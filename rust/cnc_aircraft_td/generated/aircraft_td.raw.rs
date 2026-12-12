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
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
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
pub unsafe fn operator_bitnot_4(mut a: ShapeFlags_Type) -> ShapeFlags_Type {
    return ((!(a as i32)) as ShapeFlags_Type);
}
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
pub unsafe fn operator_add_5(mut a: DirType, mut b: FacingType) -> DirType {
    return (((a as i32) + (b as i32)) as DirType);
}
pub unsafe fn operator_add_6(mut a: DirType, mut b: DirType) -> DirType {
    return (unsafe {
        let _a: DirType = a;
        operator_add_6(_a, b)
    });
}
pub unsafe fn operator_add_7(mut a: FacingType, mut b: DirType) -> DirType {
    return (((a as i32) + (b as i32)) as DirType);
}
pub unsafe fn operator_add_8(mut a: FacingType, mut b: i32) -> FacingType {
    return (((a as i32) + (b)) as FacingType);
}
pub unsafe fn operator_add_9(mut a: FacingType, mut b: FacingType) -> FacingType {
    return (((a as i32) + (b as i32)) as FacingType);
}
pub unsafe fn operator_sub_10(mut a: FacingType, mut b: i32) -> FacingType {
    return (((a as i32) - (b)) as FacingType);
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
pub unsafe fn operator_post_inc_11(value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_13(value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_14(value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_16(value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_17(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_18(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_19(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_20(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_21(value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_22(value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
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
pub unsafe fn operator_bitor_23(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_24(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) & (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_25(mut a: ThreatType) -> ThreatType {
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
pub struct FireDataStruct {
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
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)) - ((*this).Started)));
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
pub static mut ANIMATION_STAGES_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 102 });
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
    pub unsafe fn operator_assign_4(this: *mut Self, mut dir: DirType) -> *mut FacingClass {
        (*this).CurrentFacing = {
            (*this).DesiredFacing = dir;
            (*this).DesiredFacing
        };
        return &mut (*this);
    }
    pub unsafe fn operator_assign_5(this: *mut Self, mut dir: i32) -> *mut FacingClass {
        (*this).CurrentFacing = {
            (*this).DesiredFacing = ((dir) as DirType);
            (*this).DesiredFacing
        };
        return &mut (*this);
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
    pub unsafe fn Difference_13(this: *const Self) -> i32 {
        return (((((*((&(*this).DesiredFacing as *const DirType) as *mut u8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut u8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Difference_14(this: *const Self, mut facing: DirType) -> i32 {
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
pub unsafe fn operator_add_28(mut a: DirType, mut b: FacingClass) -> DirType {
    return (((a as i32) + ((unsafe { FacingClass::Current(&raw const b) }) as i32)) as DirType);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StageClass {
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
}
impl StageClass {
    pub unsafe fn Graphic_Logic() {}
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
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (false);
    }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FlyClass {
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
}
impl DefaultConstructibleUnsafe for FlyClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(((0) as MPHType));
    }
}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = <FlyClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(HousesType, construct_1, value)]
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
impl FootClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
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
pub static mut BACKUP_INTO_REFINERY_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 64 });
pub static mut OUT_OF_REFINERY_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 65 });
pub static mut OUT_OF_WEAPON_FACTORY_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 66 });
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TarComClass {}
impl TarComClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {}
}
impl DefaultConstructibleUnsafe for TarComClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TarComClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TarComClass = <TarComClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
pub struct UnitClass {
    pub Flagged: HousesType,
    #[destroy]
    pub HarvestTimer: TCountDownTimerClass,
    pub SaveLoadPadding: [u8; 28],
}
impl UnitClass {}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Flagged).write(HousesType_HOUSE_NONE);
        TCountDownTimerClass::construct(&raw mut (*this).HarvestTimer, 0);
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
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe)]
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
    #[destroy]
    pub CountDown: TCountDownTimerClass,
    pub BState: BStateType,
    pub QueueBState: BStateType,
    pub WhoLastHurtMe: HousesType,
    pub WhomToRepay: u16,
    pub LastStrength: i32,
    #[destroy]
    pub PlacementDelay: TCountDownTimerClass,
    pub SaveLoadPadding: [u8; 32],
}
impl BuildingClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (true);
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsReadyToCommence).write(0_u32);
        (&raw mut (*this).IsRepairing).write(0_u32);
        (&raw mut (*this).IsWrenchVisible).write(0_u32);
        (&raw mut (*this).IsGoingToBlow).write(0_u32);
        (&raw mut (*this).IsSurvivorless).write(0_u32);
        (&raw mut (*this).IsCharging).write(0_u32);
        (&raw mut (*this).IsCharged).write(0_u32);
        (&raw mut (*this).IsCaptured).write(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).CountDown, 0);
        (&raw mut (*this).BState).write(((0) as BStateType));
        (&raw mut (*this).QueueBState).write(((0) as BStateType));
        (&raw mut (*this).WhoLastHurtMe).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).PlacementDelay, 0);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_BUILDING;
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
pub struct CargoClass {}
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
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub IsFlammable: u32,
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFlammable).write(0_u32);
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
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
pub struct TerrainClass {
    pub Class: *const TerrainTypeClass,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WarheadTypeClass {
    pub IsWallDestroyer: u32,
    pub IsWoodDestroyer: u32,
}
impl DefaultConstructibleUnsafe for WarheadTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsWallDestroyer).write(0_u32);
        (&raw mut (*this).IsWoodDestroyer).write(0_u32);
    }
}
impl Default for WarheadTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadTypeClass = <WarheadTypeClass>::zero_init();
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
pub static mut ACTION_WINLOSE_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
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
pub static mut STEP_COUNT_36: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 28 });
pub static mut FULL_LOAD_CREDITS_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 700 });
pub static mut TIBERIUM_STEP_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 25 });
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
impl AircraftTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return std::ptr::null();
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
    pub Warhead: WarheadType,
    pub IsAntiAircraft: u32,
    pub IsDropping: u32,
    pub MaxSpeed: MPHType,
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
    pub IsCrate: u32,
    pub IsWooden: u32,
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_AircraftClass_ptr_ {
    Items: [*mut AircraftClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut AircraftClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const ::libc::c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut AircraftClass)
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut *mut AircraftClass {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut ::libc::c_void =
            libcc2rs::malloc_unsafe(::std::mem::size_of::<AircraftClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut AircraftClass);
        (*this).ActiveCount.postfix_inc();
        return (mem as *mut *mut AircraftClass);
    }
    pub unsafe fn Free(this: *mut Self, mut object: *mut AircraftClass) {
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
pub struct anon_43 {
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
pub union anon_42 {
    pub Occupy: anon_43,
    pub Composite: u8,
}
impl Default for anon_42 {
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
    pub Flag: anon_42,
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
        (&raw mut (*this).Flag).write(<anon_42>::default());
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
pub struct DisplayClass {}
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
pub struct MapClass_LayerRecorder {}
impl MapClass_LayerRecorder {
    pub unsafe fn Sort(this: *mut Self) {}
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
    pub FadingShade: *mut u8,
    pub Layer: [MapClass_LayerRecorder; 3],
    pub UnitShadow: i32,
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
        (&raw mut (*this).FadingShade).write(std::ptr::null_mut());
        (&raw mut (*this).Layer).write([<MapClass_LayerRecorder>::default(); 3]);
        (&raw mut (*this).UnitShadow).write(0_i32);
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
        (&raw mut (*this).IQGuardArea).write(0_i32);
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
    pub UnitTotals: *mut UnitTrackerClass,
    pub AircraftTotals: *mut UnitTrackerClass,
    pub UScan: u32,
    pub ActiveUScan: u32,
    pub AScan: u32,
    pub ActiveAScan: u32,
    pub Difficulty: DiffType,
    pub AirspeedBias: f32,
    pub Edge: SourceType,
    pub IsCivEvacuated: u32,
    pub IQ: i32,
    pub FlagHome: i16,
    pub IsBaseBuilding: u32,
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
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).AircraftTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UScan).write(0_u32);
        (&raw mut (*this).ActiveUScan).write(0_u32);
        (&raw mut (*this).AScan).write(0_u32);
        (&raw mut (*this).ActiveAScan).write(0_u32);
        (&raw mut (*this).Difficulty).write(0_u8);
        (&raw mut (*this).AirspeedBias).write(0_f32);
        (&raw mut (*this).Edge).write(SourceType_SOURCE_NONE);
        (&raw mut (*this).IsCivEvacuated).write(0_u32);
        (&raw mut (*this).IQ).write(0_i32);
        (&raw mut (*this).FlagHome).write(0_i16);
        (&raw mut (*this).IsBaseBuilding).write(0_u32);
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
pub static mut PRIMARY_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ARCHIVE_46: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut SELL_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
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
pub type WaypointEnum = u8;
pub const WaypointEnum_WAYPT_HOME: WaypointEnum = 26;
pub const WaypointEnum_WAYPT_REINF: WaypointEnum = 27;
pub const WaypointEnum_WAYPT_COUNT: WaypointEnum = 28;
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
    pub IsDefenderAdvantage: u32,
    pub ModernBalance: u32,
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
        (&raw mut (*this).IsDefenderAdvantage).write(0_u32);
        (&raw mut (*this).ModernBalance).write(0_u32);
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
pub struct GroundTypeRecorder_GroundEntry {
    pub Cost: [i32; 16],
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
pub unsafe fn Coord_X_114(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_115(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_116(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_117(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_118(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_119(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_120(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_116(cell) });
        let _y: i32 = (unsafe { Cell_Y_117(cell) });
        XY_Coord_119(_x, _y)
    });
}
pub unsafe fn Coord_Cell_121(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_122(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_114(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_115(coord) }) + (y));
        XY_Coord_119(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_123(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn XYP_COORD_131(mut x: i32, mut y: i32) -> u32 {
    return ((((x) as u32) << (16)) | (((y) as u32) & (65535_u32)));
}
pub unsafe fn Is_Target_Building_134(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_BUILDING as i32));
}
pub unsafe fn Coord_Sub_135(mut coord1: u32, mut coord2: u32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_114(coord1) }) - (unsafe { Coord_X_114(coord2) }));
        let _y: i32 = ((unsafe { Coord_Y_115(coord1) }) - (unsafe { Coord_Y_115(coord2) }));
        XY_Coord_119(_x, _y)
    });
}
pub unsafe fn XYPixel_Coord_136(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        XY_Coord_119(
            ((((x as i32) * (256 as i32)) / (24 as i32)) as i32),
            ((((y as i32) * (256 as i32)) / (24 as i32)) as i32),
        )
    });
}
pub unsafe fn Random_Pick_137(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Random_Pick_138(mut low: FacingType, mut high: FacingType) -> FacingType {
    return (low);
}
pub unsafe fn Random_Pick_139(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_108))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_109))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_110))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107))
            [(house as i32) as usize]);
    }
}
impl InfantryClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_113))
            [(type_ as i32) as usize]);
    }
}
pub type anon_140 = u32;
pub const anon_140_FLIGHT_LEVEL: anon_140 = 24;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(AircraftType, to_AircraftType)]
pub struct AircraftClass {
    pub Class: *const AircraftTypeClass,
    pub SecondaryFacing: FacingClass,
    IsLanding: u32,
    IsTakingOff: u32,
    IsHoming: u32,
    IsHovering: u32,
    Jitter: u8,
    pub Altitude: i32,
    SightTimer: TCountDownTimerClass,
    AttacksRemaining: libc::c_char,
    ReinforcementStart: i32,
    SaveLoadPadding: [u8; 28],
}
impl AircraftClass {
    pub unsafe fn to_AircraftType(this: *const Self) -> AircraftType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn construct_1(this: *mut Self, mut classid: AircraftType, mut house: HousesType) {
        (&raw mut (*this).Class).write((unsafe { AircraftTypeClass::As_Reference(classid) }));
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SecondaryFacing);
        (&raw mut (*this).IsLanding).write(0_u32);
        (&raw mut (*this).IsTakingOff).write(0_u32);
        (&raw mut (*this).IsHoming).write(0_u32);
        (&raw mut (*this).IsHovering).write(0_u32);
        (&raw mut (*this).Jitter).write(0_u8);
        (&raw mut (*this).Altitude).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).SightTimer, 0);
        (&raw mut (*this).AttacksRemaining).write((0 as libc::c_char));
        (&raw mut (*this).ReinforcementStart).write(0_i32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
        if ((*(*this).Class).IsTwoShooter != 0) {
            (*this).IsSecondShot = (false as u32);
        } else {
            (*this).IsSecondShot = (true as u32);
        }
        (*this).Ammo = (*(*this).Class).MaxAmmo;
        (*this).AttacksRemaining = (3 as libc::c_char);
        (*this).Altitude = (anon_140_FLIGHT_LEVEL as i32);
        (*this).IsLanding = (false as u32);
        (*this).IsTakingOff = (false as u32);
        (*this).IsHovering = (false as u32);
        (*this).IsHoming = (false as u32);
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        (*this).NavCom = (0_u16);
        (*this).SecondaryFacing = (*this).PrimaryFacing;
        (*this).Jitter = 0_u8;
        (*this).ReinforcementStart = -1_i32;
        if ((classid as i32) != (AircraftType_AIRCRAFT_CARGO as i32))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_64)) as i32)
                == (GameEnum_GAME_INTERNET as i32))
        {
            (unsafe {
                UnitTrackerClass::Increment_Unit_Total_4(
                    &raw mut (*(*(*this).House).AircraftTotals),
                    (classid as i32),
                )
            });
        }
        (unsafe {
            let _techno: *mut TechnoClass = this;
            HouseClass::Tracking_Add(&raw mut (*(*this).House), _techno)
        });
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"AIRCRAFT".as_ptr()).cast_mut();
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
        (&raw mut (*this).Altitude).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).SightTimer, 0);
        (&raw mut (*this).AttacksRemaining).write((0 as libc::c_char));
        (&raw mut (*this).ReinforcementStart).write(0_i32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
    }
}
static mut VALIDATE_AZ_142: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut PICK_ATTACK_LOCATION_143: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
static mut TAKE_OFF_144: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut FLY_TO_POSITION_145: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3 });
static mut FIRE_AT_TARGET_146: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
static mut FIRE_AT_TARGET2_147: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 5 });
static mut RETURN_TO_BASE_148: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
static mut PICK_AIRSTRIP_155: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut FLY_TO_AIRSTRIP_156: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
static mut BUG_OUT_157: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut SEARCH_FOR_LZ_162: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut FLY_TO_LZ_163: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut LAND_ON_LZ_164: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut UNLOAD_PASSENGERS_165: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3 });
static mut TAKE_OFF_166: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
static mut LOOK_FOR_TARGET_168: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut FLY_TO_TARGET_169: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut DROP_BOMBS_170: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut TAKE_OFF_171: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut FACE_MAP_EDGE_172: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut KEEP_FLYING_173: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut FLY_TO_AIRSTRIP_174: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut BUG_OUT_175: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut VALIDATE_LZ_177: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut TAKE_OFF_178: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut FLY_TO_LZ_179: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut LAND_180: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
static mut INITIAL_181: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut TAKEOFF_182: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
static mut ALTITUDE_183: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
static mut TRAVEL_184: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
static mut LANDING_185: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
static mut _toface_189: std::cell::LazyCell<[FacingType; 8]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut _list_191: std::cell::LazyCell<[i16; 16]> = std::cell::LazyCell::new(|| unsafe {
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
        32767_i16,
    ]
});
static mut _jitter_193: std::cell::LazyCell<[i32; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, -1_i32, -1_i32, -1_i32, 0,
    ]
});
static mut _response_199: std::cell::LazyCell<[VocType; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        VocType_VOC_VEHIC,
        VocType_VOC_UNIT,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_AWAIT,
    ]
});
static mut _response_202: std::cell::LazyCell<[VocType; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        VocType_VOC_MOVEOUT,
        VocType_VOC_MOVEOUT,
        VocType_VOC_MOVEOUT,
        VocType_VOC_ACKNOWL,
        VocType_VOC_AFFIRM,
        VocType_VOC_AFFIRM,
    ]
});
static mut _response_203: std::cell::LazyCell<[VocType; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        VocType_VOC_AFFIRM,
        VocType_VOC_ACKNOWL,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
    ]
});
static mut VTable_141: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl AircraftClass {
    pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = (unsafe {
            DynamicVectorClass_AircraftClass_ptr_::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                (this as *const ::libc::c_void),
            )
        });
        if ((num) < (0)) || ((num) >= (100)) {
            (unsafe { Validate_Error_205(c"AIRCRAFT".as_ptr()) });
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl AircraftClass {
    unsafe fn As_Target(&self) -> u16 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_AIRCRAFT,
                (unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                        ((self as *const AircraftClass) as *const ::libc::c_void),
                    )
                }),
            )
        });
    }
}
impl AircraftClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = ((unsafe {
            DynamicVectorClass_AircraftClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
            )
        }) as *mut ::libc::c_void);
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AircraftClass))) });
        }
        return (ptr);
    }
}
impl AircraftClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AircraftClass)).IsActive = (false as u32);
        }
        (unsafe {
            DynamicVectorClass_AircraftClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                (ptr as *mut AircraftClass),
            )
        });
    }
}
impl AircraftClass {}
impl AircraftClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (unsafe { ObjectClass::Unlimbo_9((self as *mut AircraftClass), coord, dir) }) {
            (*self.House).AScan =
                (((*self.House).AScan as i64) | ((1_i64) << ((*self.Class).Type as i32))) as u32;
            (*self.House).ActiveAScan = (((*self.House).ActiveAScan as i64)
                | ((1_i64) << ((*self.Class).Type as i32)))
                as u32;
            (unsafe { FacingClass::operator_assign_4(&raw mut self.SecondaryFacing, dir) });
            (unsafe { TechnoClass::Set_Rate((self as *mut AircraftClass), 1) });
            (unsafe { TechnoClass::Set_Stage((self as *mut AircraftClass), 0) });
            if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
                (unsafe { self.Set_Speed(255) });
            } else {
                (unsafe { self.Set_Speed(0) });
            }
            return (true);
        }
        return (false);
    }
}
impl AircraftClass {
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let shapenum: i32 = 0;
        let facing: i32 = (unsafe {
            Facing_To_32_192((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }))
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_89)).ModernBalance != 0) {
            if ((((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
                && (!(unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        (unsafe { Coord_Cell_121(self.Coord) }),
                    )
                })))
                && ((self.ReinforcementStart)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)))
            {
                return;
            }
        }
        shapefile = (unsafe { AircraftTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(!(shapefile).is_null()) {
            return;
        }
        shapenum =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_33))[(facing) as usize];
        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass))) })
            as i32)
            == (AircraftType_AIRCRAFT_ORCA as i32))
            && (((unsafe { FlyClass::Get_Speed((self as *mut AircraftClass)) }) as i32)
                >= (MPHType_MPH_MEDIUM_FAST as i32))
        {
            shapenum += 32;
        }
        if !(unsafe { TechnoClass::Is_Door_Closed((self as *mut AircraftClass)) }) {
            shapenum = ((32) + (unsafe { TechnoClass::Door_Stage((self as *mut AircraftClass)) }));
        }
        let jitter: i32 = 0;
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32))
            && (!((*self.Class).IsFixedWing != 0))
        {
            self.Jitter.postfix_inc();
            jitter = (*std::cell::LazyCell::force_mut(&mut *&raw mut _jitter_193))
                [((self.Jitter as i32) % (16)) as usize];
        }
        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
            (unsafe {
                let _y: i32 = (((y) - (self.Altitude)) + (jitter));
                TechnoClass::Techno_Draw_Object(
                    (self as *mut AircraftClass),
                    shapefile,
                    shapenum,
                    x,
                    _y,
                    window,
                )
            });
            if (((unsafe { TechnoClass::Visual_Character((self as *mut AircraftClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_194(
                        (self as *mut AircraftClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((unsafe {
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
                        }) as i32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).FadingShade
                            as *const ::libc::c_void),
                        std::ptr::null(),
                    )
                });
            }
        } else {
            if (((unsafe { TechnoClass::Visual_Character((self as *mut AircraftClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_194(
                        (self as *mut AircraftClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((unsafe {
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
                        }) as i32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).FadingShade
                            as *const ::libc::c_void),
                        std::ptr::null(),
                    )
                });
            }
            (unsafe {
                let _y: i32 = (((y) - (self.Altitude)) + (jitter));
                TechnoClass::Techno_Draw_Object(
                    (self as *mut AircraftClass),
                    shapefile,
                    shapenum,
                    x,
                    _y,
                    window,
                )
            });
        }
        if ((*self.Class).IsRotorEquipped != 0) {
            let flags: ShapeFlags_Type = (unsafe {
                operator_bitor_2(ShapeFlags_Type_SHAPE_CENTER, ShapeFlags_Type_SHAPE_WIN_REL)
            });
            if ((self.Altitude) == (0)) {
                shapenum = (((unsafe { TechnoClass::Fetch_Stage((self as *mut AircraftClass)) })
                    % (8))
                    + (4));
                flags = (unsafe {
                    let _a: ShapeFlags_Type = flags;
                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_GHOST)
                });
            } else {
                shapenum =
                    ((unsafe { TechnoClass::Fetch_Stage((self as *mut AircraftClass)) }) % (4));
                flags = (unsafe {
                    let _a: ShapeFlags_Type = (unsafe {
                        let _a: ShapeFlags_Type = flags;
                        operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                    });
                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_PREDATOR)
                });
            }
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_TRANSPORT as i32))
            {
                let _stretch: [i32; 8] = [8, 9, 10, 9, 8, 9, 10, 9];
                let xx: i16 = (x as i16);
                let yy: i16 = (((y) - (self.Altitude)) as i16);
                let face: FacingType = (unsafe {
                    Dir_Facing_195(
                        (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }),
                    )
                });
                (unsafe {
                    Move_Point_196(
                        &mut xx,
                        &mut yy,
                        (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }),
                        (_stretch[(face) as usize] as u16),
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_41));
                    CC_Draw_Shape_197(
                        _object,
                        c"RROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        (xx as i32),
                        ((yy as i32) - (2)),
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
                (unsafe {
                    Move_Point_196(
                        &mut xx,
                        &mut yy,
                        (unsafe {
                            let _a: DirType =
                                (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
                            operator_add_6(_a, DirType_DIR_S)
                        }),
                        (((_stretch[(face) as usize]) * (2)) as u16),
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut LRotorData_40));
                    CC_Draw_Shape_197(
                        _object,
                        c"LROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        (xx as i32),
                        ((yy as i32) - (2)),
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
            } else {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_41));
                    let _y: i32 = (((y) - (self.Altitude)) - (2));
                    CC_Draw_Shape_197(
                        _object,
                        c"RROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        x,
                        _y,
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
            }
        }
        (unsafe {
            let _y: i32 = ((y) - (self.Altitude));
            TechnoClass::Draw_It((self as *mut AircraftClass), x, _y, window)
        });
    }
}
impl AircraftClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut air: *mut AircraftClass = std::ptr::null_mut();
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut inhouse: HousesType = (0 as libc::c_char);
        let mut classid: AircraftType = (0 as libc::c_char);
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_206(
                (unsafe { AircraftClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_130)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_206(
                    (unsafe { AircraftClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            inhouse = (unsafe {
                HouseTypeClass::From_Name(
                    (unsafe { strtok_207(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((inhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                classid = (unsafe {
                    AircraftTypeClass::From_Name(
                        (unsafe { strtok_207(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                if ((classid as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                    if !((unsafe { HouseClass::As_Pointer(inhouse) }).is_null()) {
                        air = {
                            let __p: *mut AircraftClass =
                                Box::leak(Box::new(<AircraftClass>::zero_init()));
                            AircraftClass::construct_2(__p, classid, inhouse);
                            __p
                        };
                        if !(air).is_null() {
                            let mut coord: u32 = 0_u32;
                            let mut strength: i32 = 0_i32;
                            let mut dir: DirType = 0_u8;
                            strength = (unsafe {
                                atoi_208(
                                    (unsafe { strtok_207(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            });
                            coord = (unsafe {
                                Cell_Coord_120(
                                    ((unsafe {
                                        atoi_208(
                                            (unsafe {
                                                strtok_207(std::ptr::null_mut(), c",".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    }) as i16),
                                )
                            });
                            dir = ((unsafe {
                                atoi_208(
                                    (unsafe { strtok_207(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }) as DirType);
                            if !(unsafe {
                                MapClass::In_Radar_9(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_49,
                                    )),
                                    (unsafe { Coord_Cell_121(coord) }),
                                )
                            }) {
                                {
                                    let __p = air;
                                    if !__p.is_null() {
                                        DestructibleUnsafe::destroy(__p);
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            } else {
                                (*air).Strength = ((unsafe {
                                    Fixed_To_Cardinal_159(
                                        ((*(*air).Class).MaxStrength as i32),
                                        strength,
                                    )
                                }) as i16);
                                if (unsafe { (*air).Unlimbo(coord, dir) }) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*air),
                                            (unsafe {
                                                MissionClass::Mission_From_Name(
                                                    (unsafe {
                                                        strtok_207(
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
                                        let __p = air;
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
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
impl AircraftClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((libc::strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_130)) as usize)
                    .wrapping_sub(libc::strlen((buffer).cast_const()))) as i32);
            let _profile: *mut libc::c_char = buffer;
            WWGetPrivateProfileString_206(
                (unsafe { AircraftClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_209(
                    (unsafe { AircraftClass::INI_Name() }).cast_const(),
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
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                )
            }))
        {
            'for_body: {
                let mut unit: *mut AircraftClass = std::ptr::null_mut();
                unit = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                        index,
                    )
                }));
                if !((*unit).IsInLimbo != 0) {
                    (unsafe {
                        sprintf_210(
                            uname.as_mut_ptr(),
                            c"%03d".as_ptr(),
                            Box::new([(index).into()]),
                        )
                    });
                    (unsafe {
                        sprintf_210(
                            buf.as_mut_ptr(),
                            c"%s,%s,%d,%u,%d,%s".as_ptr(),
                            Box::new(
                                [
                                    ((*(*(*unit).House).Class).IniName).into(),
                                    ((*(*unit).Class).IniName.as_ptr()).into(),
                                    (unsafe { TechnoClass::Health_Ratio(&raw const (*unit)) })
                                        .into(),
                                    ((unsafe { Coord_Cell_121((*unit).Coord) }) as i32).into(),
                                    ((unsafe {
                                        FacingClass::Current(&raw const (*unit).PrimaryFacing)
                                    }) as i32)
                                        .into(),
                                    (unsafe { MissionClass::Mission_Name((*unit).Mission) }).into(),
                                ],
                            ),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_209(
                            (unsafe { AircraftClass::INI_Name() }).cast_const(),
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
impl AircraftClass {
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
                && (((*self.Class).Secondary as i32) == (WeaponType_WEAPON_NONE as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_RETREAT,
                    )
                });
                return (1);
            };
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut LOOK_FOR_TARGET_168,
                        )) =>
                    {
                        if (unsafe { Target_Legal_149(self.TarCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_TARGET_169,
                            )) as libc::c_char);
                            return (1);
                        } else {
                            (unsafe {
                                let _target: u16 = (unsafe {
                                    TechnoClass::Greatest_Threat(
                                        (self as *mut AircraftClass),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                });
                                TechnoClass::Assign_Target((self as *mut AircraftClass), _target)
                            });
                            if !(unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_TARGET_169)) =>
                    {
                        if (unsafe { Target_Legal_149(self.TarCom) }) {
                            self.IsHoming = (true as u32);
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            if ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Distance_78((self as *mut AircraftClass), _target)
                            }) < (896))
                            {
                                self.IsHoming = (false as u32);
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DROP_BOMBS_170,
                                )) as libc::c_char);
                                return (1);
                            }
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LOOK_FOR_TARGET_168,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DROP_BOMBS_170)) =>
                    {
                        if !(self.Ammo != 0) {
                            self.AttacksRemaining.postfix_dec();
                            if !(self.AttacksRemaining != 0) {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut AircraftClass),
                                        MissionType_MISSION_RETREAT,
                                    )
                                });
                                (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                            } else {
                                self.Ammo = (*self.Class).MaxAmmo;
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LOOK_FOR_TARGET_168,
                                )) as libc::c_char);
                            }
                        }
                        if !(unsafe { Target_Legal_149(self.TarCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LOOK_FOR_TARGET_168,
                            )) as libc::c_char);
                        } else {
                            (unsafe {
                                let _target: u16 = self.TarCom;
                                self.Fire_At(_target, 0)
                            });
                            (unsafe {
                                let _param: i32 = (self.Coord as i32);
                                CellClass::Incoming_11(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { As_Cell_154(self.TarCom) }),
                                        )
                                    })),
                                    _param,
                                    true,
                                )
                            });
                            return (5);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if !(self.Ammo != 0) {
                (unsafe { self.Enter_Idle_Mode(false) });
            } else {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        }
        return (15);
    }
}
impl AircraftClass {
    unsafe fn AI(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (!(self.IsLanding != 0)) && (!(self.IsTakingOff != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
        }
        (unsafe { TechnoClass::AI((self as *mut AircraftClass)) });
        if (!(self.IsLanding != 0)) && (!(self.IsTakingOff != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            if ((unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
                FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, _rate)
            }) != 0)
            {
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        if ((*self.Class).IsFixedWing != 0) {
            self.SecondaryFacing = self.PrimaryFacing;
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.SecondaryFacing) }) != 0) {
            if ((unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
                FacingClass::Rotation_Adjust(&raw mut self.SecondaryFacing, _rate)
            }) != 0)
            {
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        let do_physics: bool = true;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_89)).ModernBalance != 0) {
            if ((((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
                && (!(unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        (unsafe { Coord_Cell_121(self.Coord) }),
                    )
                })))
                && ((self.ReinforcementStart)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)))
            {
                do_physics = false;
            }
        }
        if (do_physics)
            && (((unsafe {
                let _coord: *mut u32 = &mut self.Coord;
                let _facing: DirType =
                    (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                FlyClass::Physics((self as *mut AircraftClass), _coord, _facing)
            }) as i32)
                != (ResultType_RESULT_NONE as i32))
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((*self.House).IsHuman != 0) && ((*self.Class).SightRange != 0))
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.SightTimer) }) != 0)
        {
            (unsafe {
                let _house: *mut HouseClass = self.House;
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _sightrange: i32 = (*self.Class).SightRange;
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _house,
                    _cell,
                    _sightrange,
                    false,
                )
            });
            (unsafe {
                let mut _arg0: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
                TCountDownTimerClass::construct(&raw mut _arg0, 15);
                assign_unsafe!(self.SightTimer = _arg0)
            });
        }
        if (unsafe { TechnoClass::Is_Door_Closed((self as *mut AircraftClass)) })
            && ((self.IsLanding != 0) || (self.IsTakingOff != 0))
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            let layer: LayerType = (unsafe { self.In_Which_Layer() });
            if (self.IsLanding != 0) {
                if (self.Altitude != 0) {
                    self.Altitude.postfix_dec();
                }
                if !(self.Altitude != 0) {
                    self.IsLanding = (false as u32);
                    (unsafe { self.Set_Speed(0) });
                    if (unsafe { Target_Legal_149(self.NavCom) })
                        && ((unsafe { TechnoClass::As_Techno_15(self.NavCom, true) })
                            == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            }))
                    {
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && ((unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_IM_IN,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe { self.Scatter(0_u32, true, false) });
                        }
                    }
                }
            }
            if (self.IsTakingOff != 0) {
                self.Altitude.postfix_inc();
                if ((self.Altitude) >= (anon_140_FLIGHT_LEVEL as i32)) {
                    self.Altitude = (anon_140_FLIGHT_LEVEL as i32);
                    self.IsTakingOff = (false as u32);
                }
            }
            if ((layer as i32) != ((unsafe { self.In_Which_Layer() }) as i32)) {
                let ok: bool = true;
                if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32))
                {
                    if !(unsafe {
                        let _target: u16 =
                            (unsafe { As_Target_167((unsafe { Coord_Cell_121(self.Coord) })) });
                        AircraftClass::Is_LZ_Clear(
                            (self as *mut AircraftClass).cast_const(),
                            _target,
                        )
                    }) {
                        self.IsTakingOff = (true as u32);
                        self.Altitude.postfix_inc();
                        ok = false;
                    }
                }
                if ok {
                    (unsafe {
                        MapClass::Remove(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (self as *mut AircraftClass),
                            layer,
                        )
                    });
                    (unsafe {
                        let _object: *const ObjectClass = (self as *mut AircraftClass);
                        let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                        MapClass::Submit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            _object,
                            _layer,
                        )
                    });
                    if (((unsafe { self.In_Which_Layer() }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_TETHER,
                            )
                        });
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                            let _object: *mut ObjectClass = (self as *mut AircraftClass);
                            MapClass::Place_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                                _cell,
                                _object,
                            )
                        });
                        if ((*self.House).IsHuman != 0) {
                            (unsafe {
                                let _house: *mut HouseClass = self.House;
                                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                MapClass::Sight_From(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_49,
                                    )),
                                    _house,
                                    _cell,
                                    1,
                                    false,
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_UNTETHER,
                            )
                        });
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                            let _object: *mut ObjectClass = (self as *mut AircraftClass);
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                                _cell,
                                _object,
                            )
                        });
                        if ((unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && (unsafe { Target_Legal_149(self.NavCom) }))
                            && ((self.NavCom as i32)
                                != ((unsafe {
                                    ObjectClass::As_Target(
                                        &raw const (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut AircraftClass),
                                            )
                                        })),
                                    )
                                }) as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                    }
                }
            }
        }
        if (unsafe {
            MapClass::In_View(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                (unsafe { Coord_Cell_121(self.Coord) }),
            )
        }) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    false,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsToRedraw_44)) = (true as u32);
        }
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                (unsafe { Coord_Cell_121(self.Coord) }),
            )
        }) {
            if ((self.Mission as i32) == (MissionType_MISSION_RETREAT as i32)) {
                'loop_: while (unsafe {
                    RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                }) {
                    let obj: *mut FootClass =
                        (unsafe { TechnoClass::Detach_Object((self as *mut AircraftClass)) });
                    if ((((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                        && ((*(*(obj as *mut InfantryClass)).Class).IsCivilian != 0))
                        && (!((*(obj as *mut InfantryClass)).IsTechnician != 0))
                    {
                        (*self.House).IsCivEvacuated = (true as u32);
                    }
                    if (((unsafe {
                        AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
                    }) as i32)
                        == (AircraftType_AIRCRAFT_CARGO as i32))
                    {
                        (unsafe {
                            HouseClass::Refund_Money(
                                &raw mut (*self.House),
                                ((unsafe {
                                    TechnoTypeClass::Cost_Of(
                                        &raw const (*(unsafe {
                                            TechnoClass::Class_Of(&raw const (*obj))
                                        })),
                                    )
                                }) as u32),
                            )
                        });
                    }
                    {
                        let __p = obj;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                (unsafe { FootClass::Stun((self as *mut AircraftClass)) });
                (unsafe { AbstractClass::Delete_This((self as *mut AircraftClass)) });
                return;
            }
        } else {
            self.IsLocked = (true as u32);
        }
    }
}
impl AircraftClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (unsafe { TechnoClass::Mark((self as *mut AircraftClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _list: *const i16 =
                    (unsafe { TechnoClass::Occupy_List_93((self as *mut AircraftClass)) });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _cell,
                    _list,
                )
            });
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
}
impl AircraftClass {
    unsafe fn Overlap_List(&self) -> *const i16 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if (self.Altitude != 0) {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_191)).as_ptr();
        }
        return (unsafe { AircraftTypeClass::Overlap_List(&raw const (*self.Class)) });
    }
}
impl AircraftClass {
    pub unsafe fn Init() {
        let mut ptr: *mut AircraftClass = std::ptr::null_mut();
        (unsafe {
            DynamicVectorClass_AircraftClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
            )
        });
        ptr = {
            let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_141)) =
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
impl AircraftClass {
    unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PICK_AIRSTRIP_155)) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            let target_building: *mut BuildingClass =
                                (unsafe { TechnoClass::As_Building_53(self.NavCom, true) });
                            let building: *mut BuildingClass = if ((!((target_building).is_null()))
                                && (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*target_building),
                                        StructType_STRUCT_AIRSTRIP,
                                    )
                                })) {
                                target_building
                            } else {
                                (unsafe {
                                    TechnoClass::Find_Docking_Bay(
                                        (self as *mut AircraftClass),
                                        StructType_STRUCT_AIRSTRIP,
                                        false,
                                    )
                                })
                            };
                            if !(building).is_null() {
                                if ((unsafe {
                                    TechnoClass::Transmit_Message_52(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_HELLO,
                                        building,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                                {
                                    (unsafe { self.Set_Speed(255) });
                                    (unsafe {
                                        TechnoClass::Assign_Destination(
                                            (self as *mut AircraftClass),
                                            (unsafe {
                                                ObjectClass::As_Target(&raw const (*building))
                                            }),
                                        )
                                    });
                                    if !(self.Team).is_null() {
                                        (*self.Team).Target = self.NavCom;
                                    }
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FLY_TO_AIRSTRIP_156,
                                    ))
                                        as libc::c_char);
                                }
                            }
                            if ((self.Status as i32)
                                == (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PICK_AIRSTRIP_155,
                                )))
                            {
                                if !((((*self.House).ActiveBScan as i64)
                                    & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                                    != 0)
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut AircraftClass),
                                            MissionType_MISSION_RETREAT,
                                        )
                                    });
                                }
                                (unsafe {
                                    FacingClass::Set_Desired(
                                        &raw mut self.PrimaryFacing,
                                        (unsafe {
                                            Random_Pick_137(DirType_DIR_N, DirType_DIR_MAX)
                                        }),
                                    )
                                });
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const self.PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                                return ((15) * (3));
                            }
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_AIRSTRIP_156,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut FLY_TO_AIRSTRIP_156,
                        )) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PICK_AIRSTRIP_155,
                            )) as libc::c_char);
                        } else {
                            if !(unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_157))
                                        as libc::c_char);
                                return (1);
                            }
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        Direction_150(
                                            ((unsafe { As_Movement_Coord_158(self.NavCom) })
                                                as i16),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Desired(&raw const self.PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            let navdist: i32 = (unsafe {
                                let _coord: u32 = (unsafe { As_Movement_Coord_158(self.NavCom) });
                                TechnoClass::Distance_79((self as *mut AircraftClass), _coord)
                            });
                            self.Altitude = (anon_140_FLIGHT_LEVEL as i32);
                            if ((navdist) < (1536)) {
                                self.Altitude = (unsafe {
                                    Fixed_To_Cardinal_159(
                                        (anon_140_FLIGHT_LEVEL as i32),
                                        ((unsafe {
                                            Cardinal_To_Fixed_160(1536_u32, (navdist as u32))
                                        }) as i32),
                                    )
                                });
                            }
                            if ((navdist) < (128)) {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                if !(unit).is_null() {
                                    let cell: i16 = (unsafe {
                                        TechnoClass::Find_Exit_Cell(
                                            &raw const (*(unsafe {
                                                RadioClass::Contact_With_Whom(
                                                    (self as *mut AircraftClass),
                                                )
                                            })
                                            .cast_const()),
                                            unit,
                                        )
                                    });
                                    if (cell != 0) {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_53,
                                        ))
                                        .postfix_inc();
                                        if !(unsafe {
                                            ObjectClass::Unlimbo_8(
                                                &raw mut (*unit),
                                                (unsafe { Cell_Coord_120(cell) }),
                                            )
                                        }) {
                                            (unsafe {
                                                TechnoClass::Attach(
                                                    (self as *mut AircraftClass),
                                                    unit,
                                                )
                                            });
                                        } else {
                                            if (((unsafe {
                                                AircraftClass::to_AircraftType(
                                                    &raw const (*(self as *mut AircraftClass)),
                                                )
                                            })
                                                as i32)
                                                == (AircraftType_AIRCRAFT_CARGO as i32))
                                                && ((self.House)
                                                    == (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_51,
                                                    )))
                                            {
                                                (unsafe {
                                                    Speak_161(
                                                        VoxType_VOX_REINFORCEMENTS,
                                                        std::ptr::null_mut(),
                                                        (unsafe { Cell_Coord_120(cell) }),
                                                    )
                                                });
                                            }
                                            (*unit).IsALoaner = (false as u32);
                                            (*unit).IsLocked = (true as u32);
                                            (unsafe {
                                                FootClass::Scatter_4(&raw mut (*unit), 0_u32, true)
                                            });
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_53,
                                        ))
                                        .postfix_dec();
                                        (unsafe {
                                            TechnoClass::Transmit_Message_20(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_OVER_OUT,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Target(
                                                (self as *mut AircraftClass),
                                                (0_u16),
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            TechnoClass::Attach((self as *mut AircraftClass), unit)
                                        });
                                    }
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BUG_OUT_157,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BUG_OUT_157,
                                    ))
                                        as libc::c_char);
                                }
                            }
                            return (1);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_157)) => {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                        return (1);
                    }
                    _ => {}
                }
            };
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut SEARCH_FOR_LZ_162)) =>
                    {
                        if ((self.Altitude) == (0))
                            && ((unsafe { Target_Legal_149(self.NavCom) })
                                || ((self.Coord) == (unsafe { As_Coord_152(self.NavCom) })))
                        {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut UNLOAD_PASSENGERS_165,
                            )) as libc::c_char);
                        } else {
                            if !(unsafe {
                                let _target: u16 = self.NavCom;
                                AircraftClass::Is_LZ_Clear(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            }) {
                                (unsafe {
                                    let _destination: u16 = (unsafe {
                                        AircraftClass::New_LZ(
                                            (self as *mut AircraftClass).cast_const(),
                                            (unsafe {
                                                As_Target_167(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Waypoint_57,
                                                    ))
                                                        [(WaypointEnum_WAYPT_REINF) as usize],
                                                )
                                            }),
                                            false,
                                        )
                                    });
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        _destination,
                                    )
                                });
                            } else {
                                if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FLY_TO_LZ_163,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TAKE_OFF_166,
                                    ))
                                        as libc::c_char);
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_163)) =>
                    {
                        if (unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        }) {
                            let distance: i32 = (unsafe {
                                AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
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
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LAND_ON_LZ_164,
                                    ))
                                        as libc::c_char);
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
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SEARCH_FOR_LZ_162,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_ON_LZ_164)) =>
                    {
                        if (self.IsTakingOff != 0) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_166))
                                    as libc::c_char);
                        } else {
                            if (unsafe {
                                AircraftClass::Process_Landing((self as *mut AircraftClass))
                            }) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut UNLOAD_PASSENGERS_165,
                                )) as libc::c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut UNLOAD_PASSENGERS_165,
                        )) =>
                    {
                        if !(self.IsTethered != 0) {
                            if (unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass);
                                    MapClass::Pick_Up(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !((unsafe { self.Exit_Object(unit) }) != 0) {
                                    {
                                        let __p = unit;
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass);
                                    MapClass::Place_Down(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !(unsafe {
                                    RadioClass::Is_Something_Attached((self as *mut AircraftClass))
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_166)) =>
                    {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SEARCH_FOR_LZ_162,
                                )) as libc::c_char);
                                if (unsafe {
                                    RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                                }) && ((unsafe {
                                    CellClass::Cell_Building(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { Coord_Cell_121(self.Coord) }),
                                            )
                                        })),
                                    )
                                }) == (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_20(
                                            (self as *mut AircraftClass),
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
                    _ => {}
                }
            };
        }
        return (10);
    }
}
impl AircraftClass {
    pub unsafe fn Is_LZ_Clear(this: *const Self, mut target: u16) -> bool {
        (unsafe { AircraftClass::Validate(this) });
        if !(unsafe { Target_Legal_149(target) }) {
            return (false);
        }
        let mut cell: i16 = (unsafe { As_Cell_154(target) });
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                cell,
            )
        }) {
            return (false);
        }
        let mut object: *mut ObjectClass = (unsafe {
            CellClass::Cell_Object(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        cell,
                    )
                })),
                0,
                0,
            )
        });
        if !(object).is_null() {
            if (((object).cast_const()) == (this)) {
                return (true);
            }
            if (unsafe { RadioClass::In_Radio_Contact(this) })
                && ((unsafe { RadioClass::Contact_With_Whom(this) }) == (object))
            {
                return (true);
            }
            return (false);
        }
        if !(unsafe {
            CellClass::Is_Generally_Clear(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        cell,
                    )
                })),
                false,
            )
        }) {
            return (false);
        }
        return (true);
    }
}
impl AircraftClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if ((*self.Class).IsFixedWing != 0) {
            return (LayerType_LAYER_TOP);
        }
        if ((self.Altitude)
            < ((anon_140_FLIGHT_LEVEL as i32) - ((anon_140_FLIGHT_LEVEL as i32) / (3))))
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
}
impl AircraftClass {
    unsafe fn Sort_Y(&self) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe { Coord_Add_187(self.Coord, 8388608_i32) });
    }
}
impl AircraftClass {
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
            {
                (unsafe { FacingClass::Set_Desired(&raw mut self.PrimaryFacing, DirType_DIR_W) });
                (unsafe {
                    let _facing: DirType =
                        (unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) });
                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                });
            }
            if ((self.Altitude) < (anon_140_FLIGHT_LEVEL as i32)) {
                self.Altitude.postfix_inc();
                return (1);
            }
            return ((15) * (10));
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_171)) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FACE_MAP_EDGE_172))
                                as libc::c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FACE_MAP_EDGE_172)) =>
                {
                    (unsafe { self.Set_Speed(255) });
                    (unsafe {
                        let _facing: DirType =
                            (((((*self.House).Edge as i32) & (3)) << (6)) as DirType);
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType =
                            (unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut KEEP_FLYING_173))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KEEP_FLYING_173)) => {
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (15);
    }
}
impl AircraftClass {
    unsafe fn Exit_Object(&mut self, unit: *mut TechnoClass) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let cell: i16 = 0_i16;
        let face: FacingType = (0 as libc::c_char);
        face = FacingType_FACING_N;
        'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
            'for_body: {
                cell = (unsafe {
                    Adjacent_Cell_186(
                        (unsafe { Coord_Cell_121(self.Coord) }),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _toface_189))
                            [(face) as usize],
                    )
                });
                if (((unsafe {
                    TechnoClass::Can_Enter_Cell(
                        &raw const (*(unit).cast_const()),
                        cell,
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    break 'loop_;
                }
            }
            (unsafe {
                let _value: *mut FacingType = &mut face;
                operator_post_inc_18(_value, 0)
            });
        }
        if (unsafe {
            ObjectClass::Unlimbo_9(
                &raw mut (*unit),
                self.Coord,
                (unsafe {
                    Facing_Dir_190(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _toface_189))
                            [(face) as usize] as i32),
                    )
                }),
            )
        }) {
            (unsafe { MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE) });
            (unsafe {
                TechnoClass::Assign_Destination(&raw mut (*unit), (unsafe { As_Target_167(cell) }))
            });
            if ((unsafe {
                TechnoClass::Transmit_Message_52(
                    (self as *mut AircraftClass),
                    RadioMessageType_RADIO_HELLO,
                    unit,
                )
            }) == (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe {
                    TechnoClass::Transmit_Message_20(
                        (self as *mut AircraftClass),
                        RadioMessageType_RADIO_UNLOAD,
                    )
                });
            }
            (unsafe { ObjectClass::Look(&raw mut (*unit), false) });
            return (1);
        }
        return (0);
    }
}
impl AircraftClass {
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let bullet: *mut BulletClass =
            (unsafe { TechnoClass::Fire_At((self as *mut AircraftClass), target, which) });
        if !(bullet).is_null() {
            let player: *mut HouseClass =
                (unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) });
            if (!((player).is_null())) && ((*player).IsHuman != 0) {
                (unsafe {
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        player,
                        (unsafe {
                            Coord_Cell_121(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *mut AircraftClass))
                                }),
                            )
                        }),
                        1,
                        false,
                    )
                });
            }
            let weapon: *const WeaponTypeClass = (if ((which) == (0)) {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_133))
                    [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
            } else {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_133))
                    [((*self.Class).Secondary) as usize] as *mut WeaponTypeClass)
            })
            .cast_const();
            (unsafe { Sound_Effect_204(((*weapon).Sound as i32), self.Coord) });
            if ((*(*bullet).Class).IsDropping != 0) {
                (unsafe {
                    let _maximum: MPHType = (*(*bullet).Class).MaxSpeed;
                    FlyClass::Fly_Speed(&raw mut (*bullet), 40, _maximum)
                });
            }
        }
        return (bullet);
    }
}
impl AircraftClass {
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let res: ResultType = ResultType_RESULT_NONE;
        if (self.Altitude != 0) {
            (*damage) /= 2;
        }
        res = (unsafe {
            TechnoClass::Take_Damage(
                (self as *mut AircraftClass),
                damage,
                distance,
                warhead,
                source,
                false,
            )
        });
        'switch: {
            match { (res as i32) } {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    {
                        (unsafe { TechnoClass::Kill_Cargo((self as *mut AircraftClass), source) });
                        (unsafe {
                            TechnoClass::Death_Announcement(
                                (self as *mut AircraftClass),
                                std::ptr::null(),
                            )
                        });
                        let coord: u32 = (unsafe { self.Target_Coord() });
                        if !(((coord as i64) & (3221274624_i64)) != 0) {
                            {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_1(__p, AnimType_ANIM_FBALL1, coord, 0, 0);
                                __p
                            };
                        }
                        (unsafe { AbstractClass::Delete_This((self as *mut AircraftClass)) });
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
}
impl AircraftClass {
    unsafe fn Mission_Move(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_A10 as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_RETREAT,
                    )
                });
                (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                return (1);
            };
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut FLY_TO_AIRSTRIP_174,
                        )) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            return (15);
                        } else {
                            if !(unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175))
                                        as libc::c_char);
                                return (1);
                            }
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.NavCom as i16)) });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Desired(&raw const self.PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            if ((unsafe {
                                let _target: u16 = self.NavCom;
                                TechnoClass::Distance_78((self as *mut AircraftClass), _target)
                            }) < (128))
                            {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                if !(unit).is_null() {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_53,
                                    ))
                                    .postfix_inc();
                                    if !(unsafe {
                                        ObjectClass::Unlimbo_8(
                                            &raw mut (*unit),
                                            (unsafe {
                                                Coord_Snap_176(
                                                    (*(unsafe {
                                                        RadioClass::Contact_With_Whom(
                                                            (self as *mut AircraftClass),
                                                        )
                                                    }))
                                                    .Coord,
                                                )
                                            }),
                                        )
                                    }) {
                                        (unsafe {
                                            TechnoClass::Attach((self as *mut AircraftClass), unit)
                                        });
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_53,
                                    ))
                                    .postfix_dec();
                                    (unsafe {
                                        TechnoClass::Transmit_Message_20(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Assign_Target(
                                            (self as *mut AircraftClass),
                                            (0_u16),
                                        )
                                    });
                                }
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175))
                                        as libc::c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175)) => {
                        return (15);
                    }
                    _ => {}
                }
            };
            return (5);
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_LZ_177)) => {
                    if !(unsafe { Target_Legal_149(self.NavCom) }) {
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        if (!(unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        })) || (!(unsafe {
                            let _cell: i16 = (unsafe { As_Cell_154(self.NavCom) });
                            AircraftClass::Cell_Seems_Ok(
                                (self as *mut AircraftClass).cast_const(),
                                _cell,
                                false,
                            )
                        })) {
                            (unsafe {
                                let _destination: u16 = (unsafe {
                                    let _oldlz: u16 = self.NavCom;
                                    AircraftClass::New_LZ(
                                        (self as *mut AircraftClass).cast_const(),
                                        _oldlz,
                                        false,
                                    )
                                });
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    _destination,
                                )
                            });
                        } else {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178))
                                    as libc::c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178)) => {
                    if !(unsafe { Target_Legal_149(self.NavCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_LZ_177))
                                as libc::c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })) {
                                (unsafe {
                                    TechnoClass::Transmit_Message_20(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_179))
                                    as libc::c_char);
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_179)) => {
                    if (unsafe {
                        let _target: u16 = self.NavCom;
                        AircraftClass::Is_LZ_Clear(
                            (self as *mut AircraftClass).cast_const(),
                            _target,
                        )
                    }) {
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (128)) {
                            if (unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180))
                                        as libc::c_char);
                            }
                            return (1);
                        }
                        (unsafe {
                            let _facing: DirType = (unsafe {
                                let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                Direction_153(_from, _to)
                            });
                            FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                        });
                    } else {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                    false,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        if !(unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180))
                                    as libc::c_char);
                        }
                    }
                    return (1);
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180)) => {
                    if (self.IsTakingOff != 0) {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                    false,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178))
                                as libc::c_char);
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        if ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)) {
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                    }
                    return (1);
                }
                _ => {}
            }
        };
        return (15);
    }
}
impl AircraftClass {
    unsafe fn Enter_Idle_Mode(&mut self, _a0: bool) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let mission: MissionType = MissionType_MISSION_GUARD;
        if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32)) {
            if (self.IsALoaner != 0) {
                if (unsafe { RadioClass::Is_Something_Attached((self as *mut AircraftClass)) }) {
                    mission = MissionType_MISSION_UNLOAD;
                } else {
                    if !(self.Team).is_null() {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                            TeamClass::Remove_4(&raw mut (*self.Team), _aircraft)
                        });
                    }
                    mission = MissionType_MISSION_RETREAT;
                }
            } else {
                (unsafe { TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16)) });
                (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                mission = MissionType_MISSION_GUARD;
            }
        } else {
            if (unsafe { RadioClass::Is_Something_Attached((self as *mut AircraftClass)) }) {
                if (self.IsALoaner != 0) {
                    if !(self.Team).is_null() {
                        mission = MissionType_MISSION_GUARD;
                    } else {
                        mission = MissionType_MISSION_UNLOAD;
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                    }
                } else {
                    (unsafe {
                        let _destination: u16 = (unsafe {
                            AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                        });
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                    });
                    mission = MissionType_MISSION_MOVE;
                }
            } else {
                if (self.IsALoaner != 0) {
                    if !(self.Team).is_null() {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                            TeamClass::Remove_4(&raw mut (*self.Team), _aircraft)
                        });
                    }
                }
                if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                    if (((self.Ammo) == (0)) && (!((*self.House).IsHuman != 0)))
                        && (self.IsALoaner != 0)
                    {
                        mission = MissionType_MISSION_RETREAT;
                    } else {
                        if ((!(unsafe {
                            RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                        })) || (((unsafe {
                            AbstractClass::What_Am_I(
                                &raw const (*(unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })),
                            )
                        }) as i32)
                            != (RTTIType_RTTI_BUILDING as i32)))
                            || (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*((unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                    })
                                        as *mut BuildingClass)),
                                    StructType_STRUCT_HELIPAD,
                                )
                            })
                        {
                            let building: *mut BuildingClass = (unsafe {
                                TechnoClass::Find_Docking_Bay(
                                    (self as *mut AircraftClass),
                                    StructType_STRUCT_HELIPAD,
                                    false,
                                )
                            });
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    (0_u16),
                                )
                            });
                            if (!(building).is_null())
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_52(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_HELLO,
                                        building,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                mission = MissionType_MISSION_ENTER;
                            } else {
                                (unsafe {
                                    let _destination: u16 = (unsafe {
                                        AircraftClass::Good_LZ(
                                            (self as *mut AircraftClass).cast_const(),
                                        )
                                    });
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        _destination,
                                    )
                                });
                                mission = MissionType_MISSION_MOVE;
                            }
                        } else {
                            mission = MissionType_MISSION_ENTER;
                        }
                    }
                } else {
                    if !(self.Team).is_null() {
                        return;
                    }
                    (unsafe {
                        let _destination: u16 = (unsafe {
                            AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                        });
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                    });
                    mission = MissionType_MISSION_MOVE;
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut AircraftClass), mission) });
        (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
    }
}
impl AircraftClass {
    pub unsafe fn Process_Fly_To(this: *mut Self, mut slowdown: bool) -> i32 {
        (unsafe { AircraftClass::Validate((this).cast_const()) });
        let mut coord: u32 = 0_u32;
        if (unsafe { Is_Target_Building_134((*this).NavCom) }) {
            coord = (unsafe {
                TechnoClass::Docking_Coord(
                    &raw const (*(unsafe { TechnoClass::As_Building_53((*this).NavCom, true) })),
                )
            });
        } else {
            coord = (unsafe { As_Coord_152((*this).NavCom) });
        }
        let mut distance: i32 = (unsafe { TechnoClass::Distance_79(this, coord) });
        (unsafe {
            FacingClass::Set_Desired(
                &raw mut (*this).PrimaryFacing,
                (unsafe { Direction_150((coord as i16)) }),
            )
        });
        if slowdown {
            let mut speed: i32 = (if ((distance) < (768)) {
                (distance)
            } else {
                (768)
            });
            speed = (unsafe { Bound_151(((speed) / (3)), 32, 255) });
            if (((*this).Speed as i32) != (speed)) {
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
}
impl AircraftClass {
    unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass :: Print ( &raw mut ( * mono ) , c"\xdaName:\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Mission:\xc4\xc4\xc4\xc2TarCom:\xc2NavCom:\xc2Radio:\xc2Coord:\xc4\xc4\xc2Altitude\xc2St:\xc4\xbf\n\xb3                   \xb3           \xb3       \xb3       \xb3      \xb3        \xb3        \xb3    \xb3\n\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2N\xc2Y\xc2Health:\xc4\xc2Fdir:\xc2\xc4Bdir:\xc4\xc2Speed:\xc2\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc2Cargo:\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xb4\n\xb3Active........\xb3 \xb3 \xb3        \xb3     \xb3       \xb3      \xb3            \xb3               \xb3\n\xb3Limbo.........\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n\xb3Owned.........\xb3 \xb3 \xb3Last Message:                                             \xb3\n\xb3Discovered....\xb3 \xb3 \xc3Timer:\xc2Arm:\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Flash:\xc2Stage:\xc2Team:\xc4\xc4\xc4\xc4\xc2Arch:\xb4\n\xb3Selected......\xb3 \xb3 \xb3      \xb3    \xb3      \xb3         \xb3      \xb3      \xb3         \xb3     \xb3\n\xb3Teathered.....\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xd9\n\xb3Locked on Map.\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Is A Loaner...\xb3 \xb3 \xb3                                                           \n\xb3Is Landing....\xb3 \xb3 \xb3                                                           \n\xb3Is Taking Off.\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Recoiling.....\xb3 \xb3 \xb3                                                           \n\xb3To Display....\xb3 \xb3 \xb3                                                           \n\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc1\xc4\xd9                                                           \n" .as_ptr() , Box::new ( [ ] ) )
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 36, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%02X:%02X".as_ptr(),
                Box::new([
                    ((unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }) as i32)
                        .into(),
                    ((unsafe { FacingClass::Desired(&raw const self.SecondaryFacing) }) as i32)
                        .into(),
                ]),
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 66, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d".as_ptr(),
                Box::new([(self.Altitude).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 44, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d".as_ptr(),
                Box::new([
                    ((unsafe { FlyClass::Get_Speed((self as *const AircraftClass)) }) as i32)
                        .into(),
                ]),
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if (self.IsLanding != 0) { 2 } else { 0 })),
                12,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if (self.IsTakingOff != 0) { 2 } else { 0 })),
                13,
            )
        });
        (unsafe { TechnoClass::Debug_Dump((self as *const AircraftClass), mono) });
    }
}
impl AircraftClass {
    unsafe fn Active_Click_With_45(&mut self, action: ActionType, object: *mut ObjectClass) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (action as i32) } {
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
        (unsafe { FootClass::Active_Click_With_9((self as *mut AircraftClass), action, object) });
    }
}
impl AircraftClass {
    unsafe fn Active_Click_With_46(&mut self, action: ActionType, cell: i16) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        (unsafe { FootClass::Active_Click_With_10((self as *mut AircraftClass), action, cell) });
    }
}
impl AircraftClass {
    unsafe fn Player_Assign_Mission(
        &mut self,
        mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            if ((mission as i32) == (MissionType_MISSION_ATTACK as i32)) {
                (unsafe { self.Response_Attack() });
            } else {
                (unsafe { self.Response_Move() });
            }
        }
        (unsafe { Queue_Mission_198((unsafe { self.As_Target() }), mission, target, destination) });
    }
}
impl AircraftClass {
    unsafe fn What_Action_25(&self, target: *mut ObjectClass) -> ActionType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_36((self as *const AircraftClass), target) });
        if ((action as i32) == (ActionType_ACTION_SELF as i32))
            && (((!((unsafe { FootClass::How_Many((self as *const AircraftClass)) }) != 0))
                || ((self.Altitude) > (0)))
                || (self.IsTethered != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        if (((unsafe { TechnoClass::Is_Owned_By_Player((self as *const AircraftClass)) })
            && (unsafe {
                HouseClass::Is_Ally_11(
                    &raw const (*(self.House).cast_const()),
                    (target).cast_const(),
                )
            }))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*target)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && ((unsafe {
                TechnoClass::Transmit_Message_52(
                    &raw mut (*((self as *const AircraftClass) as *mut AircraftClass)),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (target as *mut TechnoClass),
                )
            }) == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        return (action);
    }
}
impl AircraftClass {
    unsafe fn What_Action_26(&self, cell: i16) -> ActionType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_37((self as *const AircraftClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            || ((action as i32) == (ActionType_ACTION_ATTACK as i32)))
            && (!(unsafe {
                CellClass::Is_Visible(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            cell,
                        )
                    })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_51)),
                )
            }))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
}
impl AircraftClass {
    pub unsafe fn Pose_Dir(this: *const Self) -> DirType {
        (unsafe { AircraftClass::Validate(this) });
        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*this)) }) as i32)
            == (AircraftType_AIRCRAFT_TRANSPORT as i32))
        {
            return (DirType_DIR_N);
        }
        return (DirType_DIR_NE);
    }
}
impl AircraftClass {
    unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut AircraftClass), MissionType_MISSION_HUNT)
            });
            return (1);
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_AZ_142)) => {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        self.Status = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PICK_ATTACK_LOCATION_143,
                        )) as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                    )) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _target: u16 = self.TarCom;
                                AircraftClass::Good_Fire_Location(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        if (unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_144))
                                    as libc::c_char);
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut RETURN_TO_BASE_148,
                            )) as libc::c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_144)) => {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_POSITION_145,
                            )) as libc::c_char);
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })) {
                                (unsafe {
                                    TechnoClass::Transmit_Message_20(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            let diff: i32 = (unsafe {
                                let _facing: DirType =
                                    (unsafe { Direction_150((self.NavCom as i16)) });
                                FacingClass::Difference_14(&raw const self.SecondaryFacing, _facing)
                            });
                            diff = (unsafe { Bound_151(diff, -128_i32, 128) });
                            (unsafe {
                                let _dir: i32 = (((unsafe {
                                    FacingClass::Current(&raw const self.SecondaryFacing)
                                }) as i32)
                                    + (diff));
                                FacingClass::operator_assign_5(&raw mut self.PrimaryFacing, _dir)
                            });
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_POSITION_145)) =>
                {
                    if (unsafe { Target_Legal_149(self.TarCom) }) {
                        if !(unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PICK_ATTACK_LOCATION_143,
                            )) as libc::c_char);
                            return (1);
                        }
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (512)) {
                            (unsafe {
                                let _facing: DirType =
                                    (unsafe { Direction_150((self.TarCom as i16)) });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            if ((distance) < (16)) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FIRE_AT_TARGET_146,
                                )) as libc::c_char);
                                (unsafe {
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        (0_u16),
                                    )
                                });
                            }
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                    let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                    Direction_153(_from, _to)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            return (1);
                        }
                    } else {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FIRE_AT_TARGET_146)) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                        return (1);
                    }
                    self.IsSecondShot = (false as u32);
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Can_Fire((self as *mut AircraftClass), _target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass)) });
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _param: i32 = (self.Coord as i32);
                                    CellClass::Incoming_11(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { As_Cell_154(self.TarCom) }),
                                            )
                                        })),
                                        _param,
                                        true,
                                    )
                                });
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FIRE_AT_TARGET2_147,
                                )) as libc::c_char);
                                break 'switch;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FIRE_AT_TARGET2_147,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                        }
                    };
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FIRE_AT_TARGET2_147)) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                        return (1);
                    }
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Can_Fire((self as *mut AircraftClass), _target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass)) });
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_REARM as i32) => {
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _param: i32 = (self.Coord as i32);
                                    CellClass::Incoming_11(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { As_Cell_154(self.TarCom) }),
                                            )
                                        })),
                                        _param,
                                        true,
                                    )
                                });
                                if (self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148)) =>
                {
                    (unsafe {
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                    });
                    (unsafe { self.Enter_Idle_Mode(false) });
                    break 'switch;
                }
                _ => {}
            }
        };
        return ((15) / (2));
    }
}
impl AircraftClass {
    pub unsafe fn New_LZ(this: *const Self, mut oldlz: u16, mut stable: bool) -> u16 {
        (unsafe { AircraftClass::Validate(this) });
        if (unsafe { Target_Legal_149(oldlz) })
            && ((!(unsafe { AircraftClass::Is_LZ_Clear(this, oldlz) }))
                || (!(unsafe {
                    AircraftClass::Cell_Seems_Ok(this, (unsafe { As_Cell_154(oldlz) }), false)
                })))
        {
            let mut coord: u32 = (unsafe { As_Coord_152(oldlz) });
            {
                let mut radius: i32 = 0;
                'loop_: while ((radius) < (16)) {
                    'for_body: {
                        let mut modifier: FacingType = if stable {
                            FacingType_FACING_N
                        } else {
                            (unsafe { Random_Pick_138(FacingType_FACING_N, FacingType_FACING_NW) })
                        };
                        let mut lastcell: i16 = (-1_i32 as i16);
                        {
                            let mut facing: FacingType = FacingType_FACING_N;
                            'loop_: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                                'for_body: {
                                    let mut newcell: i16 = (unsafe {
                                        Coord_Cell_121(
                                            (unsafe {
                                                Coord_Move_122(
                                                    coord,
                                                    ((unsafe {
                                                        Facing_Dir_190(
                                                            ((unsafe {
                                                                let _a: FacingType = facing;
                                                                operator_add_9(_a, modifier)
                                                            })
                                                                as i32),
                                                        )
                                                    })
                                                        as i32),
                                                    ((radius) * (256)),
                                                )
                                            }),
                                        )
                                    });
                                    if (unsafe {
                                        MapClass::In_Radar_9(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            newcell,
                                        )
                                    }) {
                                        let mut newtarget: u16 =
                                            (unsafe { As_Target_167(newcell) });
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
                                    operator_post_inc_18(_value, 0)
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
}
impl AircraftClass {
    unsafe fn Fire_Coord(&self, _a0: i32) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            let _coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { XYP_Coord_188(0, -self.Altitude) });
                let _add: i32 = (self.Coord as i32);
                Coord_Add_187(_coord, _add)
            });
            let _x: i32 =
                ((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }) as i32);
            Coord_Move_122(_coord, _x, 64)
        });
    }
}
impl AircraftClass {
    unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            let _coord: u32 = (unsafe { XYP_Coord_188(0, -self.Altitude) });
            let _add: i32 = (self.Coord as i32);
            Coord_Add_187(_coord, _add)
        });
    }
}
impl AircraftClass {
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_PREPARED as i32) => {
                    if (unsafe { Target_Legal_149(self.TarCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if (((self.Altitude) == (0)) && ((self.Ammo) == ((*self.Class).MaxAmmo)))
                        || (((self.Altitude) > (0)) && ((self.Ammo) > (0)))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_RUN_AWAY as i32) => {
                    if (self.IsLanding != 0) {
                        self.IsLanding = (false as u32);
                        self.IsTakingOff = (true as u32);
                    }
                    (unsafe { self.Scatter(0_u32, true, false) });
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_MOVE_HERE as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut AircraftClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if (unsafe { Is_Target_Building_134(((*param) as u16)) }) {
                        if ((unsafe {
                            TechnoClass::Transmit_Message_52(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_CAN_LOAD,
                                (unsafe { TechnoClass::As_Techno_15(((*param) as u16), true) }),
                            )
                        }) != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_ENTER,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                ((*param) as u16),
                            )
                        });
                    } else {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_MOVE,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                ((*param) as u16),
                            )
                        });
                    }
                    (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_NEED_TO_MOVE as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut AircraftClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if ((!(unsafe { Target_Legal_149(self.NavCom) })) && (!(self.IsTakingOff != 0)))
                        && (!(self.IsLanding != 0))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                        == (unsafe { AircraftTypeClass::Max_Passengers(&raw const (*self.Class)) }))
                    {
                        (unsafe { TechnoClass::Close_Door((self as *mut AircraftClass), 5, 4) });
                    }
                    if ((((unsafe { AbstractClass::What_Am_I(&raw const (*from)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                        && ((*(*(from as *mut InfantryClass)).Class).IsCivilian != 0))
                        && (!((*(from as *mut InfantryClass)).IsTechnician != 0))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if ((*self.Class).IsTransporter != 0)
                        && ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                            < (unsafe {
                                AircraftTypeClass::Max_Passengers(&raw const (*self.Class))
                            }))
                    {
                        (unsafe {
                            RadioClass::Receive_Message(
                                (self as *mut AircraftClass),
                                from,
                                message,
                                param,
                            )
                        });
                        if (((!(self.IsTethered != 0)) && (!(self.IsLanding != 0)))
                            && (!(self.IsTakingOff != 0)))
                            && ((self.Altitude) == (0))
                        {
                            (unsafe { TechnoClass::Open_Door((self as *mut AircraftClass), 5, 4) });
                            if ((unsafe {
                                TechnoClass::Transmit_Message_19(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let cell: i16 = 0_i16;
                                let dir: DirType =
                                    (unsafe { self.Desired_Load_Dir(from, &mut cell) });
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_167(cell) }) as i32);
                                    if ((unsafe {
                                        TechnoClass::Transmit_Message_51(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            (*param),
                                            from,
                                        )
                                    }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        (*param) = ((unsafe { self.As_Target() }) as i32);
                                        (unsafe {
                                            TechnoClass::Transmit_Message_20(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        if ((unsafe {
                                            TechnoClass::Transmit_Message_51(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_MOVE_HERE,
                                                (*param),
                                                from,
                                            )
                                        }) != (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                TechnoClass::Transmit_Message_19(
                                                    (self as *mut AircraftClass),
                                                    RadioMessageType_RADIO_OVER_OUT,
                                                    from,
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                TechnoClass::Unselect(
                                                    &raw mut (*(unsafe {
                                                        RadioClass::Contact_With_Whom(
                                                            (self as *mut AircraftClass),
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
                    if (((((!(unsafe {
                        RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                    })) && ((*self.Class).IsTransporter != 0))
                        && ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                            < (unsafe {
                                AircraftTypeClass::Max_Passengers(&raw const (*self.Class))
                            })))
                        && (!(from).is_null()))
                        && (((*(*self.House).Class).House as i32)
                            == ((unsafe { (*from).Owner() }) as i32)))
                        && ((self.Altitude) == (0))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                _ => {}
            }
        };
        return (unsafe {
            RadioClass::Receive_Message((self as *mut AircraftClass), from, message, param)
        });
    }
}
impl AircraftClass {
    unsafe fn Desired_Load_Dir(&self, object: *mut ObjectClass, moveto: *mut i16) -> DirType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let center: i16 = (unsafe {
            Coord_Cell_121((unsafe { ObjectClass::Center_Coord((self as *const AircraftClass)) }))
        });
        {
            let sweep: i32 = (FacingType_FACING_N as i32);
            'loop_: while ((sweep) < (FacingType_FACING_S as i32)) {
                'for_body: {
                    (*moveto) = (unsafe {
                        Adjacent_Cell_186(
                            center,
                            (unsafe { operator_add_8(FacingType_FACING_S, sweep) }),
                        )
                    });
                    if (unsafe {
                        MapClass::In_Radar_9(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_121(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        (*moveto),
                                    )
                                })),
                                false,
                            )
                        }))
                    {
                        return (DirType_DIR_N);
                    }
                    (*moveto) = (unsafe {
                        Adjacent_Cell_186(
                            center,
                            (unsafe { operator_sub_10(FacingType_FACING_S, sweep) }),
                        )
                    });
                    if (unsafe {
                        MapClass::In_Radar_9(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_121(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        (*moveto),
                                    )
                                })),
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
}
impl AircraftClass {
    pub unsafe fn Process_Take_Off(this: *mut Self) -> bool {
        (unsafe { AircraftClass::Validate((this).cast_const()) });
        (*this).IsLanding = (false as u32);
        (*this).IsTakingOff = (true as u32);
        'switch: {
            match { (*this).Altitude } {
                __v if __v == 0 => {
                    (unsafe { TechnoClass::Close_Door(this, 5, 4) });
                    (*this).PrimaryFacing = (*this).SecondaryFacing;
                    break 'switch;
                }
                __v if __v == ((anon_140_FLIGHT_LEVEL as i32) / (2)) => {
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150(((*this).NavCom as i16)) });
                        FacingClass::Set_Desired(&raw mut (*this).PrimaryFacing, _facing)
                    });
                    break 'switch;
                }
                __v if __v
                    == ((anon_140_FLIGHT_LEVEL as i32)
                        - ((anon_140_FLIGHT_LEVEL as i32) / (3))) =>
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
                    == ((anon_140_FLIGHT_LEVEL as i32)
                        - ((anon_140_FLIGHT_LEVEL as i32) / (5))) =>
                {
                    (unsafe { (*this).Set_Speed(64) });
                    break 'switch;
                }
                __v if __v == (anon_140_FLIGHT_LEVEL as i32) => {
                    (unsafe { (*this).Set_Speed(255) });
                    (*this).IsTakingOff = (false as u32);
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl AircraftClass {
    pub unsafe fn Process_Landing(this: *mut Self) -> bool {
        (unsafe { AircraftClass::Validate((this).cast_const()) });
        (*this).IsTakingOff = (false as u32);
        (*this).IsLanding = (true as u32);
        'switch: {
            match { (*this).Altitude } {
                __v if __v == 0 => {
                    (*this).IsLanding = (false as u32);
                    return (true);
                }
                __v if __v == ((anon_140_FLIGHT_LEVEL as i32) / (2)) => {
                    (unsafe { (*this).Set_Speed(0) });
                    break 'switch;
                }
                __v if __v == (anon_140_FLIGHT_LEVEL as i32) => {
                    break 'switch;
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl AircraftClass {
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                cell,
            )
        }) {
            return (MoveType_MOVE_NO);
        }
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                cell,
            )
        })) as *mut CellClass);
        if !(unsafe { CellClass::Is_Generally_Clear(&raw const (*(cellptr).cast_const()), true) }) {
            return (MoveType_MOVE_NO);
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_64)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (self.IsOwnedByPlayer != 0))
            && (!(unsafe {
                CellClass::Is_Visible(
                    &raw const (*(cellptr).cast_const()),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_51)),
                )
            }))
        {
            return (MoveType_MOVE_NO);
        }
        return (MoveType_MOVE_OK);
    }
}
impl AircraftClass {
    pub unsafe fn Good_Fire_Location(this: *const Self, mut target: u16) -> u16 {
        (unsafe { AircraftClass::Validate(this) });
        if (unsafe { Target_Legal_149(target) }) {
            let mut range: i32 = (unsafe { ObjectClass::Weapon_Range(this, 0) });
            let mut tcoord: u32 = (unsafe { As_Coord_152(target) });
            let mut bestcell: i16 = 0_i16;
            let mut best2cell: i16 = 0_i16;
            let mut bestval: i32 = -1_i32;
            let mut best2val: i32 = -1_i32;
            {
                let mut r: i32 = ((range) - (384));
                'loop_: while ((r) > (384)) {
                    'for_body: {
                        {
                            let mut face: i32 = 0;
                            'loop_: while ((face) < (255)) {
                                'for_body: {
                                    let mut newcoord: u32 = (unsafe {
                                        Coord_Move_122(tcoord, (((face) as DirType) as i32), r)
                                    });
                                    let mut newcell: i16 = (unsafe { Coord_Cell_121(newcoord) });
                                    let mut actualcell: i16 = (unsafe {
                                        Coord_Cell_121(
                                            (unsafe {
                                                Coord_Sub_135(
                                                    newcoord,
                                                    (unsafe {
                                                        XYPixel_Coord_136(
                                                            0,
                                                            (anon_140_FLIGHT_LEVEL as i32),
                                                        )
                                                    }),
                                                )
                                            }),
                                        )
                                    });
                                    if ((unsafe {
                                        MapClass::In_Radar_9(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            actualcell,
                                        )
                                    }) && ((((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_64,
                                    )) as i32)
                                        != (GameEnum_GAME_NORMAL as i32))
                                        || (unsafe {
                                            CellClass::Is_Visible(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_49,
                                                        )),
                                                        newcell,
                                                    )
                                                })),
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_51,
                                                )),
                                            )
                                        })))
                                        && (unsafe {
                                            AircraftClass::Cell_Seems_Ok(this, newcell, true)
                                        })
                                    {
                                        let mut dist: i32 =
                                            (unsafe { TechnoClass::Distance_79(this, newcoord) });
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
                if ((unsafe { Random_Pick_139(0, 1) }) == (0)) {
                    return (unsafe { As_Target_167(bestcell) });
                } else {
                    return (unsafe { As_Target_167(best2cell) });
                }
            }
        }
        return (0_u16);
    }
}
impl AircraftClass {
    pub unsafe fn Cell_Seems_Ok(this: *const Self, mut cell: i16, mut strict: bool) -> bool {
        (unsafe { AircraftClass::Validate(this) });
        let mut astarget: u16 = (unsafe { As_Target_167(cell) });
        let mut ok: bool = true;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                    )
                }))
            {
                'for_body: {
                    let mut air: *mut AircraftClass = (*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                            index,
                        )
                    }));
                    if ((!(air).is_null()) && ((strict) || (((air).cast_const()) != (this))))
                        && (!((*air).IsInLimbo != 0))
                    {
                        if (((unsafe { Coord_Cell_121((*air).Coord) }) as i32) == (cell as i32))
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
}
impl AircraftClass {
    unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let retval: i32 = 0;
        if ((*self.Class).IsTransporter != 0) {
            retval = (unsafe { FootClass::How_Many((self as *const AircraftClass)) });
        } else {
            if (self.Ammo != 0) {
                retval = ((unsafe {
                    let _base: u32 = ((*self.Class).MaxAmmo as u32);
                    let _cardinal: u32 = (self.Ammo as u32);
                    Cardinal_To_Fixed_160(_base, _cardinal)
                }) as i32);
                retval = (unsafe {
                    Fixed_To_Cardinal_159(
                        (unsafe { AircraftTypeClass::Max_Pips(&raw const (*self.Class)) }),
                        retval,
                    )
                });
                if !(retval != 0) {
                    retval = 1;
                }
            }
        }
        return (retval);
    }
}
impl AircraftClass {
    unsafe fn Mission_Enter(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_181)) => {
                    if ((self.Altitude) < (anon_140_FLIGHT_LEVEL as i32)) || (self.IsLanding != 0) {
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKEOFF_182))
                            as libc::c_char);
                    } else {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183))
                                as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKEOFF_182)) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            }))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183))
                                as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183)) => {
                    if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184))
                            as libc::c_char);
                    } else {
                        let tech: *mut TechnoClass =
                            (unsafe { TechnoClass::As_Techno_15(self.NavCom, true) });
                        if (!(tech).is_null())
                            && ((unsafe {
                                TechnoClass::Transmit_Message_52(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_CAN_LOAD,
                                    tech,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_52(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_HELLO,
                                    tech,
                                )
                            });
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_DOCKING,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184))
                                    as libc::c_char);
                        } else {
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    (0_u16),
                                )
                            });
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184)) => {
                    (unsafe {
                        TechnoClass::Transmit_Message_20(
                            (self as *mut AircraftClass),
                            RadioMessageType_RADIO_DOCKING,
                        )
                    });
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (128)) {
                            if (unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LANDING_185))
                                        as libc::c_char);
                            }
                            break 'switch;
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                    let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                    Direction_153(_from, _to)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                        }
                        return (3);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LANDING_185)) => {
                    if (self.IsTakingOff != 0) {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        switch!(match (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_IM_IN,
                            )
                        }) {
                            __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut AircraftClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                break;
                            }
                            __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                (unsafe { TechnoClass::Limbo((self as *mut AircraftClass)) });
                                (unsafe {
                                    let _techno: *mut ObjectClass = (self as *mut AircraftClass);
                                    TechnoClass::Attach(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut AircraftClass),
                                            )
                                        })),
                                        _techno,
                                    )
                                });
                                break;
                            }
                            _ => {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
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
impl AircraftClass {
    pub unsafe fn Good_LZ(this: *const Self) -> u16 {
        (unsafe { AircraftClass::Validate(this) });
        let mut bestcell: i16 = 0_i16;
        let mut bestdist: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_60)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_60)),
                            index,
                        )
                    }));
                    if ((!(building).is_null()) && (!((*building).IsInLimbo != 0)))
                        && (((*building).House) == ((*this).House))
                    {
                        let mut dist: i32 = (unsafe { TechnoClass::Distance_76(this, building) });
                        if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_HELIPAD,
                            )
                        }) {
                            dist /= 4;
                        }
                        if ((bestdist) == (-1_i32)) || ((dist) < (bestdist)) {
                            bestdist = dist;
                            bestcell = (unsafe {
                                Coord_Cell_121(
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*building)) }),
                                )
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((bestdist) != (-1_i32)) {
            return (unsafe { As_Target_167(bestcell) });
        }
        return (unsafe { As_Target_167((unsafe { Coord_Cell_121((*this).Coord) })) });
    }
}
impl AircraftClass {
    unsafe fn Set_Speed(&mut self, speed: i32) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let sp: MPHType = ((if ((((((*self.Class).MaxSpeed as i32) as f32)
            * ((*self.House).AirspeedBias)) as u32)
            < ((MPHType_MPH_LIGHT_SPEED) as u32))
        {
            (((((*self.Class).MaxSpeed as i32) as f32) * ((*self.House).AirspeedBias)) as u32)
        } else {
            ((MPHType_MPH_LIGHT_SPEED) as u32)
        }) as MPHType);
        (unsafe { FlyClass::Fly_Speed((self as *mut AircraftClass), speed, sp) });
    }
}
impl AircraftClass {
    unsafe fn Fire_Direction(&self) -> DirType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
    }
}
impl DestructibleUnsafe for AircraftClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_128))
            && (!((*this).Class).is_null())
        {
            (unsafe {
                let _techno: *mut TechnoClass = this;
                HouseClass::Tracking_Remove(&raw mut (*(*this).House), _techno)
            });
            'loop_: while (unsafe { RadioClass::Is_Something_Attached(this) }) {
                {
                    let __p = (unsafe { TechnoClass::Detach_Object(this) });
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (unsafe { TechnoClass::Limbo(this) });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_128))
            && (!((*this).Class).is_null()))
            && (!((*this).Team).is_null())
        {
            (unsafe {
                let _aircraft: *mut AircraftClass = this;
                TeamClass::Remove_4(&raw mut (*(*this).Team), _aircraft)
            });
        }
        DestructibleUnsafe::destroy(&raw mut (*this).SightTimer);
    }
}
impl AircraftClass {
    unsafe fn Scatter(&mut self, _a0: u32, _a1: bool, _a2: bool) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (self.IsLanding != 0) || ((self.Altitude) == (0)) {
            self.IsLanding = (false as u32);
            self.IsTakingOff = (true as u32);
        }
        (unsafe { self.Enter_Idle_Mode(false) });
    }
}
impl AircraftClass {
    unsafe fn Rearm_Delay(&self, second: bool) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return ((unsafe { TechnoClass::Rearm_Delay((self as *const AircraftClass), second) })
            / (2));
    }
}
impl AircraftClass {
    unsafe fn Threat_Range(&self, control: i32) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if ((control) == (-1_i32)) {
            return (-1_i32);
        }
        let range: i32 = ((20) * (256));
        if ((control) == (1)) {
            range *= 2;
        }
        return (range);
    }
}
impl AircraftClass {
    unsafe fn Mission_Guard(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
            if !(self.Team).is_null() {
                if (unsafe { Target_Legal_149(self.NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                }
                return (15);
            }
            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
                (unsafe {
                    let _destination: u16 =
                        (unsafe { As_Target_167((unsafe { Coord_Cell_121(self.Coord) })) });
                    TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                });
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_MOVE,
                    )
                });
            } else {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
            return (1);
        }
        if ((*self.House).IsHuman != 0) {
            return (15);
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_64)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_125)) == (7_u32)))
            && (((*(*self.House).Class).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            return ((15) * (20));
        }
        if ((unsafe { HouseClass::Available_Money(&raw const (*(self.House).cast_const())) })
            >= (100))
            && ((unsafe { TechnoClass::Health_Ratio((self as *mut AircraftClass)) }) <= (128_u32))
        {
            if (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
                || (((self.Altitude) == (0))
                    && ((((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*(unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_BUILDING as i32))
                        || (unsafe {
                            BuildingClass::operator_ne(
                                &raw const (*((unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })
                                    as *mut BuildingClass)),
                                StructType_STRUCT_REPAIR,
                            )
                        })))
            {
                let building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay(
                        (self as *mut AircraftClass),
                        StructType_STRUCT_REPAIR,
                        true,
                    )
                });
                if !(building).is_null() {
                    (unsafe {
                        TechnoClass::Assign_Destination(
                            (self as *mut AircraftClass),
                            (unsafe { ObjectClass::As_Target(&raw const (*building)) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if ((self.Ammo) == (0))
            && (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32))
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                let building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay(
                        (self as *mut AircraftClass),
                        StructType_STRUCT_HELIPAD,
                        false,
                    )
                });
                if !(building).is_null() {
                    (unsafe {
                        TechnoClass::Assign_Destination(
                            (self as *mut AircraftClass),
                            (unsafe { ObjectClass::As_Target(&raw const (*building)) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if (unsafe { Target_Legal_149(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission(
                    (self as *mut AircraftClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
            return ((15) * (3));
        }
        if ((self.Altitude) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        return (unsafe { MissionClass::Mission_Guard((self as *mut AircraftClass)) });
    }
}
impl AircraftClass {
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
            (unsafe { self.Enter_Idle_Mode(false) });
            return (1);
        }
        if ((*self.House).IsHuman != 0) {
            return (15);
        }
        if ((self.Altitude) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        if (unsafe { Target_Legal_149(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission(
                    (self as *mut AircraftClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        return (unsafe { FootClass::Mission_Guard_Area((self as *mut AircraftClass)) });
    }
}
impl AircraftClass {
    unsafe fn Response_Attack(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_203))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
}
impl AircraftClass {
    unsafe fn Response_Move(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_202))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
}
impl AircraftClass {
    unsafe fn Response_Select(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_199))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
}
impl AircraftClass {
    pub unsafe fn Set_Reinforcement_Delay(this: *mut Self, mut delay: i32) {
        (*this).ReinforcementStart =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)) + (delay));
    }
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CreditClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_AircraftClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_AircraftClass_ptr_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BuildingClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_BuildingClass_ptr_::default_constructor is never defined")
    }
}
unsafe impl FootClass for AircraftClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_AIRCRAFT;
    }
    unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut AircraftClass), MissionType_MISSION_HUNT)
            });
            return (1);
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_AZ_142)) => {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        self.Status = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PICK_ATTACK_LOCATION_143,
                        )) as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                    )) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _target: u16 = self.TarCom;
                                AircraftClass::Good_Fire_Location(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        if (unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_144))
                                    as libc::c_char);
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut RETURN_TO_BASE_148,
                            )) as libc::c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_144)) => {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_POSITION_145,
                            )) as libc::c_char);
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })) {
                                (unsafe {
                                    TechnoClass::Transmit_Message_20(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            let diff: i32 = (unsafe {
                                let _facing: DirType =
                                    (unsafe { Direction_150((self.NavCom as i16)) });
                                FacingClass::Difference_14(&raw const self.SecondaryFacing, _facing)
                            });
                            diff = (unsafe { Bound_151(diff, -128_i32, 128) });
                            (unsafe {
                                let _dir: i32 = (((unsafe {
                                    FacingClass::Current(&raw const self.SecondaryFacing)
                                }) as i32)
                                    + (diff));
                                FacingClass::operator_assign_5(&raw mut self.PrimaryFacing, _dir)
                            });
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_POSITION_145)) =>
                {
                    if (unsafe { Target_Legal_149(self.TarCom) }) {
                        if !(unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PICK_ATTACK_LOCATION_143,
                            )) as libc::c_char);
                            return (1);
                        }
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (512)) {
                            (unsafe {
                                let _facing: DirType =
                                    (unsafe { Direction_150((self.TarCom as i16)) });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            if ((distance) < (16)) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FIRE_AT_TARGET_146,
                                )) as libc::c_char);
                                (unsafe {
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        (0_u16),
                                    )
                                });
                            }
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                    let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                    Direction_153(_from, _to)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            return (1);
                        }
                    } else {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FIRE_AT_TARGET_146)) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                        return (1);
                    }
                    self.IsSecondShot = (false as u32);
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Can_Fire((self as *mut AircraftClass), _target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass)) });
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _param: i32 = (self.Coord as i32);
                                    CellClass::Incoming_11(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { As_Cell_154(self.TarCom) }),
                                            )
                                        })),
                                        _param,
                                        true,
                                    )
                                });
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FIRE_AT_TARGET2_147,
                                )) as libc::c_char);
                                break 'switch;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FIRE_AT_TARGET2_147,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                        }
                    };
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FIRE_AT_TARGET2_147)) =>
                {
                    if !(unsafe { Target_Legal_149(self.TarCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148))
                                as libc::c_char);
                        return (1);
                    }
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_150((self.TarCom as i16)) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Can_Fire((self as *mut AircraftClass), _target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass)) });
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_REARM as i32) => {
                                break 'switch;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _param: i32 = (self.Coord as i32);
                                    CellClass::Incoming_11(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { As_Cell_154(self.TarCom) }),
                                            )
                                        })),
                                        _param,
                                        true,
                                    )
                                });
                                if (self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut RETURN_TO_BASE_148,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PICK_ATTACK_LOCATION_143,
                                    ))
                                        as libc::c_char);
                                }
                                break 'switch;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut RETURN_TO_BASE_148)) =>
                {
                    (unsafe {
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                    });
                    (unsafe { self.Enter_Idle_Mode(false) });
                    break 'switch;
                }
                _ => {}
            }
        };
        return ((15) / (2));
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PICK_AIRSTRIP_155)) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            let target_building: *mut BuildingClass =
                                (unsafe { TechnoClass::As_Building_53(self.NavCom, true) });
                            let building: *mut BuildingClass = if ((!((target_building).is_null()))
                                && (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*target_building),
                                        StructType_STRUCT_AIRSTRIP,
                                    )
                                })) {
                                target_building
                            } else {
                                (unsafe {
                                    TechnoClass::Find_Docking_Bay(
                                        (self as *mut AircraftClass),
                                        StructType_STRUCT_AIRSTRIP,
                                        false,
                                    )
                                })
                            };
                            if !(building).is_null() {
                                if ((unsafe {
                                    TechnoClass::Transmit_Message_52(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_HELLO,
                                        building,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                                {
                                    (unsafe { self.Set_Speed(255) });
                                    (unsafe {
                                        TechnoClass::Assign_Destination(
                                            (self as *mut AircraftClass),
                                            (unsafe {
                                                ObjectClass::As_Target(&raw const (*building))
                                            }),
                                        )
                                    });
                                    if !(self.Team).is_null() {
                                        (*self.Team).Target = self.NavCom;
                                    }
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FLY_TO_AIRSTRIP_156,
                                    ))
                                        as libc::c_char);
                                }
                            }
                            if ((self.Status as i32)
                                == (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PICK_AIRSTRIP_155,
                                )))
                            {
                                if !((((*self.House).ActiveBScan as i64)
                                    & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                                    != 0)
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut AircraftClass),
                                            MissionType_MISSION_RETREAT,
                                        )
                                    });
                                }
                                (unsafe {
                                    FacingClass::Set_Desired(
                                        &raw mut self.PrimaryFacing,
                                        (unsafe {
                                            Random_Pick_137(DirType_DIR_N, DirType_DIR_MAX)
                                        }),
                                    )
                                });
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const self.PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                                return ((15) * (3));
                            }
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_AIRSTRIP_156,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut FLY_TO_AIRSTRIP_156,
                        )) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PICK_AIRSTRIP_155,
                            )) as libc::c_char);
                        } else {
                            if !(unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_157))
                                        as libc::c_char);
                                return (1);
                            }
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        Direction_150(
                                            ((unsafe { As_Movement_Coord_158(self.NavCom) })
                                                as i16),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Desired(&raw const self.PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            let navdist: i32 = (unsafe {
                                let _coord: u32 = (unsafe { As_Movement_Coord_158(self.NavCom) });
                                TechnoClass::Distance_79((self as *mut AircraftClass), _coord)
                            });
                            self.Altitude = (anon_140_FLIGHT_LEVEL as i32);
                            if ((navdist) < (1536)) {
                                self.Altitude = (unsafe {
                                    Fixed_To_Cardinal_159(
                                        (anon_140_FLIGHT_LEVEL as i32),
                                        ((unsafe {
                                            Cardinal_To_Fixed_160(1536_u32, (navdist as u32))
                                        }) as i32),
                                    )
                                });
                            }
                            if ((navdist) < (128)) {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                if !(unit).is_null() {
                                    let cell: i16 = (unsafe {
                                        TechnoClass::Find_Exit_Cell(
                                            &raw const (*(unsafe {
                                                RadioClass::Contact_With_Whom(
                                                    (self as *mut AircraftClass),
                                                )
                                            })
                                            .cast_const()),
                                            unit,
                                        )
                                    });
                                    if (cell != 0) {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_53,
                                        ))
                                        .postfix_inc();
                                        if !(unsafe {
                                            ObjectClass::Unlimbo_8(
                                                &raw mut (*unit),
                                                (unsafe { Cell_Coord_120(cell) }),
                                            )
                                        }) {
                                            (unsafe {
                                                TechnoClass::Attach(
                                                    (self as *mut AircraftClass),
                                                    unit,
                                                )
                                            });
                                        } else {
                                            if (((unsafe {
                                                AircraftClass::to_AircraftType(
                                                    &raw const (*(self as *mut AircraftClass)),
                                                )
                                            })
                                                as i32)
                                                == (AircraftType_AIRCRAFT_CARGO as i32))
                                                && ((self.House)
                                                    == (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_51,
                                                    )))
                                            {
                                                (unsafe {
                                                    Speak_161(
                                                        VoxType_VOX_REINFORCEMENTS,
                                                        std::ptr::null_mut(),
                                                        (unsafe { Cell_Coord_120(cell) }),
                                                    )
                                                });
                                            }
                                            (*unit).IsALoaner = (false as u32);
                                            (*unit).IsLocked = (true as u32);
                                            (unsafe {
                                                FootClass::Scatter_4(&raw mut (*unit), 0_u32, true)
                                            });
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_53,
                                        ))
                                        .postfix_dec();
                                        (unsafe {
                                            TechnoClass::Transmit_Message_20(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_OVER_OUT,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Target(
                                                (self as *mut AircraftClass),
                                                (0_u16),
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            TechnoClass::Attach((self as *mut AircraftClass), unit)
                                        });
                                    }
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BUG_OUT_157,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BUG_OUT_157,
                                    ))
                                        as libc::c_char);
                                }
                            }
                            return (1);
                        }
                        break 'switch;
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_157)) => {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                        return (1);
                    }
                    _ => {}
                }
            };
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut SEARCH_FOR_LZ_162)) =>
                    {
                        if ((self.Altitude) == (0))
                            && ((unsafe { Target_Legal_149(self.NavCom) })
                                || ((self.Coord) == (unsafe { As_Coord_152(self.NavCom) })))
                        {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut UNLOAD_PASSENGERS_165,
                            )) as libc::c_char);
                        } else {
                            if !(unsafe {
                                let _target: u16 = self.NavCom;
                                AircraftClass::Is_LZ_Clear(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            }) {
                                (unsafe {
                                    let _destination: u16 = (unsafe {
                                        AircraftClass::New_LZ(
                                            (self as *mut AircraftClass).cast_const(),
                                            (unsafe {
                                                As_Target_167(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Waypoint_57,
                                                    ))
                                                        [(WaypointEnum_WAYPT_REINF) as usize],
                                                )
                                            }),
                                            false,
                                        )
                                    });
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        _destination,
                                    )
                                });
                            } else {
                                if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut FLY_TO_LZ_163,
                                    ))
                                        as libc::c_char);
                                } else {
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TAKE_OFF_166,
                                    ))
                                        as libc::c_char);
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_163)) =>
                    {
                        if (unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        }) {
                            let distance: i32 = (unsafe {
                                AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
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
                                    self.Status = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LAND_ON_LZ_164,
                                    ))
                                        as libc::c_char);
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
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SEARCH_FOR_LZ_162,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_ON_LZ_164)) =>
                    {
                        if (self.IsTakingOff != 0) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_166))
                                    as libc::c_char);
                        } else {
                            if (unsafe {
                                AircraftClass::Process_Landing((self as *mut AircraftClass))
                            }) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut UNLOAD_PASSENGERS_165,
                                )) as libc::c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut UNLOAD_PASSENGERS_165,
                        )) =>
                    {
                        if !(self.IsTethered != 0) {
                            if (unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass);
                                    MapClass::Pick_Up(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !((unsafe { self.Exit_Object(unit) }) != 0) {
                                    {
                                        let __p = unit;
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass);
                                    MapClass::Place_Down(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !(unsafe {
                                    RadioClass::Is_Something_Attached((self as *mut AircraftClass))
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
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_166)) =>
                    {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SEARCH_FOR_LZ_162,
                                )) as libc::c_char);
                                if (unsafe {
                                    RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                                }) && ((unsafe {
                                    CellClass::Cell_Building(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_49,
                                                )),
                                                (unsafe { Coord_Cell_121(self.Coord) }),
                                            )
                                        })),
                                    )
                                }) == (unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_20(
                                            (self as *mut AircraftClass),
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
                    _ => {}
                }
            };
        }
        return (10);
    }
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
                && (((*self.Class).Secondary as i32) == (WeaponType_WEAPON_NONE as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_RETREAT,
                    )
                });
                return (1);
            };
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut LOOK_FOR_TARGET_168,
                        )) =>
                    {
                        if (unsafe { Target_Legal_149(self.TarCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FLY_TO_TARGET_169,
                            )) as libc::c_char);
                            return (1);
                        } else {
                            (unsafe {
                                let _target: u16 = (unsafe {
                                    TechnoClass::Greatest_Threat(
                                        (self as *mut AircraftClass),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                });
                                TechnoClass::Assign_Target((self as *mut AircraftClass), _target)
                            });
                            if !(unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_TARGET_169)) =>
                    {
                        if (unsafe { Target_Legal_149(self.TarCom) }) {
                            self.IsHoming = (true as u32);
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            if ((unsafe {
                                let _target: u16 = self.TarCom;
                                TechnoClass::Distance_78((self as *mut AircraftClass), _target)
                            }) < (896))
                            {
                                self.IsHoming = (false as u32);
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DROP_BOMBS_170,
                                )) as libc::c_char);
                                return (1);
                            }
                        } else {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LOOK_FOR_TARGET_168,
                            )) as libc::c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut DROP_BOMBS_170)) =>
                    {
                        if !(self.Ammo != 0) {
                            self.AttacksRemaining.postfix_dec();
                            if !(self.AttacksRemaining != 0) {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut AircraftClass),
                                        MissionType_MISSION_RETREAT,
                                    )
                                });
                                (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                            } else {
                                self.Ammo = (*self.Class).MaxAmmo;
                                self.Status = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LOOK_FOR_TARGET_168,
                                )) as libc::c_char);
                            }
                        }
                        if !(unsafe { Target_Legal_149(self.TarCom) }) {
                            self.Status = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LOOK_FOR_TARGET_168,
                            )) as libc::c_char);
                        } else {
                            (unsafe {
                                let _target: u16 = self.TarCom;
                                self.Fire_At(_target, 0)
                            });
                            (unsafe {
                                let _param: i32 = (self.Coord as i32);
                                CellClass::Incoming_11(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { As_Cell_154(self.TarCom) }),
                                        )
                                    })),
                                    _param,
                                    true,
                                )
                            });
                            return (5);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if !(self.Ammo != 0) {
                (unsafe { self.Enter_Idle_Mode(false) });
            } else {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        }
        return (15);
    }
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
            {
                (unsafe { FacingClass::Set_Desired(&raw mut self.PrimaryFacing, DirType_DIR_W) });
                (unsafe {
                    let _facing: DirType =
                        (unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) });
                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                });
            }
            if ((self.Altitude) < (anon_140_FLIGHT_LEVEL as i32)) {
                self.Altitude.postfix_inc();
                return (1);
            }
            return ((15) * (10));
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_171)) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FACE_MAP_EDGE_172))
                                as libc::c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut FACE_MAP_EDGE_172)) =>
                {
                    (unsafe { self.Set_Speed(255) });
                    (unsafe {
                        let _facing: DirType =
                            (((((*self.House).Edge as i32) & (3)) << (6)) as DirType);
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType =
                            (unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut KEEP_FLYING_173))
                        as libc::c_char);
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KEEP_FLYING_173)) => {
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (15);
    }
    unsafe fn Mission_Move(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((*self.Class).IsFixedWing != 0) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_A10 as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_RETREAT,
                    )
                });
                (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                return (1);
            };
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut FLY_TO_AIRSTRIP_174,
                        )) =>
                    {
                        if (!(unsafe { Target_Legal_149(self.NavCom) }))
                            || (!(unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }))
                        {
                            return (15);
                        } else {
                            if !(unsafe {
                                RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                            }) {
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175))
                                        as libc::c_char);
                                return (1);
                            }
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.NavCom as i16)) });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                            }
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Desired(&raw const self.PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            if ((unsafe {
                                let _target: u16 = self.NavCom;
                                TechnoClass::Distance_78((self as *mut AircraftClass), _target)
                            }) < (128))
                            {
                                let unit: *mut FootClass = ((unsafe {
                                    TechnoClass::Detach_Object((self as *mut AircraftClass))
                                })
                                    as *mut FootClass);
                                if !(unit).is_null() {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_53,
                                    ))
                                    .postfix_inc();
                                    if !(unsafe {
                                        ObjectClass::Unlimbo_8(
                                            &raw mut (*unit),
                                            (unsafe {
                                                Coord_Snap_176(
                                                    (*(unsafe {
                                                        RadioClass::Contact_With_Whom(
                                                            (self as *mut AircraftClass),
                                                        )
                                                    }))
                                                    .Coord,
                                                )
                                            }),
                                        )
                                    }) {
                                        (unsafe {
                                            TechnoClass::Attach((self as *mut AircraftClass), unit)
                                        });
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_53,
                                    ))
                                    .postfix_dec();
                                    (unsafe {
                                        TechnoClass::Transmit_Message_20(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Assign_Target(
                                            (self as *mut AircraftClass),
                                            (0_u16),
                                        )
                                    });
                                }
                                self.Status =
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175))
                                        as libc::c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut BUG_OUT_175)) => {
                        return (15);
                    }
                    _ => {}
                }
            };
            return (5);
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_LZ_177)) => {
                    if !(unsafe { Target_Legal_149(self.NavCom) }) {
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        if (!(unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        })) || (!(unsafe {
                            let _cell: i16 = (unsafe { As_Cell_154(self.NavCom) });
                            AircraftClass::Cell_Seems_Ok(
                                (self as *mut AircraftClass).cast_const(),
                                _cell,
                                false,
                            )
                        })) {
                            (unsafe {
                                let _destination: u16 = (unsafe {
                                    let _oldlz: u16 = self.NavCom;
                                    AircraftClass::New_LZ(
                                        (self as *mut AircraftClass).cast_const(),
                                        _oldlz,
                                        false,
                                    )
                                });
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    _destination,
                                )
                            });
                        } else {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178))
                                    as libc::c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178)) => {
                    if !(unsafe { Target_Legal_149(self.NavCom) }) {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut VALIDATE_LZ_177))
                                as libc::c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })) {
                                (unsafe {
                                    TechnoClass::Transmit_Message_20(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_179))
                                    as libc::c_char);
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut FLY_TO_LZ_179)) => {
                    if (unsafe {
                        let _target: u16 = self.NavCom;
                        AircraftClass::Is_LZ_Clear(
                            (self as *mut AircraftClass).cast_const(),
                            _target,
                        )
                    }) {
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (128)) {
                            if (unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180))
                                        as libc::c_char);
                            }
                            return (1);
                        }
                        (unsafe {
                            let _facing: DirType = (unsafe {
                                let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                Direction_153(_from, _to)
                            });
                            FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                        });
                    } else {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                    false,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        if !(unsafe { Target_Legal_149(self.NavCom) }) {
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180))
                                    as libc::c_char);
                        }
                    }
                    return (1);
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LAND_180)) => {
                    if (self.IsTakingOff != 0) {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                    false,
                                )
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKE_OFF_178))
                                as libc::c_char);
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        if ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)) {
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                    }
                    return (1);
                }
                _ => {}
            }
        };
        return (15);
    }
    unsafe fn Mission_Enter(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut INITIAL_181)) => {
                    if ((self.Altitude) < (anon_140_FLIGHT_LEVEL as i32)) || (self.IsLanding != 0) {
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TAKEOFF_182))
                            as libc::c_char);
                    } else {
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183))
                                as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TAKEOFF_182)) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_49,
                                            )),
                                            (unsafe { Coord_Cell_121(self.Coord) }),
                                        )
                                    })),
                                )
                            }) == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            }))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                        self.Status =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183))
                                as libc::c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut ALTITUDE_183)) => {
                    if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                        self.Status = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184))
                            as libc::c_char);
                    } else {
                        let tech: *mut TechnoClass =
                            (unsafe { TechnoClass::As_Techno_15(self.NavCom, true) });
                        if (!(tech).is_null())
                            && ((unsafe {
                                TechnoClass::Transmit_Message_52(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_CAN_LOAD,
                                    tech,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_52(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_HELLO,
                                    tech,
                                )
                            });
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_DOCKING,
                                )
                            });
                            self.Status =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184))
                                    as libc::c_char);
                        } else {
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    (0_u16),
                                )
                            });
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut TRAVEL_184)) => {
                    (unsafe {
                        TechnoClass::Transmit_Message_20(
                            (self as *mut AircraftClass),
                            RadioMessageType_RADIO_DOCKING,
                        )
                    });
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        let distance: i32 = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true)
                        });
                        if ((distance) < (128)) {
                            if (unsafe { Target_Legal_149(self.TarCom) }) {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_150((self.TarCom as i16)) });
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
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LANDING_185))
                                        as libc::c_char);
                            }
                            break 'switch;
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _from: u32 = (unsafe { self.Fire_Coord(0) });
                                    let _to: u32 = (unsafe { As_Coord_152(self.NavCom) });
                                    Direction_153(_from, _to)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                        }
                        return (3);
                    }
                    break 'switch;
                }
                __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut LANDING_185)) => {
                    if (self.IsTakingOff != 0) {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        switch!(match (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_IM_IN,
                            )
                        }) {
                            __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut AircraftClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                break;
                            }
                            __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                (unsafe { TechnoClass::Limbo((self as *mut AircraftClass)) });
                                (unsafe {
                                    let _techno: *mut ObjectClass = (self as *mut AircraftClass);
                                    TechnoClass::Attach(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut AircraftClass),
                                            )
                                        })),
                                        _techno,
                                    )
                                });
                                break;
                            }
                            _ => {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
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
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
            if !(self.Team).is_null() {
                if (unsafe { Target_Legal_149(self.NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                }
                return (15);
            }
            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
                (unsafe {
                    let _destination: u16 =
                        (unsafe { As_Target_167((unsafe { Coord_Cell_121(self.Coord) })) });
                    TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                });
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut AircraftClass),
                        MissionType_MISSION_MOVE,
                    )
                });
            } else {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
            return (1);
        }
        if ((*self.House).IsHuman != 0) {
            return (15);
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_64)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_125)) == (7_u32)))
            && (((*(*self.House).Class).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            return ((15) * (20));
        }
        if ((unsafe { HouseClass::Available_Money(&raw const (*(self.House).cast_const())) })
            >= (100))
            && ((unsafe { TechnoClass::Health_Ratio((self as *mut AircraftClass)) }) <= (128_u32))
        {
            if (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
                || (((self.Altitude) == (0))
                    && ((((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*(unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            })),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_BUILDING as i32))
                        || (unsafe {
                            BuildingClass::operator_ne(
                                &raw const (*((unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })
                                    as *mut BuildingClass)),
                                StructType_STRUCT_REPAIR,
                            )
                        })))
            {
                let building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay(
                        (self as *mut AircraftClass),
                        StructType_STRUCT_REPAIR,
                        true,
                    )
                });
                if !(building).is_null() {
                    (unsafe {
                        TechnoClass::Assign_Destination(
                            (self as *mut AircraftClass),
                            (unsafe { ObjectClass::As_Target(&raw const (*building)) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if ((self.Ammo) == (0))
            && (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32))
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }) {
                let building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay(
                        (self as *mut AircraftClass),
                        StructType_STRUCT_HELIPAD,
                        false,
                    )
                });
                if !(building).is_null() {
                    (unsafe {
                        TechnoClass::Assign_Destination(
                            (self as *mut AircraftClass),
                            (unsafe { ObjectClass::As_Target(&raw const (*building)) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut AircraftClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if (unsafe { Target_Legal_149(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission(
                    (self as *mut AircraftClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
            return ((15) * (3));
        }
        if ((self.Altitude) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        return (unsafe { MissionClass::Mission_Guard((self as *mut AircraftClass)) });
    }
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
            (unsafe { self.Enter_Idle_Mode(false) });
            return (1);
        }
        if ((*self.House).IsHuman != 0) {
            return (15);
        }
        if ((self.Altitude) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        if (unsafe { Target_Legal_149(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission(
                    (self as *mut AircraftClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        return (unsafe { FootClass::Mission_Guard_Area((self as *mut AircraftClass)) });
    }
    unsafe fn Threat_Range(&self, control: i32) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if ((control) == (-1_i32)) {
            return (-1_i32);
        }
        let range: i32 = ((20) * (256));
        if ((control) == (1)) {
            range *= 2;
        }
        return (range);
    }
    unsafe fn Rearm_Delay(&self, second: bool) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return ((unsafe { TechnoClass::Rearm_Delay((self as *const AircraftClass), second) })
            / (2));
    }
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                cell,
            )
        }) {
            return (MoveType_MOVE_NO);
        }
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                cell,
            )
        })) as *mut CellClass);
        if !(unsafe { CellClass::Is_Generally_Clear(&raw const (*(cellptr).cast_const()), true) }) {
            return (MoveType_MOVE_NO);
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_64)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (self.IsOwnedByPlayer != 0))
            && (!(unsafe {
                CellClass::Is_Visible(
                    &raw const (*(cellptr).cast_const()),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_51)),
                )
            }))
        {
            return (MoveType_MOVE_NO);
        }
        return (MoveType_MOVE_OK);
    }
    unsafe fn In_Which_Layer(&self) -> LayerType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if ((*self.Class).IsFixedWing != 0) {
            return (LayerType_LAYER_TOP);
        }
        if ((self.Altitude)
            < ((anon_140_FLIGHT_LEVEL as i32) - ((anon_140_FLIGHT_LEVEL as i32) / (3))))
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn What_Action_25(&self, target: *mut ObjectClass) -> ActionType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_36((self as *const AircraftClass), target) });
        if ((action as i32) == (ActionType_ACTION_SELF as i32))
            && (((!((unsafe { FootClass::How_Many((self as *const AircraftClass)) }) != 0))
                || ((self.Altitude) > (0)))
                || (self.IsTethered != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        if (((unsafe { TechnoClass::Is_Owned_By_Player((self as *const AircraftClass)) })
            && (unsafe {
                HouseClass::Is_Ally_11(
                    &raw const (*(self.House).cast_const()),
                    (target).cast_const(),
                )
            }))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*target)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && ((unsafe {
                TechnoClass::Transmit_Message_52(
                    &raw mut (*((self as *const AircraftClass) as *mut AircraftClass)),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (target as *mut TechnoClass),
                )
            }) == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        return (action);
    }
    unsafe fn What_Action_26(&self, cell: i16) -> ActionType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_37((self as *const AircraftClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            || ((action as i32) == (ActionType_ACTION_ATTACK as i32)))
            && (!(unsafe {
                CellClass::Is_Visible(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            cell,
                        )
                    })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_51)),
                )
            }))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
    unsafe fn Desired_Load_Dir(&self, object: *mut ObjectClass, moveto: *mut i16) -> DirType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let center: i16 = (unsafe {
            Coord_Cell_121((unsafe { ObjectClass::Center_Coord((self as *const AircraftClass)) }))
        });
        {
            let sweep: i32 = (FacingType_FACING_N as i32);
            'loop_: while ((sweep) < (FacingType_FACING_S as i32)) {
                'for_body: {
                    (*moveto) = (unsafe {
                        Adjacent_Cell_186(
                            center,
                            (unsafe { operator_add_8(FacingType_FACING_S, sweep) }),
                        )
                    });
                    if (unsafe {
                        MapClass::In_Radar_9(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_121(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        (*moveto),
                                    )
                                })),
                                false,
                            )
                        }))
                    {
                        return (DirType_DIR_N);
                    }
                    (*moveto) = (unsafe {
                        Adjacent_Cell_186(
                            center,
                            (unsafe { operator_sub_10(FacingType_FACING_S, sweep) }),
                        )
                    });
                    if (unsafe {
                        MapClass::In_Radar_9(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_121(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Generally_Clear(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_49,
                                        )),
                                        (*moveto),
                                    )
                                })),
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
    unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        let retval: i32 = 0;
        if ((*self.Class).IsTransporter != 0) {
            retval = (unsafe { FootClass::How_Many((self as *const AircraftClass)) });
        } else {
            if (self.Ammo != 0) {
                retval = ((unsafe {
                    let _base: u32 = ((*self.Class).MaxAmmo as u32);
                    let _cardinal: u32 = (self.Ammo as u32);
                    Cardinal_To_Fixed_160(_base, _cardinal)
                }) as i32);
                retval = (unsafe {
                    Fixed_To_Cardinal_159(
                        (unsafe { AircraftTypeClass::Max_Pips(&raw const (*self.Class)) }),
                        retval,
                    )
                });
                if !(retval != 0) {
                    retval = 1;
                }
            }
        }
        return (retval);
    }
    unsafe fn Fire_Direction(&self) -> DirType {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
    }
    unsafe fn Sort_Y(&self) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe { Coord_Add_187(self.Coord, 8388608_i32) });
    }
    unsafe fn Fire_Coord(&self, _a0: i32) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            let _coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { XYP_Coord_188(0, -self.Altitude) });
                let _add: i32 = (self.Coord as i32);
                Coord_Add_187(_coord, _add)
            });
            let _x: i32 =
                ((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }) as i32);
            Coord_Move_122(_coord, _x, 64)
        });
    }
    unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            let _coord: u32 = (unsafe { XYP_Coord_188(0, -self.Altitude) });
            let _add: i32 = (self.Coord as i32);
            Coord_Add_187(_coord, _add)
        });
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (unsafe { ObjectClass::Unlimbo_9((self as *mut AircraftClass), coord, dir) }) {
            (*self.House).AScan =
                (((*self.House).AScan as i64) | ((1_i64) << ((*self.Class).Type as i32))) as u32;
            (*self.House).ActiveAScan = (((*self.House).ActiveAScan as i64)
                | ((1_i64) << ((*self.Class).Type as i32)))
                as u32;
            (unsafe { FacingClass::operator_assign_4(&raw mut self.SecondaryFacing, dir) });
            (unsafe { TechnoClass::Set_Rate((self as *mut AircraftClass), 1) });
            (unsafe { TechnoClass::Set_Stage((self as *mut AircraftClass), 0) });
            if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32)) {
                (unsafe { self.Set_Speed(255) });
            } else {
                (unsafe { self.Set_Speed(0) });
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Exit_Object(&mut self, unit: *mut TechnoClass) -> i32 {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let cell: i16 = 0_i16;
        let face: FacingType = (0 as libc::c_char);
        face = FacingType_FACING_N;
        'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
            'for_body: {
                cell = (unsafe {
                    Adjacent_Cell_186(
                        (unsafe { Coord_Cell_121(self.Coord) }),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _toface_189))
                            [(face) as usize],
                    )
                });
                if (((unsafe {
                    TechnoClass::Can_Enter_Cell(
                        &raw const (*(unit).cast_const()),
                        cell,
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    break 'loop_;
                }
            }
            (unsafe {
                let _value: *mut FacingType = &mut face;
                operator_post_inc_18(_value, 0)
            });
        }
        if (unsafe {
            ObjectClass::Unlimbo_9(
                &raw mut (*unit),
                self.Coord,
                (unsafe {
                    Facing_Dir_190(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _toface_189))
                            [(face) as usize] as i32),
                    )
                }),
            )
        }) {
            (unsafe { MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE) });
            (unsafe {
                TechnoClass::Assign_Destination(&raw mut (*unit), (unsafe { As_Target_167(cell) }))
            });
            if ((unsafe {
                TechnoClass::Transmit_Message_52(
                    (self as *mut AircraftClass),
                    RadioMessageType_RADIO_HELLO,
                    unit,
                )
            }) == (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe {
                    TechnoClass::Transmit_Message_20(
                        (self as *mut AircraftClass),
                        RadioMessageType_RADIO_UNLOAD,
                    )
                });
            }
            (unsafe { ObjectClass::Look(&raw mut (*unit), false) });
            return (1);
        }
        return (0);
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (unsafe { TechnoClass::Mark((self as *mut AircraftClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _list: *const i16 =
                    (unsafe { TechnoClass::Occupy_List_93((self as *mut AircraftClass)) });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _cell,
                    _list,
                )
            });
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
    unsafe fn Overlap_List(&self) -> *const i16 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        if (self.Altitude != 0) {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_191)).as_ptr();
        }
        return (unsafe { AircraftTypeClass::Overlap_List(&raw const (*self.Class)) });
    }
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let shapenum: i32 = 0;
        let facing: i32 = (unsafe {
            Facing_To_32_192((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }))
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_89)).ModernBalance != 0) {
            if ((((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
                && (!(unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        (unsafe { Coord_Cell_121(self.Coord) }),
                    )
                })))
                && ((self.ReinforcementStart)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)))
            {
                return;
            }
        }
        shapefile = (unsafe { AircraftTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(!(shapefile).is_null()) {
            return;
        }
        shapenum =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_33))[(facing) as usize];
        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass))) })
            as i32)
            == (AircraftType_AIRCRAFT_ORCA as i32))
            && (((unsafe { FlyClass::Get_Speed((self as *mut AircraftClass)) }) as i32)
                >= (MPHType_MPH_MEDIUM_FAST as i32))
        {
            shapenum += 32;
        }
        if !(unsafe { TechnoClass::Is_Door_Closed((self as *mut AircraftClass)) }) {
            shapenum = ((32) + (unsafe { TechnoClass::Door_Stage((self as *mut AircraftClass)) }));
        }
        let jitter: i32 = 0;
        if ((self.Altitude) == (anon_140_FLIGHT_LEVEL as i32))
            && (!((*self.Class).IsFixedWing != 0))
        {
            self.Jitter.postfix_inc();
            jitter = (*std::cell::LazyCell::force_mut(&mut *&raw mut _jitter_193))
                [((self.Jitter as i32) % (16)) as usize];
        }
        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
            (unsafe {
                let _y: i32 = (((y) - (self.Altitude)) + (jitter));
                TechnoClass::Techno_Draw_Object(
                    (self as *mut AircraftClass),
                    shapefile,
                    shapenum,
                    x,
                    _y,
                    window,
                )
            });
            if (((unsafe { TechnoClass::Visual_Character((self as *mut AircraftClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_194(
                        (self as *mut AircraftClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((unsafe {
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
                        }) as i32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).FadingShade
                            as *const ::libc::c_void),
                        std::ptr::null(),
                    )
                });
            }
        } else {
            if (((unsafe { TechnoClass::Visual_Character((self as *mut AircraftClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_194(
                        (self as *mut AircraftClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((unsafe {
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
                        }) as i32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).FadingShade
                            as *const ::libc::c_void),
                        std::ptr::null(),
                    )
                });
            }
            (unsafe {
                let _y: i32 = (((y) - (self.Altitude)) + (jitter));
                TechnoClass::Techno_Draw_Object(
                    (self as *mut AircraftClass),
                    shapefile,
                    shapenum,
                    x,
                    _y,
                    window,
                )
            });
        }
        if ((*self.Class).IsRotorEquipped != 0) {
            let flags: ShapeFlags_Type = (unsafe {
                operator_bitor_2(ShapeFlags_Type_SHAPE_CENTER, ShapeFlags_Type_SHAPE_WIN_REL)
            });
            if ((self.Altitude) == (0)) {
                shapenum = (((unsafe { TechnoClass::Fetch_Stage((self as *mut AircraftClass)) })
                    % (8))
                    + (4));
                flags = (unsafe {
                    let _a: ShapeFlags_Type = flags;
                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_GHOST)
                });
            } else {
                shapenum =
                    ((unsafe { TechnoClass::Fetch_Stage((self as *mut AircraftClass)) }) % (4));
                flags = (unsafe {
                    let _a: ShapeFlags_Type = (unsafe {
                        let _a: ShapeFlags_Type = flags;
                        operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                    });
                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_PREDATOR)
                });
            }
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_TRANSPORT as i32))
            {
                let _stretch: [i32; 8] = [8, 9, 10, 9, 8, 9, 10, 9];
                let xx: i16 = (x as i16);
                let yy: i16 = (((y) - (self.Altitude)) as i16);
                let face: FacingType = (unsafe {
                    Dir_Facing_195(
                        (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }),
                    )
                });
                (unsafe {
                    Move_Point_196(
                        &mut xx,
                        &mut yy,
                        (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }),
                        (_stretch[(face) as usize] as u16),
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_41));
                    CC_Draw_Shape_197(
                        _object,
                        c"RROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        (xx as i32),
                        ((yy as i32) - (2)),
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
                (unsafe {
                    Move_Point_196(
                        &mut xx,
                        &mut yy,
                        (unsafe {
                            let _a: DirType =
                                (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
                            operator_add_6(_a, DirType_DIR_S)
                        }),
                        (((_stretch[(face) as usize]) * (2)) as u16),
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut LRotorData_40));
                    CC_Draw_Shape_197(
                        _object,
                        c"LROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        (xx as i32),
                        ((yy as i32) - (2)),
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
            } else {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AircraftClass);
                    let _shapefile: *const ::libc::c_void =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_41));
                    let _y: i32 = (((y) - (self.Altitude)) - (2));
                    CC_Draw_Shape_197(
                        _object,
                        c"RROTOR".as_ptr(),
                        _shapefile,
                        shapenum,
                        x,
                        _y,
                        window,
                        (flags as i32),
                        std::ptr::null(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)).UnitShadow,
                        0,
                    )
                });
            }
        }
        (unsafe {
            let _y: i32 = ((y) - (self.Altitude));
            TechnoClass::Draw_It((self as *mut AircraftClass), x, _y, window)
        });
    }
    unsafe fn Set_Speed(&mut self, speed: i32) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let sp: MPHType = ((if ((((((*self.Class).MaxSpeed as i32) as f32)
            * ((*self.House).AirspeedBias)) as u32)
            < ((MPHType_MPH_LIGHT_SPEED) as u32))
        {
            (((((*self.Class).MaxSpeed as i32) as f32) * ((*self.House).AirspeedBias)) as u32)
        } else {
            ((MPHType_MPH_LIGHT_SPEED) as u32)
        }) as MPHType);
        (unsafe { FlyClass::Fly_Speed((self as *mut AircraftClass), speed, sp) });
    }
    unsafe fn Active_Click_With_45(&mut self, action: ActionType, object: *mut ObjectClass) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (action as i32) } {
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
        (unsafe { FootClass::Active_Click_With_9((self as *mut AircraftClass), action, object) });
    }
    unsafe fn Active_Click_With_46(&mut self, action: ActionType, cell: i16) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        (unsafe { FootClass::Active_Click_With_10((self as *mut AircraftClass), action, cell) });
    }
    unsafe fn Player_Assign_Mission(
        &mut self,
        mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            if ((mission as i32) == (MissionType_MISSION_ATTACK as i32)) {
                (unsafe { self.Response_Attack() });
            } else {
                (unsafe { self.Response_Move() });
            }
        }
        (unsafe { Queue_Mission_198((unsafe { self.As_Target() }), mission, target, destination) });
    }
    unsafe fn Response_Select(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_199))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
    unsafe fn Response_Move(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_202))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
    unsafe fn Response_Attack(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let response: VocType = (*std::cell::LazyCell::force_mut(&mut *&raw mut _response_203))[(unsafe {
            Sim_Random_Pick_200(
                0,
                ((((::std::mem::size_of::<[VocType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_91)) {
            (unsafe {
                Sound_Effect_201(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_63,
                            )),
                            ((self as *mut AircraftClass) as *const ::libc::c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let res: ResultType = ResultType_RESULT_NONE;
        if (self.Altitude != 0) {
            (*damage) /= 2;
        }
        res = (unsafe {
            TechnoClass::Take_Damage(
                (self as *mut AircraftClass),
                damage,
                distance,
                warhead,
                source,
                false,
            )
        });
        'switch: {
            match { (res as i32) } {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    {
                        (unsafe { TechnoClass::Kill_Cargo((self as *mut AircraftClass), source) });
                        (unsafe {
                            TechnoClass::Death_Announcement(
                                (self as *mut AircraftClass),
                                std::ptr::null(),
                            )
                        });
                        let coord: u32 = (unsafe { self.Target_Coord() });
                        if !(((coord as i64) & (3221274624_i64)) != 0) {
                            {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_1(__p, AnimType_ANIM_FBALL1, coord, 0, 0);
                                __p
                            };
                        }
                        (unsafe { AbstractClass::Delete_This((self as *mut AircraftClass)) });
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
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let bullet: *mut BulletClass =
            (unsafe { TechnoClass::Fire_At((self as *mut AircraftClass), target, which) });
        if !(bullet).is_null() {
            let player: *mut HouseClass =
                (unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) });
            if (!((player).is_null())) && ((*player).IsHuman != 0) {
                (unsafe {
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        player,
                        (unsafe {
                            Coord_Cell_121(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *mut AircraftClass))
                                }),
                            )
                        }),
                        1,
                        false,
                    )
                });
            }
            let weapon: *const WeaponTypeClass = (if ((which) == (0)) {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_133))
                    [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
            } else {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_133))
                    [((*self.Class).Secondary) as usize] as *mut WeaponTypeClass)
            })
            .cast_const();
            (unsafe { Sound_Effect_204(((*weapon).Sound as i32), self.Coord) });
            if ((*(*bullet).Class).IsDropping != 0) {
                (unsafe {
                    let _maximum: MPHType = (*(*bullet).Class).MaxSpeed;
                    FlyClass::Fly_Speed(&raw mut (*bullet), 40, _maximum)
                });
            }
        }
        return (bullet);
    }
    unsafe fn As_Target(&self) -> u16 {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_AIRCRAFT,
                (unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_63)),
                        ((self as *const AircraftClass) as *const ::libc::c_void),
                    )
                }),
            )
        });
    }
    unsafe fn AI(&mut self) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (!(self.IsLanding != 0)) && (!(self.IsTakingOff != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
        }
        (unsafe { TechnoClass::AI((self as *mut AircraftClass)) });
        if (!(self.IsLanding != 0)) && (!(self.IsTakingOff != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            if ((unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
                FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, _rate)
            }) != 0)
            {
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        if ((*self.Class).IsFixedWing != 0) {
            self.SecondaryFacing = self.PrimaryFacing;
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.SecondaryFacing) }) != 0) {
            if ((unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
                FacingClass::Rotation_Adjust(&raw mut self.SecondaryFacing, _rate)
            }) != 0)
            {
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        let do_physics: bool = true;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_89)).ModernBalance != 0) {
            if ((((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_CARGO as i32))
                && (!(unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                        (unsafe { Coord_Cell_121(self.Coord) }),
                    )
                })))
                && ((self.ReinforcementStart)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_26)))
            {
                do_physics = false;
            }
        }
        if (do_physics)
            && (((unsafe {
                let _coord: *mut u32 = &mut self.Coord;
                let _facing: DirType =
                    (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                FlyClass::Physics((self as *mut AircraftClass), _coord, _facing)
            }) as i32)
                != (ResultType_RESULT_NONE as i32))
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((*self.House).IsHuman != 0) && ((*self.Class).SightRange != 0))
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.SightTimer) }) != 0)
        {
            (unsafe {
                let _house: *mut HouseClass = self.House;
                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                let _sightrange: i32 = (*self.Class).SightRange;
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    _house,
                    _cell,
                    _sightrange,
                    false,
                )
            });
            (unsafe {
                let mut _arg0: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
                TCountDownTimerClass::construct(&raw mut _arg0, 15);
                assign_unsafe!(self.SightTimer = _arg0)
            });
        }
        if (unsafe { TechnoClass::Is_Door_Closed((self as *mut AircraftClass)) })
            && ((self.IsLanding != 0) || (self.IsTakingOff != 0))
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            let layer: LayerType = (unsafe { self.In_Which_Layer() });
            if (self.IsLanding != 0) {
                if (self.Altitude != 0) {
                    self.Altitude.postfix_dec();
                }
                if !(self.Altitude != 0) {
                    self.IsLanding = (false as u32);
                    (unsafe { self.Set_Speed(0) });
                    if (unsafe { Target_Legal_149(self.NavCom) })
                        && ((unsafe { TechnoClass::As_Techno_15(self.NavCom, true) })
                            == (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                            }))
                    {
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && ((unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_IM_IN,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe { self.Scatter(0_u32, true, false) });
                        }
                    }
                }
            }
            if (self.IsTakingOff != 0) {
                self.Altitude.postfix_inc();
                if ((self.Altitude) >= (anon_140_FLIGHT_LEVEL as i32)) {
                    self.Altitude = (anon_140_FLIGHT_LEVEL as i32);
                    self.IsTakingOff = (false as u32);
                }
            }
            if ((layer as i32) != ((unsafe { self.In_Which_Layer() }) as i32)) {
                let ok: bool = true;
                if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32))
                {
                    if !(unsafe {
                        let _target: u16 =
                            (unsafe { As_Target_167((unsafe { Coord_Cell_121(self.Coord) })) });
                        AircraftClass::Is_LZ_Clear(
                            (self as *mut AircraftClass).cast_const(),
                            _target,
                        )
                    }) {
                        self.IsTakingOff = (true as u32);
                        self.Altitude.postfix_inc();
                        ok = false;
                    }
                }
                if ok {
                    (unsafe {
                        MapClass::Remove(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            (self as *mut AircraftClass),
                            layer,
                        )
                    });
                    (unsafe {
                        let _object: *const ObjectClass = (self as *mut AircraftClass);
                        let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                        MapClass::Submit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                            _object,
                            _layer,
                        )
                    });
                    if (((unsafe { self.In_Which_Layer() }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16))
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_TETHER,
                            )
                        });
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                            let _object: *mut ObjectClass = (self as *mut AircraftClass);
                            MapClass::Place_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                                _cell,
                                _object,
                            )
                        });
                        if ((*self.House).IsHuman != 0) {
                            (unsafe {
                                let _house: *mut HouseClass = self.House;
                                let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                                MapClass::Sight_From(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_49,
                                    )),
                                    _house,
                                    _cell,
                                    1,
                                    false,
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_UNTETHER,
                            )
                        });
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_121(self.Coord) });
                            let _object: *mut ObjectClass = (self as *mut AircraftClass);
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                                _cell,
                                _object,
                            )
                        });
                        if ((unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass)) })
                            && (unsafe { Target_Legal_149(self.NavCom) }))
                            && ((self.NavCom as i32)
                                != ((unsafe {
                                    ObjectClass::As_Target(
                                        &raw const (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                (self as *mut AircraftClass),
                                            )
                                        })),
                                    )
                                }) as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_20(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                    }
                }
            }
        }
        if (unsafe {
            MapClass::In_View(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                (unsafe { Coord_Cell_121(self.Coord) }),
            )
        }) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                    false,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsToRedraw_44)) = (true as u32);
        }
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_49)),
                (unsafe { Coord_Cell_121(self.Coord) }),
            )
        }) {
            if ((self.Mission as i32) == (MissionType_MISSION_RETREAT as i32)) {
                'loop_: while (unsafe {
                    RadioClass::Is_Something_Attached((self as *mut AircraftClass))
                }) {
                    let obj: *mut FootClass =
                        (unsafe { TechnoClass::Detach_Object((self as *mut AircraftClass)) });
                    if ((((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                        && ((*(*(obj as *mut InfantryClass)).Class).IsCivilian != 0))
                        && (!((*(obj as *mut InfantryClass)).IsTechnician != 0))
                    {
                        (*self.House).IsCivEvacuated = (true as u32);
                    }
                    if (((unsafe {
                        AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
                    }) as i32)
                        == (AircraftType_AIRCRAFT_CARGO as i32))
                    {
                        (unsafe {
                            HouseClass::Refund_Money(
                                &raw mut (*self.House),
                                ((unsafe {
                                    TechnoTypeClass::Cost_Of(
                                        &raw const (*(unsafe {
                                            TechnoClass::Class_Of(&raw const (*obj))
                                        })),
                                    )
                                }) as u32),
                            )
                        });
                    }
                    {
                        let __p = obj;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                (unsafe { FootClass::Stun((self as *mut AircraftClass)) });
                (unsafe { AbstractClass::Delete_This((self as *mut AircraftClass)) });
                return;
            }
        } else {
            self.IsLocked = (true as u32);
        }
    }
    unsafe fn Enter_Idle_Mode(&mut self, _a0: bool) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        let mission: MissionType = MissionType_MISSION_GUARD;
        if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32)) {
            if (self.IsALoaner != 0) {
                if (unsafe { RadioClass::Is_Something_Attached((self as *mut AircraftClass)) }) {
                    mission = MissionType_MISSION_UNLOAD;
                } else {
                    if !(self.Team).is_null() {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                            TeamClass::Remove_4(&raw mut (*self.Team), _aircraft)
                        });
                    }
                    mission = MissionType_MISSION_RETREAT;
                }
            } else {
                (unsafe { TechnoClass::Assign_Destination((self as *mut AircraftClass), (0_u16)) });
                (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass), (0_u16)) });
                mission = MissionType_MISSION_GUARD;
            }
        } else {
            if (unsafe { RadioClass::Is_Something_Attached((self as *mut AircraftClass)) }) {
                if (self.IsALoaner != 0) {
                    if !(self.Team).is_null() {
                        mission = MissionType_MISSION_GUARD;
                    } else {
                        mission = MissionType_MISSION_UNLOAD;
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                            });
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                _destination,
                            )
                        });
                    }
                } else {
                    (unsafe {
                        let _destination: u16 = (unsafe {
                            AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                        });
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                    });
                    mission = MissionType_MISSION_MOVE;
                }
            } else {
                if (self.IsALoaner != 0) {
                    if !(self.Team).is_null() {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                            TeamClass::Remove_4(&raw mut (*self.Team), _aircraft)
                        });
                    }
                }
                if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                    if (((self.Ammo) == (0)) && (!((*self.House).IsHuman != 0)))
                        && (self.IsALoaner != 0)
                    {
                        mission = MissionType_MISSION_RETREAT;
                    } else {
                        if ((!(unsafe {
                            RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                        })) || (((unsafe {
                            AbstractClass::What_Am_I(
                                &raw const (*(unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                })),
                            )
                        }) as i32)
                            != (RTTIType_RTTI_BUILDING as i32)))
                            || (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*((unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut AircraftClass))
                                    })
                                        as *mut BuildingClass)),
                                    StructType_STRUCT_HELIPAD,
                                )
                            })
                        {
                            let building: *mut BuildingClass = (unsafe {
                                TechnoClass::Find_Docking_Bay(
                                    (self as *mut AircraftClass),
                                    StructType_STRUCT_HELIPAD,
                                    false,
                                )
                            });
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    (self as *mut AircraftClass),
                                    (0_u16),
                                )
                            });
                            if (!(building).is_null())
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_52(
                                        (self as *mut AircraftClass),
                                        RadioMessageType_RADIO_HELLO,
                                        building,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                mission = MissionType_MISSION_ENTER;
                            } else {
                                (unsafe {
                                    let _destination: u16 = (unsafe {
                                        AircraftClass::Good_LZ(
                                            (self as *mut AircraftClass).cast_const(),
                                        )
                                    });
                                    TechnoClass::Assign_Destination(
                                        (self as *mut AircraftClass),
                                        _destination,
                                    )
                                });
                                mission = MissionType_MISSION_MOVE;
                            }
                        } else {
                            mission = MissionType_MISSION_ENTER;
                        }
                    }
                } else {
                    if !(self.Team).is_null() {
                        return;
                    }
                    (unsafe {
                        let _destination: u16 = (unsafe {
                            AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                        });
                        TechnoClass::Assign_Destination((self as *mut AircraftClass), _destination)
                    });
                    mission = MissionType_MISSION_MOVE;
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut AircraftClass), mission) });
        (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
    }
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_PREPARED as i32) => {
                    if (unsafe { Target_Legal_149(self.TarCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if (((self.Altitude) == (0)) && ((self.Ammo) == ((*self.Class).MaxAmmo)))
                        || (((self.Altitude) > (0)) && ((self.Ammo) > (0)))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_RUN_AWAY as i32) => {
                    if (self.IsLanding != 0) {
                        self.IsLanding = (false as u32);
                        self.IsTakingOff = (true as u32);
                    }
                    (unsafe { self.Scatter(0_u32, true, false) });
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_MOVE_HERE as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut AircraftClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if (unsafe { Is_Target_Building_134(((*param) as u16)) }) {
                        if ((unsafe {
                            TechnoClass::Transmit_Message_52(
                                (self as *mut AircraftClass),
                                RadioMessageType_RADIO_CAN_LOAD,
                                (unsafe { TechnoClass::As_Techno_15(((*param) as u16), true) }),
                            )
                        }) != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_ENTER,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                ((*param) as u16),
                            )
                        });
                    } else {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_MOVE,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination(
                                (self as *mut AircraftClass),
                                ((*param) as u16),
                            )
                        });
                    }
                    (unsafe { MissionClass::Commence((self as *mut AircraftClass)) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_NEED_TO_MOVE as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            (self as *mut AircraftClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if ((!(unsafe { Target_Legal_149(self.NavCom) })) && (!(self.IsTakingOff != 0)))
                        && (!(self.IsLanding != 0))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                        == (unsafe { AircraftTypeClass::Max_Passengers(&raw const (*self.Class)) }))
                    {
                        (unsafe { TechnoClass::Close_Door((self as *mut AircraftClass), 5, 4) });
                    }
                    if ((((unsafe { AbstractClass::What_Am_I(&raw const (*from)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                        && ((*(*(from as *mut InfantryClass)).Class).IsCivilian != 0))
                        && (!((*(from as *mut InfantryClass)).IsTechnician != 0))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut AircraftClass),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if ((*self.Class).IsTransporter != 0)
                        && ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                            < (unsafe {
                                AircraftTypeClass::Max_Passengers(&raw const (*self.Class))
                            }))
                    {
                        (unsafe {
                            RadioClass::Receive_Message(
                                (self as *mut AircraftClass),
                                from,
                                message,
                                param,
                            )
                        });
                        if (((!(self.IsTethered != 0)) && (!(self.IsLanding != 0)))
                            && (!(self.IsTakingOff != 0)))
                            && ((self.Altitude) == (0))
                        {
                            (unsafe { TechnoClass::Open_Door((self as *mut AircraftClass), 5, 4) });
                            if ((unsafe {
                                TechnoClass::Transmit_Message_19(
                                    (self as *mut AircraftClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let cell: i16 = 0_i16;
                                let dir: DirType =
                                    (unsafe { self.Desired_Load_Dir(from, &mut cell) });
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_167(cell) }) as i32);
                                    if ((unsafe {
                                        TechnoClass::Transmit_Message_51(
                                            (self as *mut AircraftClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            (*param),
                                            from,
                                        )
                                    }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        (*param) = ((unsafe { self.As_Target() }) as i32);
                                        (unsafe {
                                            TechnoClass::Transmit_Message_20(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        if ((unsafe {
                                            TechnoClass::Transmit_Message_51(
                                                (self as *mut AircraftClass),
                                                RadioMessageType_RADIO_MOVE_HERE,
                                                (*param),
                                                from,
                                            )
                                        }) != (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                TechnoClass::Transmit_Message_19(
                                                    (self as *mut AircraftClass),
                                                    RadioMessageType_RADIO_OVER_OUT,
                                                    from,
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                TechnoClass::Unselect(
                                                    &raw mut (*(unsafe {
                                                        RadioClass::Contact_With_Whom(
                                                            (self as *mut AircraftClass),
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
                    if (((((!(unsafe {
                        RadioClass::In_Radio_Contact((self as *mut AircraftClass))
                    })) && ((*self.Class).IsTransporter != 0))
                        && ((unsafe { FootClass::How_Many((self as *mut AircraftClass)) })
                            < (unsafe {
                                AircraftTypeClass::Max_Passengers(&raw const (*self.Class))
                            })))
                        && (!(from).is_null()))
                        && (((*(*self.House).Class).House as i32)
                            == ((unsafe { (*from).Owner() }) as i32)))
                        && ((self.Altitude) == (0))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                _ => {}
            }
        };
        return (unsafe {
            RadioClass::Receive_Message((self as *mut AircraftClass), from, message, param)
        });
    }
    unsafe fn Scatter(&mut self, _a0: u32, _a1: bool, _a2: bool) {
        (unsafe { AircraftClass::Validate((self as *mut AircraftClass).cast_const()) });
        if (self.IsLanding != 0) || ((self.Altitude) == (0)) {
            self.IsLanding = (false as u32);
            self.IsTakingOff = (true as u32);
        }
        (unsafe { self.Enter_Idle_Mode(false) });
    }
    unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        (unsafe { AircraftClass::Validate((self as *const AircraftClass)) });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass :: Print ( &raw mut ( * mono ) , c"\xdaName:\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Mission:\xc4\xc4\xc4\xc2TarCom:\xc2NavCom:\xc2Radio:\xc2Coord:\xc4\xc4\xc2Altitude\xc2St:\xc4\xbf\n\xb3                   \xb3           \xb3       \xb3       \xb3      \xb3        \xb3        \xb3    \xb3\n\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2N\xc2Y\xc2Health:\xc4\xc2Fdir:\xc2\xc4Bdir:\xc4\xc2Speed:\xc2\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc2Cargo:\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xb4\n\xb3Active........\xb3 \xb3 \xb3        \xb3     \xb3       \xb3      \xb3            \xb3               \xb3\n\xb3Limbo.........\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n\xb3Owned.........\xb3 \xb3 \xb3Last Message:                                             \xb3\n\xb3Discovered....\xb3 \xb3 \xc3Timer:\xc2Arm:\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Flash:\xc2Stage:\xc2Team:\xc4\xc4\xc4\xc4\xc2Arch:\xb4\n\xb3Selected......\xb3 \xb3 \xb3      \xb3    \xb3      \xb3         \xb3      \xb3      \xb3         \xb3     \xb3\n\xb3Teathered.....\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xd9\n\xb3Locked on Map.\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Is A Loaner...\xb3 \xb3 \xb3                                                           \n\xb3Is Landing....\xb3 \xb3 \xb3                                                           \n\xb3Is Taking Off.\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Recoiling.....\xb3 \xb3 \xb3                                                           \n\xb3To Display....\xb3 \xb3 \xb3                                                           \n\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc1\xc4\xd9                                                           \n" .as_ptr() , Box::new ( [ ] ) )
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 36, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%02X:%02X".as_ptr(),
                Box::new([
                    ((unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }) as i32)
                        .into(),
                    ((unsafe { FacingClass::Desired(&raw const self.SecondaryFacing) }) as i32)
                        .into(),
                ]),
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 66, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d".as_ptr(),
                Box::new([(self.Altitude).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 44, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d".as_ptr(),
                Box::new([
                    ((unsafe { FlyClass::Get_Speed((self as *const AircraftClass)) }) as i32)
                        .into(),
                ]),
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if (self.IsLanding != 0) { 2 } else { 0 })),
                12,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if (self.IsTakingOff != 0) { 2 } else { 0 })),
                13,
            )
        });
        (unsafe { TechnoClass::Debug_Dump((self as *const AircraftClass), mono) });
    }
}
unsafe impl RadioClass for TechnoClass {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ANIMATION_STAGES_27);
    std::cell::LazyCell::force(&*&raw const BACKUP_INTO_REFINERY_30);
    std::cell::LazyCell::force(&*&raw const OUT_OF_REFINERY_31);
    std::cell::LazyCell::force(&*&raw const OUT_OF_WEAPON_FACTORY_32);
    std::cell::LazyCell::force(&*&raw const ACTION_WINLOSE_34);
    std::cell::LazyCell::force(&*&raw const STEP_COUNT_36);
    std::cell::LazyCell::force(&*&raw const FULL_LOAD_CREDITS_37);
    std::cell::LazyCell::force(&*&raw const TIBERIUM_STEP_38);
    std::cell::LazyCell::force(&*&raw const PRIMARY_45);
    std::cell::LazyCell::force(&*&raw const ARCHIVE_46);
    std::cell::LazyCell::force(&*&raw const SELL_47);
    std::cell::LazyCell::force(&*&raw const VTable_141);
}
