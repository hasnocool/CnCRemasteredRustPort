use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// Defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors, and the C++ harness drives its own
// definitions from `cpp/extracted/foot_td/footstub.cpp`.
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

pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialFlag_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MPlayerBlitz_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut OutList_33: std::cell::LazyCell<FootOutList> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_35: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerPtr_44: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut GameToPlay_45: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Weapons_47: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_48: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_49: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_63: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_121: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_122: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_123: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_124: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_125: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_127: std::cell::LazyCell<[OverlayTypeClass; 30]> =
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
pub unsafe fn operator_post_inc_5(value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_11(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_13(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_14(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_16(value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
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
    pub IsPresent: u32,
    pub IsOneTime: u32,
    pub IsReady: u32,
    pub IsSuspended: u32,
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
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return (((*this).IsReady) != 0);
    }
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return (((*this).IsPresent) != 0);
    }
    pub unsafe fn Is_One_Time(this: *const Self) -> bool {
        return (((*this).IsOneTime != 0) && ((*this).IsPresent != 0));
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
    pub IsToRedraw: u32,
    pub IsUp: u32,
    pub IsAudible: u32,
    Countdown: i32,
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn IsInLimboFlag(this: *const Self) -> bool {
        return (((*this).IsInLimbo) != 0);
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RadioClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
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
    pub IsToRedraw: u32,
}
impl DoorClass {
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).IsToRedraw) != 0);
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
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
#[derive(Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub FirepowerBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CurUnits: u32,
    pub MaxUnit: u32,
    pub BlitzTime: TCountDownTimerClass,
    pub IsHuman: u32,
    pub IsDiscovered: u32,
    pub IsActive: u32,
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
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return ((unsafe { ObjectClass::Class_Of(this as *const ObjectClass) }) as *const TechnoTypeClass);
    }
}
pub unsafe fn Max_21(mut a: u32, mut b: u32) -> u32 {
    return (if ((a) > (b)) { a } else { b });
}
pub unsafe fn Max_22(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) > (b)) { a } else { b });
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
struct AdjacentCell_23_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_23_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_23_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_23() -> AdjacentCell_23_SyncCell<[i16; 8]> {
    AdjacentCell_23_SyncCell(unsafe {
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
pub static AdjacentCell_23: std::sync::OnceLock<AdjacentCell_23_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_23_get() -> &'static [i16; 8] {
    &AdjacentCell_23.get_or_init(|| unsafe { __static_init_AdjacentCell_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_23_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_23.get_or_init(|| unsafe { __static_init_AdjacentCell_23() });
    &mut (*(cell as *const AdjacentCell_23_SyncCell<[i16; 8]> as *mut AdjacentCell_23_SyncCell<[i16; 8]>)).0
}
pub unsafe fn Coord_Add_24(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut lo: u32 = (((((((coord1) & (65535_u32)) as i16) as i32)
        + ((((coord2) & (65535_u32)) as i16) as i32)) as u16) as u32);
    let mut hi: u32 = ((((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((coord2) >> (16)) & (65535_u32)) as i16) as i32)) as u16)
        as u32);
    return ((((hi) << (16)) | (lo)) as u32);
}
pub unsafe fn Adjacent_Cell_25(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_23_get_mut())[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Desired_Facing256_26(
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
pub unsafe fn operator_inc_27(m: *mut MoveType) -> *mut MoveType {
    (*m) = ((((*m) as i32) + (1)) as MoveType);
    return m;
}
pub unsafe fn operator_post_inc_28(m: *mut MoveType, mut _a1: i32) -> MoveType {
    let mut old: MoveType = (*m);
    (*m) = ((((*m) as i32) + (1)) as MoveType);
    return old;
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
pub type anon_34 = u32;
pub const anon_34_PATH_DELAY: anon_34 = 15;
pub const anon_34_PATH_RETRY: anon_34 = 10;
#[repr(C)]
#[derive(Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    SaveLoadPadding_FootClass: [u8; 16],
}
impl FootClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl FootClass {
pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        TechnoClass::construct_1(this as *mut TechnoClass, house);
        (*this).set_IsInitiated(0_u32);
        (*this).set_IsNewNavCom(0_u32);
        (*this).set_IsPlanningToLook(0_u32);
        (*this).set_IsDeploying(0_u32);
        (*this).set_IsFiring(0_u32);
        (*this).set_IsRotating(0_u32);
        (*this).set_IsDriving(0_u32);
        (*this).set_IsUnloading(0_u32);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);
        (*this).Member = std::ptr::null_mut();
        (*this).Team = std::ptr::null_mut();
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        (*this).NavCom = (0_u16);
        (*this).SuspendedNavCom = (0_u16);
        (*this).set_IsUnloading( (false as u32));
        (*this).set_IsDriving( (false as u32));
        (*this).set_IsInitiated( (false as u32));
        (*this).set_IsRotating( (false as u32));
        (*this).set_IsFiring( (false as u32));
        (*this).set_IsDeploying( (false as u32));
        (*this).set_IsNewNavCom( (false as u32));
        (*this).set_IsPlanningToLook( (false as u32));
        (*this).HeadToCoord = 0_u32;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).PathDelay = _arg0;
        });
        (*this).Group = (-1_i32 as u8);
        (*this).TryTryAgain = (anon_34_PATH_RETRY as i32);
        (*(*this).House).CurUnits.postfix_inc();
    }

    // The shipped `FootClass(void)` (FOOT.CPP): Speed(0) plus the body
    // writes; the normaliser drops the default constructor.
    pub unsafe fn construct(this: *mut Self) {
        TechnoClass::construct(this as *mut TechnoClass);
        (*this).set_IsInitiated(0);
        (*this).set_IsNewNavCom(0);
        (*this).set_IsPlanningToLook(0);
        (*this).set_IsDeploying(0);
        (*this).set_IsFiring(0);
        (*this).set_IsRotating(0);
        (*this).set_IsDriving(0);
        (*this).set_IsUnloading(0);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0_i32);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0_i32);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);
        (*this).set_IsDriving(0);
        (*this).set_IsInitiated(0);
        (*this).set_IsPlanningToLook(0);
        (*this).set_IsDeploying(0);
        (*this).set_IsNewNavCom(0);
        (*this).set_IsFiring(0);
        (*this).set_IsRotating(0);
        (*this).set_IsUnloading(0);
        (*this).NavCom = (0_u16);
        (*this).SuspendedNavCom = (0_u16);
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        (*this).HeadToCoord = 0_u32;
        (*this).Member = std::ptr::null_mut();
        (*this).Team = std::ptr::null_mut();
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0_i32);
            (*this).PathDelay = _arg0;
        });
        (*this).TryTryAgain = (anon_34_PATH_RETRY as i32);
        if !((*this).House).is_null() {
            (*(*this).House).CurUnits.postfix_inc();
        }
        (*this).Group = (-1_i32 as u8);
    }
    // The shipped `~FootClass` (FOOT.CPP): decrement the house unit count
    // while the game is active.
    pub unsafe fn destroy(this: *mut Self) {
        if crate::rec_game_active() && !((*this).House).is_null() {
            (*(*this).House).CurUnits.postfix_dec();
        }
    }
pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {
        return ((*this).HeadToCoord);
    }
#[allow(unconditional_panic)]
pub unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 63, 7) });
        if !(self.Team).is_null() {
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%s(%d)".as_ptr(),
                    Box::new([
                        ((*(*self.Team).Class).IniName.as_ptr()).into(),
                        (unsafe {
                            DynamicVectorClass_TeamClass_ptr_::ID(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Teams_63,
                                )),
                                (self.Team as *const c_void),
                            )
                        })
                        .into(),
                    ]),
                )
            });
        } else {
            (unsafe { MonoClass::Printf(&raw mut (*mono), c"(none)".as_ptr(), Box::new([])) });
        }
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 73, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([(self.ArchiveTarget as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 42, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([(self.NavCom as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 44, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d".as_ptr(),
                Box::new([(self.Speed as i32).into()]),
            )
        });
        if (((unsafe { AbstractClass::What_Am_I(((self as *const FootClass) as *const AbstractClass) as *const AbstractClass) }) as i32)
            != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 50, 3) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%s%s%s%s%s%s%s%s%s%s%s%s".as_ptr(),
                    Box::new(
                        [
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(0) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(0) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(0) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(1) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(1) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(1) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(2) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(2) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(2) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(3) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(3) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(3) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(4) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(4) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(4) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(5) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(5) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(5) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(6) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(6) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(6) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(7) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(7) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(7) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(8) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(8) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(8) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(9) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(9) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(9) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(10) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(10) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(10) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(11) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(11) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(11) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                            ((*_p2c_62_get_mut())[((if (((self
                                .Path[(12) as usize]
                                as i32)
                                + (1))
                                < (0))
                            {
                                -((self.Path[(12) as usize] as i32) + (1))
                            } else {
                                ((self.Path[(12) as usize] as i32) + (1))
                            }) % (9))
                                as usize])
                                .into(),
                        ],
                    ),
                )
            });
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 65, 1) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%08lX".as_ptr(),
                    Box::new([
                        (unsafe { FootClass::Head_To_Coord(((self as *const FootClass) as *const FootClass)) }).into(),
                    ]),
                )
            });
            (unsafe {
                MonoClass::Text_Print(
                    &raw mut (*mono),
                    c"X".as_ptr(),
                    ((16) + (if (self.get_IsDeploying() != 0) { 2 } else { 0 })),
                    12,
                )
            });
            (unsafe {
                MonoClass::Text_Print(
                    &raw mut (*mono),
                    c"X".as_ptr(),
                    ((16) + (if (self.get_IsRotating() != 0) { 2 } else { 0 })),
                    13,
                )
            });
            (unsafe {
                MonoClass::Text_Print(
                    &raw mut (*mono),
                    c"X".as_ptr(),
                    ((16) + (if (self.get_IsDriving() != 0) { 2 } else { 0 })),
                    15,
                )
            });
            (unsafe {
                MonoClass::Text_Print(
                    &raw mut (*mono),
                    c"X".as_ptr(),
                    ((16) + (if (self.get_IsFiring() != 0) { 2 } else { 0 })),
                    14,
                )
            });
            (unsafe {
                MonoClass::Text_Print(
                    &raw mut (*mono),
                    c"X".as_ptr(),
                    ((16) + (if (self.get_IsPlanningToLook() != 0) { 2 } else { 0 })),
                    16,
                )
            });
        }
        (unsafe { TechnoClass::Debug_Dump(((self as *const FootClass) as *const TechnoClass).cast_const(), mono) });
    }
