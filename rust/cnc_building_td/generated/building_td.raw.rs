extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type MissionType = libc::c_char;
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
pub type HousesType = libc::c_char;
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
pub type PlayerColorType = libc::c_char;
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
pub type StructType = libc::c_char;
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
pub type OverlayType = libc::c_char;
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
pub type InfantryType = libc::c_char;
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
pub type UnitType = libc::c_char;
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
pub type AircraftType = libc::c_char;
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
pub type VoxType = libc::c_char;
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
pub type SourceType = libc::c_char;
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
pub type ZoneType = libc::c_char;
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type BSizeType = libc::c_char;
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
pub type FacingType = libc::c_char;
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
pub type SpeedType = libc::c_char;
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
pub type AnimType = libc::c_char;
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
pub type BulletType = libc::c_char;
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
pub type TerrainType = libc::c_char;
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
pub type SmudgeType = libc::c_char;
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
pub type WarheadType = libc::c_char;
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
pub type WeaponType = libc::c_char;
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
pub type DoType = libc::c_char;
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
pub type BStateType = libc::c_char;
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
pub type VocType = libc::c_char;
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
pub type EventType = libc::c_char;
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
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
impl DestructibleUnsafe for TCountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct(this, 0);
        }
    }
}
pub type SuperClass_TimerAnimEnum = u32;
pub const SuperClass_TimerAnimEnum_ANIMATION_STAGES: SuperClass_TimerAnimEnum = 102;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
pub struct SuperClass {
    pub IsPresent: u32,
    pub IsOneTime: u32,
    pub IsReady: u32,
    pub IsSuspended: u32,
    #[destroy]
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CreditClass {
    pub Credits: i32,
    pub Current: i32,
    pub IsToRedraw: u32,
    pub IsUp: u32,
    pub IsAudible: u32,
    Countdown: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RegionClass {
    pub Threat: i32,
}
impl RegionClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Threat = 0;
    }
}
impl DefaultConstructibleUnsafe for RegionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Threat).write(0);
    }
}
impl Default for RegionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RegionClass = <RegionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Data: *mut u8,
    pub DataSize: i32,
    pub Length: i32,
    pub Position: i32,
}
impl FileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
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
                    { ((*this).Data.offset(((*this).Position) as isize) as *const ::libc::c_void) };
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((size) < (0))) || (((*this).Position) < (0)) {
            return (0);
        }
        if ((((*this).Position) + (size)) > ((*this).DataSize)) {
            return (0);
        }
        if ((size) > (0)) {
            {
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut ::libc::c_void) };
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
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).DataSize).write(0);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Position).write(0);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CCINIClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MonoClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(DirType, construct_1, value)]
#[cpp_into(DirType, to_DirType)]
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
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write(((0) as DirType));
        (&raw mut (*this).DesiredFacing).write(((0) as DirType));
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StageClass {
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct DoInfoStruct {
    pub Field: [i32; 4],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct DoStruct {
    pub Field: [i32; 4],
}
pub type AnimControlType = libc::c_char;
pub const AnimControlType_ANIMCONTROL_NONE: AnimControlType = -1;
pub const AnimControlType_ANIMCONTROL_FIRST: AnimControlType = 0;
pub const AnimControlType_ANIMCONTROL_COUNT: AnimControlType = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TeamMissionStruct {
    pub Mission: MissionType,
    pub Param1: i32,
    pub Param2: i32,
    pub Param3: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct AbstractClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
}
impl AbstractClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Id).write(0);
    }
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = <AbstractClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct ObjectClass {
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
    pub SaveLoadPadding: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn IsInLimboFlag(this: *const Self) -> bool {
        return (((*this).IsInLimbo) != 0);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: libc::c_char,
    #[destroy]
    pub Timer: TCountDownTimerClass,
}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write((0 as libc::c_char));
        TCountDownTimerClass::construct(&raw mut (*this).Timer, 0);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct RadioClass {
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
}
impl RadioClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (false);
    }
}
impl DefaultConstructibleUnsafe for RadioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).LastMessage).write(((0) as RadioMessageType));
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
    }
}
impl Default for RadioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadioClass = <RadioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoClass {
    pub ClassOf: *const TechnoTypeClass,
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
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding: [u8; 16],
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
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ClassOf).write(std::ptr::null());
        (&raw mut (*this).IsTickedOff).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).IsInRecoilState).write(0_u32);
        (&raw mut (*this).IsTethered).write(0_u32);
        (&raw mut (*this).IsOwnedByPlayer).write(0_u32);
        (&raw mut (*this).IsDiscoveredByPlayer).write(0_u32);
        (&raw mut (*this).IsDiscoveredByComputer).write(0_u32);
        (&raw mut (*this).IsALemon).write(0_u32);
        (&raw mut (*this).IsSecondShot).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write(0_u16);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Cloak).write(((0) as CloakType));
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).CloakingDevice);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).SuspendedTarCom).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).Arm).write(0_u8);
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).Lines).write([[0_i32; 5]; 3]);
        (&raw mut (*this).LineCount).write(0);
        (&raw mut (*this).LineFrame).write(0);
        (&raw mut (*this).LineMaxFrames).write(0);
        (&raw mut (*this).PurchasePrice).write(0);
        (&raw mut (*this).IsDiscoveredByPlayerMask).write(0_u32);
        (&raw mut (*this).FlashCount).write(0_u32);
        (&raw mut (*this).IsBlushing).write(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 10]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct FootClass {
    pub IsInitiated: u32,
    pub IsNewNavCom: u32,
    pub IsPlanningToLook: u32,
    pub IsDeploying: u32,
    pub IsFiring: u32,
    pub IsRotating: u32,
    pub IsDriving: u32,
    pub IsUnloading: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    #[destroy]
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    #[destroy]
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding: [u8; 16],
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsNewNavCom).write(0_u32);
        (&raw mut (*this).IsPlanningToLook).write(0_u32);
        (&raw mut (*this).IsDeploying).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).IsUnloading).write(0_u32);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as libc::c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0);
        (&raw mut (*this).TryTryAgain).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
pub type DriveClass_DriveTrackEnum = u32;
pub const DriveClass_DriveTrackEnum_OUT_OF_REFINERY: DriveClass_DriveTrackEnum = 0;
pub const DriveClass_DriveTrackEnum_OUT_OF_WEAPON_FACTORY: DriveClass_DriveTrackEnum = 1;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct DriveClass {
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub IsHarvesting: u32,
    pub IsReturning: u32,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: libc::c_char,
    pub TrackIndex: libc::c_char,
}
impl DefaultConstructibleUnsafe for DriveClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).SimLeptonX).write(0_i16);
        (&raw mut (*this).SimLeptonY).write(0_i16);
        (&raw mut (*this).Tiberium).write(0_u8);
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsReturning).write(0_u32);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_u8);
        (&raw mut (*this).TrackNumber).write((0 as libc::c_char));
        (&raw mut (*this).TrackIndex).write((0 as libc::c_char));
    }
}
impl Default for DriveClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DriveClass = <DriveClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, CopyableUnsafe,
)]
pub struct TurretClass {
    #[destroy]
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TarComClass {}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct UnitClass {
    pub Flagged: HousesType,
    #[destroy]
    pub HarvestTimer: TCountDownTimerClass,
    pub TiberiumUnloadRefinery: *mut BuildingClass,
    pub SaveLoadPadding: [u8; 28],
}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Flagged).write(HousesType_HOUSE_NONE);
        TCountDownTimerClass::construct(&raw mut (*this).HarvestTimer, 0);
        (&raw mut (*this).TiberiumUnloadRefinery).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
        (*this).RTTI = RTTIType_RTTI_UNIT;
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct InfantryClass {
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
    #[destroy]
    pub Comment: TCountDownTimerClass,
    pub IsTechnician: u32,
    pub IsStoked: u32,
    pub IsProne: u32,
    pub IsBoxing: u32,
    pub StopDriverFrame: i32,
    pub Fear: u8,
    pub SaveLoadPadding: [u8; 32],
}
impl InfantryClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Doing).write(((0) as DoType));
        TCountDownTimerClass::construct(&raw mut (*this).Comment, 0);
        (&raw mut (*this).IsTechnician).write(0_u32);
        (&raw mut (*this).IsStoked).write(0_u32);
        (&raw mut (*this).IsProne).write(0_u32);
        (&raw mut (*this).IsBoxing).write(0_u32);
        (&raw mut (*this).StopDriverFrame).write(0);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_INFANTRY;
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct AircraftClass {
    pub Class: *const AircraftTypeClass,
    pub SecondaryFacing: FacingClass,
    pub IsLanding: u32,
    pub IsTakingOff: u32,
    pub IsHoming: u32,
    pub IsHovering: u32,
    pub Jitter: u8,
    pub Altitude: i32,
    #[destroy]
    pub SightTimer: TCountDownTimerClass,
    pub AttacksRemaining: libc::c_char,
    pub ReinforcementStart: i32,
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
    pub SaveLoadPadding: [u8; 28],
}
impl AircraftClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: AircraftType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SecondaryFacing);
        (&raw mut (*this).IsLanding).write(0_u32);
        (&raw mut (*this).IsTakingOff).write(0_u32);
        (&raw mut (*this).IsHoming).write(0_u32);
        (&raw mut (*this).IsHovering).write(0_u32);
        (&raw mut (*this).Jitter).write(0_u8);
        (&raw mut (*this).Altitude).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).SightTimer, 0);
        (&raw mut (*this).AttacksRemaining).write((0 as libc::c_char));
        (&raw mut (*this).ReinforcementStart).write(0);
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(((0) as MPHType));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
        (*this).RTTI = RTTIType_RTTI_AIRCRAFT;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(SmudgeType, construct_1, value)]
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
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(SmudgeType_SMUDGE_NONE);
        (*this).RTTI = RTTIType_RTTI_NONE;
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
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
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WeaponTypeClass {
    pub Damage: i32,
    pub Projectile: i32,
    pub Sound: VocType,
    pub Fires: BulletType,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Damage).write(0);
        (&raw mut (*this).Projectile).write(0);
        (&raw mut (*this).Sound).write((0 as libc::c_char));
        (&raw mut (*this).Fires).write((0 as libc::c_char));
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
    }
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct AnimClass {
    pub Object: *mut ObjectClass,
    pub SortTarget: u16,
    pub OwnerHouse: HousesType,
    pub Loops: libc::c_char,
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
    pub SaveLoadPadding: [u8; 24],
}
impl AnimClass {}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write((0 as libc::c_char));
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsAlternate).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct BulletClass {
    pub Class: *const BulletTypeClass,
    pub Payback: *mut TechnoClass,
    pub PrimaryFacing: FacingClass,
    pub IsInaccurate: u32,
    pub IsToAnimate: u32,
    pub Altitude: i32,
    pub Riser: i8,
    pub TarCom: u16,
    pub IsLocked: u32,
    pub SaveLoadPadding: [u8; 32],
}
impl BulletClass {}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).Altitude).write(0);
        (&raw mut (*this).Riser).write(0_i8);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsSuspended).write(0_u32);
        (&raw mut (*this).IsDifferent).write(0_u32);
        (&raw mut (*this).IsBlocked).write(0_u32);
        (&raw mut (*this).Balance).write(0);
        (&raw mut (*this).OriginalBalance).write(0);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SpecialItem).write(0);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct TeamClass {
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
    #[destroy]
    pub SuspendTimer: TCountDownTimerClass,
    pub CurrentMission: i32,
    #[destroy]
    pub TimeOut: TCountDownTimerClass,
    pub Member: *mut FootClass,
    pub SaveLoadPadding: [u8; 32],
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).IsForcedActive).write(0_u32);
        (&raw mut (*this).IsHasBeen).write(0_u32);
        (&raw mut (*this).IsFullStrength).write(0_u32);
        (&raw mut (*this).IsUnderStrength).write(0_u32);
        (&raw mut (*this).IsReforming).write(0_u32);
        (&raw mut (*this).IsLagging).write(0_u32);
        (&raw mut (*this).IsAltered).write(0_u32);
        (&raw mut (*this).IsMoving).write(0_u32);
        (&raw mut (*this).IsNextMission).write(0_u32);
        (&raw mut (*this).Suspended).write(0_u32);
        (&raw mut (*this).Center).write(0_i16);
        (&raw mut (*this).ObjectiveCenter).write(0_i16);
        (&raw mut (*this).MissionTarget).write(0_u16);
        (&raw mut (*this).Target).write(0_u16);
        (&raw mut (*this).Total).write(0);
        (&raw mut (*this).Risk).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).SuspendTimer, 0);
        (&raw mut (*this).CurrentMission).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).TimeOut, 0);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_TEAM;
    }
}
pub type TriggerClass_TriggerActionEnum = u32;
pub const TriggerClass_TriggerActionEnum_ACTION_WINLOSE: TriggerClass_TriggerActionEnum = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub House: HousesType,
    pub Event: EventType,
    pub Action: libc::c_char,
    pub Name: [libc::c_char; 20],
    pub AttachCount: i32,
}
impl TriggerClass {
    pub unsafe fn Get_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Name).as_ptr();
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Event).write(EventType_EVENT_NONE);
        (&raw mut (*this).Action).write((0 as libc::c_char));
        (&raw mut (*this).Name).write([(0 as libc::c_char); 20]);
        (&raw mut (*this).AttachCount).write(0_i32);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
}
impl AbstractTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ObjectTypeClass {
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
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TechnoTypeClass {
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
    pub CameoData: *const ::libc::c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
}
impl TechnoTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass_AnimControlType {
    pub Start: i32,
    pub Count: i32,
    pub Rate: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {
    pub IsBibbed: u32,
    pub IsWall: u32,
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
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const ::libc::c_void,
}
impl BuildingTypeClass {
    pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).BuildupData);
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitTypeClass {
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
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct InfantryTypeClass {
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsAvoidingTiberium: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 34],
    pub FireLaunch: libc::c_char,
    pub ProneLaunch: libc::c_char,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            InfantryTypeClass {
                IsFemale: 0_u32,
                IsCrawling: 0_u32,
                IsCapture: 0_u32,
                IsFraidyCat: 0_u32,
                IsCivilian: 0_u32,
                IsAvoidingTiberium: 0_u32,
                Type: (0 as libc::c_char),
                DoControls: [<DoInfoStruct>::default(); 34],
                FireLaunch: (0 as libc::c_char),
                ProneLaunch: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {
    pub IsFixedWing: u32,
    pub IsLandable: u32,
    pub IsRotorEquipped: u32,
    pub IsRotorCustom: u32,
    pub Type: AircraftType,
    pub ROT: u8,
    pub Mission: MissionType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AnimTypeClass {
    pub Type: AnimType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BulletTypeClass {
    pub Type: BulletType,
    pub IsAntiAircraft: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayTypeClass {
    pub IsWall: u32,
    pub Type: OverlayType,
    pub FullName: i32,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const libc::c_char,
    pub FullName: i32,
    pub Suffix: [libc::c_char; 4],
    pub Lemon: u32,
    pub Color: u8,
    pub BrightColor: u8,
    pub RemapTable: *const u8,
    pub RemapColor: PlayerColorType,
    pub Prefix: libc::c_char,
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TeamTypeClass {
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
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
impl DefaultConstructibleUnsafe for UnitTrackerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitCount).write(0);
        (&raw mut (*this).InNetworkFormat).write(0);
    }
}
impl Default for UnitTrackerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTrackerClass = <UnitTrackerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub unsafe fn ID(this: *const Self, mut object: *const ::libc::c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut BuildingClass)
                        as *const ::libc::c_void)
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
        let mut mem: *mut ::libc::c_void =
            libcc2rs::malloc_unsafe(::std::mem::size_of::<BuildingClass>());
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SidebarClass_SidebarColumn {
    pub IsToRedraw: u32,
}
impl SidebarClass_SidebarColumn {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRedraw = 1_u32;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SideX).write(0);
        (&raw mut (*this).SideY).write(0);
        (&raw mut (*this).SideBarWidth).write(0);
        (&raw mut (*this).SideWidth).write(0);
        (&raw mut (*this).SideHeight).write(0);
        (&raw mut (*this).TopHeight).write(0);
        (&raw mut (*this).MaxVisible).write(0);
        (&raw mut (*this).ButtonOneWidth).write(0);
        (&raw mut (*this).ButtonTwoWidth).write(0);
        (&raw mut (*this).ButtonThreeWidth).write(0);
        (&raw mut (*this).ButtonHeight).write(0);
        (&raw mut (*this).Column).write([<SidebarClass_SidebarColumn>::default(); 2]);
        (&raw mut (*this).IsSidebarActive).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsRepairActive).write(0_u32);
        (&raw mut (*this).IsUpgradeActive).write(0_u32);
        (&raw mut (*this).IsDemolishActive).write(0_u32);
        (*this).Column[(0) as usize].IsToRedraw = 0_u32;
        (*this).Column[(1) as usize].IsToRedraw = 0_u32;
    }
}
impl Default for SidebarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass = <SidebarClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub Flag: anon_20,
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
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsPlot).write(0_u32);
        (&raw mut (*this).IsCursorHere).write(0_u32);
        (&raw mut (*this).IsMapped).write(0_u32);
        (&raw mut (*this).IsVisible).write(0_u32);
        (&raw mut (*this).IsTrigger).write(0_u32);
        (&raw mut (*this).IsWaypoint).write(0_u32);
        (&raw mut (*this).IsRadarCursor).write(0_u32);
        (&raw mut (*this).IsFlagged).write(0_u32);
        (&raw mut (*this).TType).write(((0) as TemplateType));
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(((0) as OverlayType));
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Smudge).write(((0) as SmudgeType));
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).InfType).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).OccupierPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Overlapper).write([std::ptr::null_mut(); 3]);
        (&raw mut (*this).IsMappedByPlayerMask).write(0_u32);
        (&raw mut (*this).IsVisibleByPlayerMask).write(0_u32);
        (&raw mut (*this).Flag).write(<anon_20>::default());
        (&raw mut (*this).Land).write(((0) as LandType));
        (&raw mut (*this).OverrideLand).write(((0) as LandType));
        (&raw mut (*this).CTFFlag).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
        (*this).Overlapper[(0) as usize] = std::ptr::null_mut();
        (*this).Overlapper[(1) as usize] = std::ptr::null_mut();
        (*this).Overlapper[(2) as usize] = std::ptr::null_mut();
        (*this).Flag.Occupy.Center = 0_u32;
        (*this).Flag.Occupy.NW = 0_u32;
        (*this).Flag.Occupy.NE = 0_u32;
        (*this).Flag.Occupy.SW = 0_u32;
        (*this).Flag.Occupy.SE = 0_u32;
        (*this).Flag.Occupy.Vehicle = 0_u32;
        (*this).Flag.Occupy.Monolith = 0_u32;
        (*this).Flag.Occupy.Building = 0_u32;
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PowerClass {
    pub IsToRedraw: bool,
}
impl DefaultConstructibleUnsafe for PowerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsToRedraw).write(false);
    }
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = <PowerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).XSize).write(0);
        (&raw mut (*this).YSize).write(0);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TiberiumGrowth).write([0_i16; 50]);
        (&raw mut (*this).TiberiumGrowthCount).write(0);
        (&raw mut (*this).TiberiumSpread).write([0_i16; 50]);
        (&raw mut (*this).TiberiumSpreadCount).write(0);
        (&raw mut (*this).TiberiumScan).write(0_i16);
        (&raw mut (*this).IsForwardScan).write(0_u32);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsTargettingMode).write(0_u32);
        (&raw mut (*this).IsSellMode).write(0_u32);
        (&raw mut (*this).FadingLight).write([0_u8; 256]);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 4096, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4096)) {
                'for_body: {
                    (*this).Cells[(i) as usize] = {
                        let mut __v: CellClass = <CellClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for DifficultyClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FirepowerBias).write(0_f32);
        (&raw mut (*this).GroundspeedBias).write(0_f32);
        (&raw mut (*this).AirspeedBias).write(0_f32);
        (&raw mut (*this).ArmorBias).write(0_f32);
        (&raw mut (*this).ROFBias).write(0_f32);
        (&raw mut (*this).CostBias).write(0_f32);
        (&raw mut (*this).BuildSpeedBias).write(0_f32);
        (&raw mut (*this).RepairDelay).write(0_f32);
        (&raw mut (*this).BuildDelay).write(0_f32);
        (&raw mut (*this).IsBuildSlowdown).write(0_u32);
        (&raw mut (*this).IsWallDestroyer).write(0_u32);
        (&raw mut (*this).IsContentScan).write(0_u32);
    }
}
impl Default for DifficultyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DifficultyClass = <DifficultyClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BaseSizeAdd).write(0);
        (&raw mut (*this).PowerSurplus).write(0);
        (&raw mut (*this).AttackInterval).write(0);
        (&raw mut (*this).PowerEmergencyFraction).write(0_u16);
        (&raw mut (*this).RefineryLimit).write(0);
        (&raw mut (*this).RefineryRatio).write(0_u16);
        (&raw mut (*this).BarracksLimit).write(0);
        (&raw mut (*this).BarracksRatio).write(0_u16);
        (&raw mut (*this).WarLimit).write(0);
        (&raw mut (*this).WarRatio).write(0_u16);
        (&raw mut (*this).DefenseLimit).write(0);
        (&raw mut (*this).DefenseRatio).write(0_u16);
        (&raw mut (*this).AALimit).write(0);
        (&raw mut (*this).AARatio).write(0_u16);
        (&raw mut (*this).TeslaLimit).write(0);
        (&raw mut (*this).TeslaRatio).write(0_u16);
        (&raw mut (*this).HelipadLimit).write(0);
        (&raw mut (*this).HelipadRatio).write(0_u16);
        (&raw mut (*this).AirstripLimit).write(0);
        (&raw mut (*this).AirstripRatio).write(0_u16);
        (&raw mut (*this).MaxIQ).write(0);
        (&raw mut (*this).IQProduction).write(0);
        (&raw mut (*this).IQAircraft).write(0);
        (&raw mut (*this).IQHarvester).write(0);
        (&raw mut (*this).InfantryReserve).write(0);
        (&raw mut (*this).InfantryBaseMult).write(0);
        (&raw mut (*this).IsComputerParanoid).write(false);
        (&raw mut (*this).AllowSuperWeapons).write(false);
        (&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: DifficultyClass = <DifficultyClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameEnum,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameEnum_GAME_NORMAL);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub Waypoint: [i32; 26],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).Waypoint).write([0_i32; 26]);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(HousesType, to_HousesType)]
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
    pub IsHuman: u32,
    pub IsStarted: u32,
    pub IsToDie: u32,
    pub IsRecalcNeeded: u32,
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
    pub unsafe fn to_HousesType(this: *const Self) -> HousesType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).House
        } else {
            HousesType_HOUSE_NONE
        });
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NukeDest).write(0_i16);
        (&raw mut (*this).JustBuilt).write((0 as libc::c_char));
        (&raw mut (*this).AircraftFactory).write(0_i32);
        (&raw mut (*this).InfantryFactory).write(0_i32);
        (&raw mut (*this).UnitFactory).write(0_i32);
        (&raw mut (*this).BuildingFactory).write(0_i32);
        (&raw mut (*this).SpecialFactory).write(0_i32);
        (&raw mut (*this).CapturedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsStarted).write(0_u32);
        (&raw mut (*this).IsToDie).write(0_u32);
        (&raw mut (*this).IsRecalcNeeded).write(0_u32);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Capacity).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).BScan).write(0_u32);
        (&raw mut (*this).ActiveBScan).write(0_u32);
        (&raw mut (*this).CurBuildings).write(0_u32);
        (&raw mut (*this).AircraftFactories).write(0);
        (&raw mut (*this).InfantryFactories).write(0);
        (&raw mut (*this).UnitFactories).write(0);
        (&raw mut (*this).BuildingFactories).write(0);
        (&raw mut (*this).BuildStructure).write(StructType_STRUCT_NONE);
        (&raw mut (*this).BuildingTotals).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut PRIMARY_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ARCHIVE_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut SELL_24: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).Param1).write(0_u16);
        (&raw mut (*this).Param2).write(0_u16);
        (&raw mut (*this).Param3).write(0);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MPlayerScoreType {
    pub Name: [libc::c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GameOptionsClass {
    pub IsDeathAnnounce: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsJurassic: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisceroids: u32,
    pub IsEarlyWin: u32,
    pub IsMCVDeploy: u32,
    pub IsSmartDefense: u32,
    pub IsScatter: bool,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsJurassic).write(0_u32);
        (&raw mut (*this).IsCaptureTheFlag).write(0_u32);
        (&raw mut (*this).IsVisceroids).write(0_u32);
        (&raw mut (*this).IsEarlyWin).write(0_u32);
        (&raw mut (*this).IsMCVDeploy).write(0_u32);
        (&raw mut (*this).IsSmartDefense).write(0_u32);
        (&raw mut (*this).IsScatter).write(false);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IPXManagerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeClass {
    pub Type: StructType,
    pub Coord: u32,
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Coord).write(0_u32);
    }
}
impl Default for BaseNodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BaseClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_79))
            [(type_ as i32) as usize]);
    }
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
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl InfantryClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl AircraftClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: AircraftType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_84))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(StructType, to_StructType)]
pub struct BuildingClass {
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
    SaveLoadPadding: [u8; 32],
}
impl BuildingClass {
    pub unsafe fn to_StructType(this: *const Self) -> StructType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn construct_1(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).Class).write((unsafe { BuildingTypeClass::As_Reference(type_) }));
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write((0 as libc::c_char));
        (&raw mut (*this).IsReadyToCommence).write(0_u32);
        (&raw mut (*this).IsRepairing).write(0_u32);
        (&raw mut (*this).IsWrenchVisible).write(0_u32);
        (&raw mut (*this).IsGoingToBlow).write(0_u32);
        (&raw mut (*this).IsSurvivorless).write(0_u32);
        (&raw mut (*this).IsCharging).write(0_u32);
        (&raw mut (*this).IsCharged).write(0_u32);
        (&raw mut (*this).IsCaptured).write(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).CountDown, 0);
        (&raw mut (*this).BState).write((0 as libc::c_char));
        (&raw mut (*this).QueueBState).write((0 as libc::c_char));
        (&raw mut (*this).WhoLastHurtMe).write((0 as libc::c_char));
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).PlacementDelay, 0);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (unsafe {
            let mut _arg0: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            assign_unsafe!((*this).PlacementDelay = _arg0)
        });
        (*this).LastStrength = 0;
        (*this).ActLike = (*(*this).House).ActLike;
        (*this).BState = BStateType_BSTATE_NONE;
        (unsafe { TCountDownTimerClass::Set(&raw mut (*this).CountDown, 0) });
        (*this).Factory = std::ptr::null_mut();
        (*this).WhomToRepay = (0_u16);
        (*this).IsCaptured = (false as u32);
        (*this).IsCharged = (false as u32);
        (*this).IsCharging = (false as u32);
        (*this).IsSurvivorless = (false as u32);
        (*this).IsGoingToBlow = (false as u32);
        (*this).IsReadyToCommence = (false as u32);
        (*this).IsRepairing = (false as u32);
        (*this).IsSecondShot = (!((*(*this).Class).IsTwoShooter != 0) as u32);
        (*this).IsWrenchVisible = (false as u32);
        (*this).QueueBState = BStateType_BSTATE_NONE;
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        (*this).WhoLastHurtMe = house;
        (*this).Ammo = (*(*this).Class).MaxAmmo;
        if (((type_ as i32) == (StructType_STRUCT_AIRSTRIP as i32))
            || ((type_ as i32) == (StructType_STRUCT_HAND as i32)))
            && ((house as i32) != (HousesType_HOUSE_BAD as i32))
        {
            (*this).ActLike = HousesType_HOUSE_BAD;
            (*this).IsCaptured = (true as u32);
        }
        if (((type_ as i32) == (StructType_STRUCT_WEAP as i32))
            || ((type_ as i32) == (StructType_STRUCT_BARRACKS as i32)))
            && ((house as i32) != (HousesType_HOUSE_GOOD as i32))
        {
            (*this).ActLike = HousesType_HOUSE_GOOD;
            (*this).IsCaptured = (true as u32);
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
            let _techno: *mut TechnoClass = this;
            HouseClass::Tracking_Add(&raw mut (*(*this).House), _techno)
        });
    }
    pub unsafe fn Fetch_Anim_Control(this: *mut Self) -> *const BuildingTypeClass_AnimControlType {
        return (&(*(*this).Class).Anims[((*this).BState) as usize]
            as *const BuildingTypeClass_AnimControlType);
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"STRUCTURES".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write((0 as libc::c_char));
        (&raw mut (*this).IsReadyToCommence).write(0_u32);
        (&raw mut (*this).IsRepairing).write(0_u32);
        (&raw mut (*this).IsWrenchVisible).write(0_u32);
        (&raw mut (*this).IsGoingToBlow).write(0_u32);
        (&raw mut (*this).IsSurvivorless).write(0_u32);
        (&raw mut (*this).IsCharging).write(0_u32);
        (&raw mut (*this).IsCharged).write(0_u32);
        (&raw mut (*this).IsCaptured).write(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).CountDown, 0);
        (&raw mut (*this).BState).write((0 as libc::c_char));
        (&raw mut (*this).QueueBState).write((0 as libc::c_char));
        (&raw mut (*this).WhoLastHurtMe).write((0 as libc::c_char));
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).PlacementDelay, 0);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
}
static mut _num_facings_117: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
static mut _facings_118: std::cell::LazyCell<[FacingType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            FacingType_FACING_S,
            FacingType_FACING_E,
            FacingType_FACING_SE,
        ]
    });