pub unsafe fn Set_Speed(&mut self, mut speed: i32) {
        speed &= 255;
        (*(&raw const self.Speed).cast_mut()) = (speed as u8);
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { TechnoClass::Mark(((self as *mut FootClass) as *mut TechnoClass), mark) }) {
            let mut cell: i16 = (unsafe { Coord_Cell_37(self.Coord) });
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) })
                            as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                            || (!((*(*((self as *mut FootClass) as *mut AircraftClass)).Class)
                                .IsFixedWing
                                != 0))
                        {
                            (unsafe {
                                MapClass::Pick_Up(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_35,
                                    )),
                                    cell,
                                    ((self as *mut FootClass) as *mut ObjectClass),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) })
                            as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                            || (!((*(*((self as *mut FootClass) as *mut AircraftClass)).Class)
                                .IsFixedWing
                                != 0))
                        {
                            (unsafe {
                                MapClass::Place_Down(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_35,
                                    )),
                                    cell,
                                    ((self as *mut FootClass) as *mut ObjectClass),
                                )
                            });
                        }
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                cell,
                                (unsafe { ObjectClass::Overlap_List(((self as *mut FootClass) as *mut ObjectClass)) }),
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                cell,
                                (unsafe {
                                    TechnoClass::Occupy_List(((self as *mut FootClass) as *mut TechnoClass), false)
                                }),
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
pub unsafe fn Basic_Path(this: *mut Self) -> bool {
        let mut path: *mut PathType = std::ptr::null_mut();
        let mut cell: i16 = 0_i16;
        let mut skip_path: i32 = (false as i32);
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        if (unsafe { crate::Target_Legal_38((*this).NavCom) }) {
            cell = (unsafe { crate::As_Cell_58((*this).NavCom) });
            if (((unsafe { (*(this).cast_const()).Can_Enter_Cell(cell, FacingType_FACING_NONE) })
                as i32)
                == (MoveType_MOVE_NO as i32))
                && ((unsafe {
                    let _target: u16 = (*this).NavCom;
                    ObjectClass::Distance_29(this as *mut ObjectClass, _target)
                }) > (768))
            {
                let mut f2: FacingType = ((((unsafe {
                    crate::Direction_141(
                        (cell as u32),
                        ((unsafe { Coord_Cell_37((*this).Coord) }) as u32),
                    )
                }) as u32)
                    >> (5)) as FacingType);
                {
                    let mut index: u32 = 0_u32;
                    'loop_: while ((index as usize)
                        < ((::std::mem::size_of::<[i32; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                    {
                        'for_body: {
                            let mut cell2: i16 = 0_i16;
                            cell2 = (unsafe {
                                Adjacent_Cell_25(
                                    cell,
                                    ((((f2 as i32)
                                        + ((*_faceadjust_140_get_mut())[(index) as usize]))
                                        & (7)) as FacingType),
                                )
                            });
                            if (((unsafe {
                                (*(this).cast_const()).Can_Enter_Cell(cell2, FacingType_FACING_NONE)
                            }) as i32)
                                <= (MoveType_MOVE_CLOAK as i32))
                            {
                                cell = cell2;
                                break 'loop_;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !(skip_path != 0) {
                (unsafe { (*this).Mark(MarkType_MARK_UP) });
                (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                let mut found1: bool = false;
                let mut path1: PathType = <PathType>::default();
                let mut workpath1: [FacingType; 200] = [(0 as c_char); 200];
                let mut workpath2: [FacingType; 200] = [(0 as c_char); 200];
                let mut maxtype: MoveType = MoveType_MOVE_TEMP;
                if !((*(*this).House).IsHuman != 0) {
                    maxtype = MoveType_MOVE_DESTROYABLE;
                } else {
                    if (((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                        && ((unsafe {
                            let _target: u16 = (*this).NavCom;
                            ObjectClass::Distance_29(this as *mut ObjectClass, _target)
                        }) < (640))
                    {
                        maxtype = MoveType_MOVE_DESTROYABLE;
                    }
                }
                path = (unsafe {
                    let _final_moves: *mut FacingType =
                        (&mut workpath1[(0) as usize] as *mut FacingType);
                    let _maxlen: i32 = (::std::mem::size_of::<[FacingType; 200]>() as i32);
                    FootClass::Find_Path(this as *mut FootClass, cell, _final_moves, _maxlen, maxtype)
                });
                if (!(path).is_null()) && ((*path).Cost != 0) {
                    {
                        let mut __tmp_4 =
                            { ((&mut path1 as *mut PathType) as *mut c_void) };
                        let mut __tmp_5 = { (path as *const c_void) };
                        if ::std::mem::size_of::<PathType>() != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                __tmp_5,
                                __tmp_4,
                                ::std::mem::size_of::<PathType>(),
                            )
                        }
                        __tmp_4
                    };
                    found1 = true;
                    path = (unsafe {
                        let _final_moves: *mut FacingType =
                            (&mut workpath2[(0) as usize] as *mut FacingType);
                        let _maxlen: i32 = (::std::mem::size_of::<[FacingType; 200]>() as i32);
                        FootClass::Find_Path(this as *mut FootClass, cell, _final_moves, _maxlen, MoveType_MOVE_CLOAK)
                    });
                    if ((!(path).is_null()) && ((*path).Cost != 0))
                        && (((*path).Cost)
                            < (if (((path1.Cost) + ((path1.Cost) / (2))) > (3)) {
                                ((path1.Cost) + ((path1.Cost) / (2)))
                            } else {
                                (3)
                            }))
                    {
                        {
                            let mut __tmp_6 =
                                { ((&mut path1 as *mut PathType) as *mut c_void) };
                            let mut __tmp_7 = { (path as *const c_void) };
                            if ::std::mem::size_of::<PathType>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_7,
                                    __tmp_6,
                                    ::std::mem::size_of::<PathType>(),
                                )
                            }
                            __tmp_6
                        };
                        {
                            let mut __tmp_8 = { (workpath1.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_9 = { (workpath2.as_mut_ptr() as *const c_void) };
                            if ::std::mem::size_of::<[FacingType; 200]>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_9,
                                    __tmp_8,
                                    ::std::mem::size_of::<[FacingType; 200]>(),
                                )
                            }
                            __tmp_8
                        };
                    } else {
                        {
                            let mut move_: MoveType = MoveType_MOVE_MOVING_BLOCK;
                            'loop_: while ((move_ as i32) < (maxtype as i32)) {
                                'for_body: {
                                    path = (unsafe {
                                        let _final_moves: *mut FacingType =
                                            (&mut workpath2[(0) as usize] as *mut FacingType);
                                        let _maxlen: i32 =
                                            (::std::mem::size_of::<[FacingType; 200]>() as i32);
                                        FootClass::Find_Path(
                                            this,
                                            cell,
                                            _final_moves,
                                            _maxlen,
                                            move_,
                                        )
                                    });
                                    if ((!(path).is_null()) && ((*path).Cost != 0))
                                        && (((*path).Cost)
                                            < (if (((path1.Cost) + ((path1.Cost) / (2))) > (3)) {
                                                ((path1.Cost) + ((path1.Cost) / (2)))
                                            } else {
                                                (3)
                                            }))
                                    {
                                        {
                                            let mut __tmp_10 = {
                                                ((&mut path1 as *mut PathType)
                                                    as *mut c_void)
                                            };
                                            let mut __tmp_11 = { (path as *const c_void) };
                                            if ::std::mem::size_of::<PathType>() != 0 {
                                                ::std::ptr::copy_nonoverlapping(
                                                    __tmp_11,
                                                    __tmp_10,
                                                    ::std::mem::size_of::<PathType>(),
                                                )
                                            }
                                            __tmp_10
                                        };
                                        {
                                            let mut __tmp_12 =
                                                { (workpath1.as_mut_ptr() as *mut c_void) };
                                            let mut __tmp_13 = {
                                                (workpath2.as_mut_ptr() as *const c_void)
                                            };
                                            if ::std::mem::size_of::<[FacingType; 200]>() != 0 {
                                                ::std::ptr::copy_nonoverlapping(
                                                    __tmp_13,
                                                    __tmp_12,
                                                    ::std::mem::size_of::<[FacingType; 200]>(),
                                                )
                                            }
                                            __tmp_12
                                        };
                                    }
                                }
                                (unsafe {
                                    let _m: *mut MoveType = &mut move_;
                                    operator_post_inc_28(_m, 0)
                                });
                            }
                        }
                    }
                }
                if found1 {
                    (unsafe { (*this).Fixup_Path((&mut path1 as *mut PathType)) });
                    {
                        let mut __tmp_14 = {
                            ((&mut (*this).Path[(0) as usize] as *mut FacingType)
                                as *mut c_void)
                        };
                        let mut __tmp_15 = {
                            ((&mut workpath1[(0) as usize] as *mut FacingType)
                                as *const c_void)
                        };
                        let mut __tmp_16 = {
                            ((if (((*path).Length)
                                < (::std::mem::size_of::<[FacingType; 9]>() as i32))
                            {
                                ((*path).Length)
                            } else {
                                (::std::mem::size_of::<[FacingType; 9]>() as i32)
                            }) as usize)
                        };
                        if __tmp_16 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, __tmp_16)
                        }
                        __tmp_14
                    };
                }
                (unsafe { (*this).Mark(MarkType_MARK_DOWN) });
            }
            (unsafe {
                let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(&raw mut _arg0, (anon_34_PATH_DELAY as i32));
                (*this).PathDelay = _arg0;
            });
            if (((*this).Path[(0) as usize] as i32) != (FacingType_FACING_NONE as i32)) {
                return (true);
            }
            (unsafe { (*this).Stop_Driver() });
        }
        return (false);
    }
pub unsafe fn Mission_Move(&mut self) -> i32 {
        if ((!(unsafe { crate::Target_Legal_38(self.NavCom) })) && (!(self.get_IsDriving() != 0)))
            && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32))
        {
            (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
        }
        if (!(unsafe { crate::Target_Legal_38(self.TarCom) })) && (!((*self.House).IsHuman != 0)) {
            (unsafe {
                TechnoClass::Target_Something_Nearby(((self as *mut FootClass) as *mut TechnoClass),
                    ThreatType_THREAT_RANGE,
                )
            });
        }
        return ((15) + (3));
    }
pub unsafe fn Mission_Capture(&mut self) -> i32 {
        if (!(unsafe { crate::Target_Legal_38(self.NavCom) }))
            && (!(unsafe { RadioClass::In_Radio_Contact(((self as *mut FootClass) as *mut RadioClass)) }))
        {
            (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
            if !(unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                            (unsafe {
                                Coord_Cell_37(
                                    (unsafe {
                                        ObjectClass::Center_Coord(((self as *mut FootClass) as *mut ObjectClass))
                                    }),
                                )
                            }),
                        )
                    })),
                )
            })
            .is_null()
            {
                (unsafe { TechnoClass::Scatter(((self as *mut FootClass) as *mut TechnoClass), 0_u32, true, false) });
            }
        }
        return ((15) - (2));
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        if (unsafe { crate::Target_Legal_38(self.TarCom) }) {
            (unsafe { self.Approach_Target() });
        } else {
            (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
        }
        return ((15) + (2));
    }
pub unsafe fn Mission_Guard(&mut self) -> i32 {
        if !(unsafe {
            TechnoClass::Target_Something_Nearby(((self as *mut FootClass) as *mut TechnoClass), ThreatType_THREAT_RANGE)
        }) {
            (unsafe { TechnoClass::Random_Animate(((self as *mut FootClass) as *mut TechnoClass)) });
        }
        return ((15) + (unsafe { Random_Picky_54(0, 4, std::ptr::null_mut(), 0) }));
    }
pub unsafe fn Mission_Hunt(&mut self) -> i32 {
        if !(unsafe {
            TechnoClass::Target_Something_Nearby(((self as *mut FootClass) as *mut TechnoClass), ThreatType_THREAT_NORMAL)
        }) {
            (unsafe { TechnoClass::Random_Animate(((self as *mut FootClass) as *mut TechnoClass)) });
        } else {
            if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
                && (((*(unsafe { ObjectClass::Class_Of(((self as *mut FootClass) as *mut ObjectClass)) } as *const InfantryTypeClass)).Type as i32)
                    == (InfantryType_INFANTRY_E7 as i32))
            {
                (unsafe {
                    let _target: u16 = self.TarCom;
                    self.Assign_Destination(_target)
                });
                (unsafe { self.Assign_Mission(MissionType_MISSION_CAPTURE) });
            } else {
                (unsafe { self.Approach_Target() });
            }
        }
        return ((15) + (5));
    }
pub unsafe fn Mission_Timed_Hunt(&mut self) -> i32 {
        let mut rndmax: i32 = 0_i32;
        let mut changed: i32 = 0;
        if !((*self.House).IsHuman != 0) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBlitz_31)) != 0)
                && ((unsafe { TCountDownTimerClass::to_i32(&raw const (*self.House).BlitzTime) })
                    == (0)))
                || (((*self.House).CurUnits)
                    < ((((*self.House).MaxUnit).wrapping_mul(4_u32)).wrapping_div(5_u32)))
            {
                (unsafe { self.Assign_Mission(MissionType_MISSION_HUNT) });
                changed = 1;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_32)) != 0) {
                rndmax = 5000;
            } else {
                rndmax = 1000;
            }
            if ((unsafe { crate::IRandom_55(0, rndmax) }) == (1)) {
                (unsafe { self.Assign_Mission(MissionType_MISSION_HUNT) });
                changed = 1;
            }
            if !(changed != 0) {
                (unsafe { self.Mission_Guard_Area() });
            }
        }
        return ((15) + (unsafe { Random_Pick_56(0, 4) }));
    }
pub unsafe fn Stop_Driver(&mut self) -> bool {
        if (self.HeadToCoord != 0) {
            self.HeadToCoord = (0_u32);
            (unsafe { self.Set_Speed(0) });
            self.set_IsDriving( (false as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        (unsafe { self.Stop_Driver() });
        if ((*headto) != 0) {
            self.HeadToCoord = (*headto);
            self.set_IsDriving( (true as u32));
            if (unsafe {
                CellClass::Goodie_Check(
                    &raw mut (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                            (unsafe { Coord_Cell_37((*headto)) }),
                        )
                    })),
                    (self as *mut FootClass),
                    false,
                )
            }) {
                return (true);
            }
            self.HeadToCoord = (0_u32);
            self.set_IsDriving( (false as u32));
        }
        return (false);
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        if (self.get_IsUnloading() != 0) {
            return (unsafe { Coord_Add_24(self.Coord, 16777216_u32) });
        }
        if ((unsafe { RadioClass::In_Radio_Contact(((self as *const FootClass) as *const RadioClass)) })
            && (self.IsTethered != 0))
            && (((unsafe {
                AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom(((self as *const FootClass) as *const RadioClass)) } as *const AbstractClass)),
                )
            }) as i32)
                == (RTTIType_RTTI_UNIT as i32))
        {
            return (unsafe { Coord_Add_24(self.Coord, 16777216_u32) });
        }
        return (unsafe { Coord_Add_24(self.Coord, 3145728_u32) });
    }
pub unsafe fn Stun(&mut self) {
        (unsafe { self.Assign_Destination((0_u16)) });
        self.Path[(0) as usize] = FacingType_FACING_NONE;
        (unsafe { self.Stop_Driver() });
        (unsafe { TechnoClass::Stun(((self as *mut FootClass) as *mut TechnoClass)) });
    }
pub unsafe fn Approach_Target(&mut self) {
        if (unsafe { crate::Target_Legal_38(self.TarCom) }) {
            let mut maxrange: i32 =
                (if ((unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 0) })
                    > (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 1) }))
                {
                    (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 0) })
                } else {
                    (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 1) })
                });
            if (!(unsafe { crate::Target_Legal_38(self.NavCom) }))
                && ((!(unsafe {
                    let _target: u16 = self.TarCom;
                    TechnoClass::In_Range_39(((self as *mut FootClass) as *mut TechnoClass), _target, 0, true)
                })) || (!(self.IsLocked != 0)))
            {
                let obj: *mut BuildingClass = (unsafe { crate::As_Building_64(self.TarCom) });
                if !(obj).is_null() {
                    maxrange +=
                        (((unsafe { BuildingTypeClass::Width(&raw const (*(*obj).Class)) })
                            + (unsafe { BuildingTypeClass::Height(&raw const (*(*obj).Class)) }))
                            * ((256) / (4)));
                }
                maxrange -= 183;
                maxrange = (if ((maxrange) > (0)) { (maxrange) } else { (0) });
                let tcoord: u32 = (unsafe { crate::As_Coord_61(self.TarCom) });
                let mut trycoord: u32 = 0_u32;
                let tcell: i16 = (unsafe { Coord_Cell_37(tcoord) });
                let mut trycell: i16 = tcell;
                let dir: DirType = (unsafe {
                    Direction256_65(
                        tcoord,
                        (unsafe { ObjectClass::Center_Coord(((self as *mut FootClass) as *mut ObjectClass)) }),
                    )
                });
                let mut found: bool = false;
                {
                    let mut range: i32 = maxrange;
                    'loop_: while ((range) > (128)) {
                        'for_body: {
                            {
                                let mut index: i32 = 0;
                                'loop__2: while ((index as usize)
                                    < ((::std::mem::size_of::<[i32; 13]>() as usize)
                                        .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                                {
                                    'for_body_2: {
                                        trycoord = (unsafe {
                                            Coord_Move_67(
                                                tcoord,
                                                ((((dir as i32)
                                                    + ((*_angles_66_get_mut())
                                                        [(index) as usize]))
                                                    as DirType)
                                                    as i32),
                                                range,
                                            )
                                        });
                                        if ((unsafe { crate::Distance_68(trycoord, tcoord) }) < (range)) {
                                            trycell = (unsafe { Coord_Cell_37(trycoord) });
                                            if (((unsafe {
                                                self.Can_Enter_Cell(trycell, FacingType_FACING_NONE)
                                            })
                                                as i32)
                                                <= (MoveType_MOVE_CLOAK as i32))
                                                && (unsafe {
                                                    MapClass :: In_Radar_9 ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)) , trycell , )
                                                })
                                            {
                                                found = true;
                                                break 'loop__2;
                                            }
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                            if found {
                                break 'loop_;
                            }
                        }
                        range -= 256;
                    }
                }
                if (found)
                    && (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
                        != (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe { self.Assign_Destination((unsafe { crate::As_Target_39(trycell) })) });
                } else {
                    (unsafe {
                        let _target: u16 = self.TarCom;
                        self.Assign_Destination(_target)
                    });
                }
            }
        }
    }