static mut _offsets_119: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [8388608_u32, 128_u32, 8388736_u32] });
static mut INITIAL_9_144: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut CLEAR_BIB_9_145: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut OPEN_9_146: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut LEAVE_9_147: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
static mut CLOSE_9_148: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
static mut INITIAL_5_149: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut DURING_5_150: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut INITIAL_6_151: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut IDLE_6_152: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut DURING_6_153: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut INITIAL_7_154: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut DURING_7_155: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut INITIAL_4_158: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut WAIT_FOR_DOCK_4_159: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
static mut MIDDLE_4_160: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut WAIT_FOR_UNDOCK_4_161: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3 });
static mut EXITING_4_162: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
static mut INITIAL_ENTRY_1_163: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut IDLE_1_164: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut INITIAL_2_165: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut DURING_2_166: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut INITIAL_3_167: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut HOLDING_3_168: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut DURING_3_169: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut INITIAL_8_171: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut DOOR_OPENING_8_172: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut LAUNCH_UP_8_173: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut LAUNCH_DOWN_8_174: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
static mut DONE_LAUNCH_8_175: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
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
static mut CenterOffset_108: std::cell::LazyCell<[u32; 9]> = std::cell::LazyCell::new(|| unsafe {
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
});
static mut VTable_109: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl BuildingClass {
    pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                (this as *const ::libc::c_void),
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
}
impl BuildingClass {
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
                            (self as *mut BuildingClass),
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
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            }))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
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
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (!((*(*(from as *const AircraftClass)).Class).IsFixedWing
                                        != 0))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                        as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                return (RadioMessageType_RADIO_NEGATIVE);
                            }
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if ((((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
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
                                                (self as *mut BuildingClass),
                                            )
                                        })))
                                {
                                    return (if ((unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    }) != (from))
                                    {
                                        RadioMessageType_RADIO_ROGER
                                    } else {
                                        RadioMessageType_RADIO_NEGATIVE
                                    });
                                }
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                self.IsReadyToCommence = (true as u32);
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*from),
                                        MissionType_MISSION_SLEEP,
                                    )
                                });
                                return (RadioMessageType_RADIO_ROGER);
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*from),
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
                                        (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        }) != (from))
                        {
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_ON_DEPOT,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_NEED_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                                {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                            }
                        }
                    }
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }) {
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_HELLO,
                                from,
                            )
                        });
                    }
                    if ((unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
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
                                        (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_MOVE_HERE,
                                (*param),
                            )
                        }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_BACKUP_NOW,
                                        from,
                                    )
                                }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    RadioClass::Scatter_9(
                                        &raw mut (*from),
                                        (Default::default() as u32),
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
                        RadioClass::Is_Something_Attached((self as *mut BuildingClass))
                    }) || (unsafe {
                        RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                    })) || (self.IsInLimbo != 0))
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
                            (self as *mut BuildingClass),
                            MissionType_MISSION_REPAIR,
                        )
                    });
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
            RadioClass::Receive_Message((self as *mut BuildingClass), from, message, param)
        });
    }
}
impl BuildingClass {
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
                    ((*(*self.House).Class).IniName).into(),
                    ((*self.Class).IniName.as_ptr()).into(),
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
                ((16) + (if (self.IsRepairing != 0) { 2 } else { 0 })),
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
        (unsafe { TechnoClass::Debug_Dump((self as *const BuildingClass).cast_const(), mono) });
    }
}
impl BuildingClass {
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let shapenum: i32 = 0_i32;
        shapenum = (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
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
                if (self.IsCharged != 0) {
                    shapenum = 3;
                } else {
                    if (self.IsCharging != 0) {
                        shapenum =
                            (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
                    } else {
                        shapenum = 0;
                    }
                }
            }
            if ((*self.Class).IsTurretEquipped != 0) {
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
                            (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
                    }
                } else {
                    if (self.IsInRecoilState != 0) {
                        shapenum += 32;
                    }
                }
                if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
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
                        if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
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
                            let level: i32 = 0;
                            if ((*self.House).Capacity != 0) {
                                level =
                                    ((((*self.House).Tiberium) * (5)) / ((*self.House).Capacity));
                            }
                            shapenum += (unsafe { Bound_129(level, 0, 4) });
                            if ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) < (128_u32))
                            {
                                shapenum += 5;
                            }
                        } else {
                            if ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) < (128_u32))
                            {
                                if !((*self.Class).IsSimpleDamage != 0) {
                                    let last1: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_IDLE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims[(BStateType_BSTATE_IDLE) as usize]
                                            .Count));
                                    let last2: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_ACTIVE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims
                                            [(BStateType_BSTATE_ACTIVE) as usize]
                                            .Count));
                                    let largest: i32 = (if ((last1) > (last2)) {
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
            ((*self.Class).IsTheater != 0);
        (unsafe {
            TechnoClass::Techno_Draw_Object(
                (self as *mut BuildingClass),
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
                && (self.IsTethered != 0))
                && (unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }))
                && (!((*(unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) }))
                    .IsInLimbo
                    != 0))
            {
                let contact: *mut TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) });
                assert!(((*contact).IsActive != 0));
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
                                        TechnoClass::Render_Coord((self as *mut BuildingClass))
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
                                        TechnoClass::Render_Coord((self as *mut BuildingClass))
                                    }),
                                )
                            }),
                        )
                    })));
                (unsafe { TechnoClass::Draw_It(&raw mut (*contact), xxx, yyy, window) });
                (*contact).IsToDisplay = (false as u32);
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                && ((self.Strength as i32) > (1))
            {
                shapenum = (unsafe { TechnoClass::Door_Stage((self as *mut BuildingClass)) });
                if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
                    < (128_u32))
                {
                    shapenum += 10;
                }
                (unsafe {
                    TechnoClass::Techno_Draw_Object_Virtual(
                        (self as *mut BuildingClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WarFactoryOverlay_103)),
                        shapenum,
                        x,
                        y,
                        window,
                        c"WEAP2".as_ptr(),
                    )
                });
            }
            if (self.IsRepairing != 0) && (self.IsWrenchVisible != 0) {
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
        (unsafe { TechnoClass::Draw_It((self as *mut BuildingClass), x, y, window) });
    }
}
impl BuildingClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Mark((self as *mut BuildingClass), mark) }) {
            let offset: *const i16 =
                (unsafe { TechnoClass::Overlap_List((self as *mut BuildingClass)) });
            let occupy: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77((self as *mut BuildingClass)) });
            let cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            let bib: SmudgeType = (0 as libc::c_char);
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                cell,
                                (self as *mut BuildingClass),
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
                                let __p: *mut SmudgeClass =
                                    Box::leak(Box::new(<SmudgeClass>::zero_init()));
                                SmudgeClass::construct_1(__p, bib);
                                __p
                            };
                            if !(smudge).is_null() {
                                (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
                                {
                                    let __p = smudge;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        if ((*self.Class).IsWall != 0) {
                            'switch: {
                                match { ((*self.Class).Type as i32) } {
                                    __v if __v == (StructType_STRUCT_BRICK_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BRICK_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_BARBWIRE_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BARBWIRE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_SANDBAG_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_SANDBAG_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_WOOD_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_WOOD_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_CYCLONE_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_CYCLONE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        } else {
                            if (((unsafe { self.Can_Enter_Cell(cell, FacingType_FACING_NONE) })
                                as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                let newcell: i16 = cell;
                                if (unsafe {
                                    BuildingTypeClass::Bib_And_Offset(
                                        &raw const (*self.Class),
                                        &mut bib,
                                        &mut newcell,
                                    )
                                }) {
                                    {
                                        let __p: *mut SmudgeClass =
                                            Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
                                        (self as *mut BuildingClass),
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
}
impl BuildingClass {
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let bullet: *mut BulletClass = std::ptr::null_mut();
        let weapon: *const WeaponTypeClass = (if ((which) == (0)) {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
        } else {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Secondary) as usize] as *mut WeaponTypeClass)
        })
        .cast_const();
        bullet = (unsafe { TechnoClass::Fire_At((self as *mut BuildingClass), target, which) });
        if !(bullet).is_null() {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
            {
                let anim: *mut AnimClass = {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        AnimClass::Attach_To_5(&raw mut (*anim), (self as *mut BuildingClass))
                    });
                }
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
            } else {
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
                let anim: *mut AnimClass = std::ptr::null_mut();
                if (((*weapon).Fires as i32) == (BulletType_BULLET_BULLET as i32)) {
                    anim = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                self.IsCharging = (false as u32);
                                self.IsCharged = (false as u32);
                                (unsafe {
                                    TechnoClass::Set_Stage((self as *mut BuildingClass), 0)
                                });
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                                break 'switch;
                            }
                            _ => {
                                anim = {
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        AnimClass::Attach_To_5(&raw mut (*anim), (self as *mut BuildingClass))
                    });
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        return (bullet);
    }
}
impl BuildingClass {
    unsafe fn AI(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let stagechange: bool =
            (unsafe { TechnoClass::Graphic_Logic_23((self as *mut BuildingClass)) });
        let toloop: bool = false;
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
            && (stagechange)
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((!((*self.Class).IsTurretEquipped != 0))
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
                if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                    == ((((*ctrl).Start) + ((*ctrl).Count)) - (1)))
                    || (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                        .IsMCVDeploy
                        != 0)
                        && (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_CONST as i32)))
                        && ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            == ((42) - (19))))
                {
                    self.IsReadyToCommence = (true as u32);
                }
                if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                    >= (((*ctrl).Start) + ((*ctrl).Count)))
                {
                    toloop = true;
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            } else {
                if ((self.BState as i32) == (BStateType_BSTATE_NONE as i32))
                    || ((unsafe { TechnoClass::Fetch_Rate((self as *mut BuildingClass)) }) == (0))
                {
                    self.IsReadyToCommence = (true as u32);
                }
            }
        }
        if (unsafe { TechnoClass::Time_To_Redraw((self as *mut BuildingClass)) }) {
            (unsafe { TechnoClass::Clear_Redraw_Flag((self as *mut BuildingClass)) });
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
                        (self as *mut BuildingClass),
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
                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), (*ctrl).Rate) });
            }
            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), (*ctrl).Start) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.IsReadyToCommence != 0)
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { MissionClass::Commence((self as *mut BuildingClass)) }) {
                self.IsReadyToCommence = (false as u32);
            }
        }
        (unsafe { TechnoClass::AI((self as *mut BuildingClass)) });
        if (self.IsReadyToCommence != 0) {
            if (unsafe { MissionClass::Commence((self as *mut BuildingClass)) }) {
                self.IsReadyToCommence = (false as u32);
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
                            (self as *mut BuildingClass),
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
                    (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), (*ctrl).Rate) });
                }
                (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), (*ctrl).Start) });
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
                (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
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
                if !(self.IsCharged != 0) {
                    if (self.IsCharging != 0) {
                        if stagechange {
                            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                            if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                                >= (4))
                            {
                                self.IsCharged = (true as u32);
                                self.IsCharging = (false as u32);
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            }
                        }
                    } else {
                        self.IsCharged = (false as u32);
                        self.IsCharging = (true as u32);
                        (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                        (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 15) });
                        (unsafe { Sound_Effect_137((VocType_VOC_LASER_POWER as i32), self.Coord) });
                    }
                }
            } else {
                if (self.IsCharging != 0) || (self.IsCharged != 0) {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    self.IsCharging = (false as u32);
                    self.IsCharged = (false as u32);
                    (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                    (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                }
            }
        }
        if (self.IsRepairing != 0) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) % (15)) == (0)) {
                self.IsWrenchVisible = (((self.IsWrenchVisible as i32) == (false as i32)) as u32);
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                let cost: i32 =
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
                        self.IsRepairing = (false as u32);
                    }
                } else {
                    self.IsRepairing = (false as u32);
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
                            let __p = self.Factory;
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
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                            assign_unsafe!(self.PlacementDelay = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe { FactoryClass::Completed(&raw mut (*self.Factory)) });
                        {
                            let __p = self.Factory;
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
        if ((!((*self.House).IsHuman != 0))
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            let ratio: i32 = 64;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (6_u32)) {
                ratio = 128;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (10_u32)) {
                ratio = 192;
            }
            if ((*self.Class).IsRepairable != 0)
                && ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
                    <= (ratio as u32))
            {
                if ((unsafe {
                    HouseClass::Available_Money(&raw const (*(self.House).cast_const()))
                }) >= (1000))
                {
                    (unsafe { self.Repair(1) });
                } else {
                    if (((self.IsTickedOff != 0)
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
                            let __p = self.Factory;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        self.Factory = std::ptr::null_mut();
                    }
                } else {
                    if ((*self.House).IsStarted != 0)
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
                                let __p: *mut FactoryClass =
                                    Box::leak(Box::new(<FactoryClass>::zero_init()));
                                DefaultConstructibleUnsafe::default_constructor(__p);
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
                                        let __p = self.Factory;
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
        if (self.IsGoingToBlow != 0)
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.CountDown) }) != 0)
        {
            let object_type: *const TechnoTypeClass =
                (unsafe { TechnoClass::Techno_Type_Class((self as *mut BuildingClass)) });
            if !(object_type).is_null() {
                let saboteur: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                if (((!(saboteur).is_null()) && ((*saboteur).IsActive != 0))
                    && (!((*saboteur).House).is_null()))
                    && ((*(*saboteur).House).IsHuman != 0)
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
            let damage: i32 = 5000;
            (unsafe {
                let _source: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                self.Take_Damage(&mut damage, 0, WarheadType_WARHEAD_FIRE, _source)
            });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.IsInRecoilState != 0) {
            self.IsInRecoilState = (false as u32);
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((*self.Class).IsTurretEquipped != 0)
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
}
impl BuildingClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((*self.Class).IsWall != 0) {
            if (((unsafe {
                self.Can_Enter_Cell((unsafe { Coord_Cell_92(coord) }), FacingType_FACING_NONE)
            }) as i32)
                == (MoveType_MOVE_OK as i32))
            {
                let otype: OverlayType = OverlayType_OVERLAY_NONE;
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
                    if (!(o).is_null()) && (unsafe { ObjectClass::Unlimbo_4(&raw mut (*o), coord) })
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
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        return (true);
                    }
                }
            }
            return (false);
        }
        if (unsafe { ObjectClass::Unlimbo_5((self as *mut BuildingClass), coord, dir) }) {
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
            (*self.House).IsRecalcNeeded = (true as u32);
            self.LastStrength = 0;
            if ((!(unsafe {
                let _house: *mut HouseClass = self.House;
                TechnoClass::Is_Discovered_By_Player_31((self as *mut BuildingClass), _house)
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
                if ((*self.House).IsHuman != 0) {
                    (unsafe {
                        let _house: *mut HouseClass = self.House;
                        self.Revealed(_house)
                    });
                }
            }
            if !((*self.House).IsHuman != 0) {
                (unsafe {
                    let _house: *mut HouseClass = self.House;
                    self.Revealed(_house)
                });
            }
            if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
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
}
impl BuildingClass {
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let res: ResultType = ResultType_RESULT_NONE;
        let shakes: i32 = 0_i32;
        if ((self as *mut BuildingClass) != (source)) {
            if !(source).is_null() {
                (unsafe { Base_Is_Attacked_136(source) });
            }
            let offset: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77((self as *mut BuildingClass)) });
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
                    (self as *mut BuildingClass),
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
                        TechnoClass::Attached_Object((self as *mut BuildingClass))
                    })
                    .is_null()
                    {
                        let obj: *mut FootClass =
                            (unsafe { TechnoClass::Detach_Object((self as *mut BuildingClass)) });
                        (unsafe { self.Detach_All(true) });
                        {
                            let __p = obj;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        {
                            let __p: *mut SmudgeClass =
                                Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*self.Class)) }) / (400));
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
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, 0);
                            assign_unsafe!(self.CountDown = _arg0)
                        });
                        (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                    } else {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, 8);
                            assign_unsafe!(self.CountDown = _arg0)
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
                            && (!((*self.House).IsHuman != 0)))
                            && (!(source).is_null()))
                            && (!((*source).House).is_null()))
                            && ((*(*source).House).IsHuman != 0)
                        {
                            let object_type: *const TechnoTypeClass = (unsafe {
                                TechnoClass::Techno_Type_Class((self as *mut BuildingClass))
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
                    break;
                }
                __v if __v == (ResultType_RESULT_HALF as i32) => {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_PUMP as i32))
                    {
                        let anim: *mut AnimClass = {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    (self as *mut BuildingClass),
                                )
                            });
                        }
                    }
                }
                __v if __v == (ResultType_RESULT_MAJOR as i32) => {
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        let anim: *mut AnimClass = std::ptr::null_mut();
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    (self as *mut BuildingClass),
                                )
                            });
                        }
                    }
                    break;
                }
                __v if __v == (ResultType_RESULT_NONE as i32) => {
                    break;
                }
                _ => {}
            });
            if (!(source).is_null()) && ((res as i32) != (ResultType_RESULT_NONE as i32)) {
                (unsafe {
                    let _techno: *mut TechnoClass = (self as *mut BuildingClass);
                    HouseClass::Attacked(&raw mut (*self.House), _techno)
                });
                self.WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
                if (((((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    != (StructType_STRUCT_SAM as i32))
                    && (!(unsafe {
                        HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), source)
                    })))
                    && (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)))
                    && ((!(unsafe { Target_Legal_114(self.TarCom) }))
                        || (!(unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::In_Range_13((self as *mut BuildingClass), _target)
                        })))
                {
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*source)) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        && ((!((*self.House).IsHuman != 0))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsSmartDefense
                                != 0))
                    {
                        (unsafe {
                            self.Assign_Target(
                                (unsafe { ObjectClass::As_Target(&raw const (*source)) }),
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
}
impl BuildingClass {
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
}
impl BuildingClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = ((unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
            )
        }) as *mut ::libc::c_void);
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut BuildingClass))) });
        }
        return (ptr);
    }
}
impl BuildingClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut BuildingClass)).IsActive = (false as u32);
        }
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                (ptr as *mut BuildingClass),
            )
        });
    }
}
impl BuildingClass {}
impl DestructibleUnsafe for BuildingClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_99))
            && (!((*this).Class).is_null())
        {
            if !((*this).House).is_null() {
                (unsafe {
                    let _techno: *mut TechnoClass = this;
                    HouseClass::Tracking_Remove(&raw mut (*(*this).House), _techno)
                });
            }
            (unsafe { (*this).Limbo() });
        }
        DestructibleUnsafe::destroy(&raw mut (*this).PlacementDelay);
        DestructibleUnsafe::destroy(&raw mut (*this).CountDown);
    }
}
impl BuildingClass {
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
                let __p: *mut InfantryClass = Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                    &raw mut (*i),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                    DirType_DIR_N,
                )
            }) {
                (*i).Trigger = (unsafe { TriggerClass::As_Pointer(c"win".as_ptr()) });
                (*i).Strength =
                    ((unsafe { Random_Pick_107(5, ((*(*i).Class).MaxStrength as i32)) }) as i16);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
                (unsafe { FootClass::Scatter_3(&raw mut (*i), 0_u32, true) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
                (unsafe {
                    MissionClass::Assign_Mission(&raw mut (*i), MissionType_MISSION_GUARD_AREA)
                });
            } else {
                {
                    let __p = i;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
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
        offset = (unsafe { TechnoClass::Occupy_List_77(this) });
        let mut odds: i32 = 2;
        if (unsafe { Target_Legal_114((*this).WhomToRepay) }) {
            odds -= 1;
        }
        if ((*this).IsCaptured != 0) {
            odds += 6;
        }
        'loop_: while (((*offset) as i32) != (32767)) {
            let mut newcell: i16 = 0_i16;
            newcell = (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            if (!((*(*this).House).IsToDie != 0)) && (!((*this).IsSurvivorless != 0)) {
                let mut i: *mut InfantryClass = std::ptr::null_mut();
                if ((unsafe { Random_Pick_107(0, odds) }) == (1)) {
                    i = {
                        let __p: *mut InfantryClass =
                            Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                            && ((*(*i).Class).IsNominal != 0)
                        {
                            (*i).IsTechnician = (true as u32);
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            ObjectClass::Unlimbo_5(
                                &raw mut (*i),
                                (unsafe { Cell_Coord_91(newcell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (*i).Strength = ((unsafe {
                                Random_Pick_107(5, ((*(*i).Class).MaxStrength as i32))
                            }) as i16);
                            (unsafe { FootClass::Scatter_3(&raw mut (*i), 0_u32, true) });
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
                                        &raw mut (*i),
                                        MissionType_MISSION_ATTACK,
                                    )
                                });
                                (unsafe { TechnoClass::Assign_Target(&raw mut (*i), source) });
                            } else {
                                if ((*(*this).House).IsHuman != 0) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*i),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*i),
                                            MissionType_MISSION_HUNT,
                                        )
                                    });
                                }
                            }
                        } else {
                            {
                                let __p = i;
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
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
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
}
impl BuildingClass {
    unsafe fn Active_Click_With_45(&mut self, action: ActionType, object: *mut ObjectClass) {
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
            && ((*self.Class).IsFactory != 0)
        {
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_1(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PRIMARY_22)),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
        }
    }
}
impl BuildingClass {
    unsafe fn Active_Click_With_46(&mut self, action: ActionType, cell: i16) {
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
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_2(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ARCHIVE_23)),
                    (unsafe { self.As_Target() }),
                    (unsafe { As_Target_125(cell) }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_1(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SELL_24)),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            let coord: u32 = (unsafe {
                MapClass::Pixel_To_Coord(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    (unsafe { Get_Mouse_X_133() }),
                    (unsafe { Get_Mouse_Y_134() }),
                )
            });
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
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
}
impl BuildingClass {
    unsafe fn Assign_Target(&mut self, target: u16) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            != (StructType_STRUCT_SAM as i32))
            && (!(unsafe { TechnoClass::In_Range_14((self as *mut BuildingClass), target, 0) }))
        {
            target = (0_u16);
        }
        (unsafe { TechnoClass::Assign_Target((self as *mut BuildingClass), target) });
    }
}
impl BuildingClass {
    pub unsafe fn Init() {
        let mut ptr: *mut BuildingClass = std::ptr::null_mut();
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
            )
        });
        ptr = {
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_109)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl BuildingClass {
    unsafe fn Exit_Object(&mut self, base: *mut TechnoClass) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(!(base).is_null()) {
            return (0);
        }
        let ttype: *const TechnoTypeClass =
            ((unsafe { TechnoClass::Class_Of(&raw const (*(base).cast_const())) })
                as *const TechnoTypeClass);
        (*base).IsLocked = (true as u32);
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*base)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }) {
                        let air: *mut AircraftClass = (base as *mut AircraftClass);
                        (*air).Altitude = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            let _dir: DirType = (unsafe {
                                AircraftClass::Pose_Dir(&raw const (*(air).cast_const()))
                            });
                            ObjectClass::Unlimbo_5(
                                &raw mut (*air),
                                (unsafe { self.Docking_Coord() }),
                                _dir,
                            )
                        }) {
                            (unsafe {
                                TechnoClass::Transmit_Message_19(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_HELLO,
                                    air,
                                )
                            });
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                        let air: *mut AircraftClass = (base as *mut AircraftClass);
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
                                &raw mut (*air),
                                (unsafe { Cell_Coord_91(cell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (unsafe {
                                let _destination: u16 = (unsafe {
                                    As_Target_125((unsafe { Nearby_Location_123(air) }))
                                });
                                TechnoClass::Assign_Destination(&raw mut (*air), _destination)
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*air),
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
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*base)) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                {
                                    let cell: i16 = (unsafe {
                                        Coord_Cell_92((unsafe { self.Center_Coord() }))
                                    });
                                    let unit: *mut UnitClass = (base as *mut UnitClass);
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
                                            &raw mut (*unit),
                                            _coord,
                                            DirType_DIR_SW_X2,
                                        )
                                    }) {
                                        (*unit).PrimaryFacing = {
                                            let mut __v: FacingClass = <FacingClass>::zero_init();
                                            FacingClass::construct_1(
                                                &raw mut __v,
                                                DirType_DIR_SW_X2,
                                            );
                                            __v
                                        };
                                        (unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_HELLO,
                                                unit,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Transmit_Message_21(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*unit),
                                                MissionType_MISSION_HARVEST,
                                            )
                                        });
                                        (unsafe {
                                            DriveClass::Force_Track(
                                                &raw mut (*unit),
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
                                    (unsafe { TechnoClass::Scatter_45(&raw mut (*base), true) });
                                }
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (unsafe {
                                    let _house: *mut HouseClass = self.House;
                                    let _target: u16 = (unsafe { self.As_Target() });
                                    Create_Special_Reinforcement_126(
                                        _house,
                                        (unsafe {
                                            AircraftTypeClass::As_Reference(
                                                AircraftType_AIRCRAFT_CARGO,
                                            )
                                        }),
                                        ttype,
                                        MissionType_MISSION_UNLOAD,
                                        _target,
                                    )
                                }) {
                                    {
                                        let __p = base;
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
                                        &raw mut (*base),
                                        (unsafe {
                                            let _coord: u32 = self.Coord;
                                            let _add: i32 = ((*self.Class).ExitPoint as i32);
                                            Coord_Add_113(_coord, _add)
                                        }),
                                        DirType_DIR_SW,
                                    )
                                }) {
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*base), MarkType_MARK_UP)
                                    });
                                    (*base).Coord = (unsafe {
                                        let _coord: u32 = self.Coord;
                                        let _add: i32 = ((*self.Class).ExitPoint as i32);
                                        Coord_Add_113(_coord, _add)
                                    });
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*base), MarkType_MARK_DOWN)
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_HELLO,
                                            base,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_TETHER,
                                        )
                                    });
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut BuildingClass),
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
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_BARRACKS as i32)
                                || __v == (StructType_STRUCT_HAND as i32) =>
                            {
                                let cell: i16 = 0_i16;
                                let found: bool = false;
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
                                        ObjectClass::Unlimbo_5(&raw mut (*base), start, dir)
                                    }) {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*base),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Destination(
                                                &raw mut (*base),
                                                (unsafe { As_Target_125(cell) }),
                                            )
                                        });
                                        if ((unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_HELLO,
                                                base,
                                            )
                                        }) == (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                TechnoClass::Transmit_Message_21(
                                                    (self as *mut BuildingClass),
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
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if !((*self.House).IsHuman != 0) {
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
                                    ObjectClass::Unlimbo_4(&raw mut (*base), (*node).Coord)
                                }) {
                                    return (2);
                                }
                            }
                        } else {
                            let coord: u32 = 0_u32;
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
                                if (unsafe { ObjectClass::Unlimbo_4(&raw mut (*base), coord) }) {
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
}
impl BuildingClass {
    unsafe fn Update_Buildables(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((self.House) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                || (((*self.House).IsHuman as i32) == (false as i32))
            {
                return;
            }
        }
        let buildable_via_capture: bool = if ((self.IsCaptured != 0)
            && ((self.ActLike as i32) != ((*self.House).ActLike as i32)))
        {
            true
        } else {
            false
        };
        if (!(self.IsInLimbo != 0))
            && (unsafe { TechnoClass::Is_Discovered_By_Player_43((self as *mut BuildingClass)) })
        {
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        i = StructType_STRUCT_FIRST;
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
                        u = UnitType_UNIT_FIRST;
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
                        f = InfantryType_INFANTRY_FIRST;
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
                        a = AircraftType_AIRCRAFT_FIRST;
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
}
impl BuildingClass {
    unsafe fn Fire_Out(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
    }
}
impl BuildingClass {
    unsafe fn Limbo(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.IsInLimbo != 0) {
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
            (*self.House).IsRecalcNeeded = (true as u32);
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if (self.IsOwnedByPlayer != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0))
            {
                self.IsInLimbo = (true as u32);
                (unsafe {
                    MapClass::Recalc(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    )
                });
                self.IsInLimbo = (false as u32);
            }
        }
        return (unsafe { TechnoClass::Limbo((self as *mut BuildingClass)) });
    }
}
impl BuildingClass {
    unsafe fn Fire_Data(&self, _a0: i32) -> FireDataType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let coord: u32 = (unsafe { self.Center_Coord() });
        let dist: i32 = 0;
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
}
impl BuildingClass {
    unsafe fn Fire_Coord(&self, _a0: i32) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let coord: u32 = (unsafe { self.Center_Coord() });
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
}
impl BuildingClass {
    unsafe fn Greatest_Threat(&self, threat: ThreatType) -> u16 {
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
            if !((*self.House).IsHuman != 0) {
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
            }))
            .IsAntiAircraft
                != 0)
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_14(_a, ThreatType_THREAT_AIR)
            });
        }
        return (unsafe {
            TechnoClass::Greatest_Threat((self as *const BuildingClass).cast_const(), threat)
        });
    }
}
impl BuildingClass {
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
        (*self.House).IsRecalcNeeded = (true as u32);
        if ((((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REFINERY as i32))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0)))
            && (!(captured)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))))
            && (((!((*self.House).IsHuman != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            let cell: i16 = (unsafe {
                Coord_Cell_92(
                    ((unsafe {
                        Adjacent_Cell_122((unsafe { self.Center_Coord() }), DirType_DIR_SW)
                    }) as u32),
                )
            });
            let unit: *mut UnitClass = {
                let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
                UnitClass::construct_1(__p, UnitType_UNIT_HARVESTER, (*(*self.House).Class).House);
                __p
            };
            if !(unit).is_null() {
                if !(unsafe {
                    ObjectClass::Unlimbo_5(
                        &raw mut (*unit),
                        (unsafe { Cell_Coord_91(cell) }),
                        DirType_DIR_SW,
                    )
                }) {
                    cell = (unsafe { Nearby_Location_123(unit) });
                    if !(unsafe {
                        ObjectClass::Unlimbo_5(
                            &raw mut (*unit),
                            (unsafe { Cell_Coord_91(cell) }),
                            DirType_DIR_SW,
                        )
                    }) {
                        (unsafe {
                            HouseClass::Refund_Money(
                                &raw mut (*self.House),
                                ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(*unit).Class)) })
                                    as u32),
                            )
                        });
                        {
                            let __p = unit;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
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
                                })),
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
            && (((!((*self.House).IsHuman != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
            let air: *mut AircraftClass = std::ptr::null_mut();
            if (((*self.House).ActLike as i32) == (HousesType_HOUSE_GOOD as i32)) {
                air = {
                    let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
                    AircraftClass::construct_1(
                        __p,
                        AircraftType_AIRCRAFT_ORCA,
                        (*(*self.House).Class).House,
                    );
                    __p
                };
            } else {
                air = {
                    let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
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
                    ObjectClass::Unlimbo_5(&raw mut (*air), (unsafe { self.Docking_Coord() }), _dir)
                }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*air), MissionType_MISSION_GUARD)
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_19(
                            &raw mut (*air),
                            RadioMessageType_RADIO_HELLO,
                            (self as *mut BuildingClass),
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_TETHER,
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
        }
    }
}
impl BuildingClass {
    unsafe fn Repair(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    self.IsRepairing = (((self.IsRepairing as i32) == (false as i32)) as u32);
                    break 'switch;
                }
                __v if __v == 1 => {
                    if (self.IsRepairing != 0) {
                        return;
                    }
                    self.IsRepairing = (true as u32);
                    break 'switch;
                }
                __v if __v == 0 => {
                    if !(self.IsRepairing != 0) {
                        return;
                    }
                    self.IsRepairing = (false as u32);
                    break 'switch;
                }
                _ => {}
            }
        };
        let sound: VocType = VocType_VOC_NONE;
        if (self.IsRepairing != 0) {
            if ((self.Strength as i32) == ((*self.Class).MaxStrength as i32)) {
                sound = VocType_VOC_SCOLD;
            } else {
                sound = VocType_VOC_BUTTON;
                (unsafe {
                    TechnoClass::Clicked_As_Target(
                        (self as *mut BuildingClass),
                        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))).Class)
                            .House,
                    )
                });
                self.IsWrenchVisible = (true as u32);
            }
        } else {
            sound = VocType_VOC_BUTTON;
        }
        if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
            (unsafe { Sound_Effect_137((sound as i32), self.Coord) });
        }
    }
}
impl BuildingClass {
    unsafe fn Sell_Back(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(unsafe { BuildingTypeClass::Get_Buildup_Data(&raw const (*self.Class)) }).is_null() {
            let decon: bool = false;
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
                        (self as *mut BuildingClass),
                        MissionType_MISSION_DECONSTRUCTION,
                    )
                });
                if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            (self as *mut BuildingClass),
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                                .Class)
                                .House,
                        )
                    });
                }
            }
            if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                (unsafe { Sound_Effect_142((VocType_VOC_BUTTON as i32)) });
            }
        }
    }
}
impl BuildingClass {
    unsafe fn What_Action_15(&self, object: *mut ObjectClass) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let action: ActionType = (unsafe {
            TechnoClass::What_Action_37((self as *const BuildingClass).cast_const(), object)
        });
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if ((*self.Class).IsFactory != 0)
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
}
impl BuildingClass {
    unsafe fn What_Action_16(&self, cell: i16) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let action: ActionType = (unsafe {
            TechnoClass::What_Action_38((self as *const BuildingClass).cast_const(), cell)
        });
        if ((action as i32) == (ActionType_ACTION_MOVE as i32))
            && ((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_CONST as i32))
                || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsMCVDeploy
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
}
impl BuildingClass {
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
            if ((*(*this).Class).IsRegulated != 0)
                && ((bstate as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
            {
                rate = (unsafe {
                    GameOptionsClass::Normalize_Delay(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_64)),
                        rate,
                    )
                });
            }
            (unsafe { TechnoClass::Set_Rate(this, rate) });
            (unsafe { TechnoClass::Set_Stage(this, (*ctrl).Start) });
        }
    }
}
impl BuildingClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut bhouse: HousesType = (0 as libc::c_char);
        let mut classid: StructType = (0 as libc::c_char);
        let mut len: i32 = 0_i32;
        let mut cell: i16 = 0_i16;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut trigname: *mut libc::c_char = std::ptr::null_mut();
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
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
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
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
                    atoi_182(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                cell = ((unsafe {
                    atoi_182(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                }) as i16);
                facing = ((unsafe {
                    atoi_182(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                }) as DirType);
                trigname = (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) });
                if !((unsafe { HouseClass::As_Pointer(bhouse) }).is_null()) {
                    b = {
                        let __p: *mut BuildingClass =
                            Box::leak(Box::new(<BuildingClass>::zero_init()));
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
                            (*b).IsALemon = (false as u32);
                            (*b).Trigger =
                                (unsafe { TriggerClass::As_Pointer((trigname).cast_const()) });
                            if !((*b).Trigger).is_null() {
                                (*(*b).Trigger).AttachCount.postfix_inc();
                            }
                        } else {
                            {
                                let __p = b;
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl BuildingClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut buf: [libc::c_char; 127] = [(0 as libc::c_char); 127];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((libc::strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_101)) as usize)
                    .wrapping_sub(libc::strlen((buffer).cast_const()))) as i32);
            let _profile: *mut libc::c_char = buffer;
            WWGetPrivateProfileString_180(
                (unsafe { BuildingClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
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
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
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
                if !((*building).IsInLimbo != 0) {
                    (unsafe {
                        sprintf_184(
                            uname.as_mut_ptr(),
                            c"%03d".as_ptr(),
                            Box::new([(index).into()]),
                        )
                    });
                    (unsafe {
                        sprintf_184(
                            buf.as_mut_ptr(),
                            c"%s,%s,%d,%u,%d,%s".as_ptr(),
                            Box::new([
                                ((*(*(*building).House).Class).IniName).into(),
                                ((*(*building).Class).IniName.as_ptr()).into(),
                                (unsafe { TechnoClass::Health_Ratio(&raw const (*building)) })
                                    .into(),
                                ((unsafe { Coord_Cell_92((*building).Coord) }) as i32).into(),
                                ((unsafe {
                                    FacingClass::Current(&raw const (*building).PrimaryFacing)
                                }) as i32)
                                    .into(),
                                (if !((*building).Trigger).is_null() {
                                    (unsafe {
                                        TriggerClass::Get_Name(
                                            &raw const (*((*building).Trigger).cast_const()),
                                        )
                                    })
                                } else {
                                    c"None".as_ptr()
                                })
                                .into(),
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
}
impl BuildingClass {
    unsafe fn As_Target(&self) -> u16 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_BUILDING,
                (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                        ((self as *const BuildingClass) as *const ::libc::c_void),
                    )
                }),
            )
        });
    }
}
impl BuildingClass {
    unsafe fn Center_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _coord: u32 = self.Coord;
            let _add: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CenterOffset_108))
                [((*self.Class).Size) as usize] as i32);
            Coord_Add_113(_coord, _add)
        });
    }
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
impl BuildingClass {
    unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let offset: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CenterOffset_108))
            [((*self.Class).Size) as usize];
        let list: *const i16 =
            (unsafe { TechnoClass::Occupy_List_77((self as *const BuildingClass)) });
        let cell: i16 = (unsafe { Coord_Cell_92(offset) });
        if !(unsafe { Occupy_List_Contains_120(list, cell) }) {
            {
                let i: i32 = 0;
                'loop_: while ((i)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut _num_facings_117)))
                {
                    'for_body: {
                        let adjcell: i16 = (unsafe {
                            Adjacent_Cell_121(
                                cell,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _facings_118))
                                    [(i) as usize],
                            )
                        });
                        if (unsafe { Occupy_List_Contains_120(list, adjcell) }) {
                            offset = ((unsafe {
                                Coord_Add_113(
                                    offset,
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _offsets_119))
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
}
impl BuildingClass {
    unsafe fn Docking_Coord(&self) -> u32 {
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
            TechnoClass::Docking_Coord((self as *const BuildingClass).cast_const())
        });
    }
}
impl BuildingClass {
    unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let canfire: FireErrorType = (unsafe {
            TechnoClass::Can_Fire((self as *const BuildingClass).cast_const(), target, which)
        });
        if ((canfire as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*self.Class).IsTurretEquipped != 0) {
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
                && (!(self.IsCharged != 0))
            {
                return (FireErrorType_FIRE_BUSY);
            }
        }
        return (canfire);
    }
}
impl BuildingClass {
    unsafe fn Toggle_Primary(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (self.IsLeader != 0) {
            self.IsLeader = (false as u32);
        } else {
            {
                let index: i32 = 0;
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
                        let building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_36,
                                )),
                                index,
                            )
                        }));
                        if ((!((*building).IsInLimbo != 0))
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((unsafe { self.Owner() }) as i32)))
                            && (((*(*building).Class).ToBuild as i32)
                                == ((*self.Class).ToBuild as i32))
                        {
                            (*building).IsLeader = (false as u32);
                        }
                    }
                    index.postfix_inc();
                }
            }
            self.IsLeader = (true as u32);
            if !((*self.House).IsHuman as *mut HouseClass).is_null() {
                (unsafe { Speak_143(VoxType_VOX_PRIMARY_SELECTED, self.House) });
            }
        }
        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        return ((self.IsLeader) != 0);
    }
}
impl BuildingClass {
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if ((*newowner).IsHuman != 0) {
                let object_type: *const TechnoTypeClass =
                    (unsafe { TechnoClass::Techno_Type_Class((self as *mut BuildingClass)) });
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
            let tech: *mut TechnoClass =
                (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) });
            if !(tech).is_null() {
                (unsafe { TechnoClass::Captured(&raw mut (*tech), newowner) });
            }
            tech = (unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) });
            if !(tech).is_null() {
                if ((unsafe {
                    TechnoClass::Transmit_Message_21(
                        (self as *mut BuildingClass),
                        RadioMessageType_RADIO_NEED_TO_MOVE,
                    )
                }) == (RadioMessageType_RADIO_ROGER as i32))
                    && ((unsafe {
                        Distance_141(
                            (unsafe { ObjectClass::Center_Coord(&raw const (*tech)) }),
                            (unsafe { self.Docking_Coord() }),
                        )
                    }) < (64))
                {
                    (unsafe { TechnoClass::Captured(&raw mut (*tech), newowner) });
                } else {
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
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
            (*self.House).IsRecalcNeeded = (true as u32);
            (*newowner).IsRecalcNeeded = (true as u32);
            let oldowner: *mut HouseClass = self.House;
            self.IsCaptured = (true as u32);
            (unsafe { TechnoClass::Captured((self as *mut BuildingClass), newowner) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*oldowner)) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            let bib: SmudgeType = (0 as libc::c_char);
            let cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            if (unsafe {
                BuildingTypeClass::Bib_And_Offset(&raw const (*self.Class), &mut bib, &mut cell)
            }) {
                let smudge: *mut SmudgeClass = {
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                    SmudgeClass::construct_1(__p, bib);
                    __p
                };
                if !(smudge).is_null() {
                    (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
                    {
                        let __p = smudge;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                {
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
            self.IsRepairing = (false as u32);
            (unsafe { self.Grand_Opening(true) });
            (unsafe { HouseClass::Harvested(&raw mut (*self.House), booty) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                && ((*self.House).IsHuman != 0)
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
}
impl BuildingClass {
    unsafe fn Sort_Y(&self) -> u32 {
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
}
impl BuildingClass {
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
            && (self.IsDown != 0)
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
        return (if (unsafe { TechnoTypeClass::Legal_Placement(&raw const (*self.Class), cell) }) {
            MoveType_MOVE_OK
        } else {
            MoveType_MOVE_NO
        });
    }
}
impl BuildingClass {
    unsafe fn Can_Demolish(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).IsUnsellable != 0) {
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
                && (unsafe { RadioClass::Is_Something_Attached((self as *const BuildingClass)) })
            {
                return (false);
            }
            return (true);
        }
        return (false);
    }
}
impl BuildingClass {
    unsafe fn Can_Demolish_Unit(&self) -> bool {
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REPAIR as i32))
            && (unsafe { RadioClass::In_Radio_Contact((self as *const BuildingClass)) }))
            && ((unsafe {
                let _other: *const TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom((self as *const BuildingClass)) })
                        .cast_const();
                TechnoClass::Distance_64((self as *const BuildingClass), _other)
            }) < (128)));
    }
}
impl BuildingClass {
    unsafe fn Can_Capture(&self) -> bool {
        let can_capture: bool = ((*self.Class).IsCaptureable != 0)
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32));
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if ((!((*self.House).IsHuman != 0)) && (!((self.Trigger).is_null())))
                && (((*self.Trigger).Action as i32)
                    == (TriggerClass_TriggerActionEnum_ACTION_WINLOSE as i32))
            {
                can_capture = true;
            }
        }
        return (can_capture);
    }
}
impl BuildingClass {
    unsafe fn Mission_Guard(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            self.IsReadyToCommence = (true as u32);
            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                let threat: ThreatType = ThreatType_THREAT_NORMAL;
                (unsafe {
                    let _target: u16 = (unsafe { self.Greatest_Threat(threat) });
                    self.Assign_Target(_target)
                });
            }
            if (unsafe { Target_Legal_114(self.TarCom) }) {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut BuildingClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut INITIAL_ENTRY_1_163,
                        )) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_1_164))
                            as libc::c_char);
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_1_164)) => {
                        if (((((((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_REPAIR as i32))
                            && (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            }))
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })
                                    .cast_const()),
                                )
                            }))
                            && (((*((unsafe {
                                RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                            }) as *mut TechnoClass))
                                .Mission as i32)
                                == (MissionType_MISSION_ENTER as i32)))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64((self as *mut BuildingClass), _other)
                            }) < (64)))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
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
}
impl BuildingClass {
    unsafe fn Mission_Construction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_2_165)) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_CONSTRUCTION,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_BUILDING,
                        )
                    });
                    if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                        (unsafe {
                            Sound_Effect_137((VocType_VOC_CONSTRUCTION as i32), self.Coord)
                        });
                    }
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_2_166))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_2_166)) => {
                    if (self.IsReadyToCommence != 0) {
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_COMPLETE,
                            )
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = <FacingClass>::zero_init();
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
}
impl BuildingClass {
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { self.Repair(0) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_3_167)) => {
                    if (unsafe { self.Can_Demolish_Unit() })
                        && ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        let tech: *mut TechnoClass = (unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { TechnoClass::Sell_Back(&raw mut (*tech), 1) });
                        self.IsReadyToCommence = (true as u32);
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        return (1);
                    }
                    self.IsReadyToCommence = (false as u32);
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HOLDING_3_168))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut HOLDING_3_168)) => {
                    if !(self.IsTethered != 0) {
                        if ((!(unsafe { Target_Legal_114(self.ArchiveTarget) }))
                            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsMCVDeploy
                                != 0)))
                            || (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                != (StructType_STRUCT_CONST as i32))
                        {
                            let divisor: i32 = 200;
                            if (self.IsCaptured != 0) {
                                divisor *= 2;
                            }
                            let count: i32 = (((unsafe {
                                BuildingTypeClass::Raw_Cost(&raw const (*self.Class))
                            }) + ((divisor) - (1)))
                                / (divisor));
                            let engine: bool = false;
                            count = (unsafe { Bound_129(count, 1, 5) });
                            'loop_: while (count != 0) {
                                let typ: InfantryType = (unsafe { self.Crew_Type() });
                                'loop_: while ((typ as i32) == (InfantryType_INFANTRY_E7 as i32))
                                    && (engine)
                                {
                                    typ = (unsafe { self.Crew_Type() });
                                }
                                if ((typ as i32) == (InfantryType_INFANTRY_E7 as i32)) {
                                    engine = true;
                                }
                                let infantry: *mut InfantryClass = {
                                    let __p: *mut InfantryClass =
                                        Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                                    let coord: u32 = (unsafe {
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
                                            &raw mut (*infantry),
                                            coord,
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        if ((*(*infantry).Class).IsNominal != 0) {
                                            (*infantry).IsTechnician = (true as u32);
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_dec();
                                        (unsafe {
                                            FootClass::Scatter_3(&raw mut (*infantry), 0_u32, true)
                                        });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_inc();
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*infantry),
                                                MissionType_MISSION_GUARD_AREA,
                                            )
                                        });
                                    } else {
                                        {
                                            let __p = infantry;
                                            if !__p.is_null() {
                                                DestructibleUnsafe::destroy(__p);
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
                            TechnoClass::Attached_Object((self as *mut BuildingClass))
                        })
                        .is_null()
                        {
                            let obj: *mut FootClass = (unsafe {
                                TechnoClass::Detach_Object((self as *mut BuildingClass))
                            });
                            (unsafe { self.Detach_All(true) });
                            {
                                let __p = obj;
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_3_169))
                                as libc::c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_CONSTRUCTION,
                            )
                        });
                        self.IsReadyToCommence = (false as u32);
                        self.IsSurvivorless = (true as u32);
                        break 'switch;
                    }
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_3_169)) => {
                    if (self.IsReadyToCommence != 0) {
                        if (((unsafe { Target_Legal_114(self.ArchiveTarget) })
                            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsMCVDeploy
                                != 0))
                            && (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_CONST as i32)))
                            && ((*self.House).IsHuman != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_inc();
                            let unit: *mut UnitClass = {
                                let __p: *mut UnitClass =
                                    Box::leak(Box::new(<UnitClass>::zero_init()));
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
                                let ratio: i32 = ((unsafe {
                                    TechnoClass::Health_Ratio((self as *mut BuildingClass))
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
                                    AbstractClass::Delete_This((self as *mut BuildingClass))
                                });
                                if (unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*unit), place, DirType_DIR_SW)
                                }) {
                                    (*unit).Strength = ((unsafe {
                                        Fixed_To_Cardinal_110(
                                            ((*(unsafe {
                                                TechnoClass::Class_Of(&raw const (*unit))
                                            }))
                                            .MaxStrength
                                                as i32),
                                            ratio,
                                        )
                                    })
                                        as i16);
                                    if (unsafe { Target_Legal_114(arch) }) {
                                        (unsafe {
                                            TechnoClass::Assign_Destination(&raw mut (*unit), arch)
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*unit),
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
                                    AbstractClass::Delete_This((self as *mut BuildingClass))
                                });
                            }
                        } else {
                            self.WhoLastHurtMe = HousesType_HOUSE_NONE;
                            (unsafe {
                                TechnoClass::Record_The_Kill(
                                    (self as *mut BuildingClass),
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
                            (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        }
                        (*self.House).IsRecalcNeeded = (true as u32);
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (1);
    }
}
impl BuildingClass {
    unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (SAMState_SAM_UNDERGROUND as i32) => {
                        self.IsReadyToCommence = (true as u32);
                        if (unsafe { Target_Legal_114(self.TarCom) }) {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
                            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                            self.Status = (SAMState_SAM_RISING as libc::c_char);
                            return (1);
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (SAMState_SAM_RISING as i32) => {
                        if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            == (15))
                        {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            self.PrimaryFacing = {
                                let mut __v: FacingClass = <FacingClass>::zero_init();
                                FacingClass::construct_1(&raw mut __v, DirType_DIR_N);
                                __v
                            };
                            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                                self.Status = (SAMState_SAM_LOWERING as libc::c_char);
                            } else {
                                self.Status = (SAMState_SAM_READY as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let facing: DirType =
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
                                    self.Status = (SAMState_SAM_FIRING as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY as libc::c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_READY2 as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let facing: DirType =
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
                                    self.Status = (SAMState_SAM_FIRING2 as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY2 as libc::c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
                                (unsafe {
                                    TechnoClass::Set_Stage((self as *mut BuildingClass), 48)
                                });
                                self.Status = (SAMState_SAM_LOWERING as libc::c_char);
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
                        if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            >= (63))
                        {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                            self.Status = (SAMState_SAM_UNDERGROUND as libc::c_char);
                            return (15);
                        } else {
                            if ((unsafe { TechnoClass::Fetch_Rate((self as *mut BuildingClass)) })
                                == (0))
                            {
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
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
            self.IsReadyToCommence = (true as u32);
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { MissionClass::Commence((self as *mut BuildingClass)) });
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
                        (unsafe { TechnoClass::Do_Uncloak((self as *mut BuildingClass)) });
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
}
impl BuildingClass {
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_4_158)) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_ACTIVE,
                        )
                    });
                    self.Status =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_DOCK_4_159))
                            as libc::c_char);
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_DOCK_4_159)) =>
                {
                    if (self.IsReadyToCommence != 0) {
                        self.IsReadyToCommence = (false as u32);
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MIDDLE_4_160))
                                as libc::c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_AUX1,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut MIDDLE_4_160)) => {
                    if (self.IsReadyToCommence != 0) {
                        self.IsReadyToCommence = (false as u32);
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
                            (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) });
                        if !(techno).is_null() {
                            let bail: i32 =
                                (unsafe { FootClass::Offload_Tiberium_Bail(&raw mut (*techno)) });
                            if (bail != 0) {
                                (unsafe { HouseClass::Harvested(&raw mut (*self.House), bail) });
                                if (unsafe { FootClass::Tiberium_Load(&raw mut (*techno)) }) {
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
                        self.Status = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut WAIT_FOR_UNDOCK_4_161,
                        )) as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_UNDOCK_4_161)) =>
                {
                    if (self.IsReadyToCommence != 0) {
                        (unsafe {
                            let _base: *mut TechnoClass = (unsafe {
                                TechnoClass::Detach_Object((self as *mut BuildingClass))
                            });
                            self.Exit_Object(_base)
                        });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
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
}
impl BuildingClass {
    unsafe fn Mission_Repair(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_5_149)) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_5_150))
                                as libc::c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_5_150)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_6_151)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        self.IsReadyToCommence = (false as u32);
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64((self as *mut BuildingClass), _other)
                            }) < (16))
                        {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                    as libc::c_char);
                            return ((15) / (4));
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152)) => {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if ((unsafe {
                                TechnoClass::Health_Ratio(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })
                                    .cast_const()),
                                )
                            }) < (256_u32))
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (self.IsOwnedByPlayer != 0) && (!(self.House).is_null()) {
                                    (unsafe { Speak_143(VoxType_VOX_REPAIRING, self.House) });
                                }
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_6_153))
                                        as libc::c_char);
                                (unsafe {
                                    BuildingClass::Begin_Mode(
                                        (self as *mut BuildingClass),
                                        BStateType_BSTATE_ACTIVE,
                                    )
                                });
                                self.IsReadyToCommence = (false as u32);
                            } else {
                                if !((*self.House).IsHuman != 0) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_6_153)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                    as libc::c_char);
                            return (1);
                        }
                        if (self.IsReadyToCommence != 0)
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.IsReadyToCommence = (false as u32);
                            let param: i32 = ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) as i32);
                            if ((unsafe {
                                TechnoClass::Transmit_Message_22(
                                    (self as *mut BuildingClass),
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                        as libc::c_char);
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_7_154)) =>
                    {
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })),
                                    MissionType_MISSION_SLEEP,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_7_155))
                                    as libc::c_char);
                            return (1);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_7_155)) =>
                    {
                        if (self.IsReadyToCommence != 0) {
                            if (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            })) || ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut BuildingClass),
                                            )
                                        })),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_RELOAD,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut BuildingClass),
                                            )
                                        })),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            } else {
                                let time: i32 = (unsafe {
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
                                self.IsReadyToCommence = (false as u32);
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
}
impl BuildingClass {
    unsafe fn Mission_Missile(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_TEMPLE as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_8_171)) =>
                    {
                        self.IsReadyToCommence = (false as u32);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DOOR_OPENING_8_172))
                                as libc::c_char);
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DOOR_OPENING_8_172)) =>
                    {
                        if (self.IsReadyToCommence != 0) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_UP_8_173))
                                    as libc::c_char);
                            return (14);
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_UP_8_173)) =>
                    {
                        {
                            let bullet: *mut BulletClass = {
                                let __p: *mut BulletClass =
                                    Box::leak(Box::new(<BulletClass>::zero_init()));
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
                                        &raw mut (*bullet),
                                        launch,
                                        DirType_DIR_N,
                                    )
                                }) {
                                    {
                                        let __p = bullet;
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
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LAUNCH_DOWN_8_174,
                                )) as libc::c_char);
                                return ((8) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_DOWN_8_174)) =>
                    {
                        {
                            let bullet: *mut BulletClass = {
                                let __p: *mut BulletClass =
                                    Box::leak(Box::new(<BulletClass>::zero_init()));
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
                                (*bullet).Payback = (self as *mut BuildingClass);
                                (*bullet).Strength = 1_i16;
                                if !(unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*bullet), start, DirType_DIR_S)
                                }) {
                                    {
                                        let __p = bullet;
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
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DONE_LAUNCH_8_175,
                                )) as libc::c_char);
                                return ((7) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DONE_LAUNCH_8_175)) =>
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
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
}
impl BuildingClass {
    unsafe fn Revealed(&mut self, house: *mut HouseClass) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Revealed((self as *mut BuildingClass), house) }) {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0) {
                (*self.House).JustBuilt = (*self.Class).Type;
            }
            (*self.House).IsRecalcNeeded = (true as u32);
            if ((!(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }))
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
}
impl BuildingClass {
    unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mission: MissionType = MissionType_MISSION_GUARD;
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
        (unsafe { MissionClass::Assign_Mission((self as *mut BuildingClass), mission) });
    }
}
impl BuildingClass {
    pub unsafe fn Update_Specials(this: *mut Self) {
        (unsafe { BuildingClass::Validate((this).cast_const()) });
    }
}
impl BuildingClass {
    unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _cardinal: i32 = (unsafe { BuildingTypeClass::Max_Pips(&raw const (*self.Class)) });
            let _fixed: i32 =
                (unsafe { HouseClass::Tiberium_Fraction(&raw const (*(self.House).cast_const())) });
            Fixed_To_Cardinal_110(_cardinal, _fixed)
        });
    }
}
impl BuildingClass {
    unsafe fn Death_Announcement(&self, _a0: *const TechnoClass) {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (unsafe { TechnoClass::Is_Discovered_By_Player_43((self as *const BuildingClass)) })
            || (unsafe { TechnoClass::Is_Owned_By_Player((self as *const BuildingClass)) })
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
}
impl BuildingClass {
    unsafe fn Fire_Direction(&self) -> DirType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).IsTurretEquipped != 0) {
            return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
        }
        return (unsafe { Direction_112((self.TarCom as i16)) });
    }
}
impl BuildingClass {
    unsafe fn Remap_Table(&mut self) -> *const ::libc::c_void {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        return (unsafe {
            let _blushing: bool = (self.IsBlushing != 0);
            HouseClass::Remap_Table(&raw mut (*self.House), _blushing, false)
        });
    }
}
impl BuildingClass {
    unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_WEAP as i32))
        {
            let coord: u32 = ((unsafe {
                Adjacent_Cell_121(
                    ((unsafe { self.Center_Coord() }) as i16),
                    FacingType_FACING_SW,
                )
            }) as u32);
            let cell: i16 = (unsafe { Coord_Cell_92(coord) });
            let cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            })) as *mut CellClass);
            let unit: *mut UnitClass = std::ptr::null_mut();
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_9_144)) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        }) as *mut UnitClass);
                        if !(unit).is_null() {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*unit),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            (unsafe { MissionClass::Commence(&raw mut (*unit)) });
                        }
                        (unsafe { TechnoClass::Open_Door((self as *mut BuildingClass), 2, 11) });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLEAR_BIB_9_145))
                                as libc::c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut CLEAR_BIB_9_145)) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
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
                                let f: FacingType = FacingType_FACING_FIRST;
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
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OPEN_9_146))
                                    as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut OPEN_9_146)) => {
                        if (unsafe { TechnoClass::Is_Door_Open((self as *mut BuildingClass)) }) {
                            unit = ((unsafe {
                                RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                            }) as *mut UnitClass);
                            if !(unit).is_null() {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*unit),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                                (unsafe {
                                    DriveClass::Force_Track(
                                        &raw mut (*unit),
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEAVE_9_147))
                                        as libc::c_char);
                            } else {
                                (unsafe {
                                    TechnoClass::Close_Door((self as *mut BuildingClass), 2, 11)
                                });
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148))
                                        as libc::c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LEAVE_9_147)) => {
                        if !(self.IsTethered != 0) {
                            (unsafe {
                                TechnoClass::Close_Door((self as *mut BuildingClass), 2, 11)
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148))
                                    as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148)) => {
                        if (unsafe { TechnoClass::Is_Door_Closed((self as *mut BuildingClass)) }) {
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
            MissionClass::Assign_Mission((self as *mut BuildingClass), MissionType_MISSION_GUARD)
        });
        return (15);
    }
}
impl BuildingClass {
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
}
impl BuildingClass {
    unsafe fn Detach(&mut self, target: u16, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { TechnoClass::Detach((self as *mut BuildingClass), target, all) });
        if ((target as i32) == (self.WhomToRepay as i32)) {
            self.WhomToRepay = (0_u16);
        }
    }
}
impl BuildingClass {
    unsafe fn Refund_Amount(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let cost: i32 =
            (unsafe { TechnoClass::Refund_Amount((self as *const BuildingClass).cast_const()) });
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
}
impl BuildingClass {
    unsafe fn Crew_Type(&self) -> InfantryType {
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
                if ((!(self.IsCaptured != 0)) && ((*self.House).IsHuman != 0))
                    && ((unsafe { Random_Pick_107(0, 3) }) == (0))
                {
                    return (InfantryType_INFANTRY_E7);
                }
                break;
            }
            _ => {
                break;
            }
        });
        return (unsafe { TechnoClass::Crew_Type((self as *const BuildingClass).cast_const()) });
    }
}
impl BuildingClass {
    unsafe fn Detach_All(&mut self, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.Factory).is_null() {
            (unsafe { FactoryClass::Abandon(&raw mut (*self.Factory)) });
            {
                let __p = self.Factory;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            self.Factory = std::ptr::null_mut();
        }
        if !(self.House).is_null() {
            let fnum: i32 = -1_i32;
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
            let factory: *mut FactoryClass = std::ptr::null_mut();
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
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                self.IsInLimbo = (true as u32);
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
                self.IsInLimbo = (false as u32);
            }
        }
        (unsafe { TechnoClass::Detach_All((self as *mut BuildingClass), all) });
    }
}
impl BuildingClass {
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
                                this,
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
}
impl BuildingClass {
    unsafe fn Hidden(&mut self) {
        (unsafe { TechnoClass::Hidden((self as *mut BuildingClass)) });
    }
}
impl BuildingClass {
    unsafe fn Find_Exit_Cell(&self, techno: *const TechnoClass) -> i16 {
        let ptr: *const i16 = std::ptr::null();
        let origin: i16 = (unsafe { Coord_Cell_92(self.Coord) });
        let found: bool = false;
        ptr = (*self.Class).ExitList;
        if !(ptr).is_null() {
            'loop_: while (((*ptr) as i32) != (32767)) {
                let cell: i16 = (((origin as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        cell,
                    )
                }) && (((unsafe {
                    TechnoClass::Can_Enter_Cell(&raw const (*techno), cell, FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    return (cell);
                }
            }
        }
        return ((0) as i16);
    }
}
impl BuildingClass {
    unsafe fn Can_Player_Move(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_CONST as i32))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsMCVDeploy != 0));
    }
}
impl BuildingClass {
    pub unsafe fn Passes_Proximity_Check(this: *mut Self, mut homecell: i16) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))
            || (!((*(*this).House).IsHuman != 0))
        {
            return (true);
        }
        let mut ptr: *const i16 = (unsafe { TechnoClass::Occupy_List_78(this, true) });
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
                'loop_: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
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
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CreditClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BuildingClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_BuildingClass_ptr_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_EventClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_EventClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_FactoryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_FactoryClass_::default_constructor is never defined")
    }
}
unsafe impl RadioClass for TechnoClass {}
unsafe impl TechnoClass for BuildingClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_BUILDING;
    }
    unsafe fn Find_Exit_Cell(&self, techno: *const TechnoClass) -> i16 {
        let ptr: *const i16 = std::ptr::null();
        let origin: i16 = (unsafe { Coord_Cell_92(self.Coord) });
        let found: bool = false;
        ptr = (*self.Class).ExitList;
        if !(ptr).is_null() {
            'loop_: while (((*ptr) as i32) != (32767)) {
                let cell: i16 = (((origin as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        cell,
                    )
                }) && (((unsafe {
                    TechnoClass::Can_Enter_Cell(&raw const (*techno), cell, FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    return (cell);
                }
            }
        }
        return ((0) as i16);
    }
    unsafe fn Crew_Type(&self) -> InfantryType {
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
                if ((!(self.IsCaptured != 0)) && ((*self.House).IsHuman != 0))
                    && ((unsafe { Random_Pick_107(0, 3) }) == (0))
                {
                    return (InfantryType_INFANTRY_E7);
                }
                break;
            }
            _ => {
                break;
            }
        });
        return (unsafe { TechnoClass::Crew_Type((self as *const BuildingClass).cast_const()) });
    }
    unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _cardinal: i32 = (unsafe { BuildingTypeClass::Max_Pips(&raw const (*self.Class)) });
            let _fixed: i32 =
                (unsafe { HouseClass::Tiberium_Fraction(&raw const (*(self.House).cast_const())) });
            Fixed_To_Cardinal_110(_cardinal, _fixed)
        });
    }
    unsafe fn Can_Player_Move(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_CONST as i32))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsMCVDeploy != 0));
    }
    unsafe fn What_Action_15(&self, object: *mut ObjectClass) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let action: ActionType = (unsafe {
            TechnoClass::What_Action_37((self as *const BuildingClass).cast_const(), object)
        });
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if ((*self.Class).IsFactory != 0)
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
    unsafe fn What_Action_16(&self, cell: i16) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let action: ActionType = (unsafe {
            TechnoClass::What_Action_38((self as *const BuildingClass).cast_const(), cell)
        });
        if ((action as i32) == (ActionType_ACTION_MOVE as i32))
            && ((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_CONST as i32))
                || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsMCVDeploy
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
    unsafe fn Can_Demolish(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).IsUnsellable != 0) {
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
                && (unsafe { RadioClass::Is_Something_Attached((self as *const BuildingClass)) })
            {
                return (false);
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Can_Demolish_Unit(&self) -> bool {
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REPAIR as i32))
            && (unsafe { RadioClass::In_Radio_Contact((self as *const BuildingClass)) }))
            && ((unsafe {
                let _other: *const TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom((self as *const BuildingClass)) })
                        .cast_const();
                TechnoClass::Distance_64((self as *const BuildingClass), _other)
            }) < (128)));
    }
    unsafe fn Can_Capture(&self) -> bool {
        let can_capture: bool = ((*self.Class).IsCaptureable != 0)
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32));
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if ((!((*self.House).IsHuman != 0)) && (!((self.Trigger).is_null())))
                && (((*self.Trigger).Action as i32)
                    == (TriggerClass_TriggerActionEnum_ACTION_WINLOSE as i32))
            {
                can_capture = true;
            }
        }
        return (can_capture);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Refund_Amount(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let cost: i32 =
            (unsafe { TechnoClass::Refund_Amount((self as *const BuildingClass).cast_const()) });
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
    unsafe fn Fire_Direction(&self) -> DirType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).IsTurretEquipped != 0) {
            return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
        }
        return (unsafe { Direction_112((self.TarCom as i16)) });
    }
    unsafe fn Docking_Coord(&self) -> u32 {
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
            TechnoClass::Docking_Coord((self as *const BuildingClass).cast_const())
        });
    }
    unsafe fn Fire_Data(&self, _a0: i32) -> FireDataType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let coord: u32 = (unsafe { self.Center_Coord() });
        let dist: i32 = 0;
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
    unsafe fn Fire_Coord(&self, _a0: i32) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let coord: u32 = (unsafe { self.Center_Coord() });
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
    unsafe fn Center_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _coord: u32 = self.Coord;
            let _add: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CenterOffset_108))
                [((*self.Class).Size) as usize] as i32);
            Coord_Add_113(_coord, _add)
        });
    }
    unsafe fn Sort_Y(&self) -> u32 {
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
    unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let offset: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CenterOffset_108))
            [((*self.Class).Size) as usize];
        let list: *const i16 =
            (unsafe { TechnoClass::Occupy_List_77((self as *const BuildingClass)) });
        let cell: i16 = (unsafe { Coord_Cell_92(offset) });
        if !(unsafe { Occupy_List_Contains_120(list, cell) }) {
            {
                let i: i32 = 0;
                'loop_: while ((i)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut _num_facings_117)))
                {
                    'for_body: {
                        let adjcell: i16 = (unsafe {
                            Adjacent_Cell_121(
                                cell,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _facings_118))
                                    [(i) as usize],
                            )
                        });
                        if (unsafe { Occupy_List_Contains_120(list, adjcell) }) {
                            offset = ((unsafe {
                                Coord_Add_113(
                                    offset,
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _offsets_119))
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
    unsafe fn Detach(&mut self, target: u16, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { TechnoClass::Detach((self as *mut BuildingClass), target, all) });
        if ((target as i32) == (self.WhomToRepay as i32)) {
            self.WhomToRepay = (0_u16);
        }
    }
    unsafe fn Detach_All(&mut self, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.Factory).is_null() {
            (unsafe { FactoryClass::Abandon(&raw mut (*self.Factory)) });
            {
                let __p = self.Factory;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            self.Factory = std::ptr::null_mut();
        }
        if !(self.House).is_null() {
            let fnum: i32 = -1_i32;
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
            let factory: *mut FactoryClass = std::ptr::null_mut();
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
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                self.IsInLimbo = (true as u32);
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
                self.IsInLimbo = (false as u32);
            }
        }
        (unsafe { TechnoClass::Detach_All((self as *mut BuildingClass), all) });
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
        (*self.House).IsRecalcNeeded = (true as u32);
        if ((((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REFINERY as i32))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0)))
            && (!(captured)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))))
            && (((!((*self.House).IsHuman != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            let cell: i16 = (unsafe {
                Coord_Cell_92(
                    ((unsafe {
                        Adjacent_Cell_122((unsafe { self.Center_Coord() }), DirType_DIR_SW)
                    }) as u32),
                )
            });
            let unit: *mut UnitClass = {
                let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
                UnitClass::construct_1(__p, UnitType_UNIT_HARVESTER, (*(*self.House).Class).House);
                __p
            };
            if !(unit).is_null() {
                if !(unsafe {
                    ObjectClass::Unlimbo_5(
                        &raw mut (*unit),
                        (unsafe { Cell_Coord_91(cell) }),
                        DirType_DIR_SW,
                    )
                }) {
                    cell = (unsafe { Nearby_Location_123(unit) });
                    if !(unsafe {
                        ObjectClass::Unlimbo_5(
                            &raw mut (*unit),
                            (unsafe { Cell_Coord_91(cell) }),
                            DirType_DIR_SW,
                        )
                    }) {
                        (unsafe {
                            HouseClass::Refund_Money(
                                &raw mut (*self.House),
                                ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(*unit).Class)) })
                                    as u32),
                            )
                        });
                        {
                            let __p = unit;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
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
                                })),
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
            && (((!((*self.House).IsHuman != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
            let air: *mut AircraftClass = std::ptr::null_mut();
            if (((*self.House).ActLike as i32) == (HousesType_HOUSE_GOOD as i32)) {
                air = {
                    let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
                    AircraftClass::construct_1(
                        __p,
                        AircraftType_AIRCRAFT_ORCA,
                        (*(*self.House).Class).House,
                    );
                    __p
                };
            } else {
                air = {
                    let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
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
                    ObjectClass::Unlimbo_5(&raw mut (*air), (unsafe { self.Docking_Coord() }), _dir)
                }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*air), MissionType_MISSION_GUARD)
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_19(
                            &raw mut (*air),
                            RadioMessageType_RADIO_HELLO,
                            (self as *mut BuildingClass),
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_TETHER,
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
        }
    }
    unsafe fn Update_Buildables(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((self.House) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                || (((*self.House).IsHuman as i32) == (false as i32))
            {
                return;
            }
        }
        let buildable_via_capture: bool = if ((self.IsCaptured != 0)
            && ((self.ActLike as i32) != ((*self.House).ActLike as i32)))
        {
            true
        } else {
            false
        };
        if (!(self.IsInLimbo != 0))
            && (unsafe { TechnoClass::Is_Discovered_By_Player_43((self as *mut BuildingClass)) })
        {
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        i = StructType_STRUCT_FIRST;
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
                        u = UnitType_UNIT_FIRST;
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
                        f = InfantryType_INFANTRY_FIRST;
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
                        a = AircraftType_AIRCRAFT_FIRST;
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
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
            && (self.IsDown != 0)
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
        return (if (unsafe { TechnoTypeClass::Legal_Placement(&raw const (*self.Class), cell) }) {
            MoveType_MOVE_OK
        } else {
            MoveType_MOVE_NO
        });
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((*self.Class).IsWall != 0) {
            if (((unsafe {
                self.Can_Enter_Cell((unsafe { Coord_Cell_92(coord) }), FacingType_FACING_NONE)
            }) as i32)
                == (MoveType_MOVE_OK as i32))
            {
                let otype: OverlayType = OverlayType_OVERLAY_NONE;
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
                    if (!(o).is_null()) && (unsafe { ObjectClass::Unlimbo_4(&raw mut (*o), coord) })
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
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        return (true);
                    }
                }
            }
            return (false);
        }
        if (unsafe { ObjectClass::Unlimbo_5((self as *mut BuildingClass), coord, dir) }) {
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
            (*self.House).IsRecalcNeeded = (true as u32);
            self.LastStrength = 0;
            if ((!(unsafe {
                let _house: *mut HouseClass = self.House;
                TechnoClass::Is_Discovered_By_Player_31((self as *mut BuildingClass), _house)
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
                if ((*self.House).IsHuman != 0) {
                    (unsafe {
                        let _house: *mut HouseClass = self.House;
                        self.Revealed(_house)
                    });
                }
            }
            if !((*self.House).IsHuman != 0) {
                (unsafe {
                    let _house: *mut HouseClass = self.House;
                    self.Revealed(_house)
                });
            }
            if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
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
    unsafe fn Limbo(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.IsInLimbo != 0) {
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
            (*self.House).IsRecalcNeeded = (true as u32);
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if (self.IsOwnedByPlayer != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0))
            {
                self.IsInLimbo = (true as u32);
                (unsafe {
                    MapClass::Recalc(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    )
                });
                self.IsInLimbo = (false as u32);
            }
        }
        return (unsafe { TechnoClass::Limbo((self as *mut BuildingClass)) });
    }
    unsafe fn Remap_Table(&mut self) -> *const ::libc::c_void {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        return (unsafe {
            let _blushing: bool = (self.IsBlushing != 0);
            HouseClass::Remap_Table(&raw mut (*self.House), _blushing, false)
        });
    }
    unsafe fn Exit_Object(&mut self, base: *mut TechnoClass) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(!(base).is_null()) {
            return (0);
        }
        let ttype: *const TechnoTypeClass =
            ((unsafe { TechnoClass::Class_Of(&raw const (*(base).cast_const())) })
                as *const TechnoTypeClass);
        (*base).IsLocked = (true as u32);
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*base)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }) {
                        let air: *mut AircraftClass = (base as *mut AircraftClass);
                        (*air).Altitude = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            let _dir: DirType = (unsafe {
                                AircraftClass::Pose_Dir(&raw const (*(air).cast_const()))
                            });
                            ObjectClass::Unlimbo_5(
                                &raw mut (*air),
                                (unsafe { self.Docking_Coord() }),
                                _dir,
                            )
                        }) {
                            (unsafe {
                                TechnoClass::Transmit_Message_19(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_HELLO,
                                    air,
                                )
                            });
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                        let air: *mut AircraftClass = (base as *mut AircraftClass);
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
                                &raw mut (*air),
                                (unsafe { Cell_Coord_91(cell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (unsafe {
                                let _destination: u16 = (unsafe {
                                    As_Target_125((unsafe { Nearby_Location_123(air) }))
                                });
                                TechnoClass::Assign_Destination(&raw mut (*air), _destination)
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*air),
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
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*base)) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                {
                                    let cell: i16 = (unsafe {
                                        Coord_Cell_92((unsafe { self.Center_Coord() }))
                                    });
                                    let unit: *mut UnitClass = (base as *mut UnitClass);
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
                                            &raw mut (*unit),
                                            _coord,
                                            DirType_DIR_SW_X2,
                                        )
                                    }) {
                                        (*unit).PrimaryFacing = {
                                            let mut __v: FacingClass = <FacingClass>::zero_init();
                                            FacingClass::construct_1(
                                                &raw mut __v,
                                                DirType_DIR_SW_X2,
                                            );
                                            __v
                                        };
                                        (unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_HELLO,
                                                unit,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Transmit_Message_21(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*unit),
                                                MissionType_MISSION_HARVEST,
                                            )
                                        });
                                        (unsafe {
                                            DriveClass::Force_Track(
                                                &raw mut (*unit),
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
                                    (unsafe { TechnoClass::Scatter_45(&raw mut (*base), true) });
                                }
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (unsafe {
                                    let _house: *mut HouseClass = self.House;
                                    let _target: u16 = (unsafe { self.As_Target() });
                                    Create_Special_Reinforcement_126(
                                        _house,
                                        (unsafe {
                                            AircraftTypeClass::As_Reference(
                                                AircraftType_AIRCRAFT_CARGO,
                                            )
                                        }),
                                        ttype,
                                        MissionType_MISSION_UNLOAD,
                                        _target,
                                    )
                                }) {
                                    {
                                        let __p = base;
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
                                        &raw mut (*base),
                                        (unsafe {
                                            let _coord: u32 = self.Coord;
                                            let _add: i32 = ((*self.Class).ExitPoint as i32);
                                            Coord_Add_113(_coord, _add)
                                        }),
                                        DirType_DIR_SW,
                                    )
                                }) {
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*base), MarkType_MARK_UP)
                                    });
                                    (*base).Coord = (unsafe {
                                        let _coord: u32 = self.Coord;
                                        let _add: i32 = ((*self.Class).ExitPoint as i32);
                                        Coord_Add_113(_coord, _add)
                                    });
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*base), MarkType_MARK_DOWN)
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_HELLO,
                                            base,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_TETHER,
                                        )
                                    });
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut BuildingClass),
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
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_BARRACKS as i32)
                                || __v == (StructType_STRUCT_HAND as i32) =>
                            {
                                let cell: i16 = 0_i16;
                                let found: bool = false;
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
                                        ObjectClass::Unlimbo_5(&raw mut (*base), start, dir)
                                    }) {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*base),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Destination(
                                                &raw mut (*base),
                                                (unsafe { As_Target_125(cell) }),
                                            )
                                        });
                                        if ((unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                (self as *mut BuildingClass),
                                                RadioMessageType_RADIO_HELLO,
                                                base,
                                            )
                                        }) == (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                TechnoClass::Transmit_Message_21(
                                                    (self as *mut BuildingClass),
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
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if !((*self.House).IsHuman != 0) {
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
                                    ObjectClass::Unlimbo_4(&raw mut (*base), (*node).Coord)
                                }) {
                                    return (2);
                                }
                            }
                        } else {
                            let coord: u32 = 0_u32;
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
                                if (unsafe { ObjectClass::Unlimbo_4(&raw mut (*base), coord) }) {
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
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let shapenum: i32 = 0_i32;
        shapenum = (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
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
                if (self.IsCharged != 0) {
                    shapenum = 3;
                } else {
                    if (self.IsCharging != 0) {
                        shapenum =
                            (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
                    } else {
                        shapenum = 0;
                    }
                }
            }
            if ((*self.Class).IsTurretEquipped != 0) {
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
                            (unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) });
                    }
                } else {
                    if (self.IsInRecoilState != 0) {
                        shapenum += 32;
                    }
                }
                if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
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
                        if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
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
                            let level: i32 = 0;
                            if ((*self.House).Capacity != 0) {
                                level =
                                    ((((*self.House).Tiberium) * (5)) / ((*self.House).Capacity));
                            }
                            shapenum += (unsafe { Bound_129(level, 0, 4) });
                            if ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) < (128_u32))
                            {
                                shapenum += 5;
                            }
                        } else {
                            if ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) < (128_u32))
                            {
                                if !((*self.Class).IsSimpleDamage != 0) {
                                    let last1: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_IDLE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims[(BStateType_BSTATE_IDLE) as usize]
                                            .Count));
                                    let last2: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_ACTIVE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims
                                            [(BStateType_BSTATE_ACTIVE) as usize]
                                            .Count));
                                    let largest: i32 = (if ((last1) > (last2)) {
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
            ((*self.Class).IsTheater != 0);
        (unsafe {
            TechnoClass::Techno_Draw_Object(
                (self as *mut BuildingClass),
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
                && (self.IsTethered != 0))
                && (unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }))
                && (!((*(unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) }))
                    .IsInLimbo
                    != 0))
            {
                let contact: *mut TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) });
                assert!(((*contact).IsActive != 0));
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
                                        TechnoClass::Render_Coord((self as *mut BuildingClass))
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
                                        TechnoClass::Render_Coord((self as *mut BuildingClass))
                                    }),
                                )
                            }),
                        )
                    })));
                (unsafe { TechnoClass::Draw_It(&raw mut (*contact), xxx, yyy, window) });
                (*contact).IsToDisplay = (false as u32);
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                && ((self.Strength as i32) > (1))
            {
                shapenum = (unsafe { TechnoClass::Door_Stage((self as *mut BuildingClass)) });
                if ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
                    < (128_u32))
                {
                    shapenum += 10;
                }
                (unsafe {
                    TechnoClass::Techno_Draw_Object_Virtual(
                        (self as *mut BuildingClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WarFactoryOverlay_103)),
                        shapenum,
                        x,
                        y,
                        window,
                        c"WEAP2".as_ptr(),
                    )
                });
            }
            if (self.IsRepairing != 0) && (self.IsWrenchVisible != 0) {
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
        (unsafe { TechnoClass::Draw_It((self as *mut BuildingClass), x, y, window) });
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Mark((self as *mut BuildingClass), mark) }) {
            let offset: *const i16 =
                (unsafe { TechnoClass::Overlap_List((self as *mut BuildingClass)) });
            let occupy: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77((self as *mut BuildingClass)) });
            let cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            let bib: SmudgeType = (0 as libc::c_char);
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                cell,
                                (self as *mut BuildingClass),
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
                                let __p: *mut SmudgeClass =
                                    Box::leak(Box::new(<SmudgeClass>::zero_init()));
                                SmudgeClass::construct_1(__p, bib);
                                __p
                            };
                            if !(smudge).is_null() {
                                (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
                                {
                                    let __p = smudge;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        if ((*self.Class).IsWall != 0) {
                            'switch: {
                                match { ((*self.Class).Type as i32) } {
                                    __v if __v == (StructType_STRUCT_BRICK_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BRICK_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_BARBWIRE_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BARBWIRE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_SANDBAG_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_SANDBAG_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_WOOD_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_WOOD_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == (StructType_STRUCT_CYCLONE_WALL as i32) => {
                                        {
                                            let __p: *mut OverlayClass =
                                                Box::leak(Box::new(<OverlayClass>::zero_init()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_CYCLONE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        } else {
                            if (((unsafe { self.Can_Enter_Cell(cell, FacingType_FACING_NONE) })
                                as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                let newcell: i16 = cell;
                                if (unsafe {
                                    BuildingTypeClass::Bib_And_Offset(
                                        &raw const (*self.Class),
                                        &mut bib,
                                        &mut newcell,
                                    )
                                }) {
                                    {
                                        let __p: *mut SmudgeClass =
                                            Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
                                        (self as *mut BuildingClass),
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
    unsafe fn Fire_Out(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
    }
    unsafe fn Active_Click_With_45(&mut self, action: ActionType, object: *mut ObjectClass) {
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
            && ((*self.Class).IsFactory != 0)
        {
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_1(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PRIMARY_22)),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
        }
    }
    unsafe fn Active_Click_With_46(&mut self, action: ActionType, cell: i16) {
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
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_2(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ARCHIVE_23)),
                    (unsafe { self.As_Target() }),
                    (unsafe { As_Target_125(cell) }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
                EventClass::construct_1(
                    &raw mut _object,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SELL_24)),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            let coord: u32 = (unsafe {
                MapClass::Pixel_To_Coord(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    (unsafe { Get_Mouse_X_133() }),
                    (unsafe { Get_Mouse_Y_134() }),
                )
            });
            (unsafe {
                let mut _object: EventClass = <EventClass>::zero_init();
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
    unsafe fn Death_Announcement(&self, _a0: *const TechnoClass) {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (unsafe { TechnoClass::Is_Discovered_By_Player_43((self as *const BuildingClass)) })
            || (unsafe { TechnoClass::Is_Owned_By_Player((self as *const BuildingClass)) })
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
    unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let canfire: FireErrorType = (unsafe {
            TechnoClass::Can_Fire((self as *const BuildingClass).cast_const(), target, which)
        });
        if ((canfire as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*self.Class).IsTurretEquipped != 0) {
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
                && (!(self.IsCharged != 0))
            {
                return (FireErrorType_FIRE_BUSY);
            }
        }
        return (canfire);
    }
    unsafe fn Greatest_Threat(&self, threat: ThreatType) -> u16 {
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
            if !((*self.House).IsHuman != 0) {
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
            }))
            .IsAntiAircraft
                != 0)
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_14(_a, ThreatType_THREAT_AIR)
            });
        }
        return (unsafe {
            TechnoClass::Greatest_Threat((self as *const BuildingClass).cast_const(), threat)
        });
    }
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let res: ResultType = ResultType_RESULT_NONE;
        let shakes: i32 = 0_i32;
        if ((self as *mut BuildingClass) != (source)) {
            if !(source).is_null() {
                (unsafe { Base_Is_Attacked_136(source) });
            }
            let offset: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77((self as *mut BuildingClass)) });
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
                    (self as *mut BuildingClass),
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
                        TechnoClass::Attached_Object((self as *mut BuildingClass))
                    })
                    .is_null()
                    {
                        let obj: *mut FootClass =
                            (unsafe { TechnoClass::Detach_Object((self as *mut BuildingClass)) });
                        (unsafe { self.Detach_All(true) });
                        {
                            let __p = obj;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        {
                            let __p: *mut SmudgeClass =
                                Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*self.Class)) }) / (400));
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
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, 0);
                            assign_unsafe!(self.CountDown = _arg0)
                        });
                        (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                    } else {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, 8);
                            assign_unsafe!(self.CountDown = _arg0)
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
                            && (!((*self.House).IsHuman != 0)))
                            && (!(source).is_null()))
                            && (!((*source).House).is_null()))
                            && ((*(*source).House).IsHuman != 0)
                        {
                            let object_type: *const TechnoTypeClass = (unsafe {
                                TechnoClass::Techno_Type_Class((self as *mut BuildingClass))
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
                    break;
                }
                __v if __v == (ResultType_RESULT_HALF as i32) => {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_PUMP as i32))
                    {
                        let anim: *mut AnimClass = {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    (self as *mut BuildingClass),
                                )
                            });
                        }
                    }
                }
                __v if __v == (ResultType_RESULT_MAJOR as i32) => {
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        let anim: *mut AnimClass = std::ptr::null_mut();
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                            let __p: *mut AnimClass =
                                                Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                    (self as *mut BuildingClass),
                                )
                            });
                        }
                    }
                    break;
                }
                __v if __v == (ResultType_RESULT_NONE as i32) => {
                    break;
                }
                _ => {}
            });
            if (!(source).is_null()) && ((res as i32) != (ResultType_RESULT_NONE as i32)) {
                (unsafe {
                    let _techno: *mut TechnoClass = (self as *mut BuildingClass);
                    HouseClass::Attacked(&raw mut (*self.House), _techno)
                });
                self.WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
                if (((((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    != (StructType_STRUCT_SAM as i32))
                    && (!(unsafe {
                        HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), source)
                    })))
                    && (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)))
                    && ((!(unsafe { Target_Legal_114(self.TarCom) }))
                        || (!(unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::In_Range_13((self as *mut BuildingClass), _target)
                        })))
                {
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*source)) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        && ((!((*self.House).IsHuman != 0))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsSmartDefense
                                != 0))
                    {
                        (unsafe {
                            self.Assign_Target(
                                (unsafe { ObjectClass::As_Target(&raw const (*source)) }),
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
    unsafe fn As_Target(&self) -> u16 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_BUILDING,
                (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                        ((self as *const BuildingClass) as *const ::libc::c_void),
                    )
                }),
            )
        });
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).IsToRedraw = true;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if ((*newowner).IsHuman != 0) {
                let object_type: *const TechnoTypeClass =
                    (unsafe { TechnoClass::Techno_Type_Class((self as *mut BuildingClass)) });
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
            let tech: *mut TechnoClass =
                (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) });
            if !(tech).is_null() {
                (unsafe { TechnoClass::Captured(&raw mut (*tech), newowner) });
            }
            tech = (unsafe { RadioClass::Contact_With_Whom((self as *mut BuildingClass)) });
            if !(tech).is_null() {
                if ((unsafe {
                    TechnoClass::Transmit_Message_21(
                        (self as *mut BuildingClass),
                        RadioMessageType_RADIO_NEED_TO_MOVE,
                    )
                }) == (RadioMessageType_RADIO_ROGER as i32))
                    && ((unsafe {
                        Distance_141(
                            (unsafe { ObjectClass::Center_Coord(&raw const (*tech)) }),
                            (unsafe { self.Docking_Coord() }),
                        )
                    }) < (64))
                {
                    (unsafe { TechnoClass::Captured(&raw mut (*tech), newowner) });
                } else {
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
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
            (*self.House).IsRecalcNeeded = (true as u32);
            (*newowner).IsRecalcNeeded = (true as u32);
            let oldowner: *mut HouseClass = self.House;
            self.IsCaptured = (true as u32);
            (unsafe { TechnoClass::Captured((self as *mut BuildingClass), newowner) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*oldowner)) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            let bib: SmudgeType = (0 as libc::c_char);
            let cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            if (unsafe {
                BuildingTypeClass::Bib_And_Offset(&raw const (*self.Class), &mut bib, &mut cell)
            }) {
                let smudge: *mut SmudgeClass = {
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                    SmudgeClass::construct_1(__p, bib);
                    __p
                };
                if !(smudge).is_null() {
                    (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
                    {
                        let __p = smudge;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                {
                    let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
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
            self.IsRepairing = (false as u32);
            (unsafe { self.Grand_Opening(true) });
            (unsafe { HouseClass::Harvested(&raw mut (*self.House), booty) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                && ((*self.House).IsHuman != 0)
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
    unsafe fn Hidden(&mut self) {
        (unsafe { TechnoClass::Hidden((self as *mut BuildingClass)) });
    }
    unsafe fn Revealed(&mut self, house: *mut HouseClass) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Revealed((self as *mut BuildingClass), house) }) {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0) {
                (*self.House).JustBuilt = (*self.Class).Type;
            }
            (*self.House).IsRecalcNeeded = (true as u32);
            if ((!(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }))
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
    unsafe fn Repair(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    self.IsRepairing = (((self.IsRepairing as i32) == (false as i32)) as u32);
                    break 'switch;
                }
                __v if __v == 1 => {
                    if (self.IsRepairing != 0) {
                        return;
                    }
                    self.IsRepairing = (true as u32);
                    break 'switch;
                }
                __v if __v == 0 => {
                    if !(self.IsRepairing != 0) {
                        return;
                    }
                    self.IsRepairing = (false as u32);
                    break 'switch;
                }
                _ => {}
            }
        };
        let sound: VocType = VocType_VOC_NONE;
        if (self.IsRepairing != 0) {
            if ((self.Strength as i32) == ((*self.Class).MaxStrength as i32)) {
                sound = VocType_VOC_SCOLD;
            } else {
                sound = VocType_VOC_BUTTON;
                (unsafe {
                    TechnoClass::Clicked_As_Target(
                        (self as *mut BuildingClass),
                        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))).Class)
                            .House,
                    )
                });
                self.IsWrenchVisible = (true as u32);
            }
        } else {
            sound = VocType_VOC_BUTTON;
        }
        if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
            (unsafe { Sound_Effect_137((sound as i32), self.Coord) });
        }
    }
    unsafe fn Sell_Back(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(unsafe { BuildingTypeClass::Get_Buildup_Data(&raw const (*self.Class)) }).is_null() {
            let decon: bool = false;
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
                        (self as *mut BuildingClass),
                        MissionType_MISSION_DECONSTRUCTION,
                    )
                });
                if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            (self as *mut BuildingClass),
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                                .Class)
                                .House,
                        )
                    });
                }
            }
            if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                (unsafe { Sound_Effect_142((VocType_VOC_BUTTON as i32)) });
            }
        }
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
                            (self as *mut BuildingClass),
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
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            }))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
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
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (!((*(*(from as *const AircraftClass)).Class).IsFixedWing
                                        != 0))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch;
                            }
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
                                        as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                return (RadioMessageType_RADIO_NEGATIVE);
                            }
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if ((((unsafe { AbstractClass::What_Am_I(&raw const (*from)) })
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
                                                (self as *mut BuildingClass),
                                            )
                                        })))
                                {
                                    return (if ((unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    }) != (from))
                                    {
                                        RadioMessageType_RADIO_ROGER
                                    } else {
                                        RadioMessageType_RADIO_NEGATIVE
                                    });
                                }
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                self.IsReadyToCommence = (true as u32);
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*from),
                                        MissionType_MISSION_SLEEP,
                                    )
                                });
                                return (RadioMessageType_RADIO_ROGER);
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*from),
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
                                        (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        }) != (from))
                        {
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_ON_DEPOT,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_NEED_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                                {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                            }
                        }
                    }
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) }) {
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_HELLO,
                                from,
                            )
                        });
                    }
                    if ((unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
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
                                        (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_MOVE_HERE,
                                (*param),
                            )
                        }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_BACKUP_NOW,
                                        from,
                                    )
                                }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    RadioClass::Scatter_9(
                                        &raw mut (*from),
                                        (Default::default() as u32),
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
                        RadioClass::Is_Something_Attached((self as *mut BuildingClass))
                    }) || (unsafe {
                        RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                    })) || (self.IsInLimbo != 0))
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
                            (self as *mut BuildingClass),
                            MissionType_MISSION_REPAIR,
                        )
                    });
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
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
                            (self as *mut BuildingClass),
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
            RadioClass::Receive_Message((self as *mut BuildingClass), from, message, param)
        });
    }
    unsafe fn AI(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let stagechange: bool =
            (unsafe { TechnoClass::Graphic_Logic_23((self as *mut BuildingClass)) });
        let toloop: bool = false;
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
            && (stagechange)
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((!((*self.Class).IsTurretEquipped != 0))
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
                if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                    == ((((*ctrl).Start) + ((*ctrl).Count)) - (1)))
                    || (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                        .IsMCVDeploy
                        != 0)
                        && (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_CONST as i32)))
                        && ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            == ((42) - (19))))
                {
                    self.IsReadyToCommence = (true as u32);
                }
                if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                    >= (((*ctrl).Start) + ((*ctrl).Count)))
                {
                    toloop = true;
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            } else {
                if ((self.BState as i32) == (BStateType_BSTATE_NONE as i32))
                    || ((unsafe { TechnoClass::Fetch_Rate((self as *mut BuildingClass)) }) == (0))
                {
                    self.IsReadyToCommence = (true as u32);
                }
            }
        }
        if (unsafe { TechnoClass::Time_To_Redraw((self as *mut BuildingClass)) }) {
            (unsafe { TechnoClass::Clear_Redraw_Flag((self as *mut BuildingClass)) });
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
                        (self as *mut BuildingClass),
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
                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), (*ctrl).Rate) });
            }
            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), (*ctrl).Start) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.IsReadyToCommence != 0)
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { MissionClass::Commence((self as *mut BuildingClass)) }) {
                self.IsReadyToCommence = (false as u32);
            }
        }
        (unsafe { TechnoClass::AI((self as *mut BuildingClass)) });
        if (self.IsReadyToCommence != 0) {
            if (unsafe { MissionClass::Commence((self as *mut BuildingClass)) }) {
                self.IsReadyToCommence = (false as u32);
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
                            (self as *mut BuildingClass),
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
                    (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), (*ctrl).Rate) });
                }
                (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), (*ctrl).Start) });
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
                (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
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
                if !(self.IsCharged != 0) {
                    if (self.IsCharging != 0) {
                        if stagechange {
                            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                            if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                                >= (4))
                            {
                                self.IsCharged = (true as u32);
                                self.IsCharging = (false as u32);
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            }
                        }
                    } else {
                        self.IsCharged = (false as u32);
                        self.IsCharging = (true as u32);
                        (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                        (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 15) });
                        (unsafe { Sound_Effect_137((VocType_VOC_LASER_POWER as i32), self.Coord) });
                    }
                }
            } else {
                if (self.IsCharging != 0) || (self.IsCharged != 0) {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    self.IsCharging = (false as u32);
                    self.IsCharged = (false as u32);
                    (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                    (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                }
            }
        }
        if (self.IsRepairing != 0) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) % (15)) == (0)) {
                self.IsWrenchVisible = (((self.IsWrenchVisible as i32) == (false as i32)) as u32);
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                let cost: i32 =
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
                        self.IsRepairing = (false as u32);
                    }
                } else {
                    self.IsRepairing = (false as u32);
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
                            let __p = self.Factory;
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
                                <TCountDownTimerClass>::zero_init();
                            TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                            assign_unsafe!(self.PlacementDelay = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe { FactoryClass::Completed(&raw mut (*self.Factory)) });
                        {
                            let __p = self.Factory;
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
        if ((!((*self.House).IsHuman != 0))
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            let ratio: i32 = 64;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (6_u32)) {
                ratio = 128;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (10_u32)) {
                ratio = 192;
            }
            if ((*self.Class).IsRepairable != 0)
                && ((unsafe { TechnoClass::Health_Ratio((self as *mut BuildingClass)) })
                    <= (ratio as u32))
            {
                if ((unsafe {
                    HouseClass::Available_Money(&raw const (*(self.House).cast_const()))
                }) >= (1000))
                {
                    (unsafe { self.Repair(1) });
                } else {
                    if (((self.IsTickedOff != 0)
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
                            let __p = self.Factory;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        self.Factory = std::ptr::null_mut();
                    }
                } else {
                    if ((*self.House).IsStarted != 0)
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
                                let __p: *mut FactoryClass =
                                    Box::leak(Box::new(<FactoryClass>::zero_init()));
                                DefaultConstructibleUnsafe::default_constructor(__p);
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
                                        let __p = self.Factory;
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
        if (self.IsGoingToBlow != 0)
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.CountDown) }) != 0)
        {
            let object_type: *const TechnoTypeClass =
                (unsafe { TechnoClass::Techno_Type_Class((self as *mut BuildingClass)) });
            if !(object_type).is_null() {
                let saboteur: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                if (((!(saboteur).is_null()) && ((*saboteur).IsActive != 0))
                    && (!((*saboteur).House).is_null()))
                    && ((*(*saboteur).House).IsHuman != 0)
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
            let damage: i32 = 5000;
            (unsafe {
                let _source: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                self.Take_Damage(&mut damage, 0, WarheadType_WARHEAD_FIRE, _source)
            });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.IsInRecoilState != 0) {
            self.IsInRecoilState = (false as u32);
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((*self.Class).IsTurretEquipped != 0)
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
    unsafe fn Assign_Target(&mut self, target: u16) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            != (StructType_STRUCT_SAM as i32))
            && (!(unsafe { TechnoClass::In_Range_14((self as *mut BuildingClass), target, 0) }))
        {
            target = (0_u16);
        }
        (unsafe { TechnoClass::Assign_Target((self as *mut BuildingClass), target) });
    }
    unsafe fn Toggle_Primary(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (self.IsLeader != 0) {
            self.IsLeader = (false as u32);
        } else {
            {
                let index: i32 = 0;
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
                        let building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_36,
                                )),
                                index,
                            )
                        }));
                        if ((!((*building).IsInLimbo != 0))
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((unsafe { self.Owner() }) as i32)))
                            && (((*(*building).Class).ToBuild as i32)
                                == ((*self.Class).ToBuild as i32))
                        {
                            (*building).IsLeader = (false as u32);
                        }
                    }
                    index.postfix_inc();
                }
            }
            self.IsLeader = (true as u32);
            if !((*self.House).IsHuman as *mut HouseClass).is_null() {
                (unsafe { Speak_143(VoxType_VOX_PRIMARY_SELECTED, self.House) });
            }
        }
        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        return ((self.IsLeader) != 0);
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_WEAP as i32))
        {
            let coord: u32 = ((unsafe {
                Adjacent_Cell_121(
                    ((unsafe { self.Center_Coord() }) as i16),
                    FacingType_FACING_SW,
                )
            }) as u32);
            let cell: i16 = (unsafe { Coord_Cell_92(coord) });
            let cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            })) as *mut CellClass);
            let unit: *mut UnitClass = std::ptr::null_mut();
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_9_144)) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        }) as *mut UnitClass);
                        if !(unit).is_null() {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*unit),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            (unsafe { MissionClass::Commence(&raw mut (*unit)) });
                        }
                        (unsafe { TechnoClass::Open_Door((self as *mut BuildingClass), 2, 11) });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLEAR_BIB_9_145))
                                as libc::c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut CLEAR_BIB_9_145)) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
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
                                let f: FacingType = FacingType_FACING_FIRST;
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
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OPEN_9_146))
                                    as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut OPEN_9_146)) => {
                        if (unsafe { TechnoClass::Is_Door_Open((self as *mut BuildingClass)) }) {
                            unit = ((unsafe {
                                RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                            }) as *mut UnitClass);
                            if !(unit).is_null() {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*unit),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                                (unsafe {
                                    DriveClass::Force_Track(
                                        &raw mut (*unit),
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEAVE_9_147))
                                        as libc::c_char);
                            } else {
                                (unsafe {
                                    TechnoClass::Close_Door((self as *mut BuildingClass), 2, 11)
                                });
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148))
                                        as libc::c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LEAVE_9_147)) => {
                        if !(self.IsTethered != 0) {
                            (unsafe {
                                TechnoClass::Close_Door((self as *mut BuildingClass), 2, 11)
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148))
                                    as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut CLOSE_9_148)) => {
                        if (unsafe { TechnoClass::Is_Door_Closed((self as *mut BuildingClass)) }) {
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
            MissionClass::Assign_Mission((self as *mut BuildingClass), MissionType_MISSION_GUARD)
        });
        return (15);
    }
    unsafe fn Mission_Repair(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_5_149)) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_5_150))
                                as libc::c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_5_150)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_6_151)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        self.IsReadyToCommence = (false as u32);
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64((self as *mut BuildingClass), _other)
                            }) < (16))
                        {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                    as libc::c_char);
                            return ((15) / (4));
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152)) => {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if ((unsafe {
                                TechnoClass::Health_Ratio(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })
                                    .cast_const()),
                                )
                            }) < (256_u32))
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        (self as *mut BuildingClass),
                                        RadioMessageType_RADIO_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (self.IsOwnedByPlayer != 0) && (!(self.House).is_null()) {
                                    (unsafe { Speak_143(VoxType_VOX_REPAIRING, self.House) });
                                }
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_6_153))
                                        as libc::c_char);
                                (unsafe {
                                    BuildingClass::Begin_Mode(
                                        (self as *mut BuildingClass),
                                        BStateType_BSTATE_ACTIVE,
                                    )
                                });
                                self.IsReadyToCommence = (false as u32);
                            } else {
                                if !((*self.House).IsHuman != 0) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            (self as *mut BuildingClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_6_153)) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut BuildingClass)) })
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                    as libc::c_char);
                            return (1);
                        }
                        if (self.IsReadyToCommence != 0)
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.IsReadyToCommence = (false as u32);
                            let param: i32 = ((unsafe {
                                TechnoClass::Health_Ratio((self as *mut BuildingClass))
                            }) as i32);
                            if ((unsafe {
                                TechnoClass::Transmit_Message_22(
                                    (self as *mut BuildingClass),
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_6_152))
                                        as libc::c_char);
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_7_154)) =>
                    {
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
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
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })),
                                    MissionType_MISSION_SLEEP,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_7_155))
                                    as libc::c_char);
                            return (1);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_7_155)) =>
                    {
                        if (self.IsReadyToCommence != 0) {
                            if (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            })) || ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut BuildingClass),
                                            )
                                        })),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_RELOAD,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut BuildingClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut BuildingClass),
                                            )
                                        })),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            } else {
                                let time: i32 = (unsafe {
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
                                self.IsReadyToCommence = (false as u32);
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
    unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (SAMState_SAM_UNDERGROUND as i32) => {
                        self.IsReadyToCommence = (true as u32);
                        if (unsafe { Target_Legal_114(self.TarCom) }) {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
                            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                            self.Status = (SAMState_SAM_RISING as libc::c_char);
                            return (1);
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (SAMState_SAM_RISING as i32) => {
                        if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            == (15))
                        {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            self.PrimaryFacing = {
                                let mut __v: FacingClass = <FacingClass>::zero_init();
                                FacingClass::construct_1(&raw mut __v, DirType_DIR_N);
                                __v
                            };
                            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                                self.Status = (SAMState_SAM_LOWERING as libc::c_char);
                            } else {
                                self.Status = (SAMState_SAM_READY as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let facing: DirType =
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
                                    self.Status = (SAMState_SAM_FIRING as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY as libc::c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_READY2 as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let facing: DirType =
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
                                    self.Status = (SAMState_SAM_FIRING2 as libc::c_char);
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
                            self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as libc::c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY2 as libc::c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_LOCKING as libc::c_char);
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
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
                                (unsafe {
                                    TechnoClass::Set_Stage((self as *mut BuildingClass), 48)
                                });
                                self.Status = (SAMState_SAM_LOWERING as libc::c_char);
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
                        if ((unsafe { TechnoClass::Fetch_Stage((self as *mut BuildingClass)) })
                            >= (63))
                        {
                            (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                            (unsafe { TechnoClass::Set_Stage((self as *mut BuildingClass), 0) });
                            self.Status = (SAMState_SAM_UNDERGROUND as libc::c_char);
                            return (15);
                        } else {
                            if ((unsafe { TechnoClass::Fetch_Rate((self as *mut BuildingClass)) })
                                == (0))
                            {
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 2) });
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
            self.IsReadyToCommence = (true as u32);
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { MissionClass::Commence((self as *mut BuildingClass)) });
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
                        (unsafe { TechnoClass::Do_Uncloak((self as *mut BuildingClass)) });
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
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_4_158)) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_ACTIVE,
                        )
                    });
                    self.Status =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_DOCK_4_159))
                            as libc::c_char);
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_DOCK_4_159)) =>
                {
                    if (self.IsReadyToCommence != 0) {
                        self.IsReadyToCommence = (false as u32);
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MIDDLE_4_160))
                                as libc::c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_AUX1,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut MIDDLE_4_160)) => {
                    if (self.IsReadyToCommence != 0) {
                        self.IsReadyToCommence = (false as u32);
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
                            (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) });
                        if !(techno).is_null() {
                            let bail: i32 =
                                (unsafe { FootClass::Offload_Tiberium_Bail(&raw mut (*techno)) });
                            if (bail != 0) {
                                (unsafe { HouseClass::Harvested(&raw mut (*self.House), bail) });
                                if (unsafe { FootClass::Tiberium_Load(&raw mut (*techno)) }) {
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
                        self.Status = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut WAIT_FOR_UNDOCK_4_161,
                        )) as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut WAIT_FOR_UNDOCK_4_161)) =>
                {
                    if (self.IsReadyToCommence != 0) {
                        (unsafe {
                            let _base: *mut TechnoClass = (unsafe {
                                TechnoClass::Detach_Object((self as *mut BuildingClass))
                            });
                            self.Exit_Object(_base)
                        });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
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
    unsafe fn Mission_Guard(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            self.IsReadyToCommence = (true as u32);
            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                let threat: ThreatType = ThreatType_THREAT_NORMAL;
                (unsafe {
                    let _target: u16 = (unsafe { self.Greatest_Threat(threat) });
                    self.Assign_Target(_target)
                });
            }
            if (unsafe { Target_Legal_114(self.TarCom) }) {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut BuildingClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut INITIAL_ENTRY_1_163,
                        )) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_1_164))
                            as libc::c_char);
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut IDLE_1_164)) => {
                        if (((((((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_REPAIR as i32))
                            && (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut BuildingClass))
                            }))
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                    })
                                    .cast_const()),
                                )
                            }))
                            && (((*((unsafe {
                                RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                            }) as *mut TechnoClass))
                                .Mission as i32)
                                == (MissionType_MISSION_ENTER as i32)))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64((self as *mut BuildingClass), _other)
                            }) < (64)))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    (self as *mut BuildingClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut BuildingClass),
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
    unsafe fn Mission_Construction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_2_165)) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_CONSTRUCTION,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_BUILDING,
                        )
                    });
                    if (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut BuildingClass)) }) {
                        (unsafe {
                            Sound_Effect_137((VocType_VOC_CONSTRUCTION as i32), self.Coord)
                        });
                    }
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_2_166))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_2_166)) => {
                    if (self.IsReadyToCommence != 0) {
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_COMPLETE,
                            )
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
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
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = <FacingClass>::zero_init();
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
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { self.Repair(0) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_3_167)) => {
                    if (unsafe { self.Can_Demolish_Unit() })
                        && ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        let tech: *mut TechnoClass = (unsafe {
                            RadioClass::Contact_With_Whom((self as *mut BuildingClass))
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { TechnoClass::Sell_Back(&raw mut (*tech), 1) });
                        self.IsReadyToCommence = (true as u32);
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        return (1);
                    }
                    self.IsReadyToCommence = (false as u32);
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HOLDING_3_168))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut HOLDING_3_168)) => {
                    if !(self.IsTethered != 0) {
                        if ((!(unsafe { Target_Legal_114(self.ArchiveTarget) }))
                            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsMCVDeploy
                                != 0)))
                            || (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                != (StructType_STRUCT_CONST as i32))
                        {
                            let divisor: i32 = 200;
                            if (self.IsCaptured != 0) {
                                divisor *= 2;
                            }
                            let count: i32 = (((unsafe {
                                BuildingTypeClass::Raw_Cost(&raw const (*self.Class))
                            }) + ((divisor) - (1)))
                                / (divisor));
                            let engine: bool = false;
                            count = (unsafe { Bound_129(count, 1, 5) });
                            'loop_: while (count != 0) {
                                let typ: InfantryType = (unsafe { self.Crew_Type() });
                                'loop_: while ((typ as i32) == (InfantryType_INFANTRY_E7 as i32))
                                    && (engine)
                                {
                                    typ = (unsafe { self.Crew_Type() });
                                }
                                if ((typ as i32) == (InfantryType_INFANTRY_E7 as i32)) {
                                    engine = true;
                                }
                                let infantry: *mut InfantryClass = {
                                    let __p: *mut InfantryClass =
                                        Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                                    let coord: u32 = (unsafe {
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
                                            &raw mut (*infantry),
                                            coord,
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        if ((*(*infantry).Class).IsNominal != 0) {
                                            (*infantry).IsTechnician = (true as u32);
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_dec();
                                        (unsafe {
                                            FootClass::Scatter_3(&raw mut (*infantry), 0_u32, true)
                                        });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_inc();
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*infantry),
                                                MissionType_MISSION_GUARD_AREA,
                                            )
                                        });
                                    } else {
                                        {
                                            let __p = infantry;
                                            if !__p.is_null() {
                                                DestructibleUnsafe::destroy(__p);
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
                            TechnoClass::Attached_Object((self as *mut BuildingClass))
                        })
                        .is_null()
                        {
                            let obj: *mut FootClass = (unsafe {
                                TechnoClass::Detach_Object((self as *mut BuildingClass))
                            });
                            (unsafe { self.Detach_All(true) });
                            {
                                let __p = obj;
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                (self as *mut BuildingClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_3_169))
                                as libc::c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_CONSTRUCTION,
                            )
                        });
                        self.IsReadyToCommence = (false as u32);
                        self.IsSurvivorless = (true as u32);
                        break 'switch;
                    }
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            (self as *mut BuildingClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut DURING_3_169)) => {
                    if (self.IsReadyToCommence != 0) {
                        if (((unsafe { Target_Legal_114(self.ArchiveTarget) })
                            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65))
                                .IsMCVDeploy
                                != 0))
                            && (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_CONST as i32)))
                            && ((*self.House).IsHuman != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_inc();
                            let unit: *mut UnitClass = {
                                let __p: *mut UnitClass =
                                    Box::leak(Box::new(<UnitClass>::zero_init()));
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
                                let ratio: i32 = ((unsafe {
                                    TechnoClass::Health_Ratio((self as *mut BuildingClass))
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
                                    AbstractClass::Delete_This((self as *mut BuildingClass))
                                });
                                if (unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*unit), place, DirType_DIR_SW)
                                }) {
                                    (*unit).Strength = ((unsafe {
                                        Fixed_To_Cardinal_110(
                                            ((*(unsafe {
                                                TechnoClass::Class_Of(&raw const (*unit))
                                            }))
                                            .MaxStrength
                                                as i32),
                                            ratio,
                                        )
                                    })
                                        as i16);
                                    if (unsafe { Target_Legal_114(arch) }) {
                                        (unsafe {
                                            TechnoClass::Assign_Destination(&raw mut (*unit), arch)
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*unit),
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
                                    AbstractClass::Delete_This((self as *mut BuildingClass))
                                });
                            }
                        } else {
                            self.WhoLastHurtMe = HousesType_HOUSE_NONE;
                            (unsafe {
                                TechnoClass::Record_The_Kill(
                                    (self as *mut BuildingClass),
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
                            (unsafe { AbstractClass::Delete_This((self as *mut BuildingClass)) });
                        }
                        (*self.House).IsRecalcNeeded = (true as u32);
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (1);
    }
    unsafe fn Mission_Missile(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_TEMPLE as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_8_171)) =>
                    {
                        self.IsReadyToCommence = (false as u32);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DOOR_OPENING_8_172))
                                as libc::c_char);
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DOOR_OPENING_8_172)) =>
                    {
                        if (self.IsReadyToCommence != 0) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_UP_8_173))
                                    as libc::c_char);
                            return (14);
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_UP_8_173)) =>
                    {
                        {
                            let bullet: *mut BulletClass = {
                                let __p: *mut BulletClass =
                                    Box::leak(Box::new(<BulletClass>::zero_init()));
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
                                        &raw mut (*bullet),
                                        launch,
                                        DirType_DIR_N,
                                    )
                                }) {
                                    {
                                        let __p = bullet;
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
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LAUNCH_DOWN_8_174,
                                )) as libc::c_char);
                                return ((8) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAUNCH_DOWN_8_174)) =>
                    {
                        {
                            let bullet: *mut BulletClass = {
                                let __p: *mut BulletClass =
                                    Box::leak(Box::new(<BulletClass>::zero_init()));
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
                                (*bullet).Payback = (self as *mut BuildingClass);
                                (*bullet).Strength = 1_i16;
                                if !(unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*bullet), start, DirType_DIR_S)
                                }) {
                                    {
                                        let __p = bullet;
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
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DONE_LAUNCH_8_175,
                                )) as libc::c_char);
                                return ((7) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DONE_LAUNCH_8_175)) =>
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut BuildingClass),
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
    unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mission: MissionType = MissionType_MISSION_GUARD;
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
        (unsafe { MissionClass::Assign_Mission((self as *mut BuildingClass), mission) });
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
                    ((*(*self.House).Class).IniName).into(),
                    ((*self.Class).IniName.as_ptr()).into(),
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
                ((16) + (if (self.IsRepairing != 0) { 2 } else { 0 })),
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
        (unsafe { TechnoClass::Debug_Dump((self as *const BuildingClass).cast_const(), mono) });
    }
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let bullet: *mut BulletClass = std::ptr::null_mut();
        let weapon: *const WeaponTypeClass = (if ((which) == (0)) {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
        } else {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Secondary) as usize] as *mut WeaponTypeClass)
        })
        .cast_const();
        bullet = (unsafe { TechnoClass::Fire_At((self as *mut BuildingClass), target, which) });
        if !(bullet).is_null() {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
            {
                let anim: *mut AnimClass = {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        AnimClass::Attach_To_5(&raw mut (*anim), (self as *mut BuildingClass))
                    });
                }
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
            } else {
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
                let anim: *mut AnimClass = std::ptr::null_mut();
                if (((*weapon).Fires as i32) == (BulletType_BULLET_BULLET as i32)) {
                    anim = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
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
                                self.IsCharging = (false as u32);
                                self.IsCharged = (false as u32);
                                (unsafe {
                                    TechnoClass::Set_Stage((self as *mut BuildingClass), 0)
                                });
                                (unsafe { TechnoClass::Set_Rate((self as *mut BuildingClass), 0) });
                                break 'switch;
                            }
                            _ => {
                                anim = {
                                    let __p: *mut AnimClass =
                                        Box::leak(Box::new(<AnimClass>::zero_init()));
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
                        AnimClass::Attach_To_5(&raw mut (*anim), (self as *mut BuildingClass))
                    });
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        return (bullet);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRIMARY_22);
    std::cell::LazyCell::force(&*&raw const ARCHIVE_23);
    std::cell::LazyCell::force(&*&raw const SELL_24);
    std::cell::LazyCell::force(&*&raw const CenterOffset_108);
    std::cell::LazyCell::force(&*&raw const VTable_109);
}