pub unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
            == (RTTIType_RTTI_UNIT as i32))
            && ((*(*((self as *mut FootClass) as *mut UnitClass)).Class).IsToHarvest != 0)
        {
            (unsafe { self.Assign_Mission(MissionType_MISSION_HARVEST) });
            return ((1) + (unsafe { Random_Pick_56(1, 10) }));
        }
        if !(unsafe { crate::Target_Legal_38(self.ArchiveTarget) }) {
            self.ArchiveTarget = (unsafe { crate::As_Target_39((unsafe { Coord_Cell_37(self.Coord) })) });
        }
        if (unsafe { crate::Target_Legal_38(self.NavCom) }) && (unsafe { Is_Target_Cell_57(self.NavCom) })
        {
            let mut cell: i16 = (unsafe { crate::As_Cell_58(self.NavCom) });
            let x: i32 = (unsafe { Cell_X_59(cell) });
            let y: i32 = (unsafe { Cell_Y_60(cell) });
            if ((((x) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX))
                || ((y) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY)))
                || ((x)
                    >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth))))
                || ((y)
                    >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight)))
            {
                (unsafe { TechnoClass::Assign_Target(((self as *mut FootClass) as *mut TechnoClass), (0_u16)) });
                (unsafe { self.Assign_Destination((0_u16)) });
                self.ArchiveTarget =
                    (unsafe { crate::As_Target_39((unsafe { Coord_Cell_37(self.Coord) })) });
            }
        }
        let mut maxrange: i32 =
            ((if ((unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 0) })
                > (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 1) }))
            {
                (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 0) })
            } else {
                (unsafe { TechnoClass::Weapon_Range(((self as *mut FootClass) as *mut TechnoClass), 1) })
            }) + (256));
        if (!(unsafe { crate::Target_Legal_38(self.NavCom) }))
            && (((unsafe {
                let _target: u16 = self.ArchiveTarget;
                ObjectClass::Distance_29(((self as *mut FootClass) as *mut ObjectClass), _target)
            }) > (maxrange))
                || ((!(unsafe { crate::Target_Legal_38(self.TarCom) }))
                    && ((unsafe {
                        let _target: u16 = self.ArchiveTarget;
                        ObjectClass::Distance_29(((self as *mut FootClass) as *mut ObjectClass), _target)
                    }) > (512))))
        {
            (unsafe { TechnoClass::Assign_Target(((self as *mut FootClass) as *mut TechnoClass), (0_u16)) });
            (unsafe {
                let _target: u16 = self.ArchiveTarget;
                self.Assign_Destination(_target)
            });
        }
        if !(unsafe { crate::Target_Legal_38(self.TarCom) }) {
            let old: u32 = self.Coord;
            self.Coord = (unsafe { crate::As_Coord_61(self.ArchiveTarget) });
            (unsafe {
                TechnoClass::Target_Something_Nearby(((self as *mut FootClass) as *mut TechnoClass),
                    ThreatType_THREAT_AREA,
                )
            });
            self.Coord = old;
            if (unsafe { crate::Target_Legal_38(self.TarCom) }) {
                return (1);
            }
            (unsafe { TechnoClass::Random_Animate(((self as *mut FootClass) as *mut TechnoClass)) });
        } else {
            (unsafe { self.Approach_Target() });
        }
        return ((15) + (unsafe { Random_Picky_54(0, 4, std::ptr::null_mut(), 0) }));
    }
pub unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        if (unsafe { TechnoClass::Unlimbo(((self as *mut FootClass) as *mut TechnoClass), coord, dir) }) {
            (unsafe {
                let _house: *mut HouseClass = self.House;
                TechnoClass::Revealed(((self as *mut FootClass) as *mut TechnoClass), _house)
            });
            self.Path[(0) as usize] = FacingType_FACING_NONE;
            return (true);
        }
        return (false);
    }
pub unsafe fn Assign_Mission(&mut self, order: MissionType) {
        if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
            != (RTTIType_RTTI_UNIT as i32))
            || (unsafe {
                UnitClass::operator_ne(
                    &raw const (*((self as *mut FootClass) as *mut UnitClass)),
                    UnitType_UNIT_GUNBOAT,
                )
            })
        {
            self.Path[(0) as usize] = FacingType_FACING_NONE;
        }
        (unsafe { MissionClass::Assign_Mission(((self as *mut FootClass) as *mut MissionClass), order) });
    }
pub unsafe fn Limbo(&mut self) -> bool {
        if !(self.IsInLimbo != 0) {
            if !(self.Team).is_null() {
                (unsafe {
                    let _foot: *mut FootClass = (self as *mut FootClass);
                    TeamClass::Remove_3(&raw mut (*self.Team), _foot, -1_i32)
                });
            }
        }
        return (unsafe { TechnoClass::Limbo(((self as *mut FootClass) as *mut TechnoClass)) });
    }
pub unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        let result: ResultType = (unsafe {
            TechnoClass::Take_Damage(((self as *mut FootClass) as *mut TechnoClass), damage, distance, warhead, source)
        });
        if ((result as i32) != (ResultType_RESULT_NONE as i32)) && (!(self.Team).is_null()) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45)) as i32)
                != (GameEnum_GAME_NORMAL as i32))
                || ((!(source).is_null())
                    && (!(unsafe {
                        HouseClass::Is_Ally_4(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))
                    })))
            {
                (unsafe {
                    let _obj: *mut FootClass = (self as *mut FootClass);
                    TeamClass::Took_Damage(&raw mut (*self.Team), _obj, result, source)
                });
            }
        } else {
            if ((result as i32) != (ResultType_RESULT_DESTROYED as i32)) {
                let mut weap: WeaponType = WeaponType_WEAPON_NONE;
                if !(unsafe { crate::As_Techno_46(self.TarCom) }).is_null() {
                    weap = (*(unsafe {
                        TechnoClass::Techno_Type_Class(
                            &raw const (*(unsafe { crate::As_Techno_46(self.TarCom) }).cast_const()),
                        )
                    }))
                    .Primary;
                }
                let tweap: bool = (((weap as i32) != (WeaponType_WEAPON_NONE as i32))
                    && ((weap as i32) != (WeaponType_WEAPON_NIKE as i32)));
                if (!(source).is_null())
                    && ((self.Mission as i32) == (MissionType_MISSION_STICKY as i32))
                {
                    (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
                }
                if (((((!(source).is_null())
                    && (!(unsafe {
                        HouseClass::Is_Ally_4(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))
                    })))
                    && (((*(unsafe { TechnoClass::Techno_Type_Class(((self as *mut FootClass) as *mut TechnoClass)) }))
                        .Primary as i32)
                        != (WeaponType_WEAPON_NONE as i32)))
                    && ((((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        || ((*(unsafe {
                            BulletTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_47))
                                    [((*(unsafe {
                                        TechnoClass::Techno_Type_Class(((self as *mut FootClass) as *mut TechnoClass))
                                    }))
                                    .Primary) as usize]
                                    .Fires,
                            )
                        }))
                        .IsAntiAircraft
                            != 0)))
                    && ((!(unsafe { crate::Target_Legal_38(self.TarCom) }))
                        || (((!((*self.House).IsHuman != 0))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_48))
                                .IsSmartDefense
                                != 0))
                            && ((!(tweap))
                                || (!(unsafe {
                                    let _target: u16 = self.TarCom;
                                    TechnoClass::In_Range_39(((self as *mut FootClass) as *mut TechnoClass),
                                        _target,
                                        0,
                                        true,
                                    )
                                }))))))
                    && (((((((self.Mission as i32) == (MissionType_MISSION_AMBUSH as i32))
                        || ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
                        || ((self.Mission as i32) == (MissionType_MISSION_RESCUE as i32)))
                        || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                        || ((self.Mission as i32) == (MissionType_MISSION_ATTACK as i32)))
                        || ((self.Mission as i32) == (MissionType_MISSION_TIMED_HUNT as i32)))
                {
                    if !((*self.House).IsHuman != 0) {
                        if ((self.Mission as i32) == (MissionType_MISSION_TIMED_HUNT as i32)) {
                            (unsafe {
                                MissionClass::Set_Mission(((self as *mut FootClass) as *mut MissionClass),
                                    MissionType_MISSION_HUNT,
                                )
                            });
                        } else {
                            (unsafe { self.Assign_Mission(MissionType_MISSION_HUNT) });
                        }
                        (unsafe {
                            TechnoClass::Assign_Target(((self as *mut FootClass) as *mut TechnoClass),
                                (unsafe { ObjectClass::As_Target(&raw const (*(source as *const ObjectClass))) }),
                            )
                        });
                    } else {
                        if (unsafe {
                            TechnoClass::In_Range_40(((self as *mut FootClass) as *mut TechnoClass), (source as *const ObjectClass), 0, true)
                        }) {
                            (unsafe {
                                TechnoClass::Assign_Target(((self as *mut FootClass) as *mut TechnoClass),
                                    (unsafe { ObjectClass::As_Target(&raw const (*(source as *const ObjectClass))) }),
                                )
                            });
                        } else {
                            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_48))
                                .IsScatter
                                != 0)
                            {
                                (unsafe {
                                    TechnoClass::Scatter(((self as *mut FootClass) as *mut TechnoClass),
                                        0_u32,
                                        true,
                                        false,
                                    )
                                });
                            }
                        }
                    }
                } else {
                    if ((((!(self.get_IsDriving() != 0))
                        && (!(unsafe { crate::Target_Legal_38(self.TarCom) })))
                        && (!(unsafe { crate::Target_Legal_38(self.NavCom) })))
                        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_48)).IsScatter
                            != 0))
                        && (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) })
                            as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                    {
                        (unsafe {
                            TechnoClass::Scatter(((self as *mut FootClass) as *mut TechnoClass), 0_u32, true, false)
                        });
                    }
                }
            }
        }
        return (result);
    }
pub unsafe fn Active_Click_With_16(&mut self, action: ActionType, object: *mut ObjectClass) {
        'switch: {
            match { (action as i32) } {
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    if (unsafe { TechnoClass::Can_Player_Fire(((self as *mut FootClass) as *mut TechnoClass)) })
                        && (unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) })
                    {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_GUARD_AREA,
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                                (0_u16),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (unsafe {
                        TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                            MissionType_MISSION_UNLOAD,
                            (0_u16),
                            (0_u16),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                    if (unsafe { TechnoClass::Can_Player_Fire(((self as *mut FootClass) as *mut TechnoClass)) }) {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_ATTACK,
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                                (0_u16),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ENTER as i32) => {
                    if ((unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) })
                        && (!(object).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_ENTER,
                                (0_u16),
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_CAPTURE as i32) => {
                    if (unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) }) {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_CAPTURE,
                                (0_u16),
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                    if (unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) }) {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_SABOTAGE,
                                (0_u16),
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32)
                    || __v == (ActionType_ACTION_MOVE as i32) =>
                {
                    if (unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) }) {
                        (unsafe {
                            TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                                MissionType_MISSION_MOVE,
                                (0_u16),
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (unsafe { crate::Speak_40(VoxType_VOX_DEPLOY) });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Active_Click_With_17(&mut self, action: ActionType, mut cell: i16) {
        switch!(match (action as i32) {
            __v if __v == (ActionType_ACTION_HARVEST as i32) => {
                (unsafe {
                    TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                        MissionType_MISSION_HARVEST,
                        (0_u16),
                        (unsafe { crate::As_Target_39(cell) }),
                    )
                });
                break;
            }
            __v if __v == (ActionType_ACTION_MOVE as i32) => {
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_41)) {
                    let coord: u32 = (unsafe {
                        MapClass::Pixel_To_Coord(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                            (unsafe { crate::Get_Mouse_X_42() }),
                            (unsafe { crate::Get_Mouse_Y_43() }),
                        )
                    });
                    (unsafe {
                        let mut _event: EventClass = std::mem::zeroed();
                        EventClass::construct_1(
                            &raw mut _event,
                            AnimType_ANIM_MOVE_FLASH,
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_44)))
                                .Class)
                                .House,
                            coord,
                            ((1) << ((*(*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_44,
                            )))
                            .Class)
                                .House as i32)),
                        );
                        FootOutList::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_33)),
                            &mut _event,
                        )
                    });
                }
            }
            __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
                    != (RTTIType_RTTI_AIRCRAFT as i32))
                    || (unsafe {
                        CellClass::Is_Visible_15(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_35,
                                    )),
                                    cell,
                                )
                            })),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_44)),
                        )
                    })
                {
                    (unsafe {
                        TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                            MissionType_MISSION_MOVE,
                            (0_u16),
                            (unsafe { crate::As_Target_39(cell) }),
                        )
                    });
                }
                break;
            }
            __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                (unsafe {
                    TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                        MissionType_MISSION_ATTACK,
                        (unsafe { crate::As_Target_39(cell) }),
                        (0_u16),
                    )
                });
                break;
            }
            __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                if (unsafe { TechnoClass::Can_Player_Fire(((self as *mut FootClass) as *mut TechnoClass)) })
                    && (unsafe { TechnoClass::Can_Player_Move(((self as *mut FootClass) as *mut TechnoClass)) })
                {
                    (unsafe {
                        TechnoClass::Player_Assign_Mission(((self as *mut FootClass) as *mut TechnoClass),
                            MissionType_MISSION_GUARD_AREA,
                            (unsafe { crate::As_Target_39(cell) }),
                            (0_u16),
                        )
                    });
                }
                break;
            }
            _ => {}
        });
    }
pub unsafe fn Per_Cell_Process(&mut self, center: bool) {
        self.set_IsUnloading( (false as u32));
        if ((self.Cloak as i32) == (CloakType_CLOAKED as i32)) {
            {
                let mut face: FacingType = FacingType_FACING_N;
                'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                    'for_body: {
                        let mut cell: i16 = (unsafe {
                            Adjacent_Cell_25((unsafe { Coord_Cell_37(self.Coord) }), face)
                        });
                        if (unsafe {
                            MapClass::In_Radar_9(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                cell,
                            )
                        }) {
                            let techno: *const TechnoClass = (unsafe {
                                CellClass::Cell_Techno(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_35,
                                            )),
                                            cell,
                                        )
                                    })),
                                )
                            })
                            .cast_const();
                            if ((!(techno).is_null())
                                && (!(unsafe {
                                    HouseClass::Is_Ally_4(
                                        &raw const (*(self.House).cast_const()),
                                        (techno as *const ObjectClass),
                                    )
                                })))
                                && ((*(unsafe {
                                    TechnoClass::Techno_Type_Class(&raw const (*(techno as *const TechnoClass)))
                                }))
                                .IsScanner
                                    != 0)
                            {
                                (unsafe { TechnoClass::Do_Shimmer(((self as *mut FootClass) as *mut TechnoClass)) });
                                break 'loop_;
                            }
                        }
                    }
                    (unsafe {
                        let _value: *mut FacingType = &mut face;
                        operator_post_inc_12(_value, 0)
                    });
                }
            }
        }
        if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
            != (RTTIType_RTTI_UNIT as i32))
            || (unsafe {
                UnitClass::operator_ne(
                    &raw const (*((self as *mut FootClass) as *mut UnitClass)),
                    UnitType_UNIT_GUNBOAT,
                )
            })
        {
            let mut inrange: bool = (unsafe {
                let _target: u16 = self.TarCom;
                TechnoClass::In_Range_39(((self as *mut FootClass) as *mut TechnoClass), _target, 0, true)
            });
            let techno: *const TechnoClass = (unsafe { crate::As_Techno_46(self.TarCom) }).cast_const();
            if (!(techno).is_null())
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
                    != (RTTIType_RTTI_BUILDING as i32))
            {
                let foot: *const FootClass = (techno as *const FootClass);
                let mut speed: MPHType =
                    (*(unsafe { (ObjectClass::Class_Of(&raw const (*(techno as *const ObjectClass))) as *const TechnoTypeClass) })).MaxSpeed;
                let rangecoord: u32 = if ((speed as i32) > (MPHType_MPH_SLOW as i32)) {
                    (unsafe { (*foot).Likely_Coord() })
                } else {
                    (unsafe { ObjectClass::Target_Coord(&raw const (*(foot as *const ObjectClass))) })
                };
                inrange =
                    (unsafe { TechnoClass::In_Range_38(((self as *mut FootClass) as *mut TechnoClass), rangecoord, 0) });
            }
            if ((unsafe { crate::Target_Legal_38(self.TarCom) })
                && (((((self.Mission as i32) == (MissionType_MISSION_RESCUE as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                    || ((self.Mission as i32) == (MissionType_MISSION_ATTACK as i32)))
                    || ((self.Mission as i32) == (MissionType_MISSION_HUNT as i32))))
                && (inrange)
            {
                (unsafe { self.Assign_Destination((0_u16)) });
                self.Path[(0) as usize] = FacingType_FACING_NONE;
            }
        }
        let trigger: *mut TriggerClass = (unsafe {
            CellClass::Get_Trigger(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        (unsafe { Coord_Cell_37(self.Coord) }),
                    )
                })),
            )
        });
        if (((self.Cloak as i32) != (CloakType_CLOAKED as i32)) && (!(trigger).is_null()))
            && (((*trigger).House as i32) == ((unsafe { ObjectClass::Owner(((self as *const FootClass) as *const ObjectClass)) }) as i32))
        {
            (unsafe {
                TriggerClass::Spring_6(
                    &raw mut (*trigger),
                    EventType_EVENT_PLAYER_ENTERED,
                    (unsafe { Coord_Cell_37(self.Coord) }),
                )
            });
        }
        (unsafe {
            let _object: *mut FootClass = (self as *mut FootClass);
            CellClass::Goodie_Check(
                &raw mut (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        (unsafe { Coord_Cell_37(self.Coord) }),
                    )
                })),
                _object,
                true,
            )
        });
        (unsafe { TechnoClass::Per_Cell_Process(((self as *mut FootClass) as *mut TechnoClass), center) });
    }
pub unsafe fn Override_Mission(&mut self, mission: MissionType, tarcom: u16, navcom: u16) {
        self.SuspendedNavCom = self.NavCom;
        (unsafe {
            TechnoClass::Override_Mission(((self as *mut FootClass) as *mut TechnoClass), mission, tarcom, navcom)
        });
        (unsafe { self.Assign_Destination(navcom) });
    }
pub unsafe fn Restore_Mission(&mut self) -> bool {
        if (unsafe { TechnoClass::Restore_Mission(((self as *mut FootClass) as *mut TechnoClass)) }) {
            (unsafe {
                let _target: u16 = self.SuspendedNavCom;
                self.Assign_Destination(_target)
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_ON_DEPOT as i32) => {
                    if !((unsafe {
                        CellClass::Cell_Building(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_35,
                                    )),
                                    (unsafe {
                                        Coord_Cell_37(
                                            (unsafe {
                                                ObjectClass::Center_Coord(((self as *mut FootClass) as *mut ObjectClass))
                                            }),
                                        )
                                    }),
                                )
                            })),
                        )
                    })
                    .is_null())
                    {
                        let building: *const BuildingClass = (unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        (unsafe {
                                            Coord_Cell_37(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(((self as *mut FootClass) as *mut ObjectClass),
                                                    )
                                                }),
                                            )
                                        }),
                                    )
                                })),
                            )
                        })
                        .cast_const();
                        if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_REPAIR,
                            )
                        }) {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_REPAIR as i32) => {
                    if (unsafe { crate::Target_Legal_38(self.NavCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_RUN_AWAY as i32) => {
                    if (unsafe { RadioClass::In_Radio_Contact(((self as *mut FootClass) as *mut RadioClass)) }) {
                        if ((self.NavCom as i32)
                            == ((unsafe {
                                ObjectClass::As_Target(
                                    &raw const (*(unsafe { RadioClass::Contact_With_Whom(((self as *mut FootClass) as *mut RadioClass)) } as *mut ObjectClass)),
                                )
                            }) as i32))
                        {
                            (unsafe { self.Assign_Destination((0_u16)) });
                        }
                    }
                    if ((self.Mission as i32) == (MissionType_MISSION_SLEEP as i32)) {
                        (unsafe { self.Assign_Mission(MissionType_MISSION_GUARD) });
                        (unsafe { ObjectClass::Commence(((self as *mut FootClass) as *mut ObjectClass)) });
                    }
                    if ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32)) {
                        (unsafe { self.Assign_Mission(MissionType_MISSION_GUARD) });
                    }
                    if (!(self.get_IsRotating() != 0)) && (!(unsafe { crate::Target_Legal_38(self.NavCom) })) {
                        (unsafe {
                            TechnoClass::Scatter(((self as *mut FootClass) as *mut TechnoClass), 0_u32, true, true)
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_NEED_TO_MOVE as i32) => {
                    (*param) = (self.NavCom as i32);
                    if !(unsafe { crate::Target_Legal_38(self.NavCom) }) {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_MOVE_HERE as i32) => {
                    if ((self.NavCom as i32) != (((*param) as u16) as i32)) {
                        if (((unsafe { crate::As_Target_39((unsafe { Coord_Cell_37(self.Coord) })) })
                            as i32)
                            == (((*param) as u16) as i32))
                        {
                            return (RadioMessageType_RADIO_YEA_NOW_WHAT);
                        } else {
                            if ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                                && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32))
                            {
                                (unsafe { self.Assign_Mission(MissionType_MISSION_MOVE) });
                            }
                            (unsafe { self.Assign_Destination(((*param) as u16)) });
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_TRYING_TO_LOAD as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                        || ((self.MissionQueue as i32) == (MissionType_MISSION_ENTER as i32))
                    {
                        (unsafe {
                            TechnoClass::Receive_Message(((self as *mut FootClass) as *mut TechnoClass),
                                from,
                                message,
                                param,
                            )
                        });
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (unsafe {
            TechnoClass::Receive_Message(((self as *mut FootClass) as *mut TechnoClass), from, message, param)
        });
    }
pub unsafe fn Mission_Enter(&mut self) -> i32 {
        let mut contact: *mut TechnoClass =
            (unsafe { RadioClass::Contact_With_Whom(((self as *mut FootClass) as *mut RadioClass)) });
        if (contact).is_null() {
            contact = (unsafe { crate::As_Techno_46(self.ArchiveTarget) });
        }
        if (contact).is_null() {
            contact = (unsafe { crate::As_Techno_46(self.NavCom) });
        }
        if !((contact).is_null()) {
            if (((unsafe {
                RadioClass::Transmit_Message_4(((self as *mut FootClass) as *mut RadioClass),
                    RadioMessageType_RADIO_DOCKING,
                    (contact as *mut RadioClass)
                )
            }) as i32)
                != (RadioMessageType_RADIO_ROGER as i32))
                && (!(self.IsTethered != 0))
            {
                (unsafe {
                    RadioClass::Transmit_Message_5(((self as *mut FootClass) as *mut RadioClass),
                        RadioMessageType_RADIO_OVER_OUT,
                    )
                });
                (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
            }
        } else {
            if ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)) {
                if (((unsafe { AbstractClass::What_Am_I(((self as *mut FootClass) as *mut AbstractClass)) }) as i32)
                    == (RTTIType_RTTI_UNIT as i32))
                    && ((*(*((self as *mut FootClass) as *mut UnitClass)).Class).IsToHarvest != 0)
                {
                    (unsafe { self.Assign_Mission(MissionType_MISSION_HARVEST) });
                    (unsafe {
                        let _target: u16 =
                            (unsafe { ObjectClass::As_Target(((self as *mut FootClass) as *mut ObjectClass)) });
                        TechnoClass::Assign_Target(((self as *mut FootClass) as *mut TechnoClass), _target)
                    });
                    (unsafe { self.Assign_Destination((0_u16)) });
                } else {
                    self.ArchiveTarget = (0_u16);
                    (unsafe { TechnoClass::Enter_Idle_Mode(((self as *mut FootClass) as *mut TechnoClass), false) });
                }
            }
        }
        return ((15) / (2));
    }
pub unsafe fn Assign_Destination(&mut self, target: u16) {
        self.NavCom = target;
    }
pub unsafe fn Detach_All(&mut self, all: bool) {
        if !(self.Team).is_null() {
            (unsafe {
                let _foot: *mut FootClass = (self as *mut FootClass);
                TeamClass::Remove_3(&raw mut (*self.Team), _foot, -1_i32)
            });
        }
        self.Team = std::ptr::null_mut();
        (unsafe { ObjectClass::Detach_All(((self as *mut FootClass) as *mut ObjectClass), all) });
    }
pub unsafe fn Rescue_Mission(this: *mut Self, mut tarcom: u16) -> i32 {
        if !(unsafe { crate::Target_Legal_38(tarcom) }) {
            return (0);
        }
        if (((*this).TarCom as i32) == (tarcom as i32)) {
            return (-(unsafe { TechnoClass::Risk(this as *mut TechnoClass) }));
        }
        if (unsafe { crate::Target_Legal_38((*this).TarCom) }) {
            let mut techno: *mut TechnoClass = (unsafe { crate::As_Techno_46((*this).TarCom) });
            if (!(techno).is_null())
                && (((*(unsafe {
                    TechnoClass::Techno_Type_Class(&raw const (*(techno).cast_const()))
                }))
                .Primary as i32)
                    != (WeaponType_WEAPON_NONE as i32))
            {
                return (0);
            }
        }
        if ((!((*this).Team).is_null())
            || (((*this).Mission as i32) == (MissionType_MISSION_HARVEST as i32)))
            || (!((unsafe { TechnoClass::Risk(this as *mut TechnoClass) }) != 0))
        {
            return (0);
        }
        let mut dist: i32 = ((unsafe { ObjectClass::Distance_29(this as *mut ObjectClass, tarcom) })
            - (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) }));
        let mut threat: i32 = ((unsafe { TechnoClass::Risk(this as *mut TechnoClass) }) * (256));
        let mut speed: i32 = -1_i32;
        if ((dist) > (0)) {
            speed = ((unsafe {
                Max_21(
                    ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MaxSpeed as u32),
                    1_u32,
                )
            }) as i32);
            let mut ratio: i32 = if ((speed) > (0)) {
                (unsafe { Max_22(((dist) / (speed)), 1) })
            } else {
                1
            };
            threat = (unsafe { Max_22(((threat) / (ratio)), 1) });
        }
        return (threat);
    }
pub unsafe fn Death_Announcement(&self, source: *const TechnoClass) {
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45)) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            && ((*self.House).IsHuman != 0))
            || (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45)) as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                && (unsafe {
                    TechnoClass::Is_Discovered_By_Player(((self as *const FootClass) as *const TechnoClass),
                        std::ptr::null_mut(),
                    )
                }))
                || (unsafe {
                    TechnoClass::Is_Owned_By_Player(((self as *const FootClass) as *const TechnoClass),
                        std::ptr::null_mut(),
                    )
                }))
        {
            if ((!(!(source).is_null()))
                || (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                    != (RTTIType_RTTI_INFANTRY as i32)))
                || (unsafe {
                    InfantryClass::operator_ne(
                        &raw const (*(source as *const InfantryClass)),
                        InfantryType_INFANTRY_RAMBO,
                    )
                })
            {
                if ((((unsafe { AbstractClass::What_Am_I(((self as *const FootClass) as *const AbstractClass) as *const AbstractClass) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                    && ((*(unsafe { ObjectClass::Class_Of(((self as *const FootClass) as *const ObjectClass)) } as *const InfantryTypeClass)).IsCivilian
                        != 0))
                    && (!((*((self as *const FootClass) as *mut InfantryClass)).IsTechnician != 0))
                {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_49))
                        .IsDeathAnnounce
                        != 0)
                    {
                        (unsafe {
                            let _house: *mut HouseClass = self.House;
                            let _coord: u32 =
                                (unsafe { ObjectClass::Center_Coord(((self as *const FootClass) as *const ObjectClass)) });
                            crate::Speak_50(VoxType_VOX_DEAD_CIV, _house, _coord)
                        });
                    }
                } else {
                    if ((self.House)
                        != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_44)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45))
                            as i32)
                            != (GameEnum_GAME_NORMAL as i32))
                    {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_49))
                            .IsDeathAnnounce
                            != 0)
                        {
                            (unsafe { crate::Speak_51(VoxType_VOX_ENEMY_UNIT, self.House) });
                        }
                    } else {
                        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_45))
                            as i32)
                            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                            && ((*self.House).IsHuman != 0))
                            || ((self.House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_44))))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_49))
                                .IsDeathAnnounce
                                != 0)
                        {
                            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_49))
                                .IsDeathAnnounce
                                != 0)
                            {
                                (unsafe {
                                    let _house: *mut HouseClass = self.House;
                                    let _coord: u32 = (unsafe {
                                        ObjectClass::Center_Coord(((self as *const FootClass) as *const ObjectClass))
                                    });
                                    crate::Speak_50(VoxType_VOX_UNIT_LOST, _house, _coord)
                                });
                            } else {
                                'switch: {
                                    match { ((*self.House).ActLike as i32) } {
                                        __v if __v == (HousesType_HOUSE_GOOD as i32) => {
                                            (unsafe {
                                                let _house: *mut HouseClass = self.House;
                                                let _coord: u32 = (unsafe {
                                                    ObjectClass::Center_Coord(((self as *const FootClass) as *const ObjectClass),
                                                    )
                                                });
                                                crate::Speak_50(VoxType_VOX_DEAD_GDI, _house, _coord)
                                            });
                                            break 'switch;
                                        }
                                        __v if __v == (HousesType_HOUSE_BAD as i32) => {
                                            (unsafe {
                                                let _house: *mut HouseClass = self.House;
                                                let _coord: u32 = (unsafe {
                                                    ObjectClass::Center_Coord(((self as *const FootClass) as *const ObjectClass),
                                                    )
                                                });
                                                crate::Speak_50(VoxType_VOX_DEAD_NOD, _house, _coord)
                                            });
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
        }
    }
pub unsafe fn Greatest_Threat(&self, mut method: ThreatType) -> u16 {
        if (((*self.House).IsHuman != 0) && (self.IsCloakable != 0))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
        {
            return (0_u16);
        }
        if (((*(unsafe { TechnoClass::Techno_Type_Class(((self as *const FootClass) as *const TechnoClass)) })).Primary
            as i32)
            != (WeaponType_WEAPON_NONE as i32))
            && ((*(unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_47))[((*(unsafe {
                        TechnoClass::Techno_Type_Class(((self as *const FootClass) as *const TechnoClass))
                    }))
                    .Primary)
                        as usize]
                        .Fires,
                )
            }))
            .IsAntiAircraft
                != 0)
        {
            method = (unsafe {
                let _a: ThreatType = method;
                operator_bitor_53(_a, ThreatType_THREAT_AIR)
            });
        }
        if (((*(unsafe { TechnoClass::Techno_Type_Class(((self as *const FootClass) as *const TechnoClass)) })).Secondary
            as i32)
            != (WeaponType_WEAPON_NONE as i32))
            && ((*(unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_47))[((*(unsafe {
                        TechnoClass::Techno_Type_Class(((self as *const FootClass) as *const TechnoClass))
                    }))
                    .Secondary)
                        as usize]
                        .Fires,
                )
            }))
            .IsAntiAircraft
                != 0)
        {
            method = (unsafe {
                let _a: ThreatType = method;
                operator_bitor_53(_a, ThreatType_THREAT_AIR)
            });
        }
        return (unsafe {
            TechnoClass::Greatest_Threat(((self as *const FootClass) as *const TechnoClass).cast_const(),
                (unsafe {
                    let _a: ThreatType = method;
                    operator_bitor_53(
                        _a,
                        (unsafe {
                            let _a: ThreatType = (unsafe {
                                operator_bitor_53(
                                    ThreatType_THREAT_VEHICLES,
                                    ThreatType_THREAT_BUILDINGS,
                                )
                            });
                            operator_bitor_53(_a, ThreatType_THREAT_INFANTRY)
                        }),
                    )
                }),
            )
        });
    }
pub unsafe fn Detach(&mut self, target: u16, all: bool) {
        (unsafe { TechnoClass::Detach(((self as *mut FootClass) as *mut TechnoClass), target, all) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialFlag_30)) {
            if ((self.ArchiveTarget as i32) == (target as i32)) {
                self.ArchiveTarget = (0_u16);
            }
        }
        if ((self.SuspendedNavCom as i32) == (target as i32)) {
            self.SuspendedNavCom = (0_u16);
            self.SuspendedMission = MissionType_MISSION_NONE;
        }
        if ((self.NavCom as i32) == (target as i32)) {
            self.NavCom = (0_u16);
            self.Path[(0) as usize] = FacingType_FACING_NONE;
            (unsafe { self.Restore_Mission() });
        }
        if ((self.TarCom as i32) == (target as i32)) && ((*self.House).IsHuman != 0) {
            self.Path[(0) as usize] = FacingType_FACING_NONE;
        }
    }
pub unsafe fn Offload_Tiberium_Bail(&mut self) -> i32 {
        return (0);
    }
pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _a1: FacingType) -> MoveType {
        return MoveType_MOVE_OK;
    }
pub unsafe fn Can_Demolish(&self) -> bool {
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(((self as *const FootClass) as *const AbstractClass) as *const AbstractClass) }) as i32) } {
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                {
                    if (((unsafe { RadioClass::In_Radio_Contact(((self as *const FootClass) as *const RadioClass)) })
                        && (((unsafe {
                            AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom(((self as *const FootClass) as *const RadioClass)) } as *const AbstractClass)),
                            )
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32)))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*((unsafe {
                                    RadioClass::Contact_With_Whom(((self as *const FootClass) as *const RadioClass))
                                })
                                    as *mut BuildingClass)),
                                StructType_STRUCT_REPAIR,
                            )
                        }))
                        && ((unsafe {
                            let _object: *const AbstractClass = (unsafe { RadioClass::Contact_With_Whom(((self as *const FootClass) as *const RadioClass)) } as *const AbstractClass);
                            ObjectClass::Distance_32(((self as *const FootClass) as *const ObjectClass), _object)
                        }) < (128))
                    {
                        return (true);
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe { TechnoClass::Can_Demolish(((self as *const FootClass) as *const TechnoClass).cast_const()) });
    }
pub unsafe fn Sell_Back(&mut self, control: i32) {
        if ((control) != (0)) {
            if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_44))) {
                (unsafe { crate::Sound_Effect_52((VocType_VOC_CASHTURN as i32)) });
            }
            (unsafe {
                let _money: u32 =
                    ((unsafe { TechnoClass::Refund_Amount(((self as *mut FootClass) as *mut TechnoClass)) }) as u32);
                HouseClass::Refund_Money(&raw mut (*self.House), _money)
            });
            (unsafe { self.Stun() });
            (unsafe { self.Limbo() });
            (unsafe { TechnoClass::Delete_This(((self as *mut FootClass) as *mut TechnoClass)) });
        }
    }
pub unsafe fn Likely_Coord(&self) -> u32 {
        if ((unsafe { FootClass::Head_To_Coord(((self as *const FootClass) as *const FootClass)) }) != 0) {
            return (unsafe { FootClass::Head_To_Coord(((self as *const FootClass) as *const FootClass)) });
        }
        return (unsafe { ObjectClass::Target_Coord(((self as *const FootClass) as *const ObjectClass)) });
    }
pub unsafe fn Fixup_Path(&mut self, _a0: *mut PathType) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _p2c_62_SyncCell<T>(T);
impl<T> std::ops::Deref for _p2c_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _p2c_62_SyncCell<T> {}
unsafe impl<T> Send for _p2c_62_SyncCell<T> {}

pub unsafe fn __static_init__p2c_62() -> _p2c_62_SyncCell<[*const c_char; 9]> {
    _p2c_62_SyncCell(unsafe {
        [
            c"-".as_ptr(),
            c"0".as_ptr(),
            c"1".as_ptr(),
            c"2".as_ptr(),
            c"3".as_ptr(),
            c"4".as_ptr(),
            c"5".as_ptr(),
            c"6".as_ptr(),
            c"7".as_ptr(),
        ]

    })
}

/// The static, initialised exactly once.
pub static _p2c_62: std::sync::OnceLock<_p2c_62_SyncCell<[*const c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _p2c_62_get() -> &'static [*const c_char; 9] {
    &_p2c_62.get_or_init(|| unsafe { __static_init__p2c_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _p2c_62_get_mut() -> &'static mut [*const c_char; 9] {
    let cell = _p2c_62.get_or_init(|| unsafe { __static_init__p2c_62() });
    &mut (*(cell as *const _p2c_62_SyncCell<[*const c_char; 9]> as *mut _p2c_62_SyncCell<[*const c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _angles_66_SyncCell<T>(T);
impl<T> std::ops::Deref for _angles_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _angles_66_SyncCell<T> {}
unsafe impl<T> Send for _angles_66_SyncCell<T> {}

pub unsafe fn __static_init__angles_66() -> _angles_66_SyncCell<[i32; 13]> {
    _angles_66_SyncCell(unsafe {
    [
        0, 8, -8_i32, 16, -16_i32, 24, -24_i32, 32, -32_i32, 48, -48_i32, 64, -64_i32,
    ]

    })
}

/// The static, initialised exactly once.
pub static _angles_66: std::sync::OnceLock<_angles_66_SyncCell<[i32; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _angles_66_get() -> &'static [i32; 13] {
    &_angles_66.get_or_init(|| unsafe { __static_init__angles_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _angles_66_get_mut() -> &'static mut [i32; 13] {
    let cell = _angles_66.get_or_init(|| unsafe { __static_init__angles_66() });
    &mut (*(cell as *const _angles_66_SyncCell<[i32; 13]> as *mut _angles_66_SyncCell<[i32; 13]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DriveClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub IsHarvesting: u32,
    pub IsReturning: u32,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub IsHarvesting: u32,
    pub IsReturning: u32,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TarComClass {}
#[repr(C)]
#[derive(Clone)]
pub struct UnitClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub IsHarvesting: u32,
    pub IsReturning: u32,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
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
pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: UnitType) -> bool {
        return !(unsafe { UnitClass::operator_eq(&raw const (*this), type_) });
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
    pub Comment: TCountDownTimerClass,
    pub IsTechnician: u32,
    pub IsStoked: u32,
    pub IsProne: u32,
    pub IsBoxing: u32,
    pub StopDriverFrame: i32,
    pub Fear: u8,
    pub SaveLoadPadding_InfantryClass: [u8; 32],
}
impl InfantryClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: InfantryType) -> bool {
        return !(unsafe { InfantryClass::operator_eq(&raw const (*this), type_) });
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub IsTickedOff_FootClass: u32,
    pub IsCloakable_FootClass: u32,
    pub IsLeader_FootClass: u32,
    pub IsALoaner_FootClass: u32,
    pub IsLocked_FootClass: u32,
    pub IsInRecoilState_FootClass: u32,
    pub IsTethered_FootClass: u32,
    pub IsOwnedByPlayer_FootClass: u32,
    pub IsDiscoveredByPlayer_FootClass: u32,
    pub IsDiscoveredByComputer_FootClass: u32,
    pub IsALemon_FootClass: u32,
    pub IsSecondShot_FootClass: u32,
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
    pub Bits: u32,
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
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const AircraftTypeClass,
    pub SecondaryFacing: FacingClass,
    pub IsLanding: u32,
    pub IsTakingOff: u32,
    pub IsHoming: u32,
    pub IsHovering: u32,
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
pub unsafe fn operator_eq(this: *const Self, mut type_: AircraftType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: AircraftType) -> bool {
        return !(unsafe { AircraftClass::operator_eq(&raw const (*this), type_) });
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub IsReadyToCommence: u32,
    pub IsRepairing: u32,
    pub IsWrenchVisible: u32,
    pub IsGoingToBlow: u32,
    pub IsSurvivorless: u32,
    pub IsCharging: u32,
    pub IsCharged: u32,
    pub IsCaptured: u32,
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
pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn operator_ne(this: *const Self, mut type_: StructType) -> bool {
        return !(unsafe { BuildingClass::operator_eq(&raw const (*this), type_) });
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Object: *mut ObjectClass,
    pub SortTarget: u16,
    pub OwnerHouse: HousesType,
    pub Loops: c_char,
    pub IsToDelete: u32,
    pub IsBrandNew: u32,
    pub IsAlternate: u32,
    pub IsInvisible: u32,
    pub VisibleFlags: u32,
    pub Class: *const AnimTypeClass,
    pub Delay: u8,
    pub Accum: u8,
    pub VirtualAnim: *mut AnimClass,
    pub KillTime: u64,
    pub SaveLoadPadding_AnimClass: [u8; 24],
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
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Class: *const BulletTypeClass,
    pub Payback: *mut TechnoClass,
    pub PrimaryFacing: FacingClass,
    pub IsInaccurate: u32,
    pub IsToAnimate: u32,
    pub Altitude: i32,
    pub Riser: i8,
    pub TarCom: u16,
    pub IsLocked: u32,
    pub SaveLoadPadding_BulletClass: [u8; 32],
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
    pub IsActive: u32,
    pub IsSuspended: u32,
    pub IsDifferent: u32,
    pub IsBlocked: u32,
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
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn Is_Blocked(this: *mut Self) -> bool {
        return ((*this).IsBlocked != 0);
    }
    pub unsafe fn Set_Is_Blocked(this: *mut Self, mut set: bool) {
        (*this).IsBlocked = (set as u32);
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
    pub IsForcedActive: u32,
    pub IsHasBeen: u32,
    pub IsFullStrength: u32,
    pub IsUnderStrength: u32,
    pub IsReforming: u32,
    pub IsLagging: u32,
    pub IsAltered: u32,
    pub IsMoving: u32,
    pub IsNextMission: u32,
    pub Suspended: u32,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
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
    pub IsBibbed: u32,
    pub IsWall: u32,
    pub IsWooden: u32,
    pub IsFactory: u32,
    pub IsSimpleDamage: u32,
    pub IsSturdy: u32,
    pub IsCaptureable: u32,
    pub IsRegulated: u32,
    pub IsUnsellable: u32,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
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
    pub IsCrateGoodie: u32,
    pub IsPieceOfEight: u32,
    pub IsCrusher: u32,
    pub IsToHarvest: u32,
    pub IsChunkyShape: u32,
    pub IsRadarEquipped: u32,
    pub IsFireAnim: u32,
    pub IsLockTurret: u32,
    pub IsTracked: u32,
    pub IsGigundo: u32,
    pub IsCloakable: u32,
    pub IsAnimating: u32,
    pub Type: UnitType,
    pub Speed: SpeedType,
    pub ROT: u8,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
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
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsAvoidingTiberium: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 34],
    pub FireLaunch: c_char,
    pub ProneLaunch: c_char,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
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
    pub IsFixedWing: u32,
    pub IsLandable: u32,
    pub IsRotorEquipped: u32,
    pub IsRotorCustom: u32,
    pub Type: AircraftType,
    pub ROT: u8,
    pub Mission: MissionType,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsHigh: u32,
    pub IsArcing: u32,
    pub IsHoming: u32,
    pub IsDropping: u32,
    pub IsInvisible: u32,
    pub IsProximityArmed: u32,
    pub IsFlameEquipped: u32,
    pub IsFueled: u32,
    pub IsFaceless: u32,
    pub IsInaccurate: u32,
    pub IsTranslucent: u32,
    pub IsAntiAircraft: u32,
    pub Type: BulletType,
    pub MaxSpeed: MPHType,
    pub Warhead: WarheadType,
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub IsWall: u32,
    pub IsWooden: u32,
    pub Type: OverlayType,
    pub FullName: i32,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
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
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsLearning: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsMercenary: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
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
pub struct DynamicVectorClass_TeamClass_ptr_ {
    Items: [*mut TeamClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_TeamClass_ptr_ {
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut TeamClass)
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
}
impl Default for DynamicVectorClass_TeamClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_TeamClass_ptr_ {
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
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    pub IsRepairActive: u32,
    pub IsUpgradeActive: u32,
    pub IsDemolishActive: u32,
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
pub struct anon_71 {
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
pub union anon_36 {
    pub Occupy: anon_71,
    pub Composite: u8,
}
impl Default for anon_36 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub IsPlot: u32,
    pub IsCursorHere: u32,
    pub IsMapped: u32,
    pub IsVisible: u32,
    pub IsTrigger: u32,
    pub IsWaypoint: u32,
    pub IsRadarCursor: u32,
    pub IsFlagged: u32,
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
    pub Flag: anon_36,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub SaveLoadPadding: [u8; 28],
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: SmudgeType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Class: *const SmudgeTypeClass,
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
pub unsafe fn operator_bitor_53(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_73(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return ((((a as u16) as i32) & ((b as u16) as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_74(mut a: ThreatType) -> ThreatType {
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
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    pub IsRepairActive: u32,
    pub IsUpgradeActive: u32,
    pub IsDemolishActive: u32,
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
    pub IsForwardScan: u32,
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
    pub IsTargettingMode: u32,
    pub IsSellMode: u32,
    pub FadingLight: [u8; 256],
    pub Cells: [CellClass; 4096],
    pub SaveLoadPadding: [u8; 1024],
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
    pub IsBuildSlowdown: u32,
    pub IsWallDestroyer: u32,
    pub IsContentScan: u32,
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
pub struct GameOptionsClass {
    pub IsDeathAnnounce: u32,
}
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
    pub IsJurassic: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisceroids: u32,
    pub IsEarlyWin: u32,
    pub IsSmartDefense: u32,
    pub IsScatter: u32,
    pub HealthBarDisplayMode: SpecialClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: SpecialClass_eResourceBarDisplayMode,
    pub IsDefenderAdvantage: u32,
    pub IsTreeTarget: u32,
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
pub unsafe fn Coord_X_128(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_129(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_59(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_60(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_130(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_131(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_132(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_59(cell) });
        let _y: i32 = (unsafe { Cell_Y_60(cell) });
        XY_Coord_131(_x, _y)
    });
}
pub unsafe fn Coord_Cell_37(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_67(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_128(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_129(coord) }) + (y));
        XY_Coord_131(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_133(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_56(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_122))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_123))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_124))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_125))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_121))
            [(house as i32) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_127))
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
pub unsafe fn Direction256_65(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe {
        let _srcx: i32 = (unsafe { Coord_X_128(coord1) });
        let _srcy: i32 = (unsafe { Coord_Y_129(coord1) });
        let _dstx: i32 = (unsafe { Coord_X_128(coord2) });
        let _dsty: i32 = (unsafe { Coord_Y_129(coord2) });
        Desired_Facing256_26(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Adjacent_Cell_138(mut cell: i16, mut dir: DirType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_23_get_mut())
            [(unsafe { crate::Dir_Facing_139(dir) }) as usize] as i32)) as i16);
}
pub unsafe fn Is_Target_Cell_57(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Random_Picky_54(
    mut a: i32,
    mut b: i32,
    mut sfile: *mut c_char,
    mut line: i32,
) -> i32 {
    return ((unsafe { crate::IRandom_55((a as i32), (b as i32)) }) as i32);
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _faceadjust_140_SyncCell<T>(T);
impl<T> std::ops::Deref for _faceadjust_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _faceadjust_140_SyncCell<T> {}
unsafe impl<T> Send for _faceadjust_140_SyncCell<T> {}

unsafe fn __static_init__faceadjust_140() -> _faceadjust_140_SyncCell<[i32; 8]> {
    _faceadjust_140_SyncCell(unsafe {  [0, 1, -1_i32, 2, -2_i32, 3, -3_i32, 4]
    })
}

/// The static, initialised exactly once.
pub static _faceadjust_140: std::sync::OnceLock<_faceadjust_140_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _faceadjust_140_get() -> &'static [i32; 8] {
    &_faceadjust_140.get_or_init(|| unsafe { __static_init__faceadjust_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _faceadjust_140_get_mut() -> &'static mut [i32; 8] {
    let cell = _faceadjust_140.get_or_init(|| unsafe { __static_init__faceadjust_140() });
    &mut (*(cell as *const _faceadjust_140_SyncCell<[i32; 8]> as *mut _faceadjust_140_SyncCell<[i32; 8]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *AdjacentCell_23_get();
}
