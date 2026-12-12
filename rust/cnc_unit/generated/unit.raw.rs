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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
pub type MissionType = libc::c_char;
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
pub type HousesType = libc::c_char;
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
pub type PlayerColorType = libc::c_char;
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
pub type StructType = libc::c_char;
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
pub type OverlayType = libc::c_char;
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
pub type InfantryType = libc::c_char;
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
pub type UnitType = libc::c_char;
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
pub type VesselType = libc::c_char;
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
pub type AircraftType = libc::c_char;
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
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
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
pub type BulletType = libc::c_char;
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
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_MECHANICAL: WarheadType = 8;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 9;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type WeaponType = libc::c_char;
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
pub type TEventType = libc::c_char;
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
pub unsafe fn operator_post_inc_4(value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_5(value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_11(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_12(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_13(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_14(value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
    (*value) = ((((*value) as i32) + (1)) as DiffType);
    return &mut (*value);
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
static mut PRECISION_16: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_17(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = <fixed>::zero_init();
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
        let mut __tmp_3: fixed = <fixed>::zero_init();
        let mut __tmp_2: fixed = <fixed>::zero_init();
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
        let mut __tmp_5: fixed = <fixed>::zero_init();
        let mut __tmp_4: fixed = <fixed>::zero_init();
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
        let mut __tmp_7: fixed = <fixed>::zero_init();
        let mut __tmp_6: fixed = <fixed>::zero_init();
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
        let mut __tmp_8: fixed = <fixed>::zero_init();
        (unsafe {
            LessThanComparableUnsafe::less(
                &(*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_gt_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater(
                &(*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_le_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::less_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ge_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_eq_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ne_26(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::not_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                }),
                rvalue,
            )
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
pub unsafe fn Round_Up_31(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Up(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_Down_32(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Down(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_33(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_34(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_35(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_36(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_37(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Inverse_38(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Inverse(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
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
pub struct anon_45 {
    pub Whole: u16,
    pub Fraction: u16,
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
#[cpp_from(f32, construct_3, value)]
#[cpp_into(u32, to_u32)]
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
            / (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) as u64)))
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
                != (*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) as u64),
            ))
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) >> (1)) as u64),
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
            let mut __tmp_14: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_14, &(*this));
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_15, &(*this));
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
            let mut __tmp_16: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_16, &(*this));
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_17, &(*this));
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
            let mut __tmp_18: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_18, &(*this));
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_19, &(*this));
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
            let mut __tmp_20: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_20, &(*this));
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_21, &(*this));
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
            let mut __tmp_22: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_22, &(*this));
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_23, &(*this));
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16))
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)));
        }
    }
    pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater(&raw const (*this), capvalue) }) {
            assign_unsafe!((*this) = (*capvalue));
        }
    }
    pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16)))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_16))))
            .wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const (*this), capvalue) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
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
                assign_unsafe!((*this) = _arg0)
            })
        };
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(<anon_44>::default());
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Data).write(<anon_44>::default());
        (*this).Data.Raw = (*rvalue).Data.Raw;
    }
}
impl LessThanComparableUnsafe for fixed {
    unsafe fn less(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) < ((*rvalue).Data.Raw));
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(u32, to_u32)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32);
    }
}
impl DefaultConstructibleUnsafe for FrameTimerClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for FrameTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FrameTimerClass = <FrameTimerClass>::zero_init();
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
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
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
impl DefaultConstructibleUnsafe for CDTimerClass_FrameTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass_FrameTimerClass_::construct_1(this, 0_u32);
        }
    }
}
impl Default for CDTimerClass_FrameTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 0_u32);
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[cpp_from(*mut TriggerClass , construct_1, value)]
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
impl CopyAssignableUnsafe for CCPtr_TriggerClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_TriggerClass_,
    ) -> *mut CCPtr_TriggerClass_ {
        (*this).Ptr = (*rvalue).Ptr;
        return &mut (*this);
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
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(*mut HouseClass , construct_2, value)]
#[cpp_into(*mut HouseClass , to_pmutHouseClass)]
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
}
impl CopyAssignableUnsafe for CCPtr_HouseClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_HouseClass_,
    ) -> *mut CCPtr_HouseClass_ {
        (*this).Ptr = (*rvalue).Ptr;
        return &mut (*this);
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
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(*mut TeamClass , construct_2, value)]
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
impl CopyAssignableUnsafe for CCPtr_TeamClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_TeamClass_,
    ) -> *mut CCPtr_TeamClass_ {
        (*this).Ptr = (*rvalue).Ptr;
        return &mut (*this);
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
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(*mut UnitTypeClass , construct_2, value)]
pub struct CCPtr_UnitTypeClass_ {
    pub Ptr: *mut UnitTypeClass,
}
impl CCPtr_UnitTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut UnitTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut UnitTypeClass {
        return &mut (*(*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut UnitTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
impl CopyAssignableUnsafe for CCPtr_UnitTypeClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_UnitTypeClass_,
    ) -> *mut CCPtr_UnitTypeClass_ {
        (*this).Ptr = (*rvalue).Ptr;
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
                let mut __tmp_25 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const ::libc::c_void) };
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((size) < (0))) || (((*this).Position) < (0)) {
            return (0);
        }
        if ((((*this).Position) + (size)) > ((*this).DataSize)) {
            return (0);
        }
        if ((size) > (0)) {
            {
                let mut __tmp_27 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut ::libc::c_void) };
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
pub type MonoClass_MonoAttribs = u32;
pub const MonoClass_MonoAttribs_NORMAL: MonoClass_MonoAttribs = 0;
pub const MonoClass_MonoAttribs_INVERSE: MonoClass_MonoAttribs = 1;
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
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(DirType, construct_2, value)]
#[cpp_into(DirType, to_DirType)]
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
impl DefaultConstructibleUnsafe for CrewClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Kills).write(0_u16);
    }
}
impl Default for CrewClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrewClass = <CrewClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AbstractClass {
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
}
impl AbstractClass {
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = 1_u32;
        (*this).IsRecentlyCreated = 1_u32;
    }
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).Id).write(id);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Id).write(0);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0);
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
pub type LayerType = u8;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_COUNT: LayerType = 2;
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
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
    pub StoredType: *const ObjectTypeClass,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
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
        return (((*this).IsInLimbo) != 0);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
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
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(u32, to_u32)]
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
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
        (&raw mut (*this).Rate).write(0);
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: libc::c_char,
    pub Timer: CDTimerClass_FrameTimerClass_,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write((0 as libc::c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write((0 as libc::c_char));
        (&raw mut (*this).SuspendedMission).write((0 as libc::c_char));
        (&raw mut (*this).MissionQueue).write((0 as libc::c_char));
        (&raw mut (*this).Status).write((0 as libc::c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
    pub unsafe fn Shorten_Mission_Timer(this: *mut Self) {
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Timer, 0_u32)
        });
    }
}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write((0 as libc::c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = <MissionClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct CargoClass {
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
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
impl DefaultConstructibleUnsafe for CargoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = <CargoClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FlasherClass {
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 20],
}
impl FlasherClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).FlashCount).write(0_u32);
        (&raw mut (*this).IsBlushing).write(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 20]);
    }
}
impl DefaultConstructibleUnsafe for FlasherClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FlashCount).write(0_u32);
        (&raw mut (*this).IsBlushing).write(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 20]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (*this).FlashCountPerPlayer[(i) as usize] = 0_u32;
                }
                i.prefix_inc();
            }
        }
    }
}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = <FlasherClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DoorClass {
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_57,
    pub IsToRedraw: u32,
}
impl DoorClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        StageClass::construct_1(&raw mut (*this).Control, x);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
    }
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).IsToRedraw as i32) != (0));
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).IsToRedraw = 0_u32;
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
impl DefaultConstructibleUnsafe for DoorClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(anon_57_IS_CLOSED);
        (&raw mut (*this).IsToRedraw).write(0_u32);
    }
}
impl Default for DoorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DoorClass = <DoorClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct RadioClass {
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut ptr: *mut ::libc::c_void, mut size: i32) {}
    pub unsafe fn Read(this: *mut Self, mut ptr: *mut ::libc::c_void, mut size: i32) -> i32 {
        return (size);
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut ptr: *const ::libc::c_void, mut size: i32) {}
    pub unsafe fn Write(this: *mut Self, mut ptr: *const ::libc::c_void, mut size: i32) -> i32 {
        return (size);
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PathType {
    pub Coord: u32,
    pub Data: i32,
}
impl DefaultConstructibleUnsafe for PathType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Data).write(0);
    }
}
impl Default for PathType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PathType = <PathType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TechnoClass {
    pub Crew: CrewClass,
    pub IsUseless: u32,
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
    pub SaveLoadPadding: [u8; 16],
}
impl TechnoClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CrewClass::construct_1(&raw mut (*this).Crew, x);
        (&raw mut (*this).IsUseless).write(0_u32);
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
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ArmorBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).FirepowerBias);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).IdleTimer, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).IronCurtainCountDown, x);
        (&raw mut (*this).SpiedBy).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write(0_u16);
        CCPtr_HouseClass_::construct_1(&raw mut (*this).House, x);
        (&raw mut (*this).Cloak).write(0_u8);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).CloakingDevice);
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
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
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
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Crew);
        (&raw mut (*this).IsUseless).write(0_u32);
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
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ArmorBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).FirepowerBias);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).IdleTimer, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).IronCurtainCountDown, 0_u32);
        (&raw mut (*this).SpiedBy).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write(0_u16);
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, std::ptr::null_mut());
        (&raw mut (*this).Cloak).write(((0) as CloakType));
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).CloakingDevice);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).CloakDelay, 0_u32);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).SuspendedTarCom).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Arm, 0_u32);
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).ElectricZapDelay).write(0);
        (&raw mut (*this).ElectricZapTarget).write(0_u32);
        (&raw mut (*this).ElectricZapWhich).write(0);
        (&raw mut (*this).PurchasePrice).write(0);
        (&raw mut (*this).IsDiscoveredByPlayerMask).write(0_u32);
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
pub type anon_59 = u32;
pub const anon_59_PATH_RETRY: anon_59 = 10;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FootClass {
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
    pub SaveLoadPadding: [u8; 16],
}
impl FootClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsScanLimited).write(0_u32);
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsNewNavCom).write(0_u32);
        (&raw mut (*this).IsPlanningToLook).write(0_u32);
        (&raw mut (*this).IsDeploying).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).IsUnloading).write(0_u32);
        (&raw mut (*this).IsFormationMove).write(0_u32);
        (&raw mut (*this).IsNavQueueLoop).write(0_u32);
        (&raw mut (*this).IsScattering).write(0_u32);
        (&raw mut (*this).IsMovingOntoBridge).write(0_u32);
        (&raw mut (*this).Speed).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SpeedBias);
        (&raw mut (*this).XFormOffset).write(0_i32);
        (&raw mut (*this).YFormOffset).write(0_i32);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).NavQueue).write([0_u16; 10]);
        CCPtr_TeamClass_::construct_1(&raw mut (*this).Team, x);
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).PathThreshhold).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).PathDelay, x);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).BaseAttackTimer, x);
        (&raw mut (*this).FormationSpeed).write((0 as libc::c_char));
        (&raw mut (*this).FormationMaxSpeed).write(0_u8);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
    pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {
        return ((*this).HeadToCoord);
    }
    pub unsafe fn Fixup_Path(this: *mut Self, mut path: *mut PathType) {}
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsScanLimited).write(0_u32);
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsNewNavCom).write(0_u32);
        (&raw mut (*this).IsPlanningToLook).write(0_u32);
        (&raw mut (*this).IsDeploying).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).IsUnloading).write(0_u32);
        (&raw mut (*this).IsFormationMove).write(0_u32);
        (&raw mut (*this).IsNavQueueLoop).write(0_u32);
        (&raw mut (*this).IsScattering).write(0_u32);
        (&raw mut (*this).IsMovingOntoBridge).write(0_u32);
        (&raw mut (*this).Speed).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SpeedBias);
        (&raw mut (*this).XFormOffset).write(0);
        (&raw mut (*this).YFormOffset).write(0);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).NavQueue).write([0_u16; 10]);
        CCPtr_TeamClass_::construct_2(&raw mut (*this).Team, std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).PathThreshhold).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).PathDelay, 0_u32);
        (&raw mut (*this).TryTryAgain).write(0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).BaseAttackTimer, 0_u32);
        (&raw mut (*this).FormationSpeed).write(((0) as SpeedType));
        (&raw mut (*this).FormationMaxSpeed).write(((0) as MPHType));
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign, copy_constructor, move_constructor)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DriveClass {
    pub IsHarvesting: u32,
    pub IsMoebius: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
}
impl DriveClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsMoebius).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).MoebiusCountDown, x);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_i32);
        (&raw mut (*this).TrackNumber).write(0_i32);
        (&raw mut (*this).TrackIndex).write(0_i32);
    }
    pub unsafe fn Overrun_Square(this: *mut Self, mut cell: i16, mut threaten: bool) {}
}
impl DefaultConstructibleUnsafe for DriveClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsMoebius).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MoebiusCountDown, 0_u32);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0);
        (&raw mut (*this).TrackNumber).write(0);
        (&raw mut (*this).TrackIndex).write(0);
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
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign, copy_constructor, move_constructor)]
pub struct InfantryClass {
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
    pub Comment: CDTimerClass_FrameTimerClass_,
    pub IsTechnician: u32,
    pub IsStoked: u32,
    pub IsProne: u32,
    pub IsBoxing: u32,
    pub StopDriverFrame: i32,
    pub Fear: u8,
    pub SaveLoadPadding: [u8; 32],
}
impl InfantryClass {}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Doing).write(((0) as DoType));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Comment, 0_u32);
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
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign, copy_constructor, move_constructor)]
pub struct BuildingClass {
    pub IsToRebuild: u32,
    pub IsToRepair: u32,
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
    pub CountDown: CDTimerClass_FrameTimerClass_,
    pub BState: i32,
    pub QueueBState: i32,
    pub WhoLastHurtMe: HousesType,
    pub WhomToRepay: u16,
    pub LastStrength: i32,
    pub PlacementDelay: CDTimerClass_FrameTimerClass_,
    pub SaveLoadPadding: [u8; 32],
}
impl BuildingClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (true);
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsToRebuild).write(0_u32);
        (&raw mut (*this).IsToRepair).write(0_u32);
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
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).CountDown, 0_u32);
        (&raw mut (*this).BState).write(0);
        (&raw mut (*this).QueueBState).write(0);
        (&raw mut (*this).WhoLastHurtMe).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).PlacementDelay, 0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_BUILDING;
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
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
    pub unsafe fn construct_2(this: *mut Self, mut type_: OverlayType, mut cell: i16) {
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
    pub IsLeaveMap: u32,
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
        (&raw mut (*this).IsLeaveMap).write(0_u32);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub IniName: [libc::c_char; 24],
    pub AttachCount: i32,
    pub Class: *const TriggerTypeClass,
    pub House: HousesType,
    pub Event: EventType,
    pub Action: libc::c_char,
    pub Name: [libc::c_char; 20],
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).AttachCount).write(0_i32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Event).write(EventType_EVENT_NONE);
        (&raw mut (*this).Action).write((0 as libc::c_char));
        (&raw mut (*this).Name).write([(0 as libc::c_char); 20]);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = ((*this).IniName.as_ptr() as *mut libc::c_char);
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_60(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectTypeClass {
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub GraphicName: [libc::c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 16]);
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
    pub unsafe fn Graphic_Name(this: *const Self) -> *const libc::c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as libc::c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this) });
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 16]);
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).GraphicName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TechnoTypeClass {
    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub IsTwoShooter: u32,
    pub IsBuildable: u32,
    pub IsTransporter: u32,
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
    pub CameoData: *const ::libc::c_void,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Remap).write(0_u8);
        (&raw mut (*this).IsDoubleOwned).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsScanner).write(0_u32);
        (&raw mut (*this).IsNominal).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsTurretEquipped).write(0_u32);
        (&raw mut (*this).IsRepairable).write(0_u32);
        (&raw mut (*this).IsCrew).write(0_u32);
        (&raw mut (*this).IsRemappable).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsSelfHealing).write(0_u32);
        (&raw mut (*this).IsExploding).write(0_u32);
        (&raw mut (*this).IsTwoShooter).write(0_u32);
        (&raw mut (*this).IsBuildable).write(0_u32);
        (&raw mut (*this).IsTransporter).write(0_u32);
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
        (&raw mut (*this).Speed).write((0 as libc::c_char));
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
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Remap).write(0_u8);
        (&raw mut (*this).IsDoubleOwned).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsScanner).write(0_u32);
        (&raw mut (*this).IsNominal).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsTurretEquipped).write(0_u32);
        (&raw mut (*this).IsRepairable).write(0_u32);
        (&raw mut (*this).IsCrew).write(0_u32);
        (&raw mut (*this).IsRemappable).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsSelfHealing).write(0_u32);
        (&raw mut (*this).IsExploding).write(0_u32);
        (&raw mut (*this).IsTwoShooter).write(0_u32);
        (&raw mut (*this).IsBuildable).write(0_u32);
        (&raw mut (*this).IsTransporter).write(0_u32);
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
        (&raw mut (*this).Speed).write((0 as libc::c_char));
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
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {
    pub IsBibbed: u32,
    pub IsFake: u32,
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
    pub Anims: [AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const ::libc::c_void,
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
pub struct UnitTypeClass {
    pub IsGapper: u32,
    pub IsNoFireWhileMoving: u32,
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
)]
pub struct InfantryTypeClass {
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsAvoidingTiberium: u32,
    pub IsDog: u32,
    pub IsBomber: u32,
    pub IsRemapOverride: u32,
    pub OverrideRemap: *const ::libc::c_void,
    pub Pip: PipEnum,
    pub IsEngineer: u32,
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
                IsDog: 0_u32,
                IsBomber: 0_u32,
                IsRemapOverride: 0_u32,
                OverrideRemap: std::ptr::null(),
                Pip: 0_u8,
                IsEngineer: 0_u32,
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct VesselTypeClass {
    pub Type: VesselType,
    pub IsSub: u32,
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BulletTypeClass {
    pub Type: BulletType,
    pub IsAntiGround: u32,
    pub IsAntiAircraft: u32,
    pub IsDropping: u32,
    pub IsSubSurface: u32,
    pub IsInaccurate: u32,
    pub ROT: i32,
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
pub struct OverlayTypeClass {
    pub IsCrate: u32,
    pub IsWall: u32,
    pub IsWooden: u32,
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
impl DefaultConstructibleUnsafe for DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 1024]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ =
                    <DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub unsafe fn ID(this: *const Self, mut object: *const ::libc::c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut UnitClass)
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
    pub unsafe fn Alloc(this: *mut Self) -> *mut ::libc::c_void {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut ::libc::c_void =
            libcc2rs::malloc_unsafe(::std::mem::size_of::<UnitClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut UnitClass);
        (*this).ActiveCount.postfix_inc();
        return (mem);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub unsafe fn Ptr_10(this: *mut Self, mut index: i32) -> *mut UnitTypeClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<UnitTypeClass>() as usize)))
                as isize,
        )) as *mut UnitTypeClass);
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_70 {
    pub Occupy: anon_71,
    pub Composite: u8,
}
impl Default for anon_70 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Zones: [u8; 8],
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
    pub Flag: anon_70,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub SaveLoadPadding: [u8; 28],
}
impl CellClass {
    pub unsafe fn Is_Spot_Free(this: *const Self, mut spot_index: i32) -> bool {
        return (!((((*this).Flag.Composite as i32) & ((1) << (spot_index))) != 0));
    }
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return ((*this).Land);
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Zones).write([0_u8; 8]);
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
        (&raw mut (*this).Flag).write(<anon_70>::default());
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RadarClass {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub UnitShadow: *const ::libc::c_void,
    pub UnitShadowAir: *const ::libc::c_void,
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
    pub IsForwardScan: u32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: *const TechnoTypeClass,
    pub PendingHouse: HousesType,
    pub IsTargettingMode: u32,
    pub IsSellMode: u32,
    pub FadingLight: [u8; 256],
    pub FadingShade: u8,
    pub Layer: [MapClass_LayerList; 8],
    pub Cells: [CellClass; 4096],
    pub SaveLoadPadding: [u8; 1024],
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
        return &mut ((*this).Cells[((unsafe { Coord_Cell_72(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_10(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[((unsafe { Coord_Cell_72(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_17(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Cells[(cell) as usize]);
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).UnitShadow).write(std::ptr::null());
        (&raw mut (*this).UnitShadowAir).write(std::ptr::null());
        (&raw mut (*this).TacPixelX).write(0_i32);
        (&raw mut (*this).TacPixelY).write(0_i32);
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
        (&raw mut (*this).FadingShade).write(0_u8);
        (&raw mut (*this).Layer).write([<MapClass_LayerList>::default(); 8]);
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
    pub IsWoodDestroyer: u32,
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
        (&raw mut (*this).IsWoodDestroyer).write(0_u32);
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
pub struct WarheadTypeClass {
    pub ID: i32,
    pub Modifier: [i32; 16],
    pub SpreadFactor: i32,
    pub IsWallDestroyer: u32,
    pub IsWoodDestroyer: u32,
    pub IsHE: u32,
    pub Damage: i32,
}
impl DefaultConstructibleUnsafe for WarheadTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Modifier).write([0_i32; 16]);
        (&raw mut (*this).SpreadFactor).write(0);
        (&raw mut (*this).IsWallDestroyer).write(0_u32);
        (&raw mut (*this).IsWoodDestroyer).write(0_u32);
        (&raw mut (*this).IsHE).write(0_u32);
        (&raw mut (*this).Damage).write(0_i32);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Modifier[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WeaponTypeClass {
    pub ID: i32,
    pub Attack: i32,
    pub Range: i32,
    pub ROF: i32,
    pub Bullet: *const BulletTypeClass,
    pub WarheadPtr: *const WarheadTypeClass,
    pub IsSupressed: u32,
    pub IsTurboBoosted: u32,
    pub IsElectric: u32,
    pub MaxSpeed: i32,
    pub Anim: AnimType,
    pub Sound: i32,
    pub Burst: i32,
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Attack).write(0);
        (&raw mut (*this).Range).write(0);
        (&raw mut (*this).ROF).write(0);
        (&raw mut (*this).Bullet).write(std::ptr::null());
        (&raw mut (*this).WarheadPtr).write(std::ptr::null());
        (&raw mut (*this).IsSupressed).write(0_u32);
        (&raw mut (*this).IsTurboBoosted).write(0_u32);
        (&raw mut (*this).IsElectric).write(0_u32);
        (&raw mut (*this).MaxSpeed).write(0_i32);
        (&raw mut (*this).Anim).write((0 as libc::c_char));
        (&raw mut (*this).Sound).write(0_i32);
        (&raw mut (*this).Burst).write(0_i32);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct HouseClass_HouseControl {
    pub TechLevel: i32,
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct HouseClass {
    pub ActiveBScan: u32,
    pub ActiveUScan: u32,
    pub UScan: u32,
    pub Capacity: i32,
    pub Tiberium: i32,
    pub FlagHome: i16,
    pub IsStarted: u32,
    pub IsTiberiumShort: u32,
    pub IsBaseBuilding: u32,
    pub HarvestedCredits: u32,
    pub RTTI: RTTIType,
    pub ID: i32,
    pub ActLike: HousesType,
    pub Enemy: HousesType,
    pub IsHuman: u32,
    pub IsPlayerControl: u32,
    pub IsDiscovered: u32,
    pub IsActive: u32,
    pub IsQueuedMovementToggle: u32,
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
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveBScan).write(0_u32);
        (&raw mut (*this).ActiveUScan).write(0_u32);
        (&raw mut (*this).UScan).write(0_u32);
        (&raw mut (*this).Capacity).write(0_i32);
        (&raw mut (*this).Tiberium).write(0_i32);
        (&raw mut (*this).FlagHome).write(0_i16);
        (&raw mut (*this).IsStarted).write(0_u32);
        (&raw mut (*this).IsTiberiumShort).write(0_u32);
        (&raw mut (*this).IsBaseBuilding).write(0_u32);
        (&raw mut (*this).HarvestedCredits).write(0_u32);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_HOUSETYPE);
        (&raw mut (*this).ID).write(-1_i32);
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Enemy).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsPlayerControl).write(0_u32);
        (&raw mut (*this).IsDiscovered).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsQueuedMovementToggle).write(0_u32);
        fixed::construct_1(&raw mut (*this).FirepowerBias, 1);
        fixed::construct_1(&raw mut (*this).GroundspeedBias, 1);
        fixed::construct_1(&raw mut (*this).AirspeedBias, 1);
        fixed::construct_1(&raw mut (*this).ArmorBias, 1);
        fixed::construct_1(&raw mut (*this).ROFBias, 1);
        fixed::construct_1(&raw mut (*this).CostBias, 1);
        fixed::construct_1(&raw mut (*this).BuildSpeedBias, 1);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).Difficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).PointTotal).write(0);
        (&raw mut (*this).UnitsLost).write(0);
        (&raw mut (*this).BuildingsLost).write(0);
        (&raw mut (*this).UnitsKilled).write([0_i32; 20]);
        (&raw mut (*this).BuildingsKilled).write([0_i32; 20]);
        (&raw mut (*this).DestroyedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedUnits).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedInfantry).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedAircraft).write(std::ptr::null_mut());
        (&raw mut (*this).UnitToTeleport).write(0_u16);
        (&raw mut (*this).WhoLastHurtMe).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).BScan).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).Control).write(<HouseClass_HouseControl>::default());
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (*this).UnitsKilled[(i) as usize] = 0;
                    (*this).BuildingsKilled[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
        (*this).DestroyedBuildings = std::ptr::null_mut();
        (*this).DestroyedUnits = std::ptr::null_mut();
        (*this).DestroyedInfantry = std::ptr::null_mut();
        (*this).DestroyedAircraft = std::ptr::null_mut();
        (*this).Control.TechLevel = 0;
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
pub type RulesClass_eHealthBarDisplayMode = u32;
pub const RulesClass_eHealthBarDisplayMode_HB_DAMAGED: RulesClass_eHealthBarDisplayMode = 0;
pub const RulesClass_eHealthBarDisplayMode_HB_ALWAYS: RulesClass_eHealthBarDisplayMode = 1;
pub const RulesClass_eHealthBarDisplayMode_HB_SELECTED: RulesClass_eHealthBarDisplayMode = 2;
pub type RulesClass_eResourceBarDisplayMode = u32;
pub const RulesClass_eResourceBarDisplayMode_RB_SELECTED: RulesClass_eResourceBarDisplayMode = 0;
pub const RulesClass_eResourceBarDisplayMode_RB_ALWAYS: RulesClass_eResourceBarDisplayMode = 1;
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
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
    pub IsAutoCrush: u32,
    pub IsExplosiveHarvester: u32,
    pub IsMineAware: u32,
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
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AVMineDamage).write(0_i32);
        (&raw mut (*this).CrushDistance).write(0_i32);
        (&raw mut (*this).GemValue).write(0_i32);
        (&raw mut (*this).GoldValue).write(0_i32);
        (&raw mut (*this).IQCrush).write(0_i32);
        (&raw mut (*this).IQGuardArea).write(0_i32);
        (&raw mut (*this).OreDumpRate).write(0_i32);
        (&raw mut (*this).TiberiumLongScan).write(0_i32);
        (&raw mut (*this).TiberiumShortScan).write(0_i32);
        (&raw mut (*this).IsAutoCrush).write(0_u32);
        (&raw mut (*this).IsExplosiveHarvester).write(0_u32);
        (&raw mut (*this).IsMineAware).write(0_u32);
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
        (&raw mut (*this).CloakDelay).write(0_i32);
        (&raw mut (*this).BailCount).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ConditionGreen);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ConditionYellow);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ConditionRed);
        (&raw mut (*this).RepairRate).write(0_i32);
        (&raw mut (*this).BaseDefenseDelay).write(0_i32);
        (&raw mut (*this).IsTreeTarget).write(false);
        (&raw mut (*this).IsSmartDefense).write(false);
        (&raw mut (*this).IQContentScan).write(0_i32);
        (&raw mut (*this).SupressRadius).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).NervousBias);
        (&raw mut (*this).TurboBoost).write(0_i32);
        (&raw mut (*this).ExplosionSpread).write(0_i32);
        (&raw mut (*this).SuspendPriority).write(0_i32);
        (&raw mut (*this).RefundPercent).write(0_i32);
        (&raw mut (*this).URepairStep).write(0_i32);
        (&raw mut (*this).URepairPercent).write(0_i32);
        (&raw mut (*this).RepairStep).write(0_i32);
        (&raw mut (*this).RepairPercent).write(0_i32);
        (&raw mut (*this).HealthBarDisplayMode).write(0_u32);
        (&raw mut (*this).ResourceBarDisplayMode).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BuildSpeedBias);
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
pub struct SessionClass_SessionPlayerRecorder_Inner {
    pub ID: HousesType,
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
pub struct SessionClass_SessionPlayerRecorder {
    pub Player: SessionClass_SessionPlayerRecorder_Inner,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Players: DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_,
    pub Type: GameEnum,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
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
    pub IsTruckCrate: u32,
    pub Scenario: i32,
    pub Waypoint: [i32; 26],
    pub FadeTimer: i32,
    pub IsFadingColor: bool,
    pub IsFadingBW: bool,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTruckCrate).write(0_u32);
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).Waypoint).write([0_i32; 26]);
        (&raw mut (*this).FadeTimer).write(0_i32);
        (&raw mut (*this).IsFadingColor).write(false);
        (&raw mut (*this).IsFadingBW).write(false);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicViewPortClass {}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut buffer: *const ::libc::c_void,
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
    pub unsafe fn Get_Graphic_Buffer(this: *const Self) -> *const ::libc::c_void {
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
pub unsafe fn BStart_75(mut bench: i32) {}
pub unsafe fn BEnd_76(mut bench: i32) {}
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
pub struct MissionControlEntry {
    pub IsNoThreat: u32,
    pub IsZombie: u32,
    pub IsRecruitable: u32,
    pub IsRetaliate: u32,
    pub IsParalyzed: u32,
    pub IsScatter: u32,
    pub Rate: i32,
}
impl MissionControlEntry {
    pub unsafe fn Normal_Delay(this: *const Self) -> i32 {
        return (((15) * (60)) * ((*this).Rate));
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
pub struct TeamFormDataStruct {
    pub TeamSpeed: [SpeedType; 8],
    pub TeamMaxSpeed: [MPHType; 8],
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
pub struct ColorRemapEntry {
    pub RemapTable: *const ::libc::c_void,
}
pub unsafe fn Lepton_To_Pixel_87(mut lepton: i32) -> i32 {
    return (lepton);
}
pub static mut Facing32__91: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
});
pub unsafe fn Dir_To_32_92(mut facing: DirType) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32__91))[(facing as u8) as usize]
        as i32);
}
pub unsafe fn Pixel_To_Lepton_93(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((256) / (2)))
        - (if ((pixel) < (0)) { ((256) - (1)) } else { 0 }))
        / (256)) as u16);
}
pub unsafe fn Coord_Add_94(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: i32 = ((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((coord2) >> (16)) & (65535_u32)) as i16) as i32));
    let mut y: i32 =
        (((((coord1) & (65535_u32)) as i16) as i32) + ((((coord2) & (65535_u32)) as i16) as i32));
    return (((((x as u16) as i32) << (16)) | ((y as u16) as i32)) as u32);
}
pub unsafe fn Coord_Snap_95(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) | (8388736_u32));
}
pub unsafe fn XYP_Coord_96(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Pixel_To_Lepton_93(x) }) as i32);
        let _y: i32 = ((unsafe { Pixel_To_Lepton_93(y) }) as i32);
        XY_Coord_97(_x, _y)
    });
}
pub static mut AdjacentCoord__98: std::cell::LazyCell<[u32; 8]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub unsafe fn Adjacent_Cell_99(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_95(
            (unsafe {
                Coord_Add_94(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCoord__98))
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Direction256_100(mut coord1: u32, mut coord2: u32) -> DirType {
    let mut dx: i32 = ((unsafe { Coord_X_101(coord2) }) - (unsafe { Coord_X_101(coord1) }));
    let mut dy: i32 = ((unsafe { Coord_Y_102(coord2) }) - (unsafe { Coord_Y_102(coord1) }));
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
pub unsafe fn Direction_103(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe { Direction256_100(coord1, coord2) });
}
pub unsafe fn Direction_104(mut cell1: i16, mut cell2: i16) -> DirType {
    return (unsafe {
        let _coord1: u32 = (unsafe { Coord_Cell_105(cell1) });
        let _coord2: u32 = (unsafe { Coord_Cell_105(cell2) });
        Direction256_100(_coord1, _coord2)
    });
}
pub unsafe fn Direction_106(mut target: u16) -> DirType {
    let mut t: *mut TechnoClass = (unsafe { As_Techno_107(target) });
    return if !(t).is_null() {
        (unsafe { Direction256_100(0_u32, (*t).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Direction_108(mut object: *const ObjectClass) -> DirType {
    return if !(object).is_null() {
        (unsafe { Direction256_100(0_u32, (*object).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Adjacent_Cell_109(mut cell: i16, mut dir: DirType) -> i16 {
    return (unsafe {
        Coord_Cell_72(
            (unsafe {
                Adjacent_Cell_99(
                    (unsafe { Coord_Cell_105(cell) }),
                    ((((dir as i32) >> (5)) & (7)) as FacingType),
                )
            }),
        )
    });
}
pub unsafe fn Fixed_To_Cardinal_110(mut base: u32, mut fixed: u32) -> u32 {
    return ((0) as u32);
}
pub unsafe fn operator_add_111(mut a: DirType, mut b: DirType) -> DirType {
    return ((((a as i32) + (b as i32)) & (255)) as DirType);
}
pub unsafe fn ABS_112(mut v: i32) -> i32 {
    return if ((v) < (0)) { -v } else { v };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GroundTypeRecorder_GroundEntry {
    pub Cost: [i32; 16],
}
impl DefaultConstructibleUnsafe for GroundTypeRecorder_GroundEntry {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cost).write([0_i32; 16]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Cost[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for GroundTypeRecorder_GroundEntry {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GroundTypeRecorder_GroundEntry =
                    <GroundTypeRecorder_GroundEntry>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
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
impl DefaultConstructibleUnsafe for GroundTypeRecorder {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write(std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: GroundTypeRecorder_GroundEntry =
                <GroundTypeRecorder_GroundEntry>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 24],
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub Type: i32,
    pub IsBib: u32,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IsBib).write(0_u32);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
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
pub struct GameOptionsClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsJurassic: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisceroids: u32,
    pub IsEarlyWin: u32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsJurassic).write(0_u32);
        (&raw mut (*this).IsCaptureTheFlag).write(0_u32);
        (&raw mut (*this).IsVisceroids).write(0_u32);
        (&raw mut (*this).IsEarlyWin).write(0_u32);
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
pub unsafe fn Coord_X_101(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_102(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_178(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_179(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_180(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_97(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_181(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_178(cell) });
        let _y: i32 = (unsafe { Cell_Y_179(cell) });
        XY_Coord_97(_x, _y)
    });
}
pub unsafe fn Coord_Cell_72(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_182(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_101(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_102(coord) }) + (y));
        XY_Coord_97(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_183(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_184(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_172))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_UnitTypeClass_::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_173)),
                (type_ as i32),
            )
        }));
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_174))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_175))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_171))
            [(house as i32) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_177))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, copy_constructor)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(UnitType, to_UnitType)]
pub struct UnitClass {
    pub Class: CCPtr_UnitTypeClass_,
    pub Flagged: HousesType,
    pub IsDumping: u32,
    pub Gold: u32,
    pub Gems: u32,
    pub IsToScatter: u32,
    pub Tiberium: i32,
    pub ShroudBits: u32,
    pub ShroudCenter: i16,
    pub Reload: CDTimerClass_FrameTimerClass_,
    pub SecondaryFacing: FacingClass,
    pub TiberiumUnloadRefinery: u16,
    pub SaveLoadPadding: [u8; 28],
}
impl UnitClass {
    pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn construct_2(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        CCPtr_UnitTypeClass_::construct_2(
            &raw mut (*this).Class,
            (unsafe {
                TFixedIHeapClass_UnitTypeClass_::Ptr_10(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_173)),
                    (classid as i32),
                )
            }),
        );
        (&raw mut (*this).Flagged).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsDumping).write((false as u32));
        (&raw mut (*this).Gold).write(0_u32);
        (&raw mut (*this).Gems).write(0_u32);
        (&raw mut (*this).IsToScatter).write((false as u32));
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).ShroudBits).write(4294967295_u32);
        (&raw mut (*this).ShroudCenter).write(0_i16);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Reload, 0_u32);
        (&raw mut (*this).SecondaryFacing).write((*this).PrimaryFacing);
        (&raw mut (*this).TiberiumUnloadRefinery).write((0_u16));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Reload, 0_u32)
        });
        (unsafe {
            let _techno: *mut TechnoClass = this;
            HouseClass::Tracking_Add(
                &raw mut (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })),
                _techno,
            )
        });
        (*this).Ammo =
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) })).MaxAmmo;
        (*this).IsCloakable =
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsCloakable;
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsAnimating
            != 0)
        {
            (unsafe {
                StageClass::Set_Rate(
                    this,
                    (unsafe {
                        GameOptionsClass::Normalize_Delay(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_157)),
                            3,
                        )
                    }),
                )
            });
        }
        (*this).IsSecondShot = (!(unsafe {
            TechnoTypeClass::Is_Two_Shooter(
                &raw const (*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                })),
            )
        }) as u32);
        (*this).Strength =
            ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxStrength as i16);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_UnitTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).Flagged).write((0 as libc::c_char));
        (&raw mut (*this).IsDumping).write(0_u32);
        (&raw mut (*this).Gold).write(0_u32);
        (&raw mut (*this).Gems).write(0_u32);
        (&raw mut (*this).IsToScatter).write(0_u32);
        (&raw mut (*this).Tiberium).write(0_i32);
        (&raw mut (*this).ShroudBits).write(0_u32);
        (&raw mut (*this).ShroudCenter).write(0_i16);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Reload, x);
        FacingClass::construct_1(&raw mut (*this).SecondaryFacing, x);
        (&raw mut (*this).TiberiumUnloadRefinery).write(0_u16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 28]);
    }
    pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) })).Type;
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"UNITS".as_ptr()).cast_mut();
    }
}
static mut _desired_to_actual_197: std::cell::LazyCell<[DirType; 8]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut _GapShroudXTable_207: std::cell::LazyCell<[i32; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            -1_i32, 0, 1, -2_i32, -1_i32, 0, 1, 2, -2_i32, -1_i32, 0, 1, 2, -2_i32, -1_i32, 0, 1,
            2, -2_i32, -1_i32, 0, 1, 2, -2_i32, -1_i32, 0, 1, 2, -1_i32, 0, 1,
        ]
    });
pub static mut _GapShroudYTable_208: std::cell::LazyCell<[i32; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            -3_i32, -3_i32, -3_i32, -2_i32, -2_i32, -2_i32, -2_i32, -2_i32, -1_i32, -1_i32, -1_i32,
            -1_i32, -1_i32, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3,
        ]
    });
pub unsafe fn Recoil_Adjust_192(mut dir: DirType, x: *mut i32, y: *mut i32) {
    let mut index: i32 = (unsafe { Dir_To_32_92(dir) });
    (*x) +=
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_210))[(index) as usize].X as i32);
    (*y) +=
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_210))[(index) as usize].Y as i32);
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
pub struct anon_209 {
    pub X: i8,
    pub Y: i8,
}
static mut _adjust_210: std::cell::LazyCell<[anon_209; 32]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_209 { X: 0_i8, Y: 1_i8 },
        anon_209 { X: 0_i8, Y: 1_i8 },
        anon_209 { X: 0_i8, Y: 1_i8 },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_209 { X: 1_i8, Y: 0_i8 },
        anon_209 { X: 1_i8, Y: 0_i8 },
        anon_209 { X: 1_i8, Y: 0_i8 },
        anon_209 { X: 1_i8, Y: 0_i8 },
        anon_209 { X: 1_i8, Y: 1_i8 },
        anon_209 { X: 1_i8, Y: 1_i8 },
        anon_209 { X: 1_i8, Y: 1_i8 },
        anon_209 { X: 1_i8, Y: 1_i8 },
        anon_209 { X: 0_i8, Y: 1_i8 },
        anon_209 { X: 0_i8, Y: 1_i8 },
    ]
});
impl UnitClass {
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            DynamicVectorClass_UnitClass_ptr_::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut UnitClass))) });
        }
        return (ptr);
    }
}
impl UnitClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut UnitClass)).IsActive = (false as u32);
        }
        (unsafe {
            DynamicVectorClass_UnitClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                (ptr as *mut UnitClass),
            )
        });
    }
}
impl DestructibleUnsafe for UnitClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_114))
            && (unsafe { CCPtr_UnitTypeClass_::Is_Valid(&raw const (*this).Class) })
        {
            if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team) }) {
                (unsafe {
                    let _unit: *mut UnitClass = this;
                    TeamClass::Remove_2(
                        &raw mut (*(unsafe {
                            CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team)
                        })),
                        _unit,
                    )
                });
                (unsafe {
                    CCPtr_TeamClass_::operator_assign_12(
                        &raw mut (*this).Team,
                        std::ptr::null_mut(),
                    )
                });
            }
            (unsafe {
                let _techno: *mut TechnoClass = this;
                HouseClass::Tracking_Remove(
                    &raw mut (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                    })),
                    _techno,
                )
            });
            'loop_: while (unsafe { CargoClass::Is_Something_Attached(this) }) {
                {
                    let __p = (unsafe { CargoClass::Detach_Object(this) });
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (unsafe { (*this).Limbo() });
        }
        (*this).ID = -1_i32;
    }
}
impl UnitClass {}
impl UnitClass {
    unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_205(1033) }),
                Box::new([]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 47, 5) });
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%03".as_ptr(),
                Box::new([(self.Gems as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 7, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%03".as_ptr(),
                Box::new([(self.Gold as i32).into()]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                13,
                12,
                1,
                (if (self.IsDumping != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { DriveClass::Debug_Dump((self as *const UnitClass).cast_const(), mono) });
    }
}
impl UnitClass {
    unsafe fn Sort_Y(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        return (unsafe { Coord_Add_94(self.Coord, 8388608_u32) });
    }
}
impl UnitClass {
    unsafe fn AI(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((((self.Height) == (0)) && (!(self.IsDumping != 0))) && (!(self.IsDriving != 0)))
            && (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
        }
        (unsafe { DriveClass::AI((self as *mut UnitClass)) });
        if (!(self.IsActive != 0)) || ((self.Height) > (0)) {
            return;
        }
        if ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32)) {
            self.IsHarvesting = (false as u32);
        }
        (unsafe { UnitClass::Firing_AI((self as *mut UnitClass)) });
        if !(self.IsActive != 0) {
            return;
        }
        (unsafe { UnitClass::Rotation_AI((self as *mut UnitClass)) });
        if ((((((!(self.IsTethered != 0)) && (!(self.IsFiring != 0)))
            && (!(self.IsDriving != 0)))
            && (!(self.IsRotating != 0)))
            && (((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))))
            && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
            && (!((unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            self.Coord,
                        )
                    })),
                )
            })
            .is_null()))
        {
            (unsafe { self.Scatter(0_u32, true, true) });
        }
        if (unsafe { UnitClass::Edge_Of_World_AI((self as *mut UnitClass)) }) {
            return;
        }
        (unsafe { UnitClass::Reload_AI((self as *mut UnitClass)) });
        if ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                })),
            )
        }) > (0))
        {
            if ((!(unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) }))
                && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32)))
                && (((unsafe {
                    RadioClass::Transmit_Message_17(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_TRYING_TO_LOAD,
                    )
                }) as i32)
                    != (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
            }
        }
        if ((!(self.IsDumping != 0)) && (!(self.IsDriving != 0)))
            && (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
        }
        if ((self.Cloak as i32) == (CloakType_CLOAKED as i32))
            && ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32))
        {
            (unsafe { TechnoClass::Do_Shimmer((self as *mut UnitClass)) });
        }
        if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsGapper
            != 0)
            && (!(self.IsDriving != 0)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (15)) == (0))
        {
            (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
        }
    }
}
impl UnitClass {
    pub unsafe fn Rotation_AI(this: *mut Self) {
        if (unsafe { Target_Legal_185((*this).TarCom) }) && (!((*this).IsRotating != 0)) {
            let mut dir: DirType = (unsafe { Direction_106((*this).TarCom) });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsTurretEquipped
                != 0)
            {
                (unsafe { FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, dir) });
            } else {
                if (((((*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Speed as i32)
                    == (SpeedType_SPEED_TRACK as i32))
                    && (!(unsafe { Target_Legal_185((*this).NavCom) })))
                    && (!((*this).IsDriving != 0)))
                    && ((unsafe {
                        FacingClass::Difference_13(&raw const (*this).PrimaryFacing, dir)
                    }) != 0)
                {
                    (unsafe { FacingClass::Set_Desired(&raw mut (*this).PrimaryFacing, dir) });
                }
            }
        }
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsRadarEquipped
            != 0)
        {
            (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE_REDRAW) });
            (unsafe {
                let _facing: DirType =
                    ((((unsafe { FacingClass::Current(&raw const (*this).SecondaryFacing) })
                        as i32)
                        + (8)) as DirType);
                FacingClass::Set(&raw mut (*this).SecondaryFacing, _facing)
            });
            (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE_REDRAW) });
        } else {
            (*this).IsRotating = (false as u32);
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsTurretEquipped
                != 0)
            {
                if ((*this).IsTurretLockedDown != 0) {
                    (unsafe {
                        let _facing: DirType =
                            (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) });
                        FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                    });
                }
                if ((unsafe { FacingClass::Is_Rotating(&raw const (*this).SecondaryFacing) }) != 0)
                {
                    (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE_REDRAW) });
                    if ((unsafe {
                        let _rate: i32 = (((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .ROT as i32)
                            + (1));
                        FacingClass::Rotation_Adjust(&raw mut (*this).SecondaryFacing, _rate)
                    }) != 0)
                    {
                        (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE_REDRAW) });
                    }
                    if !((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .IsRadarEquipped
                        != 0)
                    {
                        (*this).IsRotating = ((unsafe {
                            FacingClass::Is_Rotating(&raw const (*this).SecondaryFacing)
                        }) as u32);
                    }
                } else {
                    if (!((*this).IsTurretLockedDown != 0))
                        && (!(unsafe { Target_Legal_185((*this).TarCom) }))
                    {
                        if !(unsafe { Target_Legal_185((*this).NavCom) }) {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Current(&raw const (*this).PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                            });
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe { Direction_106((*this).NavCom) });
                                FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                            });
                        }
                    }
                }
            }
        }
    }
}
impl UnitClass {
    pub unsafe fn Edge_Of_World_AI(this: *mut Self) -> bool {
        if ((((*this).Mission as i32) == (MissionType_MISSION_GUARD as i32))
            && (!(unsafe {
                MapClass::In_Radar_21(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                    (unsafe { Coord_Cell_72((*this).Coord) }),
                )
            })))
            && ((*this).IsLocked != 0)
        {
            if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team) }) {
                (*(unsafe { CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team) }))
                    .IsLeaveMap = (true as u32);
            }
            (unsafe { FootClass::Stun(this) });
            {
                let __p = this;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    pub unsafe fn Reload_AI(this: *mut Self) {
        if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
            == (UnitType_UNIT_V2_LAUNCHER as i32))
            && (((*this).Ammo)
                < ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .MaxAmmo))
        {
            if ((*this).IsDriving != 0) {
                (unsafe {
                    let _set: u32 = (unsafe {
                        CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Reload)
                    })
                    .wrapping_add(1_u32);
                    CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Reload, _set)
                });
            } else {
                if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Reload) })
                    == (0_u32))
                {
                    (*this).Ammo.postfix_inc();
                    if (((*this).Ammo)
                        < ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .MaxAmmo))
                    {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut (*this).Reload,
                                (((15) * (30)) as u32),
                            )
                        });
                    }
                    (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE) });
                }
            }
        }
    }
}
impl UnitClass {
    pub unsafe fn Firing_AI(this: *mut Self) {
        if (unsafe { Target_Legal_185((*this).TarCom) })
            && (!(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .PrimaryWeapon)
                .is_null()))
        {
            let mut primary: i32 = (unsafe {
                let _target: u16 = (*this).TarCom;
                TechnoClass::What_Weapon_Should_I_Use(this, _target)
            });
            let mut ok: FireErrorType = (unsafe {
                let _target: u16 = (*this).TarCom;
                (*(this).cast_const()).Can_Fire(_target, primary)
            });
            'switch: {
                match { (ok as i32) } {
                    __v if __v == (FireErrorType_FIRE_OK as i32) => {
                        if !((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(
                                &raw const (*(this as *mut UnitClass)).Class,
                            )
                        }))
                        .IsFireAnim
                            != 0)
                        {
                            (unsafe { FootClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
                            (*this).IsFiring = (false as u32);
                            (unsafe { FootClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
                        }
                        (unsafe {
                            let _target: u16 = (*this).TarCom;
                            (*this).Fire_At(_target, primary)
                        });
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                        if ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .IsLockTurret
                            != 0)
                            || (((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Type as i32)
                                == (UnitType_UNIT_DEMOTRUCK as i32))
                        {
                            if (!(unsafe { Target_Legal_185((*this).NavCom) }))
                                && (!((*this).IsDriving != 0))
                            {
                                (unsafe {
                                    let _facing: DirType =
                                        (unsafe { Direction_106((*this).TarCom) });
                                    FacingClass::Set_Desired(
                                        &raw mut (*this).PrimaryFacing,
                                        _facing,
                                    )
                                });
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const (*this).PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(
                                        &raw mut (*this).SecondaryFacing,
                                        _facing,
                                    )
                                });
                            }
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe { Direction_106((*this).TarCom) });
                                FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                        (unsafe { FootClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
                        (*this).IsFiring = (false as u32);
                        (unsafe { FootClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
                        (unsafe { TechnoClass::Do_Uncloak(this) });
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
    }
}
impl UnitClass {
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_NEED_REPAIR as i32) => {
                    if ((!(self.IsDriving != 0)) && (!(unsafe { Target_Legal_185(self.NavCom) })))
                        && (({
                            let mut __tmp_37: fixed = <fixed>::zero_init();
                            (unsafe {
                                fixed::operator_ge_37(
                                    &(*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(
                                                (self as *mut UnitClass),
                                                &raw mut __tmp_37,
                                            )
                                        });
                                        &mut __tmp_37
                                    }),
                                    1,
                                )
                            })
                        }) && ((((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            != (UnitType_UNIT_MINELAYER as i32))
                            || ((self.Ammo)
                                >= ((*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .MaxAmmo))))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    if (((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })),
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
                        }))
                    {
                        return (RadioMessageType_RADIO_STATIC);
                    }
                    if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                        < (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_BACKUP_NOW as i32) => {
                    (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                    if (!(self.IsRotating != 0))
                        && (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                            as i32)
                            != (DirType_DIR_W as i32))
                    {
                        (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), DirType_DIR_W) });
                    } else {
                        if !(self.IsDriving != 0) {
                            let whom: *mut TechnoClass = (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut UnitClass))
                            });
                            if (self.IsTethered != 0) && (!((whom).is_null())) {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*whom)) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                    && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                                {
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_16(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_IM_IN,
                                            whom,
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_ROGER as i32))
                                    {
                                        (unsafe {
                                            RadioClass::Transmit_Message_16(
                                                (self as *mut UnitClass),
                                                RadioMessageType_RADIO_UNLOADED,
                                                whom,
                                            )
                                        });
                                    }
                                }
                            }
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                        == (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }))
                    {
                        (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if (self.IsDriving != 0) || (unsafe { Target_Legal_185(self.NavCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) })
                        != (from))
                    {
                        if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                            >= (unsafe {
                                TechnoTypeClass::Max_Passengers(
                                    &raw const (*(unsafe {
                                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                    })),
                                )
                            }))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }) {
                            (unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    from,
                                )
                            });
                        } else {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    if ((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })),
                        )
                    }) > (0))
                        && ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                            < (unsafe {
                                TechnoTypeClass::Max_Passengers(
                                    &raw const (*(unsafe {
                                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                    })),
                                )
                            }))
                    {
                        (unsafe {
                            FootClass::Receive_Message(
                                (self as *mut UnitClass),
                                from,
                                message,
                                param,
                            )
                        });
                        if ((!(self.IsDriving != 0)) && (!(self.IsRotating != 0)))
                            && (!(self.IsTethered != 0))
                        {
                            if (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let cell: i16 = 0_i16;
                                let dir: DirType =
                                    (unsafe { self.Desired_Load_Dir(from, &mut cell) });
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        RadioClass::Transmit_Message_16(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_198(cell) }) as i32);
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    if (((unsafe {
                                        UnitClass::to_UnitType(
                                            &raw const (*(self as *mut UnitClass)),
                                        )
                                    }) as i32)
                                        == (UnitType_UNIT_APC as i32))
                                    {
                                        if (self.IsRotating != 0) {
                                            if !(unsafe {
                                                DoorClass::Is_Door_Closed((self as *mut UnitClass))
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Close_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        } else {
                                            if !(unsafe {
                                                DoorClass::Is_Door_Open((self as *mut UnitClass))
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Open_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_15(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            param,
                                            from,
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        if (((unsafe {
                                            UnitClass::to_UnitType(
                                                &raw const (*(self as *mut UnitClass)),
                                            )
                                        }) as i32)
                                            != (UnitType_UNIT_APC as i32))
                                            || (unsafe {
                                                DoorClass::Is_Door_Open((self as *mut UnitClass))
                                            })
                                        {
                                            (*param) = ((unsafe {
                                                ObjectClass::As_Target((self as *mut UnitClass))
                                            })
                                                as i32);
                                            (unsafe {
                                                RadioClass::Transmit_Message_17(
                                                    (self as *mut UnitClass),
                                                    RadioMessageType_RADIO_TETHER,
                                                )
                                            });
                                            if (((unsafe {
                                                RadioClass::Transmit_Message_15(
                                                    (self as *mut UnitClass),
                                                    RadioMessageType_RADIO_MOVE_HERE,
                                                    param,
                                                    from,
                                                )
                                            })
                                                as i32)
                                                != (RadioMessageType_RADIO_ROGER as i32))
                                            {
                                                (unsafe {
                                                    RadioClass::Transmit_Message_16(
                                                        (self as *mut UnitClass),
                                                        RadioMessageType_RADIO_OVER_OUT,
                                                        from,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    TechnoClass::Unselect(
                                                        &raw mut (*(unsafe {
                                                            RadioClass::Contact_With_Whom(
                                                                (self as *mut UnitClass),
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
                    if (((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .IsToHarvest
                        != 0)
                        && (unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }))
                        && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    {
                        let contact: *mut TechnoClass =
                            (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(contact as *mut BuildingClass)),
                                    StructType_STRUCT_REFINERY,
                                )
                            })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                            self.TarCom =
                                (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    return (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_RETURN as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut UnitClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {}
            }
        };
        return (unsafe {
            FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
        });
    }
}
impl UnitClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        dir = (unsafe { Facing_Dir_188((unsafe { Dir_Facing_189(dir) })) });
        if (unsafe { FootClass::Unlimbo((self as *mut UnitClass), coord, dir) }) {
            self.SecondaryFacing = {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                FacingClass::construct_2(&raw mut __v, dir);
                __v
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .UScan),
            ) {
                (__tmp_38, __tmp_39) => {
                    (*__tmp_39) = (((*__tmp_39) as i64) | __tmp_38) as u32;
                }
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ActiveUScan),
            ) {
                (__tmp_40, __tmp_41) => {
                    (*__tmp_41) = (((*__tmp_41) as i64) | __tmp_40) as u32;
                }
            };
            if (self.IsCloakable != 0) && (!(self.IsLocked != 0)) {
                self.Cloak = CloakType_CLOAKED;
            }
            (unsafe { StageClass::Set_Rate((self as *mut UnitClass), 0) });
            (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
        forced: bool,
    ) -> ResultType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let res: ResultType = ResultType_RESULT_NONE;
        let select: bool =
            (unsafe { ObjectClass::Is_Selected_By_Player((self as *mut UnitClass)) });
        res = (unsafe {
            FootClass::Take_Damage(
                (self as *mut UnitClass),
                damage,
                distance,
                warhead,
                source,
                forced,
            )
        });
        if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
            (unsafe {
                FootClass::Death_Announcement((self as *mut UnitClass), (source).cast_const())
            });
            (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
            if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .Explosion as i32)
                != (AnimType_ANIM_NONE as i32))
            {
                let anim: AnimType =
                    (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Explosion;
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_V2_LAUNCHER as i32))
                    && (self.Ammo != 0)
                {
                    anim = AnimType_ANIM_NAPALM3;
                }
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(__p, anim, self.Coord);
                    __p
                };
                if ((self.Tiberium) > (0))
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                        .IsExplosiveHarvester
                        != 0)
                {
                    (unsafe {
                        let _coord: u32 = self.Coord;
                        let _damage: i32 = ((unsafe {
                            UnitClass::Credit_Load((self as *mut UnitClass).cast_const())
                        }) + ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MaxStrength as i32));
                        let _source: *mut TechnoClass = (self as *mut UnitClass);
                        Wide_Area_Damage_195(
                            _coord,
                            ((256) + ((256) / (2))),
                            _damage,
                            _source,
                            WarheadType_WARHEAD_HE,
                        )
                    });
                }
                if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .MaxStrength as i32)
                    > (400))
                {
                    (unsafe { Shake_The_Screen_196(3, ((unsafe { self.Owner() }) as u32)) });
                    if (!(source).is_null())
                        && (((unsafe { self.Owner() }) as i32)
                            != ((unsafe { (*(source).cast_const()).Owner() }) as i32))
                    {
                        (unsafe {
                            Shake_The_Screen_196(
                                3,
                                ((unsafe { (*(source).cast_const()).Owner() }) as u32),
                            )
                        });
                    }
                }
            }
            let cell: i16 = (unsafe {
                Coord_Cell_72((unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }))
            });
            (unsafe { FootClass::Mark((self as *mut UnitClass), MarkType_MARK_UP) });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrew
                != 0)
                && ((unsafe {
                    TechnoTypeClass::Max_Passengers(
                        &raw const (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        })),
                    )
                }) == (0))
            {
                if (unsafe { Percent_Chance_187(50) }) {
                    let i: *mut InfantryClass = std::ptr::null_mut();
                    if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .PrimaryWeapon)
                        .is_null()
                    {
                        i = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_C1,
                                (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !((i).is_null()) {
                            (*i).IsTechnician = (true as u32);
                        }
                    } else {
                        i = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                    }
                    if !((i).is_null()) {
                        if (unsafe { FootClass::Unlimbo(&raw mut (*i), self.Coord, DirType_DIR_N) })
                        {
                            (*i).Strength = ((unsafe {
                                Random_Pick_184(5, (((*(*i).Class).MaxStrength as i32) / (2)))
                            }) as i16);
                            (unsafe { ObjectClass::Scatter_31(&raw mut (*i), 0_u32, true) });
                            if !((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            }))
                            .IsHuman
                                != 0)
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*i),
                                        MissionType_MISSION_HUNT,
                                    )
                                });
                            } else {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*i),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                            }
                            if select {
                                (unsafe { TechnoClass::Select(&raw mut (*i), false) });
                            }
                        } else {
                            {
                                let __p = i;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            } else {
                'loop_: while (unsafe {
                    CargoClass::Is_Something_Attached((self as *mut UnitClass))
                }) {
                    let object: *mut FootClass =
                        (unsafe { CargoClass::Detach_Object((self as *mut UnitClass)) });
                    if (object).is_null() {
                        break;
                    }
                    if (unsafe { ObjectClass::Is_Infantry(&raw const (*object)) })
                        && (unsafe {
                            FootClass::Unlimbo(&raw mut (*object), self.Coord, DirType_DIR_N)
                        })
                    {
                        (unsafe { TechnoClass::Look(&raw mut (*object), false) });
                        (unsafe { ObjectClass::Scatter_31(&raw mut (*object), 0_u32, true) });
                        if select {
                            (unsafe { TechnoClass::Select(&raw mut (*object), false) });
                        }
                    } else {
                        (unsafe { TechnoClass::Record_The_Kill(&raw mut (*object), source) });
                        {
                            let __p = object;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126)).IsTruckCrate != 0)
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_TRUCK as i32))
            {
                cell = (unsafe {
                    TechnoClass::Nearby_Location((self as *mut UnitClass), std::ptr::null(), 0)
                });
                if ((cell as i32) != (0)) {
                    {
                        let __p: *mut OverlayClass =
                            Box::leak(Box::new(<OverlayClass>::zero_init()));
                        OverlayClass::construct_2(__p, OverlayType_OVERLAY_WOOD_CRATE, cell);
                        __p
                    };
                }
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                if !(unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House) })
                    .is_null()
                {
                    (unsafe {
                        HouseClass::Check_Pertinent_Structures(
                            &raw mut (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })),
                        )
                    });
                }
            }
            {
                let __p = (self as *mut UnitClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        } else {
            if ({
                let mut __tmp_42: fixed = <fixed>::zero_init();
                (unsafe {
                    PartiallyOrderedWithUnsafe::less_equal(
                        &(*{
                            (unsafe {
                                ObjectClass::Health_Ratio(
                                    (self as *mut UnitClass),
                                    &raw mut __tmp_42,
                                )
                            });
                            &mut __tmp_42
                        }),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).ConditionYellow,
                    )
                })
            }) && (!(self.IsAnimAttached != 0))
            {
                if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_ANT1 as i32))
                    && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        != (UnitType_UNIT_ANT2 as i32)))
                    && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        != (UnitType_UNIT_ANT3 as i32))
                {
                    let anim: *mut AnimClass = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_SMOKE_M,
                            (unsafe {
                                Coord_Add_94(self.Coord, (unsafe { XYP_Coord_96(0, -8_i32) }))
                            }),
                        );
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To(&raw mut (*anim), (self as *mut UnitClass))
                        });
                    }
                }
            }
            if ((((!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }))
                && (!((source).is_null())))
                && (!(self.IsTethered != 0)))
                && (!(unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (source).cast_const(),
                    )
                })))
                && ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsHuman
                    != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IsAutoCrush
                        != 0))
            {
                if (unsafe {
                    UnitClass::Should_Crush_It(
                        (self as *mut UnitClass).cast_const(),
                        (source).cast_const(),
                    )
                }) {
                    (unsafe {
                        self.Assign_Destination(
                            (unsafe { ObjectClass::As_Target(&raw const (*source)) }),
                        )
                    });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                } else {
                    if ((((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_HARVESTER as i32))
                        && ((unsafe { self.Pip_Count() }) != 0))
                        && ({
                            let mut __tmp_43: fixed = <fixed>::zero_init();
                            (unsafe {
                                PartiallyOrderedWithUnsafe::less_equal(
                                    &(*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(
                                                (self as *mut UnitClass),
                                                &raw mut __tmp_43,
                                            )
                                        });
                                        &mut __tmp_43
                                    }),
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                        .ConditionYellow,
                                )
                            })
                        })
                    {
                        let building: *mut BuildingClass = (unsafe {
                            TechnoClass::Find_Docking_Bay(
                                (self as *mut UnitClass),
                                StructType_STRUCT_REFINERY,
                                false,
                            )
                        });
                        if (!((building).is_null()))
                            && (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    building,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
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
                && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsHuman
                    != 0)))
                && (!(source).is_null())
            {
                (unsafe {
                    TechnoClass::Base_Is_Attacked((self as *mut UnitClass), (source).cast_const())
                });
            }
        }
        return (res);
    }
}
impl UnitClass {
    unsafe fn Active_Click_With_40(&mut self, action: ActionType, object: *mut ObjectClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((action as i32) != ((unsafe { self.What_Action_39((object).cast_const()) }) as i32)) {
            action = (unsafe { self.What_Action_39((object).cast_const()) });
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
                        break 'switch;
                    }
                }
            };
        }
        if ((object) == (self as *mut UnitClass))
            && ((action as i32) == (ActionType_ACTION_NOMOVE as i32))
        {
            return;
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
        } else {
            (unsafe { FootClass::Active_Click_With_18((self as *mut UnitClass), action, object) });
        }
    }
}
impl UnitClass {
    unsafe fn Active_Click_With_41(&mut self, action: ActionType, cell: i16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
        } else {
            (unsafe { FootClass::Active_Click_With_19((self as *mut UnitClass), action, cell) });
        }
    }
}
impl UnitClass {
    unsafe fn Player_Assign_Mission(
        &mut self,
        mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((mission as i32) == (MissionType_MISSION_HARVEST as i32)) {
            self.ArchiveTarget = (0_u16);
        } else if ((mission as i32) == (MissionType_MISSION_ENTER as i32)) {
            let building: *mut BuildingClass =
                (unsafe { TechnoClass::As_Building(destination, true) });
            if ((!((building).is_null()))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*building), StructType_STRUCT_REFINERY)
                }))
                && (unsafe { RadioClass::In_Radio_Contact(&raw const (*building)) })
            {
                (unsafe {
                    RadioClass::Transmit_Message_17(
                        &raw mut (*building),
                        RadioMessageType_RADIO_OVER_OUT,
                    )
                });
            }
        }
        (unsafe {
            TechnoClass::Player_Assign_Mission(
                (self as *mut UnitClass),
                mission,
                target,
                destination,
            )
        });
    }
}
impl UnitClass {
    unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let order: MissionType = MissionType_MISSION_GUARD;
        if (self.IsToScatter != 0) {
            self.IsToScatter = (false as u32);
            (unsafe { self.Scatter(0_u32, true, false) });
        }
        if ((self.Mission as i32) == (MissionType_MISSION_MOVE as i32))
            && (!(unsafe { Target_Legal_185(self.NavCom) }))
        {
            (unsafe {
                RadioClass::Transmit_Message_17(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_OVER_OUT,
                )
            });
        }
        (unsafe { FootClass::Handle_Navigation_List((self as *mut UnitClass)) });
        if (unsafe { Target_Legal_185(self.NavCom) }) {
            order = MissionType_MISSION_MOVE;
        } else {
            if !(unsafe { TechnoClass::Is_Weapon_Equipped((self as *mut UnitClass)) }) {
                if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsToHarvest
                    != 0)
                {
                    if ((!(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }))
                        && ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32)))
                        && ((self.MissionQueue as i32) != (MissionType_MISSION_HARVEST as i32))
                    {
                        if ((initial)
                            || (!((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            }))
                            .IsHuman
                                != 0)))
                            || (((unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            self.Coord,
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
                        (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16)) });
                        (unsafe { self.Assign_Destination((0_u16)) });
                    } else {
                        return;
                    }
                } else {
                    if (((self.IsALoaner != 0)
                        && ((unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }) > (0)))
                        && (unsafe { CargoClass::Is_Something_Attached((self as *mut UnitClass)) }))
                        && (!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }))
                    {
                        order = MissionType_MISSION_UNLOAD;
                    } else {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_MAD as i32))
                            && ((self.Mission as i32) == (MissionType_MISSION_UNLOAD as i32))
                        {
                            order = MissionType_MISSION_UNLOAD;
                        } else {
                            order = MissionType_MISSION_GUARD;
                            (unsafe {
                                TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16))
                            });
                            (unsafe { self.Assign_Destination((0_u16)) });
                        }
                    }
                }
            } else {
                if ((((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize]
                        .IsParalyzed
                        != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize]
                        .IsZombie
                        != 0)
                {
                    return;
                }
                if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IQ)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IQGuardArea))
                    || (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                {
                    order = MissionType_MISSION_GUARD;
                } else {
                    order = MissionType_MISSION_GUARD_AREA;
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut UnitClass), order) });
    }
}
impl UnitClass {
    pub unsafe fn Goto_Clear_Spot(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        (unsafe { FootClass::Mark(this, MarkType_MARK_UP) });
        if (!(unsafe { Target_Legal_185((*this).NavCom) }))
            && ((unsafe {
                TechnoTypeClass::Legal_Placement(
                    &raw const (*(unsafe {
                        BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                    })),
                    ((unsafe {
                        Adjacent_Cell_99(
                            ((unsafe {
                                Coord_Cell_72((unsafe { ObjectClass::Center_Coord(this) }))
                            }) as u32),
                            FacingType_FACING_NW,
                        )
                    }) as i16),
                )
            }) != 0)
        {
            (unsafe { FootClass::Mark(this, MarkType_MARK_DOWN) });
            return (true);
        }
        if !(unsafe { Target_Legal_185((*this).NavCom) }) {
            let mut ptr: *mut i32 = std::ptr::null_mut();
            ptr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _offsets_211))[(0) as usize]
                as *mut i32);
            'loop_: while ((*ptr) != 0) {
                let mut cell: i16 = ((((unsafe { Coord_Cell_72((*this).Coord) }) as i32)
                    + (*ptr.postfix_inc())) as i16);
                let mut check_cell: i16 =
                    ((unsafe { Adjacent_Cell_99((cell as u32), FacingType_FACING_NW) }) as i16);
                if ((unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                        })),
                        check_cell,
                    )
                }) != 0)
                {
                    (unsafe { (*this).Assign_Destination((unsafe { As_Target_198(cell) })) });
                    break;
                }
            }
        }
        (unsafe { FootClass::Mark(this, MarkType_MARK_DOWN) });
        if (!(unsafe { Target_Legal_185((*this).NavCom) }))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .IsHuman
                != 0))
        {
            (unsafe { (*this).Scatter(0_u32, false, false) });
        }
        return (false);
    }
}
static mut _offsets_211: std::cell::LazyCell<[i32; 37]> = std::cell::LazyCell::new(|| unsafe {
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
});
impl UnitClass {
    pub unsafe fn Try_To_Deploy(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if (!(unsafe { Target_Legal_185((*this).NavCom) })) && (!((*this).IsRotating != 0)) {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                (unsafe { FootClass::Mark(this, MarkType_MARK_UP) });
                let mut cell: i16 = (unsafe {
                    Coord_Cell_72(
                        (unsafe {
                            Adjacent_Cell_99(
                                (unsafe { ObjectClass::Center_Coord(this) }),
                                FacingType_FACING_NW,
                            )
                        }),
                    )
                });
                if !((unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                        })),
                        cell,
                    )
                }) != 0)
                {
                    if (unsafe {
                        let _lvalue: *mut HouseClass =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121));
                        operator_eq_54(_lvalue, &(*this).House)
                    }) {
                        (unsafe { Speak_204(VoxType_VOX_DEPLOY) });
                    }
                    if !((*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                    }))
                    .IsHuman
                        != 0)
                    {
                        (unsafe {
                            BuildingTypeClass::Flush_For_Placement(
                                &raw const (*(unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                                })),
                                cell,
                                (unsafe {
                                    CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                                }),
                            )
                        });
                    }
                    (unsafe { FootClass::Mark(this, MarkType_MARK_DOWN) });
                    (*this).IsDeploying = (false as u32);
                    return (false);
                }
                (unsafe { FootClass::Mark(this, MarkType_MARK_DOWN) });
                if (((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }) as i32)
                    != (DirType_DIR_SW as i32))
                {
                    (unsafe { DriveClass::Do_Turn(this, DirType_DIR_SW) });
                    (*this).IsDeploying = (true as u32);
                    return (true);
                }
                (unsafe { FootClass::Mark(this, MarkType_MARK_UP) });
                let mut building: *mut BuildingClass = {
                    let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
                    BuildingClass::construct_1(
                        __p,
                        StructType_STRUCT_CONST,
                        (*(*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        }))
                        .Class)
                            .House,
                    );
                    __p
                };
                if !((building).is_null()) {
                    if (unsafe {
                        BuildingClass::Unlimbo(
                            &raw mut (*building),
                            (unsafe { Adjacent_Cell_99((*this).Coord, FacingType_FACING_NW) }),
                        )
                    }) {
                        if (unsafe {
                            CCPtr_HouseClass_::operator_eq_10(
                                &raw const (*building).House,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                            )
                        }) {
                            (unsafe {
                                Sound_Effect_199(75, (unsafe { ObjectClass::Center_Coord(this) }))
                            });
                        } else {
                            (*building).IsToRebuild = (true as u32);
                            (*building).IsToRepair = (true as u32);
                        }
                        (unsafe {
                            TechnoClass::Revealed(
                                &raw mut (*building),
                                (unsafe {
                                    CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                                }),
                            )
                        });
                        (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        }))
                        .IsStarted = (true as u32);
                        {
                            let mut __tmp_44: fixed = <fixed>::zero_init();
                            (*building).Strength = ((unsafe {
                                fixed::operator_mul_16(
                                    &(*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(this, &raw mut __tmp_44)
                                        });
                                        &mut __tmp_44
                                    }),
                                    ((*(*building).Class).MaxStrength as i32),
                                )
                            }) as i16)
                        };
                        (unsafe { FootClass::Stun(this) });
                        if ((*this).IsMoebius != 0)
                            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126))
                                .IsFadingColor))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126)).IsFadingBW =
                                false;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126))
                                .IsFadingColor = true;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126)).FadeTimer =
                                10;
                        }
                        {
                            let __p = this;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        return (true);
                    } else {
                        {
                            let __p = building;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                }
                (unsafe { FootClass::Mark(this, MarkType_MARK_DOWN) });
                (*this).IsDeploying = (false as u32);
            }
        }
        return (false);
    }
}
impl UnitClass {
    unsafe fn Per_Cell_Process(&mut self, why: PCPType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
        let house: HousesType = (0 as libc::c_char);
        if ((why as i32) == (PCPType_PCP_END as i32))
            || ((why as i32) == (PCPType_PCP_ROTATION as i32))
        {
            if (self.IsDeploying != 0) {
                (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
                if !(self.IsActive != 0) {
                    return;
                }
            }
        }
        (unsafe { BStart_75(8) });
        if ((why as i32) == (PCPType_PCP_END as i32)) {
            let whom: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if (self.IsTethered != 0) && (!((whom).is_null())) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*whom)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32))
                    && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                {
                    if ((whom)
                        == (unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        (((cell as i32) - ((1) << (6))) as i16),
                                    )
                                })),
                            )
                        }))
                    {
                        'switch: {
                            match {
                                ((unsafe {
                                    RadioClass::Transmit_Message_16(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_IM_IN,
                                        whom,
                                    )
                                }) as i32)
                            } {
                                __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                    break 'switch;
                                }
                                __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                    break 'switch;
                                }
                                _ => {
                                    (unsafe { self.Scatter(0_u32, true, false) });
                                    break 'switch;
                                }
                            }
                        };
                    }
                }
            }
            let techno: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if ((((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                && (!(techno).is_null()))
                && (((unsafe { Coord_Cell_72(self.Coord) }) as i32)
                    == ((unsafe { Coord_Cell_72((*techno).Coord) }) as i32)))
                && ((techno) == (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) }))
            {
                if (((unsafe {
                    RadioClass::Transmit_Message_17(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_IM_IN,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ATTACH as i32))
                {
                    (unsafe { self.Limbo() });
                    (unsafe { CargoClass::Attach(&raw mut (*techno), (self as *mut UnitClass)) });
                }
                (unsafe { BEnd_76(8) });
                return;
            }
            if ((self.IsTethered != 0)
                && (((self.Mission as i32) != (MissionType_MISSION_ENTER as i32))
                    || ((!((unsafe { TechnoClass::As_Techno_2(self.NavCom, true) }).is_null()))
                        && ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) })
                            != (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) })))))
                && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
            {
                if (!((unsafe {
                    CellClass::Cell_Building(
                        &raw const (*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                self.Coord,
                            )
                        })),
                    )
                })
                .is_null()))
                    && (!(unsafe { Target_Legal_185(self.NavCom) }))
                {
                    (unsafe { self.Scatter(0_u32, true, true) });
                } else {
                    let contact: *mut TechnoClass =
                        (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
                    if (((unsafe {
                        RadioClass::Transmit_Message_17(
                            (self as *mut UnitClass),
                            RadioMessageType_RADIO_UNLOADED,
                        )
                    }) as i32)
                        == (RadioMessageType_RADIO_RUN_AWAY as i32))
                    {
                        if (((((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_HARVESTER as i32))
                            && (!(contact).is_null()))
                            && (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) })
                                as i32)
                                == (RTTIType_RTTI_BUILDING as i32)))
                            && (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*(contact as *mut BuildingClass)),
                                    StructType_STRUCT_REPAIR,
                                )
                            })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                        } else if !(unsafe { Target_Legal_185(self.NavCom) }) {
                            (unsafe { self.Scatter(0_u32, true, false) });
                        } else {
                            let techno: *mut TechnoClass =
                                (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) });
                            if !((techno).is_null()) {
                                (unsafe {
                                    RadioClass::Transmit_Message_16(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_DOCKING,
                                        techno,
                                    )
                                });
                            }
                        }
                    } else {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_HARVESTER as i32))
                        {
                            if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut UnitClass),
                                        MissionType_MISSION_HARVEST,
                                    )
                                });
                                (unsafe {
                                    let _target: u16 = self.ArchiveTarget;
                                    self.Assign_Destination(_target)
                                });
                                self.ArchiveTarget = (0_u16);
                            } else {
                                if !(unsafe { Target_Legal_185(self.NavCom) }) {
                                    (unsafe { self.Scatter(0_u32, true, false) });
                                }
                            }
                        }
                    }
                }
            }
            if (unsafe { UnitClass::Edge_Of_World_AI((self as *mut UnitClass)) }) {
                (unsafe { BEnd_76(8) });
                return;
            }
            if (self.IsPlanningToLook != 0) {
                self.IsPlanningToLook = (false as u32);
                (unsafe { TechnoClass::Look((self as *mut UnitClass), false) });
            } else {
                (unsafe { TechnoClass::Look((self as *mut UnitClass), true) });
            }
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsGapper
                != 0)
                && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsPlayerControl
                    != 0))
            {
                (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
            }
            if !(self.IsDumping != 0) {
                (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
            }
            if (!(unsafe { Target_Legal_185(self.NavCom) }))
                && ((self.Path[(0) as usize] as i32) == (FacingType_FACING_NONE as i32))
            {
                if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsNoFireWhileMoving
                    != 0)
                {
                    (unsafe {
                        let _set: u32 = (((unsafe {
                            TechnoClass::Rearm_Delay((self as *mut UnitClass), true, 0)
                        }) / (4)) as u32);
                        CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut self.Arm, _set)
                    });
                }
            }
            if ((self.Flagged as i32) == (HousesType_HOUSE_NONE as i32)) {
                if ((*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        cell,
                    )
                }))
                .IsFlagged
                    != 0)
                    && (!(unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*(unsafe {
                                MapClass::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_119,
                                    )),
                                    cell,
                                )
                            }))
                            .Owner,
                        )
                    }))
                {
                    (unsafe {
                        HouseClass::Flag_Attach_3(
                            &raw mut (*(unsafe {
                                HouseClass::As_Pointer(
                                    (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            cell,
                                        )
                                    }))
                                    .Owner,
                                )
                            })),
                            (self as *mut UnitClass),
                            false,
                        )
                    });
                }
            }
            if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
                if (!(self.IsOwnedByPlayer != 0))
                    && ((self.Flagged as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)))
                            .Class)
                            .House as i32))
                {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
                        let _range: i32 = (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .SightRange;
                        let _house: *mut HouseClass = (unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House)
                        });
                        MapClass::Sight_From(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            _cell,
                            _range,
                            _house,
                            true,
                        )
                    });
                }
                if ((cell as i32)
                    == ((*(unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) })).FlagHome
                        as i32))
                {
                    house = self.Flagged;
                    (unsafe {
                        HouseClass::Flag_Remove(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                            (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) }),
                            true,
                        )
                    });
                    (unsafe {
                        HouseClass::Flag_To_Die(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                        )
                    });
                }
            }
            let bldng: *mut BuildingClass = (unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            cell,
                        )
                    })),
                )
            });
            if ((!((bldng).is_null()))
                && ((unsafe {
                    BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_AVMINE)
                }) || (unsafe {
                    BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_APMINE)
                })))
                && (!(unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*bldng).House)
                        })
                        .cast_const()),
                        (self as *mut UnitClass),
                    )
                }))
            {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_MINELAYER as i32))
                    || (unsafe {
                        let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                        WeaklyEqualityComparableWithUnsafe::not_equal(
                            &raw const (*bldng).House,
                            _rvalue,
                        )
                    })
                {
                    let blcoord: u32 = (unsafe { ObjectClass::Center_Coord(&raw const (*bldng)) });
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_1(__p, AnimType_ANIM_MINE_EXP1, blcoord);
                        __p
                    };
                    if (unsafe {
                        BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_AVMINE)
                    }) {
                        let damage: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).AVMineDamage;
                        (unsafe {
                            self.Take_Damage(
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                false,
                            )
                        });
                    } else {
                        let damage: i32 = 10;
                        (unsafe {
                            self.Take_Damage(
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                false,
                            )
                        });
                    }
                    {
                        let __p = bldng;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    if !(self.IsActive != 0) {
                        (unsafe { BEnd_76(8) });
                        return;
                    }
                }
            }
            let land: LandType = (unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            self.Coord,
                        )
                    })),
                )
            });
            if ((!(self.IsDriving != 0)) && (self.IsMovingOntoBridge != 0))
                && ((((land as i32) == (LandType_LAND_ROCK as i32))
                    || ((land as i32) == (LandType_LAND_WATER as i32)))
                    || ((land as i32) == (8)))
            {
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(
                        __p,
                        (unsafe {
                            Combat_Anim_206((self.Strength as i32), WarheadType_WARHEAD_AP, land)
                        }),
                        self.Coord,
                    );
                    __p
                };
                let damage: i32 = (self.Strength as i32);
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
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass);
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrusher
            != 0)
            && (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
        {
            let optr: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if ((*optr).IsCrushable != 0) {
                if (((*optr).Type as i32) == (OverlayType_OVERLAY_SANDBAG_WALL as i32)) {
                    (unsafe {
                        Sound_Effect_199(
                            33,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                } else {
                    (unsafe {
                        Sound_Effect_199(
                            106,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                }
                (unsafe { CellClass::Reduce_Wall(&raw mut (*cellptr), -1_i32) });
            }
        }
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
            self.Overrun_Square(_cell, false)
        });
        if !(self.IsActive != 0) {
            (unsafe { BEnd_76(8) });
            return;
        }
        (unsafe { DriveClass::Per_Cell_Process((self as *mut UnitClass), why) });
        (unsafe { BEnd_76(8) });
    }
}
impl UnitClass {
    pub unsafe fn Shape_Number(this: *const Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        let mut shapenum: i32 = 0_i32;
        let mut facing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }))
        });
        let mut tfacing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const (*this).SecondaryFacing) }))
        });
        let mut rotation: DirType = DirType_DIR_N;
        if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Rotation)
            == (8))
        {
            shapenum = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                [(facing) as usize])
                + (2))
                / (4))
                & (7));
            if ((*this).IsDriving != 0) {
                shapenum = (((8) + ((shapenum) * (8)))
                    + ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))
                        + ((*this).ID))
                        / (2))
                        % (8)));
            } else {
                if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Arm) })
                    > (0_u32))
                {
                    shapenum = ((((8) + (64)) + ((shapenum) * (4)))
                        + ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))
                            + ((*this).ID))
                            / (2))
                            % (4)));
                }
            }
        } else {
            if ((((*this).IsHarvesting != 0)
                && (!((unsafe { FacingClass::Is_Rotating(&raw const (*this).PrimaryFacing) })
                    != 0)))
                && (!((*this).NavCom != 0)))
                && (!((*this).IsDriving != 0))
            {
                let mut stage: u32 = ((unsafe { StageClass::Fetch_Stage(this) }) as u32);
                if ((stage as usize)
                    >= ((::std::mem::size_of::<[i32; 9]>() as usize)
                        .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                {
                    stage = (((((::std::mem::size_of::<[i32; 9]>() as usize)
                        .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                        as usize)
                        .wrapping_sub(1_usize)) as u32);
                }
                shapenum = (((32)
                    + (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                        [(facing) as usize])
                        + (2))
                        / (4))
                        * (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Harvester_Load_Count_69,
                        ))))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Harvester_Load_List_67))
                        [(stage) as usize]));
            } else {
                if ((*this).IsDumping != 0) {
                    let mut stage: u32 = ((unsafe { StageClass::Fetch_Stage(this) }) as u32);
                    if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
                        == (UnitType_UNIT_MAD as i32))
                    {
                        if ((stage) >= (8_u32)) {
                            stage = 7_u32;
                        }
                        shapenum = ((((32_u32).wrapping_add(stage)).wrapping_add(
                            (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                                [(facing) as usize])
                                / (4))
                                * (8)) as u32),
                        )) as i32);
                    } else {
                        if ((stage as usize)
                            >= ((::std::mem::size_of::<[i32; 22]>() as usize)
                                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                        {
                            stage = (((((::std::mem::size_of::<[i32; 22]>() as usize)
                                .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                                as usize)
                                .wrapping_sub(1_usize))
                                as u32);
                        }
                        shapenum = (((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Harvester_Dump_List_68,
                        ))[(stage) as usize])
                            + (96));
                    }
                } else {
                    shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                        [(facing) as usize];
                    if ((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .IsAnimating
                        != 0)
                    {
                        shapenum = (unsafe { StageClass::Fetch_Stage(this) });
                    }
                    if (!(unsafe { DoorClass::Is_Door_Closed(this) }))
                        && ((((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) })
                            as i32)
                            == (DirType_DIR_NW as i32))
                            || (((unsafe {
                                FacingClass::to_DirType(&raw const (*this).PrimaryFacing)
                            }) as i32)
                                == (DirType_DIR_NE as i32)))
                    {
                        if (((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) })
                            as i32)
                            == (DirType_DIR_NE as i32))
                        {
                            shapenum = 32;
                        } else {
                            if (((unsafe {
                                FacingClass::to_DirType(&raw const (*this).PrimaryFacing)
                            }) as i32)
                                == (DirType_DIR_NW as i32))
                            {
                                shapenum = 35;
                            }
                        }
                        shapenum += (unsafe { DoorClass::Door_Stage(this) });
                    }
                }
            }
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
            == (UnitType_UNIT_V2_LAUNCHER as i32))
        {
            if (((*this).Ammo) == (0)) {
                shapenum += 32;
            }
        }
        return (shapenum);
    }
}
impl UnitClass {
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let shapenum: i32 = 0_i32;
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let facing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }))
        });
        let tfacing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }))
        });
        let rotation: DirType = DirType_DIR_N;
        let scale: i32 = 256;
        shapefile = (unsafe { Get_Image_Data_191() }).cast_const();
        if (shapefile).is_null() {
            return;
        }
        let is_hidden: bool =
            (((unsafe { TechnoClass::Visual_Character((self as *const UnitClass), false) })
                as i32)
                == (VisualType_VISUAL_HIDDEN as i32))
                && ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32));
        if !(is_hidden) {
            shapenum = (unsafe { UnitClass::Shape_Number((self as *const UnitClass)) });
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_ARTY as i32))
                && (self.IsInRecoilState != 0)
            {
                (unsafe {
                    Recoil_Adjust_192(
                        (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        &mut x,
                        &mut y,
                    )
                });
            }
            (unsafe {
                TechnoClass::Techno_Draw_Object(
                    (self as *const UnitClass),
                    shapefile,
                    shapenum,
                    x,
                    y,
                    window,
                    rotation,
                    scale,
                )
            });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsRadarEquipped
                != 0)
            {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MGG as i32))
                {
                    let x2: i32 = x;
                    let y2: i32 = y;
                    shapenum =
                        ((32) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) & (7)));
                    (unsafe {
                        let _dir: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                        UnitTypeClass::Turret_Adjust(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })
                            .cast_const()),
                            _dir,
                            &mut x2,
                            &mut y2,
                        )
                    });
                    (unsafe {
                        TechnoClass::Techno_Draw_Object(
                            (self as *const UnitClass),
                            shapefile,
                            shapenum,
                            x2,
                            y2,
                            window,
                            DirType_DIR_N,
                            256,
                        )
                    });
                } else {
                    shapenum = ((32)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (32)));
                    if (((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_TESLATANK as i32))
                    {
                        (unsafe {
                            TechnoClass::Techno_Draw_Object(
                                (self as *const UnitClass),
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                DirType_DIR_N,
                                256,
                            )
                        });
                    } else {
                        (unsafe {
                            TechnoClass::Techno_Draw_Object(
                                (self as *const UnitClass),
                                shapefile,
                                shapenum,
                                x,
                                ((y) - (5)),
                                window,
                                DirType_DIR_N,
                                256,
                            )
                        });
                    }
                }
            }
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsTurretEquipped
                != 0)
            {
                let xx: i32 = x;
                let yy: i32 = y;
                shapenum = (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                    [(tfacing) as usize])
                    + (32));
                if (self.IsInRecoilState != 0) {
                    (unsafe {
                        Recoil_Adjust_192(
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }),
                            &mut xx,
                            &mut yy,
                        )
                    });
                }
                (unsafe {
                    let _dir: DirType =
                        (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                    UnitTypeClass::Turret_Adjust(
                        &raw const (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        })
                        .cast_const()),
                        _dir,
                        &mut xx,
                        &mut yy,
                    )
                });
                (unsafe {
                    TechnoClass::Techno_Draw_Object(
                        (self as *const UnitClass),
                        shapefile,
                        shapenum,
                        xx,
                        yy,
                        window,
                        DirType_DIR_N,
                        256,
                    )
                });
            }
        }
        if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            shapefile = (unsafe { MFCD::Retrieve(c"FLAGFLY.SHP".as_ptr()) });
            let flag_x: i32 = (((x) + ((256) / (2))) - (2));
            let flag_y: i32 = (((y) + (((3) * (256)) / (4)))
                - (unsafe { Get_Build_Frame_Height_193(shapefile) }));
            (unsafe {
                let _object: *const ObjectClass = (self as *const UnitClass);
                let _remap: *const ::libc::c_void = (unsafe {
                    let _remap: RemapType =
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Remap;
                    HouseClass::Remap_Table_19(
                        &raw const (*(unsafe { HouseClass::As_Pointer(self.Flagged) })
                            .cast_const()),
                        false,
                        _remap,
                    )
                });
                let _house: HousesType = self.Flagged;
                CC_Draw_Shape_194(
                    _object,
                    c"FLAGFLY".as_ptr(),
                    shapefile,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (14)),
                    flag_x,
                    flag_y,
                    window,
                    (((2) | (1)) | (16)),
                    _remap,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).UnitShadow,
                    DirType_DIR_N,
                    256,
                    _house,
                )
            });
        }
        (unsafe { TechnoClass::Draw_It((self as *const UnitClass), x, y, window) });
    }
}
impl UnitClass {
    pub unsafe fn Tiberium_Check(this: *mut Self, center: *mut i16, mut x: i32, mut y: i32) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if (((unsafe { Cell_X_178((*center)) }) + (x))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellX))
        {
            return (0);
        }
        if (((unsafe { Cell_X_178((*center)) }) + (x))
            >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellX)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellWidth)))
        {
            return (0);
        }
        if (((unsafe { Cell_Y_179((*center)) }) + (y))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellY))
        {
            return (0);
        }
        if (((unsafe { Cell_Y_179((*center)) }) + (y))
            >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellY)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).MapCellHeight)))
        {
            return (0);
        }
        (*center) = (unsafe {
            let _x: i32 = ((unsafe { Cell_X_178((*center)) }) + (x));
            let _y: i32 = ((unsafe { Cell_Y_179((*center)) }) + (y));
            XY_Cell_180(_x, _y)
        });
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
            || ((!((*this).IsOwnedByPlayer != 0))
                || (unsafe {
                    CellClass::Is_Mapped(
                        &raw const (*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                (*center),
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                    )
                })))
        {
            if (((*(unsafe {
                MapClass::operator_index_9(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                    (*this).Coord,
                )
            }))
            .Zones[((*(unsafe {
                CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MZone) as usize] as i32)
                != ((*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        (*center),
                    )
                }))
                .Zones[((*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .MZone) as usize] as i32))
            {
                return (0);
            }
            if (!(!(unsafe {
                CellClass::Cell_Techno(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            (*center),
                        )
                    })),
                )
            })
            .is_null()))
                && (((unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                (*center),
                            )
                        })),
                    )
                }) as i32)
                    == (LandType_LAND_TIBERIUM as i32))
            {
                let mut value: i32 = 0;
                'switch: {
                    match {
                        ((*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                (*center),
                            )
                        }))
                        .Overlay as i32)
                    } {
                        __v if __v == (OverlayType_OVERLAY_GOLD1 as i32)
                            || __v == (OverlayType_OVERLAY_GOLD2 as i32)
                            || __v == (OverlayType_OVERLAY_GOLD3 as i32)
                            || __v == (OverlayType_OVERLAY_GOLD4 as i32) =>
                        {
                            value = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                .GoldValue;
                            break 'switch;
                        }
                        __v if __v == (OverlayType_OVERLAY_GEMS1 as i32)
                            || __v == (OverlayType_OVERLAY_GEMS2 as i32)
                            || __v == (OverlayType_OVERLAY_GEMS3 as i32)
                            || __v == (OverlayType_OVERLAY_GEMS4 as i32) =>
                        {
                            value = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                .GemValue)
                                * (4));
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                return ((((*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        (*center),
                    )
                }))
                .OverlayData as i32)
                    + (1))
                    * (value));
            }
        }
        return (0);
    }
}
impl UnitClass {
    pub unsafe fn Goto_Tiberium(this: *mut Self, mut rad: i32) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if !(unsafe { Target_Legal_185((*this).NavCom) }) {
            let mut center: i16 =
                (unsafe { Coord_Cell_72((unsafe { ObjectClass::Center_Coord(this) })) });
            if (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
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
                    'loop_: while ((radius) < (rad)) {
                        'for_body: {
                            let mut cell: i16 = center;
                            let mut bestcell: i16 = 0_i16;
                            let mut tiberium: i32 = 0;
                            let mut besttiberium: i32 = 0;
                            {
                                let mut x: i32 = -radius;
                                'loop_: while ((x) <= (radius)) {
                                    'for_body: {
                                        let mut corner: [i32; 2] = [0_i32; 2];
                                        let mut corners: [[i32; 2]; 4] =
                                            [[x, -radius], [x, radius], [-radius, x], [radius, x]];
                                        {
                                            let mut i: i32 = 0;
                                            'loop_: while ((i) < (3)) {
                                                'for_body: {
                                                    let mut j: i32 = ((i)
                                                        + ((unsafe { rand_212() })
                                                            / (((2147483647) / ((4) - (i)))
                                                                + (1))));
                                                    {
                                                        let mut __tmp_45 = {
                                                            ((&mut corner as *mut [i32; 2])
                                                                as *mut ::libc::c_void)
                                                        };
                                                        let mut __tmp_46 = {
                                                            ((&mut corners[(j) as usize]
                                                                as *mut [i32; 2])
                                                                as *const ::libc::c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_46,
                                                                __tmp_45,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_45
                                                    };
                                                    {
                                                        let mut __tmp_47 = {
                                                            ((&mut corners[(j) as usize]
                                                                as *mut [i32; 2])
                                                                as *mut ::libc::c_void)
                                                        };
                                                        let mut __tmp_48 = {
                                                            ((&mut corners[(i) as usize]
                                                                as *mut [i32; 2])
                                                                as *const ::libc::c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_48,
                                                                __tmp_47,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_47
                                                    };
                                                    {
                                                        let mut __tmp_49 = {
                                                            ((&mut corners[(i) as usize]
                                                                as *mut [i32; 2])
                                                                as *mut ::libc::c_void)
                                                        };
                                                        let mut __tmp_50 = {
                                                            (corner.as_mut_ptr()
                                                                as *const ::libc::c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_50,
                                                                __tmp_49,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_49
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
                                    (*this).Assign_Destination((unsafe { As_Target_198(bestcell) }))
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
}
impl UnitClass {
    pub unsafe fn Harvesting(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        let mut cell: i16 = (unsafe { Coord_Cell_72((*this).Coord) });
        let mut ptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass);
        if (unsafe { Target_Legal_185((*this).NavCom) }) {
            return (true);
        }
        if ({
            let mut __tmp_51: fixed = <fixed>::zero_init();
            (unsafe {
                fixed::operator_lt_34(
                    &(*{
                        (unsafe { (*(this).cast_const()).Tiberium_Load(&raw mut __tmp_51) });
                        &mut __tmp_51
                    }),
                    1,
                )
            })
        }) && (((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) }) as i32)
            == (LandType_LAND_TIBERIUM as i32))
        {
            let mut reducer: i32 = 1;
            let mut overlay: OverlayType = (*ptr).Overlay;
            reducer = (unsafe {
                CellClass::Reduce_Tiberium(
                    &raw mut (*ptr),
                    (if ((reducer)
                        < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount)
                            - ((*this).Tiberium)))
                    {
                        (reducer)
                    } else {
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount)
                            - ((*this).Tiberium))
                    }),
                )
            });
            (*this).Tiberium += reducer;
            'switch: {
                match { (overlay as i32) } {
                    __v if __v == (OverlayType_OVERLAY_GOLD1 as i32)
                        || __v == (OverlayType_OVERLAY_GOLD2 as i32)
                        || __v == (OverlayType_OVERLAY_GOLD3 as i32)
                        || __v == (OverlayType_OVERLAY_GOLD4 as i32) =>
                    {
                        (*this).Gold = (((*this).Gold as i32) + reducer) as u32;
                        break 'switch;
                    }
                    __v if __v == (OverlayType_OVERLAY_GEMS1 as i32)
                        || __v == (OverlayType_OVERLAY_GEMS2 as i32)
                        || __v == (OverlayType_OVERLAY_GEMS3 as i32)
                        || __v == (OverlayType_OVERLAY_GEMS4 as i32) =>
                    {
                        (*this).Gems = (((*this).Gems as i32) + reducer) as u32;
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount)
                            > ((*this).Tiberium))
                        {
                            (*this).Gems.postfix_inc();
                            (*this).Tiberium.postfix_inc();
                        }
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount)
                            > ((*this).Tiberium))
                        {
                            (*this).Gems.postfix_inc();
                            (*this).Tiberium.postfix_inc();
                        }
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount)
                            > ((*this).Tiberium))
                        {
                            (*this).Gems.postfix_inc();
                            (*this).Tiberium.postfix_inc();
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (unsafe { StageClass::Set_Stage(this, 0) });
            (unsafe {
                StageClass::Set_Rate(
                    this,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).OreDumpRate,
                )
            });
        } else {
            (unsafe { StageClass::Set_Stage(this, 0) });
            (unsafe { StageClass::Set_Rate(this, 0) });
            return (false);
        }
        return (true);
    }
}
pub type UnitMissionUnloadState = u32;
pub const UnitMissionUnloadState_INITIAL_CHECK: UnitMissionUnloadState = 0;
pub const UnitMissionUnloadState_MANEUVERING: UnitMissionUnloadState = 1;
pub const UnitMissionUnloadState_OPENING_DOOR: UnitMissionUnloadState = 2;
pub const UnitMissionUnloadState_UNLOADING: UnitMissionUnloadState = 3;
pub const UnitMissionUnloadState_CLOSING_DOOR: UnitMissionUnloadState = 4;
impl UnitClass {
    unsafe fn Mission_Unload(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let dir: DirType = 0_u8;
        let cell: i16 = 0_i16;
        'switch: {
            match {
                ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).Type
                    as i32)
            } {
                __v if __v == (UnitType_UNIT_HARVESTER as i32) => {
                    if (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                        as i32)
                        != (DirType_DIR_W as i32))
                    {
                        if !(self.IsRotating != 0) {
                            (unsafe {
                                DriveClass::Do_Turn((self as *mut UnitClass), DirType_DIR_W)
                            });
                        }
                        return (5);
                    }
                    if !(self.IsDumping != 0) {
                        self.IsDumping = (true as u32);
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate,
                            )
                        });
                        break 'switch;
                    }
                    if (((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) as usize)
                        < ((((::std::mem::size_of::<[i32; 22]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                            as usize)
                            .wrapping_sub(1_usize)))
                    {
                        break 'switch;
                    }
                    self.IsDumping = (false as u32);
                    if (self.Tiberium != 0) {
                        self.Tiberium = 0;
                        let credits: i32 = (unsafe {
                            UnitClass::Credit_Load((self as *mut UnitClass).cast_const())
                        });
                        (unsafe {
                            HouseClass::Harvested(
                                &raw mut (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                })),
                                (credits as u32),
                            )
                        });
                        self.Tiberium = ({
                            self.Gold = {
                                self.Gems = 0_u32;
                                self.Gems
                            };
                            self.Gold
                        } as i32);
                    }
                    (unsafe {
                        RadioClass::Transmit_Message_17(
                            (self as *mut UnitClass),
                            RadioMessageType_RADIO_OVER_OUT,
                        )
                    });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_HARVEST,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_TRUCK as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = (unsafe {
                                    self.Desired_Load_Dir(std::ptr::null_mut(), &mut cell)
                                });
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                    && ((cell as i32) != (0))
                                {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                {
                                    let passenger: *mut FootClass = (unsafe {
                                        CargoClass::Detach_Object((self as *mut UnitClass))
                                    });
                                    if !((passenger).is_null()) {
                                        let toface: DirType = (unsafe {
                                            operator_add_111(
                                                DirType_DIR_S,
                                                (unsafe {
                                                    FacingClass::to_DirType(
                                                        &raw const self.PrimaryFacing,
                                                    )
                                                }),
                                            )
                                        });
                                        let placed: bool = false;
                                        {
                                            let face: FacingType = FacingType_FACING_N;
                                            'loop_: while ((face as i32)
                                                < (FacingType_FACING_COUNT as i32))
                                            {
                                                'for_body: {
                                                    let newface: DirType = (unsafe {
                                                        let _a: DirType = toface;
                                                        operator_add_111(
                                                            _a,
                                                            (unsafe {
                                                                Facing_Dir_188((face as i32))
                                                            }),
                                                        )
                                                    });
                                                    let newcell: i16 = (unsafe {
                                                        Adjacent_Cell_109(
                                                            (unsafe { Coord_Cell_72(self.Coord) }),
                                                            newface,
                                                        )
                                                    });
                                                    if (((unsafe {
                                                        FootClass::Can_Enter_Cell(
                                                            &raw const (*(passenger).cast_const()),
                                                            newcell,
                                                            FacingType_FACING_NONE,
                                                        )
                                                    })
                                                        as i32)
                                                        == (MoveType_MOVE_OK as i32))
                                                    {
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_inc();
                                                        (unsafe {
                                                            let _coord: u32 = (unsafe {
                                                                Coord_Move_46(
                                                                    self.Coord, newface, 128,
                                                                )
                                                            });
                                                            let _dir: DirType = newface;
                                                            FootClass::Unlimbo(
                                                                &raw mut (*passenger),
                                                                _coord,
                                                                _dir,
                                                            )
                                                        });
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_dec();
                                                        (unsafe {
                                                            MissionClass::Assign_Mission(
                                                                &raw mut (*passenger),
                                                                MissionType_MISSION_MOVE,
                                                            )
                                                        });
                                                        (unsafe {
                                                            FootClass::Assign_Destination(
                                                                &raw mut (*passenger),
                                                                (unsafe { As_Target_198(newcell) }),
                                                            )
                                                        });
                                                        placed = true;
                                                        break 'loop_;
                                                    }
                                                }
                                                (unsafe {
                                                    let _value: *mut FacingType = &mut face;
                                                    operator_post_inc_11(_value, 0)
                                                });
                                            }
                                        }
                                        if !(placed) {
                                            (unsafe {
                                                CargoClass::Attach(
                                                    (self as *mut UnitClass),
                                                    passenger,
                                                )
                                            });
                                            self.Status = (UnitMissionUnloadState_CLOSING_DOOR
                                                as libc::c_char);
                                        } else {
                                            (unsafe {
                                                TechnoClass::Look(&raw mut (*passenger), false)
                                            });
                                        }
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut UnitClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_APC as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = (unsafe {
                                    self.Desired_Load_Dir(std::ptr::null_mut(), &mut cell)
                                });
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                    && ((cell as i32) != (0))
                                {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    (unsafe { UnitClass::APC_Open_Door((self as *mut UnitClass)) });
                                    if (unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_OPENING_DOOR as libc::c_char);
                                        return (1);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_OPENING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                } else {
                                    if !(unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_INITIAL_CHECK as libc::c_char);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                {
                                    let passenger: *mut FootClass = (unsafe {
                                        CargoClass::Detach_Object((self as *mut UnitClass))
                                    });
                                    if !((passenger).is_null()) {
                                        let toface: DirType = (unsafe {
                                            operator_add_111(
                                                DirType_DIR_S,
                                                (unsafe {
                                                    FacingClass::to_DirType(
                                                        &raw const self.PrimaryFacing,
                                                    )
                                                }),
                                            )
                                        });
                                        let placed: bool = false;
                                        {
                                            let face: FacingType = FacingType_FACING_N;
                                            'loop_: while ((face as i32)
                                                < (FacingType_FACING_COUNT as i32))
                                            {
                                                'for_body: {
                                                    let newface: DirType = (unsafe {
                                                        let _a: DirType = toface;
                                                        operator_add_111(
                                                            _a,
                                                            (unsafe {
                                                                Facing_Dir_188((face as i32))
                                                            }),
                                                        )
                                                    });
                                                    let newcell: i16 = (unsafe {
                                                        Adjacent_Cell_109(
                                                            (unsafe { Coord_Cell_72(self.Coord) }),
                                                            newface,
                                                        )
                                                    });
                                                    if (((unsafe {
                                                        FootClass::Can_Enter_Cell(
                                                            &raw const (*(passenger).cast_const()),
                                                            newcell,
                                                            FacingType_FACING_NONE,
                                                        )
                                                    })
                                                        as i32)
                                                        == (MoveType_MOVE_OK as i32))
                                                    {
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_inc();
                                                        (unsafe {
                                                            let _coord: u32 = (unsafe {
                                                                Coord_Move_46(
                                                                    self.Coord, newface, 128,
                                                                )
                                                            });
                                                            let _dir: DirType = newface;
                                                            FootClass::Unlimbo(
                                                                &raw mut (*passenger),
                                                                _coord,
                                                                _dir,
                                                            )
                                                        });
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_dec();
                                                        (unsafe {
                                                            MissionClass::Assign_Mission(
                                                                &raw mut (*passenger),
                                                                MissionType_MISSION_MOVE,
                                                            )
                                                        });
                                                        (unsafe {
                                                            FootClass::Assign_Destination(
                                                                &raw mut (*passenger),
                                                                (unsafe { As_Target_198(newcell) }),
                                                            )
                                                        });
                                                        placed = true;
                                                        break 'loop_;
                                                    }
                                                }
                                                (unsafe {
                                                    let _value: *mut FacingType = &mut face;
                                                    operator_post_inc_11(_value, 0)
                                                });
                                            }
                                        }
                                        if !(placed) {
                                            (unsafe {
                                                CargoClass::Attach(
                                                    (self as *mut UnitClass),
                                                    passenger,
                                                )
                                            });
                                            self.Status = (UnitMissionUnloadState_CLOSING_DOOR
                                                as libc::c_char);
                                        } else {
                                            (unsafe {
                                                TechnoClass::Look(&raw mut (*passenger), false)
                                            });
                                        }
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    (unsafe {
                                        UnitClass::APC_Close_Door((self as *mut UnitClass))
                                    });
                                }
                                if (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MCV as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == 0 => {
                                self.Path[(0) as usize] = FacingType_FACING_NONE;
                                self.Status = (1 as libc::c_char);
                                break 'switch;
                            }
                            __v if __v == 1 => {
                                if !(self.IsDriving != 0) {
                                    (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
                                    if (self.IsActive != 0) {
                                        if (self.IsDeploying != 0) {
                                            self.Status = (2 as libc::c_char);
                                        } else {
                                            if (!((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const self.House,
                                                )
                                            }))
                                            .IsHuman
                                                != 0))
                                                && (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Session_125,
                                                ))
                                                .Type
                                                    as i32)
                                                    != (GameEnum_GAME_NORMAL as i32))
                                            {
                                                (unsafe {
                                                    MissionClass::Assign_Mission(
                                                        (self as *mut UnitClass),
                                                        MissionType_MISSION_HUNT,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    MissionClass::Assign_Mission(
                                                        (self as *mut UnitClass),
                                                        MissionType_MISSION_GUARD,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == 2 => {
                                if !(self.IsDeploying != 0) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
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
                __v if __v == (UnitType_UNIT_MINELAYER as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = DirType_DIR_NE;
                                if ((self.Ammo) > (0)) {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    (unsafe { UnitClass::APC_Open_Door((self as *mut UnitClass)) });
                                    if (unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_OPENING_DOOR as libc::c_char);
                                        return (1);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_OPENING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                } else {
                                    if !(unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_INITIAL_CHECK as libc::c_char);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((self.Ammo) > (0)) {
                                    if !(!(unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_9(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_119,
                                                    )),
                                                    (unsafe {
                                                        ObjectClass::Center_Coord(
                                                            (self as *mut UnitClass),
                                                        )
                                                    }),
                                                )
                                            })),
                                        )
                                    })
                                    .is_null())
                                    {
                                        (unsafe {
                                            FootClass::Mark(
                                                (self as *mut UnitClass),
                                                MarkType_MARK_UP,
                                            )
                                        });
                                        let building: *mut BuildingClass = {
                                            let __p: *mut BuildingClass =
                                                Box::leak(Box::new(<BuildingClass>::zero_init()));
                                            BuildingClass::construct_1(
                                                __p,
                                                if (((((*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .ActLike
                                                    as i32)
                                                    == (HousesType_HOUSE_USSR as i32))
                                                    || (((*(unsafe {
                                                        CCPtr_HouseClass_::operator_arrow(
                                                            &raw const self.House,
                                                        )
                                                    }))
                                                    .ActLike
                                                        as i32)
                                                        == (HousesType_HOUSE_UKRAINE as i32)))
                                                    || (((*(unsafe {
                                                        CCPtr_HouseClass_::operator_arrow(
                                                            &raw const self.House,
                                                        )
                                                    }))
                                                    .ActLike
                                                        as i32)
                                                        == (HousesType_HOUSE_BAD as i32)))
                                                {
                                                    StructType_STRUCT_APMINE
                                                } else {
                                                    StructType_STRUCT_AVMINE
                                                },
                                                (*(*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .Class)
                                                    .House,
                                            );
                                            __p
                                        };
                                        if !((building).is_null()) {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            )) = (true as i32);
                                            if (unsafe {
                                                BuildingClass::Unlimbo(
                                                    &raw mut (*building),
                                                    self.Coord,
                                                )
                                            }) {
                                                (unsafe { Sound_Effect_199(4, self.Coord) });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ScenarioInit_123,
                                                )) = (false as i32);
                                                (unsafe {
                                                    TechnoClass::Revealed(
                                                        &raw mut (*building),
                                                        (unsafe {
                                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                                &raw const self.House,
                                                            )
                                                        }),
                                                    )
                                                });
                                                self.Ammo.postfix_dec();
                                            }
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            )) = (false as i32);
                                        }
                                        self.Status =
                                            (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                        (unsafe {
                                            FootClass::Mark(
                                                (self as *mut UnitClass),
                                                MarkType_MARK_DOWN,
                                            )
                                        });
                                    } else {
                                        self.Status =
                                            (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    (unsafe {
                                        UnitClass::APC_Close_Door((self as *mut UnitClass))
                                    });
                                }
                                if (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MAD as i32) => {
                    if (!(self.Gems != 0)) && (!(self.IsDumping != 0)) {
                        self.Gems = 1_u32;
                        self.Gold = 0_u32;
                        (unsafe {
                            let _set: u32 = ((unsafe {
                                let _lvalue: i32 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut QuakeDelay_117,
                                ));
                                operator_mul_17(
                                    _lvalue,
                                    &(*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    }))
                                    .ROFBias,
                                )
                            }) as u32);
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut self.Arm,
                                _set,
                            )
                        });
                        (unsafe {
                            Sound_Effect_199(
                                135,
                                (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                            )
                        });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate)
                                    * (2)),
                            )
                        });
                        self.IsDumping = (true as u32);
                        let crew: *mut InfantryClass = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_C1,
                                (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !((crew).is_null()) {
                            (*crew).IsTechnician = (true as u32);
                        }
                        if !((crew).is_null()) {
                            let toface: DirType = (unsafe {
                                operator_add_111(
                                    DirType_DIR_S,
                                    (unsafe {
                                        FacingClass::to_DirType(&raw const self.PrimaryFacing)
                                    }),
                                )
                            });
                            {
                                let face: FacingType = FacingType_FACING_N;
                                'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                                    'for_body: {
                                        let newface: DirType = (unsafe {
                                            let _a: DirType = toface;
                                            operator_add_111(
                                                _a,
                                                (unsafe { Facing_Dir_188((face as i32)) }),
                                            )
                                        });
                                        let newcell: i16 = (unsafe {
                                            Adjacent_Cell_109(
                                                (unsafe { Coord_Cell_72(self.Coord) }),
                                                newface,
                                            )
                                        });
                                        if (((unsafe {
                                            FootClass::Can_Enter_Cell(
                                                &raw const (*crew),
                                                newcell,
                                                FacingType_FACING_NONE,
                                            )
                                        }) as i32)
                                            == (MoveType_MOVE_OK as i32))
                                        {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            ))
                                            .postfix_inc();
                                            (unsafe {
                                                let _coord: u32 = (unsafe {
                                                    Coord_Move_46(self.Coord, newface, 128)
                                                });
                                                let _dir: DirType = newface;
                                                FootClass::Unlimbo(&raw mut (*crew), _coord, _dir)
                                            });
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            ))
                                            .postfix_dec();
                                            (unsafe {
                                                MissionClass::Assign_Mission(
                                                    &raw mut (*crew),
                                                    MissionType_MISSION_MOVE,
                                                )
                                            });
                                            (unsafe {
                                                FootClass::Assign_Destination(
                                                    &raw mut (*crew),
                                                    (unsafe { As_Target_198(newcell) }),
                                                )
                                            });
                                            break 'loop_;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut face;
                                        operator_post_inc_11(_value, 0)
                                    });
                                }
                            }
                        }
                    }
                    if (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Arm) })
                        != 0)
                        && (!(self.Gold != 0)))
                        || ((unsafe {
                            CDTimerClass_FrameTimerClass_::to_u32(
                                &raw const self.IronCurtainCountDown,
                            )
                        }) != 0)
                    {
                        (unsafe {
                            let _stage: i32 =
                                ((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) })
                                    & (1));
                            StageClass::Set_Stage((self as *mut UnitClass), _stage)
                        });
                        return (1);
                    }
                    if !(self.Gold != 0) {
                        (unsafe {
                            Sound_Effect_199(
                                160,
                                (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                            )
                        });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        self.Gold = 1_u32;
                        return (1);
                    }
                    if ((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) < (7)) {
                        return (1);
                    }
                    self.IsDumping = (false as u32);
                    (unsafe {
                        Sound_Effect_199(
                            161,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                    self.Strength = 1_i16;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PendingTimeQuake_115)) = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuakeCenter_116)) = (unsafe {
                        As_Target_186(
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_CHRONOTANK as i32) => {
                    if (self.IsOwnedByPlayer != 0) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                            .IsTargettingMode = 1_u32;
                        let old_player_ptr: *mut HouseClass =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121));
                        (unsafe { Logic_Switch_Player_Context_200((self as *mut UnitClass)) });
                        (unsafe { Unselect_All_201() });
                        (unsafe {
                            On_Special_Weapon_Targetting_202(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                                    .IsTargettingMode
                                    != 0),
                            )
                        });
                        (unsafe { Logic_Switch_Player_Context_203(old_player_ptr) });
                    }
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .UnitToTeleport =
                        (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
}
pub type UnitMissionHarvestState = u32;
pub const UnitMissionHarvestState_LOOKING: UnitMissionHarvestState = 0;
pub const UnitMissionHarvestState_HARVESTING: UnitMissionHarvestState = 1;
pub const UnitMissionHarvestState_FINDHOME: UnitMissionHarvestState = 2;
pub const UnitMissionHarvestState_HEADINGHOME: UnitMissionHarvestState = 3;
pub const UnitMissionHarvestState_GOINGTOIDLE: UnitMissionHarvestState = 4;
impl UnitClass {
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if !((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsToHarvest
            != 0)
        {
            return ((15) * (30));
        }
        if !((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).ActiveBScan
            as i64)
            & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
            != 0)
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_GUARD)
            });
            return (1);
        }
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (UnitMissionHarvestState_LOOKING as i32) => {
                    if (unsafe { Target_Legal_185(self.TarCom) }) {
                        (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16)) });
                        self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                        return (1);
                    }
                    if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                        (unsafe {
                            let _target: u16 = self.ArchiveTarget;
                            self.Assign_Destination(_target)
                        });
                        self.ArchiveTarget = 0_u16;
                    }
                    self.IsHarvesting = (false as u32);
                    if (unsafe {
                        UnitClass::Goto_Tiberium(
                            (self as *mut UnitClass),
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                .TiberiumLongScan)
                                / (256)),
                        )
                    }) {
                        self.IsHarvesting = (true as u32);
                        (unsafe { StageClass::Set_Rate((self as *mut UnitClass), 2) });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        self.Status = (UnitMissionHarvestState_HARVESTING as libc::c_char);
                        self.ArchiveTarget =
                            (unsafe { As_Target_198((unsafe { Coord_Cell_72(self.Coord) })) });
                        return (1);
                    } else {
                        if !(unsafe { Target_Legal_185(self.NavCom) }) {
                            if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                                (unsafe {
                                    let _target: u16 = self.ArchiveTarget;
                                    self.Assign_Destination(_target)
                                });
                            } else {
                                self.Status = (UnitMissionHarvestState_GOINGTOIDLE as libc::c_char);
                                self.IsUseless = (true as u32);
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .IsTiberiumShort = (true as u32);
                                return ((15) * (7));
                            }
                        } else {
                            self.IsUseless = (false as u32);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HARVESTING as i32) => {
                    if ((unsafe { StageClass::Fetch_Rate((self as *mut UnitClass)) }) == (0)) {
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate,
                            )
                        });
                    }
                    if (((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) as usize)
                        < ((::std::mem::size_of::<[i32; 9]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                    {
                        return (1);
                    }
                    if !(unsafe { UnitClass::Harvesting((self as *mut UnitClass)) }) {
                        self.IsHarvesting = (false as u32);
                        if {
                            let mut __tmp_52: fixed = <fixed>::zero_init();
                            (unsafe {
                                fixed::operator_eq_38(
                                    &(*{
                                        (unsafe { self.Tiberium_Load(&raw mut __tmp_52) });
                                        &mut __tmp_52
                                    }),
                                    1,
                                )
                            })
                        } {
                            self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                        } else {
                            if (!(unsafe {
                                UnitClass::Goto_Tiberium(
                                    (self as *mut UnitClass),
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                        .TiberiumShortScan)
                                        / (256)),
                                )
                            })) && (!(unsafe { Target_Legal_185(self.NavCom) }))
                            {
                                self.ArchiveTarget = (0_u16);
                                self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                            } else {
                                self.Status = (UnitMissionHarvestState_HARVESTING as libc::c_char);
                                self.IsHarvesting = (true as u32);
                            }
                        }
                        return (1);
                    } else if (!(unsafe { Target_Legal_185(self.NavCom) }))
                        && ((self.ArchiveTarget as i32) == ((0_u16) as i32))
                    {
                        self.ArchiveTarget =
                            (unsafe { As_Target_198((unsafe { Coord_Cell_72(self.Coord) })) });
                    }
                    return (1);
                }
                __v if __v == (UnitMissionHarvestState_FINDHOME as i32) => {
                    if !(unsafe { Target_Legal_185(self.NavCom) }) {
                        let nearest: *mut BuildingClass = (unsafe { self.Find_Best_Refinery() });
                        if (!((nearest).is_null()))
                            && (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    nearest,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.Status = (UnitMissionHarvestState_HEADINGHOME as libc::c_char);
                            if (((unsafe {
                                CCPtr_HouseClass_::operator_eq_10(
                                    &raw const (*nearest).House,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                                )
                            }) && ((((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_121,
                            )))
                            .Capacity)
                                - ((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .Tiberium))
                                < (300)))
                                && (((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .Capacity)
                                    > (500)))
                                && ((((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .ActiveBScan as i64)
                                    & (((1_i64) << (StructType_STRUCT_REFINERY as i32))
                                        | ((1_i64) << (StructType_STRUCT_CONST as i32))))
                                    != 0)
                            {
                                (unsafe { Speak_204(VoxType_VOX_NEED_MO_CAPACITY) });
                            }
                        } else {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123))
                                .postfix_inc();
                            nearest = (unsafe { self.Find_Best_Refinery() });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123))
                                .postfix_dec();
                            if !((nearest).is_null()) {
                                (unsafe {
                                    let _target: u16 = (unsafe {
                                        As_Target_198(
                                            (unsafe {
                                                TechnoClass::Nearby_Location(
                                                    (self as *mut UnitClass),
                                                    nearest,
                                                    0,
                                                )
                                            }),
                                        )
                                    });
                                    self.Assign_Destination(_target)
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HEADINGHOME as i32) => {
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
                __v if __v == (UnitMissionHarvestState_GOINGTOIDLE as i32) => {
                    if (self.IsUseless != 0) {
                        if ((((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        }))
                        .ActiveBScan as i64)
                            & ((1_i64) << (StructType_STRUCT_REPAIR as i32)))
                            != 0)
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_REPAIR,
                                )
                            });
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HUNT,
                                )
                            });
                        }
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
}
pub type UnitMissionHuntState = u32;
pub const UnitMissionHuntState_FIND_SPOT: UnitMissionHuntState = 0;
pub const UnitMissionHuntState_WAITING: UnitMissionHuntState = 1;
impl UnitClass {
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (UnitMissionHuntState_FIND_SPOT as i32) => {
                        if (unsafe { UnitClass::Goto_Clear_Spot((self as *mut UnitClass)) }) {
                            if (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) }) {
                                self.Status = (UnitMissionHuntState_WAITING as libc::c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (UnitMissionHuntState_WAITING as i32) => {
                        if !(self.IsDeploying != 0) {
                            self.Status = (UnitMissionHuntState_FIND_SPOT as libc::c_char);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            return (unsafe { FootClass::Mission_Hunt((self as *mut UnitClass)) });
        }
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
}
impl UnitClass {
    unsafe fn Overlap_List(&self, redraw: bool) -> *const i16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        redraw = redraw;
        let size: i32 = 256;
        if (redraw)
            && ((unsafe { ObjectClass::Is_Selected_By_Player((self as *const UnitClass)) })
                || (self.IsFiring != 0))
        {
            size += 24;
        }
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsGigundo
            != 0)
            || (self.IsAnimAttached != 0)
        {
            size = ((256) * (2));
        }
        return ((unsafe { Coord_Spillage_List_190(self.Coord, size) }).offset((1) as isize));
    }
}
impl UnitClass {
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let cancrush: bool = false;
        let cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return (MoveType_MOVE_NO);
        }
        if (((!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123)) != 0))
            && (!(unsafe {
                MapClass::In_Radar_21(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                    cell,
                )
            })))
            && (!(unsafe { FootClass::Is_Allowed_To_Leave_Map((self as *const UnitClass)) })))
            && (self.IsLocked != 0)
        {
            return (MoveType_MOVE_NO);
        }
        let retval: MoveType = MoveType_MOVE_OK;
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let optr: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if (((*optr).IsCrate != 0)
                && (!((if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type
                    as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .IsPlayerControl
                } else {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
                }) != 0)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))
            {
                return (MoveType_MOVE_NO);
            }
            if ((*optr).IsWall != 0) {
                if ((*optr).IsCrushable != 0)
                    && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsCrusher
                        != 0)
                {
                    cancrush = !(unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*cellptr).Owner,
                        )
                    });
                }
                if (!(cancrush))
                    && (unsafe { TechnoClass::Is_Weapon_Equipped((self as *const UnitClass)) })
                {
                    let whead: *const WarheadTypeClass = (*(*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon)
                        .WarheadPtr;
                    if ((*whead).IsWallDestroyer != 0)
                        || (((*whead).IsWoodDestroyer != 0) && ((*optr).IsWooden != 0))
                    {
                        if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                            retval = MoveType_MOVE_DESTROYABLE;
                        }
                    } else {
                        return (MoveType_MOVE_NO);
                    }
                }
            }
        }
        let crushable: bool = false;
        let obj: *mut ObjectClass = (unsafe { CellClass::Cell_Occupier(&raw const (*cellptr)) });
        'loop_: while !((obj).is_null()) {
            if (((obj).cast_const()) != (self as *const UnitClass)) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32))
                    && ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IsMineAware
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
                        })))
                {
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(obj as *mut BuildingClass)),
                            StructType_STRUCT_APMINE,
                        )
                    }) {
                        return (MoveType_MOVE_OK);
                    }
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(obj as *mut BuildingClass)),
                            StructType_STRUCT_AVMINE,
                        )
                    }) {
                        return (MoveType_MOVE_OK);
                    }
                }
                if ((obj) == (unsafe { RadioClass::Contact_With_Whom((self as *const UnitClass)) }))
                    && ((self.IsTethered != 0)
                        || ((((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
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
                if (((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    && (((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                        as i32)
                        == (self.NavCom as i32)))
                    && (self.IsTethered != 0)
                {
                    return (MoveType_MOVE_OK);
                }
                if ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))
                    && ((self.ArchiveTarget as i32)
                        == ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as i32))
                {
                    return (MoveType_MOVE_NO);
                }
                let is_moving: bool =
                    (unsafe { ObjectClass::Is_Foot(&raw const (*(obj).cast_const())) })
                        && (((unsafe { Target_Legal_185((*(obj as *mut FootClass)).NavCom) })
                            || ((unsafe {
                                FacingClass::Is_Rotating(
                                    &raw const (*(obj as *mut FootClass)).PrimaryFacing,
                                )
                            }) != 0))
                            || ((*(obj as *mut FootClass)).IsDriving != 0));
                if (unsafe {
                    HouseClass::Is_Ally_12(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (obj).cast_const(),
                    )
                }) {
                    if is_moving {
                        let face: i32 = (unsafe {
                            Dir_Facing_189(
                                (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }),
                            )
                        });
                        let techface: i32 = ((unsafe {
                            Dir_Facing_189(
                                (unsafe {
                                    FacingClass::to_DirType(
                                        &raw const (*(obj as *const FootClass)).PrimaryFacing,
                                    )
                                }),
                            )
                        }) ^ (4));
                        if ((face) == (techface))
                            && ((unsafe {
                                ObjectClass::Distance_1((self as *const UnitClass), obj)
                            }) <= (511))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_MOVING_BLOCK as i32)) {
                            retval = MoveType_MOVE_MOVING_BLOCK;
                        }
                    } else {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if (((*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                self.Coord,
                            )
                        }))
                        .Zones[((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MZone) as usize] as i32)
                            != ((*cellptr).Zones[((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .MZone) as usize] as i32))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_TEMP as i32)) {
                            retval = MoveType_MOVE_TEMP;
                        }
                    }
                } else {
                    if (!(unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        || (!(unsafe {
                            TechnoClass::Is_Cloaked_76(
                                &raw const (*(obj as *mut TechnoClass).cast_const()),
                                (self as *const UnitClass),
                                false,
                            )
                        }))
                    {
                        let crusher: bool = ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .IsCrusher
                            != 0);
                        if (!(crusher))
                            || (!((*(unsafe {
                                ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                            }))
                            .IsCrushable
                                != 0))
                        {
                            if ((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon)
                                .is_null()
                            {
                                return (MoveType_MOVE_NO);
                            }
                            'switch: {
                                match {
                                    ((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) })
                                        as i32)
                                } {
                                    __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                        return (MoveType_MOVE_NO);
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
        if ((!(cancrush)) && ((retval as i32) != (MoveType_MOVE_DESTROYABLE as i32)))
            && (((*(unsafe {
                GroundTypeRecorder::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_113)),
                    ((unsafe { CellClass::Land_Type(&raw const (*cellptr)) }) as i32),
                )
            }))
            .Cost[((*(unsafe {
                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .Speed) as usize])
                == (0))
        {
            return (MoveType_MOVE_NO);
        }
        if (((retval as i32) == (MoveType_MOVE_OK as i32)) && (!(crushable)))
            && ((((*cellptr).Flag.Composite as i32) & (63)) != (0))
        {
            if ((*cellptr).Flag.Occupy.Vehicle != 0) {
                retval = MoveType_MOVE_MOVING_BLOCK;
            } else {
                if (((*cellptr).InfType as i32) != (HousesType_HOUSE_NONE as i32))
                    && (unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*cellptr).InfType,
                        )
                    })
                {
                    retval = MoveType_MOVE_MOVING_BLOCK;
                } else {
                    if !((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .IsCrusher
                        != 0)
                    {
                        if (!(((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .PrimaryWeapon)
                            .is_null()))
                            && ((*(*(*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon)
                                .Bullet)
                                .IsAntiGround
                                != 0)
                        {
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
            if (!(!(unsafe { CellClass::Cell_Unit(&raw const (*cellptr)) }).is_null()))
                || (!((*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(
                        &raw const (*(unsafe { CellClass::Cell_Unit(&raw const (*cellptr)) }))
                            .Class,
                    )
                }))
                .IsCrushable
                    != 0))
            {
                return (MoveType_MOVE_MOVING_BLOCK);
            }
        }
        return (retval);
    }
}
impl UnitClass {
    pub unsafe fn Init() {
        (unsafe {
            DynamicVectorClass_UnitClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
            )
        });
    }
}
impl UnitClass {
    unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { FootClass::Start_Driver((self as *mut UnitClass), headto) })
            && (self.IsActive != 0)
        {
            (unsafe {
                DriveClass::Mark_Track((self as *mut UnitClass), (*headto), MarkType_MARK_DOWN)
            });
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    unsafe fn What_Action_39(&self, object: *const ObjectClass) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_23((self as *const UnitClass), object) });
        if ((action as i32) == (ActionType_ACTION_NONE as i32))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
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
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (!(unsafe { TechnoClass::Can_Player_Fire((self as *const UnitClass)) }))
        {
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsCrusher
                != 0)
                && ((*(unsafe { ObjectClass::Class_Of(&raw const (*object)) })).IsCrushable != 0)
            {
                action = ActionType_ACTION_MOVE;
            } else {
                action = ActionType_ACTION_SELECT;
            }
        }
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                (unsafe {
                    ObjectClass::Mark(&raw mut (*(self as *const UnitClass)), MarkType_MARK_UP)
                });
                if !((unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                        })),
                        (unsafe {
                            Coord_Cell_72(
                                (unsafe {
                                    Adjacent_Cell_99(
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *const UnitClass))
                                        }),
                                        FacingType_FACING_NW,
                                    )
                                }),
                            )
                        }),
                    )
                }) != 0)
                {
                    action = ActionType_ACTION_NO_DEPLOY;
                }
                (unsafe {
                    ObjectClass::Mark(&raw mut (*(self as *const UnitClass)), MarkType_MARK_DOWN)
                });
            } else {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MINELAYER as i32))
                {
                    if ((!(self.Ammo != 0))
                        || (!(unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_9(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *const UnitClass))
                                        }),
                                    )
                                })),
                            )
                        })
                        .is_null()))
                        || ((((*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                (unsafe { ObjectClass::Center_Coord((self as *const UnitClass)) }),
                            )
                        }))
                        .Smudge as i32)
                            != (SmudgeType_SMUDGE_NONE as i32))
                            && ((*(unsafe {
                                SmudgeTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            (unsafe {
                                                ObjectClass::Center_Coord(
                                                    (self as *const UnitClass),
                                                )
                                            }),
                                        )
                                    }))
                                    .Smudge,
                                )
                            }))
                            .IsBib
                                != 0))
                    {
                        action = ActionType_ACTION_NO_DEPLOY;
                    }
                } else {
                    if (((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_CHRONOTANK as i32))
                        || (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_MAD as i32))
                    {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_CHRONOTANK as i32))
                        {
                            if ((unsafe {
                                CDTimerClass_FrameTimerClass_::to_u32(
                                    &raw const self.MoebiusCountDown,
                                )
                            }) != 0)
                                || (((self.IsOwnedByPlayer != 0)
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    }))
                                    .UnitToTeleport
                                        != 0))
                                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                                        .IsTargettingMode
                                        as i32)
                                        == (1)))
                            {
                                action = ActionType_ACTION_NO_DEPLOY;
                            }
                        }
                    } else {
                        if ((unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }) > (0))
                        {
                            if ((unsafe { CargoClass::How_Many((self as *const UnitClass)) })
                                == (0))
                            {
                                action = ActionType_ACTION_NO_DEPLOY;
                            }
                        } else {
                            action = ActionType_ACTION_NONE;
                        }
                    }
                }
            }
        }
        let is_player_controlled: bool =
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                ((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsPlayerControl
                    != 0)
                    && (((unsafe { (*object).Owner() }) as i32) != (HousesType_HOUSE_NONE as i32)))
                    && ((*(unsafe { HouseClass::As_Pointer((unsafe { (*object).Owner() })) }))
                        .IsPlayerControl
                        != 0))
            } else {
                ((unsafe {
                    TechnoClass::Is_Owned_By_Player(
                        (self as *const UnitClass),
                        std::ptr::null_mut(),
                    )
                }) && (((*(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .Class)
                    .House as i32)
                    == ((unsafe { (*object).Owner() }) as i32)))
            };
        if ((is_player_controlled)
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && (((unsafe {
                RadioClass::Transmit_Message_16(
                    &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (object as *mut TechnoClass),
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        if ((is_player_controlled) && ((action as i32) == (ActionType_ACTION_SELECT as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            let building: *mut BuildingClass = (object as *mut BuildingClass);
            if (((((*(*building).Class).Type as i32) == (StructType_STRUCT_REPAIR as i32))
                && (((unsafe {
                    RadioClass::Transmit_Message_16(
                        &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                        RadioMessageType_RADIO_CAN_LOAD,
                        building,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32)))
                && (!(unsafe { RadioClass::In_Radio_Contact(&raw const (*building)) })))
                && (!(unsafe { CargoClass::Is_Something_Attached(&raw const (*building)) }))
            {
                action = ActionType_ACTION_MOVE;
            }
        }
        if (((unsafe {
            HouseClass::Is_Ally_12(
                &raw const (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })
                    .cast_const()),
                object,
            )
        }) && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
            .IsPlayerControl
            != 0))
            && (unsafe { ObjectClass::Is_Techno(&raw const (*object)) }))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32))
        {
            'switch: {
                match {
                    ((unsafe {
                        RadioClass::Transmit_Message_16(
                            &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                            RadioMessageType_RADIO_CAN_LOAD,
                            (object as *mut TechnoClass),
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
                        action = ActionType_ACTION_NONE;
                        break 'switch;
                    }
                }
            };
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
}
impl UnitClass {
    unsafe fn What_Action_38(&self, cell: i16) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_22((self as *const UnitClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            && (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            cell,
                        )
                    })),
                )
            }) as i32)
                == (LandType_LAND_TIBERIUM as i32)))
            && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsToHarvest
                != 0)
        {
            return (ActionType_ACTION_HARVEST);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
}
impl UnitClass {
    pub unsafe fn Exit_Repair(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        let mut i: i32 = 0_i32;
        let mut cell: i16 = 0_i16;
        let mut found: bool = false;
        cell = ((((unsafe { Coord_Cell_72((*this).Coord) }) as i32)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut ExitRepair_213))[(unsafe {
                Dir_Facing_189((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }))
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
                    cell = ((((unsafe { Coord_Cell_72((*this).Coord) }) as i32)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut ExitRepair_213))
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
            (unsafe { MissionClass::Assign_Mission(this, MissionType_MISSION_MOVE) });
            (unsafe { (*this).Assign_Destination((unsafe { As_Target_198(cell) })) });
        }
    }
}
static mut ExitRepair_213: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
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
});
impl UnitClass {
    unsafe fn Mission_Guard(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
            != 0))
            && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsToHarvest
                != 0))
            && ((unsafe {
                HouseClass::Get_Quantity(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    StructType_STRUCT_REFINERY,
                )
            }) > (0)))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .IsTiberiumShort
                != 0))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_HARVEST)
            });
            return (1);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .IsBaseBuilding
                != 0)
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_UNLOAD)
            });
            return ((unsafe {
                MissionControlEntry::Normal_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize],
                )
            }) + (unsafe { Random_Pick_184(0, 2) }));
        }
        return (unsafe { FootClass::Mission_Guard((self as *mut UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Mission_Move(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        self.IsHarvesting = (false as u32);
        if !(unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) }) {
            (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
        }
        return (unsafe { FootClass::Mission_Move((self as *mut UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Mission_Enter(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsToHarvest
            != 0)
        {
            let contact: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if (contact).is_null() {
                contact = (unsafe { TechnoClass::As_Techno_2(self.ArchiveTarget, true) });
            }
            if ((!((contact).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(
                        &raw const (*(contact as *mut BuildingClass)),
                        StructType_STRUCT_REFINERY,
                    )
                })
            {
                self.TiberiumUnloadRefinery =
                    (unsafe { ObjectClass::As_Target(&raw const (*contact)) });
            }
        }
        return (unsafe { FootClass::Mission_Enter((self as *mut UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Desired_Load_Dir(&self, passenger: *mut ObjectClass, moveto: *mut i16) -> DirType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let faceto: DirType = 0_u8;
        if !((passenger).is_null()) {
            faceto = (unsafe { Direction_108((passenger).cast_const()) });
        } else {
            faceto = (unsafe {
                let _a: DirType = (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                operator_add_111(_a, DirType_DIR_S)
            });
        }
        let bestdir: FacingType = FacingType_FACING_N;
        let bestval: i32 = -1_i32;
        {
            let face: FacingType = FacingType_FACING_N;
            'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let value: i32 = 0;
                    let cellnum: i16 = ((unsafe {
                        Adjacent_Cell_99(((unsafe { Coord_Cell_72(self.Coord) }) as u32), face)
                    }) as i16);
                    if !((passenger).is_null()) {
                        value = if (((unsafe {
                            ObjectClass::Can_Enter_Cell(
                                &raw const (*(passenger).cast_const()),
                                cellnum,
                            )
                        }) == (MoveType_MOVE_OK as i32))
                            || (((unsafe { Coord_Cell_72((*passenger).Coord) }) as i32)
                                == (cellnum as i32)))
                        {
                            128
                        } else {
                            -128_i32
                        };
                    } else {
                        let cell: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                cellnum,
                            )
                        })) as *mut CellClass);
                        if ((((((*(unsafe {
                            GroundTypeRecorder::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Ground_113,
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
                                        &raw const (*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                        })
                                        .cast_const()),
                                        (unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(cell).cast_const()),
                                            )
                                        })
                                        .cast_const(),
                                    )
                                }))
                            {
                                value = -128_i32;
                            } else {
                                value = 128;
                            }
                        }
                    }
                    value -= ((unsafe {
                        ABS_112(
                            ((((unsafe { Facing_Dir_188((face as i32)) }) as i8) as i32)
                                - ((faceto as i8) as i32)),
                        )
                    }) as i32);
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
                    operator_post_inc_11(_value, 0)
                });
            }
        }
        (*moveto) = 0_i16;
        if ((bestval) > (0)) {
            (*moveto) = ((unsafe {
                Adjacent_Cell_99(((unsafe { Coord_Cell_72(self.Coord) }) as u32), bestdir)
            }) as i16);
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _desired_to_actual_197))
                [(bestdir) as usize]);
        }
        return (DirType_DIR_S);
    }
}
impl UnitClass {
    pub unsafe fn Flag_Attach(this: *mut Self, mut house: HousesType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if ((house as i32) != (HousesType_HOUSE_NONE as i32))
            && (((*this).Flagged as i32) == (HousesType_HOUSE_NONE as i32))
        {
            (*this).Flagged = house;
            (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    pub unsafe fn Flag_Remove(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if (((*this).Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            (*this).Flagged = HousesType_HOUSE_NONE;
            (unsafe { FootClass::Mark(this, MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    unsafe fn Pip_Count(&self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                })),
            )
        }) > (0))
        {
            return (unsafe { CargoClass::How_Many((self as *const UnitClass)) });
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MINELAYER as i32))
        {
            let retval: i32 = 0;
            if ((self.Ammo) > (0)) {
                retval = (unsafe {
                    let _lvalue: i32 = (unsafe {
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Max_Pips()
                    });
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_4(
                        &raw mut _rvalue,
                        self.Ammo,
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .MaxAmmo,
                    );
                    operator_mul_17(_lvalue, &mut _rvalue)
                });
                if !(retval != 0) {
                    retval = 1;
                }
            }
            return (retval);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_HARVESTER as i32))
        {
            return (((self.Gold as i32) + (self.Gems as i32)) / (4));
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_CHRONOTANK as i32))
        {
            let fulldur: i32 = (unsafe {
                fixed::operator_mul_16(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut ChronoTankDuration_118,
                    )),
                    ((15) * (60)),
                )
            });
            return ((((fulldur as u32).wrapping_sub(
                (unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const self.MoebiusCountDown)
                }),
            ))
            .wrapping_div((((fulldur) / (5)) as u32))) as i32);
        }
        return (0);
    }
}
impl UnitClass {
    pub unsafe fn APC_Close_Door(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        (unsafe { DoorClass::Close_Door(this, 10, 2) });
    }
}
impl UnitClass {
    pub unsafe fn APC_Open_Door(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    (this as *const ::libc::c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if (!((*this).IsDriving != 0)) && (!((*this).IsRotating != 0)) {
            if (((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }) as i32)
                == (DirType_DIR_NW as i32))
                || (((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }) as i32)
                    == (DirType_DIR_NE as i32))
            {
                (unsafe { DoorClass::Open_Door(this, 10, 2) });
            } else {
                (unsafe { DoorClass::Open_Door(this, 1, 2) });
            }
        }
    }
}
impl UnitClass {
    unsafe fn Crew_Type(&self) -> InfantryType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .PrimaryWeapon)
            .is_null()
        {
            if (unsafe { Percent_Chance_187(50) }) {
                return (InfantryType_INFANTRY_C1);
            } else {
                return (InfantryType_INFANTRY_C7);
            }
        }
        return (unsafe { TechnoClass::Crew_Type((self as *const UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Mission_Repair(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let nearest: *mut BuildingClass = (unsafe {
            TechnoClass::Find_Docking_Bay(
                (self as *mut UnitClass),
                StructType_STRUCT_REFINERY,
                true,
            )
        });
        self.IsHarvesting = (false as u32);
        if (nearest).is_null() {
            if !((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
                != 0)
            {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
        } else {
            if (((unsafe {
                RadioClass::Transmit_Message_16(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_HELLO,
                    nearest,
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut UnitClass),
                        MissionType_MISSION_ENTER,
                    )
                });
                return (1);
            }
        }
        return (unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        });
    }
}
impl UnitClass {
    unsafe fn Fire_Direction(&self) -> DirType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsTurretEquipped
            != 0)
        {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_V2_LAUNCHER as i32))
            {
                let diff1: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_E)
                });
                let diff2: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_W)
                });
                diff1 = (unsafe { ABS_112(diff1) });
                diff2 = (unsafe { ABS_112(diff2) });
                let diff: i32 = (if ((diff1) < (diff2)) {
                    (diff1)
                } else {
                    (diff2)
                });
                let adj: i32 = ((unsafe {
                    Fixed_To_Cardinal_110(
                        ((unsafe {
                            ABS_112(
                                (unsafe {
                                    FacingClass::Difference_13(
                                        &raw const self.SecondaryFacing,
                                        DirType_DIR_N,
                                    )
                                }),
                            )
                        }) as u32),
                        (((64) - (diff)) as u32),
                    )
                }) as i32);
                if ((unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_N)
                }) < (0))
                {
                    return ((((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) })
                        as i32)
                        - (((adj) as DirType) as i32)) as DirType);
                } else {
                    return (unsafe {
                        let _a: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) });
                        operator_add_111(_a, ((adj) as DirType))
                    });
                }
            }
            return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
        }
        return (unsafe { TechnoClass::Fire_Direction((self as *const UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Ok_To_Move(&self, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsLockTurret
            != 0)
        {
            if (self.IsRotating != 0) {
                return (false);
            } else {
                if ((unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) })
                    != 0)
                {
                    (unsafe {
                        FacingClass::Set_Desired(
                            &raw mut (*((self as *const UnitClass) as *mut UnitClass))
                                .SecondaryFacing,
                            dir,
                        )
                    });
                    return (false);
                }
            }
        }
        return (true);
    }
}
impl UnitClass {
    unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let dir: DirType = 0_u8;
        let diff: i32 = 0_i32;
        let fire: FireErrorType =
            (unsafe { TechnoClass::Can_Fire((self as *const UnitClass), target, which) });
        if ((fire as i32) == (FireErrorType_FIRE_OK as i32)) {
            let weapon: *const WeaponTypeClass = if ((which) == (0)) {
                (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .PrimaryWeapon
            } else {
                (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .SecondaryWeapon
            };
            if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsNoFireWhileMoving)
                != 0)
                && (unsafe { Target_Legal_185(self.NavCom) })
            {
                return (FireErrorType_FIRE_MOVING);
            }
            if ((!(self.IsFiring != 0)) && (self.IsRotating != 0))
                && (((*(*weapon).Bullet).ROT) == (0))
            {
                return (FireErrorType_FIRE_ROTATING);
            }
            dir = (unsafe { Direction_106(target) });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsTurretEquipped
                != 0)
            {
                diff =
                    (unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) });
            } else {
                diff = (unsafe { FacingClass::Difference_13(&raw const self.PrimaryFacing, dir) });
            }
            diff = (unsafe { ABS_112(diff) });
            if (((*(*weapon).Bullet).ROT) != (0)) {
                diff >>= 2;
            }
            if ((diff) < (8)) {
                return (unsafe {
                    TechnoClass::Can_Fire((self as *const UnitClass), target, which)
                });
            }
            return (FireErrorType_FIRE_FACING);
        }
        return (fire);
    }
}
impl UnitClass {
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let bullet: *mut BulletClass = std::ptr::null_mut();
        let weap: *const WeaponTypeClass = if ((which) == (0)) {
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon
        } else {
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .SecondaryWeapon
        };
        if (weap).is_null() {
            return std::ptr::null_mut();
        }
        if (((unsafe { self.Can_Fire(target, which) }) as i32) == (FireErrorType_FIRE_OK as i32)) {
            bullet = (unsafe { TechnoClass::Fire_At((self as *mut UnitClass), target, which) });
            if !((bullet).is_null()) {
                if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .Type as i32)
                    == (UnitType_UNIT_DEMOTRUCK as i32))
                    && (self.IsActive != 0)
                {
                    {
                        let __p = (self as *mut UnitClass);
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_V2_LAUNCHER as i32))
                    && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Reload) })
                        == (0_u32))
                {
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_6(
                            &raw mut self.Reload,
                            (((15) * (30)) as u32),
                        )
                    });
                }
            }
        }
        return (bullet);
    }
}
impl UnitClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        return &(*(unsafe { CCPtr_UnitTypeClass_::operator_deref(&raw const self.Class) }));
    }
}
impl UnitClass {
    unsafe fn Tiberium_Load(&self, __return: *mut fixed) {
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_HARVESTER as i32))
        {
            __return.write(
                ({
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_4(
                        &raw mut __v,
                        self.Tiberium,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount,
                    );
                    __v
                }),
            );
            return;
        }
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, (0));
            __v
        });
        return;
    }
}
impl UnitClass {
    unsafe fn Find_Best_Refinery(&self) -> *mut BuildingClass {
        if (unsafe { Target_Legal_185(self.TiberiumUnloadRefinery) }) {
            let refinery: *mut BuildingClass =
                (unsafe { TechnoClass::As_Building(self.TiberiumUnloadRefinery, true) });
            if (((((!((refinery).is_null()))
                && (unsafe {
                    let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                    WeaklyEqualityComparableWithUnsafe::equal(&raw const (*refinery).House, _rvalue)
                }))
                && (!((*refinery).IsInLimbo != 0)))
                && (((*refinery).Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*refinery), StructType_STRUCT_REFINERY)
                }))
                && (((*(unsafe {
                    MapClass::operator_index_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        (unsafe { ObjectClass::Center_Coord(&raw const (*refinery)) }),
                    )
                }))
                .Zones[((*(unsafe {
                    TechnoClass::Techno_Type_Class((self as *const UnitClass))
                }))
                .MZone) as usize] as i32)
                    == ((*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            (unsafe { ObjectClass::Center_Coord((self as *const UnitClass)) }),
                        )
                    }))
                    .Zones[((*(unsafe {
                        TechnoClass::Techno_Type_Class((self as *const UnitClass))
                    }))
                    .MZone) as usize] as i32))
            {
                return refinery;
            } else {
                (*(&raw const self.TiberiumUnloadRefinery).cast_mut()) = (0_u16);
            }
        }
        return (unsafe {
            TechnoClass::Find_Docking_Bay(
                (self as *const UnitClass),
                StructType_STRUCT_REFINERY,
                false,
            )
        });
    }
}
impl UnitClass {
    unsafe fn Offload_Tiberium_Bail(&mut self) -> i32 {
        assert!((self.IsActive != 0));
        if (self.Tiberium != 0) {
            self.Tiberium.postfix_dec();
        }
        return (0);
    }
}
impl UnitClass {
    unsafe fn Approach_Target(&mut self) {
        assert!((self.IsActive != 0));
        if ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
            != 0))
            && (unsafe { Target_Legal_185(self.TarCom) }))
            && (!(unsafe { Target_Legal_185(self.NavCom) }))
        {
            let target: *mut TechnoClass = (unsafe { TechnoClass::As_Techno_2(self.TarCom, true) });
            if ((((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsCrusher
                != 0)
                && ((unsafe {
                    let _coord: u32 = (self.TarCom as u32);
                    ObjectClass::Distance_27((self as *mut UnitClass), _coord)
                }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                    .CrushDistance)))
                && (!(target).is_null()))
                && ((*(unsafe { ObjectClass::Class_Of(&raw const (*target)) })).IsCrushable != 0)
            {
                (unsafe {
                    let _target: u16 = self.TarCom;
                    self.Assign_Destination(_target)
                });
                return;
            }
        }
        (unsafe { FootClass::Approach_Target((self as *mut UnitClass)) });
    }
}
impl UnitClass {
    unsafe fn Overrun_Square(&mut self, cell: i16, threaten: bool) {
        assert!((self.IsActive != 0));
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass);
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrusher
            != 0)
        {
            if threaten {
                if ((((*cellptr).Flag.Composite as i32) & (31)) != 0) {
                    (unsafe { CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, false) });
                }
            } else {
                let object: *mut ObjectClass =
                    (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
                let crushed: i32 = (false as i32);
                'loop_: while !((object).is_null()) {
                    if (((*(unsafe {
                        ObjectClass::Class_Of(&raw const (*(object).cast_const()))
                    }))
                    .IsCrushable
                        != 0)
                        && (!(unsafe {
                            HouseClass::Is_Ally_12(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                })
                                .cast_const()),
                                (object).cast_const(),
                            )
                        })))
                        && ((unsafe {
                            ObjectClass::Distance_27(
                                (self as *mut UnitClass),
                                (unsafe {
                                    ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                                }),
                            )
                        }) < ((256) / (2)))
                    {
                        let next: *mut ObjectClass = (*object).Next;
                        crushed = (true as i32);
                        (unsafe { Sound_Effect_199(71, self.Coord) });
                        if (((*object).Height) == (0)) {
                            let anim: *mut AnimClass = {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CORPSE1,
                                    (unsafe {
                                        ObjectClass::Center_Coord(
                                            &raw const (*(object).cast_const()),
                                        )
                                    }),
                                );
                                __p
                            };
                            if !((anim).is_null()) {
                                (unsafe {
                                    AnimClass::Set_Owner(
                                        &raw mut (*anim),
                                        (unsafe { (*object).Owner() }),
                                    )
                                });
                            }
                        }
                        (unsafe {
                            ObjectClass::Record_The_Kill(
                                &raw mut (*object),
                                (self as *mut UnitClass),
                            )
                        });
                        (unsafe { ObjectClass::Mark(&raw mut (*object), MarkType_MARK_UP) });
                        (unsafe { ObjectClass::Limbo(&raw mut (*object)) });
                        {
                            let __p = object;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        object = next;
                    } else {
                        object = (*object).Next;
                    }
                }
                if (crushed != 0) {
                    (unsafe { TechnoClass::Do_Uncloak((self as *mut UnitClass)) });
                }
            }
        }
    }
}
impl UnitClass {
    unsafe fn Assign_Destination(&mut self, target: u16) {
        assert!((self.IsActive != 0));
        if ((target as i32) == (self.NavCom as i32)) {
            return;
        }
        if ((unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) })
            && ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    })),
                )
            }) > (0)))
            && (unsafe {
                ObjectClass::Is_Infantry(
                    &raw const (*(unsafe {
                        RadioClass::Contact_With_Whom((self as *mut UnitClass))
                    })),
                )
            })
        {
            (unsafe {
                RadioClass::Transmit_Message_17(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_OVER_OUT,
                )
            });
        }
        let b: *mut BuildingClass = (unsafe { TechnoClass::As_Building(target, true) });
        if ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
            || ((self.MissionQueue as i32) == (MissionType_MISSION_ENTER as i32))
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }) {
                if !((b).is_null()) {
                    if (unsafe { RadioClass::In_Radio_Contact(&raw const (*b)) }) {
                        self.ArchiveTarget = target;
                        if (unsafe {
                            BuildingClass::operator_ne(&raw const (*b), StructType_STRUCT_REPAIR)
                        }) {
                            target = (0_u16);
                        }
                    } else {
                        if (((unsafe {
                            RadioClass::Transmit_Message_16(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_DOCKING,
                                b,
                            )
                        }) as i32)
                            != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_17(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            if (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*b),
                                    StructType_STRUCT_REPAIR,
                                )
                            }) {
                                self.ArchiveTarget = target;
                            }
                        }
                        if (unsafe {
                            BuildingClass::operator_ne(&raw const (*b), StructType_STRUCT_REPAIR)
                        }) {
                            self.ArchiveTarget = target;
                            target = (0_u16);
                        }
                    }
                } else {
                    let techno: *mut TechnoClass =
                        (unsafe { TechnoClass::As_Techno_2(target, true) });
                    if !((techno).is_null()) {
                        if (unsafe { RadioClass::In_Radio_Contact(&raw const (*techno)) }) {
                            self.ArchiveTarget = target;
                        } else {
                            if (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    techno,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (((unsafe {
                                    RadioClass::Transmit_Message_17(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_DOCKING,
                                    )
                                }) as i32)
                                    != (RadioMessageType_RADIO_ROGER as i32))
                                {
                                    (unsafe {
                                        RadioClass::Transmit_Message_17(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                } else {
                                    return;
                                }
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
        if (!((b).is_null()))
            && (unsafe { BuildingClass::operator_eq(&raw const (*b), StructType_STRUCT_REPAIR) })
        {
            if (unsafe { RadioClass::In_Radio_Contact(&raw const (*b)) })
                && ((unsafe { RadioClass::Contact_With_Whom(&raw const (*b)) })
                    != (self as *mut UnitClass))
            {
                self.ArchiveTarget = target;
            } else {
                if (((unsafe {
                    RadioClass::Transmit_Message_16(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_HELLO,
                        b,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32))
                {
                    let cell: i16 = ((((unsafe {
                        Coord_Cell_72((unsafe { ObjectClass::Center_Coord(&raw const (*b)) }))
                    }) as i32)
                        + (((1) << (6)) - (1))) as i16);
                    if (((*(unsafe {
                        GroundTypeRecorder::operator_index_1(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_113)),
                            ((unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            cell,
                                        )
                                    })),
                                )
                            }) as i32),
                        )
                    }))
                    .Cost[((*(unsafe {
                        TechnoClass::Techno_Type_Class((self as *mut UnitClass))
                    }))
                    .Speed) as usize])
                        > (0))
                    {
                        if (((unsafe {
                            RadioClass::Transmit_Message_17(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_DOCKING,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                FootClass::Assign_Destination((self as *mut UnitClass), target)
                            });
                            self.Path[(0) as usize] = FacingType_FACING_NONE;
                            return;
                        }
                        (unsafe {
                            RadioClass::Transmit_Message_17(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                    }
                }
            }
        }
        (unsafe { DriveClass::Assign_Destination((self as *mut UnitClass), target) });
    }
}
impl UnitClass {
    unsafe fn Greatest_Threat(&self, threat: ThreatType) -> u16 {
        assert!((self.IsActive != 0));
        if !(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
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
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon),
                        )
                    }),
                )
            });
        }
        if !(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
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
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .SecondaryWeapon),
                        )
                    }),
                )
            });
        }
        return (unsafe {
            FootClass::Greatest_Threat((self as *const UnitClass).cast_const(), threat)
        });
    }
}
impl UnitClass {
    pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut unit: *mut UnitClass = std::ptr::null_mut();
        let mut inhouse: HousesType = (0 as libc::c_char);
        let mut classid: UnitType = (0 as libc::c_char);
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { UnitClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const libc::c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw mut (*ini),
                            (unsafe { UnitClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    (unsafe {
                        let _buffer: *mut libc::c_char = buf.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                        CCINIClass::Get_String_16(
                            &raw mut (*ini),
                            (unsafe { UnitClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    inhouse = (unsafe {
                        HouseTypeClass::From_Name(
                            (unsafe { strtok_214(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                        )
                    });
                    if ((inhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        classid = (unsafe {
                            UnitTypeClass::From_Name(
                                (unsafe { strtok_214(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )
                        });
                        if ((classid as i32) != (UnitType_UNIT_NONE as i32)) {
                            if !((unsafe { HouseClass::As_Pointer(inhouse) }).is_null()) {
                                unit = {
                                    let __p: *mut UnitClass =
                                        Box::leak(Box::new(<UnitClass>::zero_init()));
                                    UnitClass::construct_3(__p, classid, inhouse);
                                    __p
                                };
                                if !((unit).is_null()) {
                                    let mut strength: i32 = (unsafe {
                                        atoi_215(
                                            (unsafe {
                                                strtok_214(std::ptr::null_mut(), c",\r\n".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    let mut cell: i16 = ((unsafe {
                                        atoi_215(
                                            (unsafe {
                                                strtok_214(std::ptr::null_mut(), c",\r\n".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    })
                                        as i16);
                                    let mut coord: u32 = (unsafe { Cell_Coord_181(cell) });
                                    let mut dir: DirType = ((unsafe {
                                        atoi_215(
                                            (unsafe {
                                                strtok_214(std::ptr::null_mut(), c",\r\n".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    })
                                        as DirType);
                                    let mut mission: MissionType = (unsafe {
                                        MissionClass::Mission_From_Name(
                                            (unsafe {
                                                strtok_214(std::ptr::null_mut(), c",\n\r".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    (unsafe {
                                        CCPtr_TriggerClass_::operator_assign_12(
                                            &raw mut (*unit).Trigger,
                                            std::ptr::null_mut(),
                                        )
                                    });
                                    let mut tp: *mut TriggerTypeClass = (unsafe {
                                        TriggerTypeClass::From_Name(
                                            (unsafe {
                                                strtok_214(std::ptr::null_mut(), c",\r\n".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    if !((tp).is_null()) {
                                        let mut tt: *mut TriggerClass =
                                            (unsafe { Find_Or_Make_216(tp) });
                                        if !((tt).is_null()) {
                                            (*tt).AttachCount.postfix_inc();
                                            (unsafe {
                                                CCPtr_TriggerClass_::operator_assign_12(
                                                    &raw mut (*unit).Trigger,
                                                    tt,
                                                )
                                            });
                                        }
                                    }
                                    if (unsafe { (*unit).Unlimbo(coord, dir) }) {
                                        (*unit).Strength = ((unsafe {
                                            let _lvalue: i32 = ((*(unsafe {
                                                CCPtr_UnitTypeClass_::operator_arrow(
                                                    &raw const (*unit).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i32);
                                            let mut _rvalue: fixed = <fixed>::zero_init();
                                            fixed::construct_4(&raw mut _rvalue, strength, 256);
                                            operator_mul_17(_lvalue, &mut _rvalue)
                                        })
                                            as i16);
                                        if (((*unit).Strength as i32)
                                            > (((*(unsafe {
                                                CCPtr_UnitTypeClass_::operator_arrow(
                                                    &raw const (*unit).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i32)
                                                - (3)))
                                        {
                                            (*unit).Strength = ((*(unsafe {
                                                CCPtr_UnitTypeClass_::operator_arrow(
                                                    &raw const (*unit).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i16);
                                        }
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_125,
                                        ))
                                        .Type as i32)
                                            == (GameEnum_GAME_NORMAL as i32))
                                            || ((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const (*unit).House,
                                                )
                                            }))
                                            .IsHuman
                                                != 0)
                                        {
                                            (unsafe {
                                                MissionClass::Assign_Mission(
                                                    &raw mut (*unit),
                                                    mission,
                                                )
                                            });
                                            (unsafe { MissionClass::Commence(&raw mut (*unit)) });
                                        } else {
                                            (unsafe { (*unit).Enter_Idle_Mode(false) });
                                        }
                                    } else {
                                        {
                                            let __p = unit;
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
                index.postfix_inc();
            }
        }
    }
}
impl UnitClass {
    pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { UnitClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                            index,
                        )
                    }));
                    if ((!((unit).is_null())) && (!((*unit).IsInLimbo != 0)))
                        && ((*unit).IsActive != 0)
                    {
                        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
                        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                        (unsafe {
                            sprintf_217(
                                uname.as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(index).into()]),
                            )
                        });
                        {
                            let mut __tmp_53: fixed = <fixed>::zero_init();
                            (unsafe {
                                sprintf_217(
                                    buf.as_mut_ptr(),
                                    c"%s,%s,%d,%u,%d,%s,%s".as_ptr(),
                                    Box::new([
                                        ((*(*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*unit).House,
                                            )
                                        }))
                                        .Class)
                                            .IniName)
                                            .into(),
                                        ((*(unsafe {
                                            CCPtr_UnitTypeClass_::operator_arrow(
                                                &raw const (*unit).Class,
                                            )
                                        }))
                                        .IniName
                                        .as_mut_ptr())
                                        .into(),
                                        (unsafe {
                                            fixed::operator_mul_16(
                                                &(*{
                                                    (unsafe {
                                                        ObjectClass::Health_Ratio(
                                                            &raw const (*unit),
                                                            &raw mut __tmp_53,
                                                        )
                                                    });
                                                    &mut __tmp_53
                                                }),
                                                256,
                                            )
                                        })
                                        .into(),
                                        ((unsafe { Coord_Cell_72((*unit).Coord) }) as i32).into(),
                                        ((unsafe {
                                            FacingClass::Current(&raw const (*unit).PrimaryFacing)
                                        }) as i32)
                                            .into(),
                                        (unsafe { MissionClass::Mission_Name((*unit).Mission) })
                                            .into(),
                                        (if (unsafe {
                                            CCPtr_TriggerClass_::Is_Valid(
                                                &raw const (*unit).Trigger,
                                            )
                                        }) {
                                            (*(*(unsafe {
                                                CCPtr_TriggerClass_::operator_arrow(
                                                    &raw const (*unit).Trigger,
                                                )
                                            }))
                                            .Class)
                                                .IniName
                                                .as_ptr()
                                        } else {
                                            c"None".as_ptr()
                                        })
                                        .into(),
                                    ]),
                                )
                            })
                        };
                        (unsafe {
                            CCINIClass::Put_String(
                                &raw mut (*ini),
                                (unsafe { UnitClass::INI_Name() }).cast_const(),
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
}
impl UnitClass {
    pub unsafe fn Credit_Load(this: *const Self) -> i32 {
        return ((((*this).Gold as i32)
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).GoldValue))
            + (((*this).Gems as i32)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).GemValue)));
    }
}
impl UnitClass {
    pub unsafe fn Should_Crush_It(this: *const Self, mut it: *const TechnoClass) -> bool {
        assert!(((*this).IsActive != 0));
        if ((!((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsCrusher
            != 0))
            || ((it).is_null()))
            || (!((*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*it)) })).IsCrushable
                != 0))
        {
            return (false);
        }
        if ((unsafe { ObjectClass::Distance_25(this, it) })
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).CrushDistance))
        {
            return (false);
        }
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).IsHuman
            != 0)
            || (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .Difficulty as i32)
                == (DiffType_DIFF_HARD as i32))
        {
            return (false);
        }
        if (!(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .PrimaryWeapon)
            .is_null()))
            && ((*(*(*(unsafe {
                CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .PrimaryWeapon)
                .WarheadPtr)
                .IsWoodDestroyer
                != 0)
        {
            return (false);
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).IQ)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IQCrush))
        {
            return (false);
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*it)) }) as i32)
            == (RTTIType_RTTI_INFANTRY as i32))
            && (unsafe {
                InfantryClass::operator_eq(
                    &raw const (*(it as *mut InfantryClass)),
                    InfantryType_INFANTRY_SPY,
                )
            })
        {
            return (false);
        }
        return (true);
    }
}
impl UnitClass {
    unsafe fn Scatter(&mut self, threat: u32, forced: bool, nokidding: bool) {
        assert!((self.IsActive != 0));
        if (((self.Mission as i32) == (MissionType_MISSION_SLEEP as i32))
            || ((self.Mission as i32) == (MissionType_MISSION_STICKY as i32)))
            || ((self.Mission as i32) == (MissionType_MISSION_UNLOAD as i32))
        {
            return;
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
            [(self.Mission) as usize]
            .IsScatter
            != 0))
            && (!(forced))
        {
            return;
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            return;
        }
        if (unsafe { Target_Legal_185(self.NavCom) }) && (!(nokidding)) {
            return;
        }
        if ((threat) == (0_u32)) {
            (unsafe {
                let _target: u16 = (unsafe {
                    As_Target_186(
                        (unsafe {
                            let _coord: u32 = ((unsafe { Coord_Cell_72(self.Coord) }) as u32);
                            let _force: bool = ((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Speed
                                != 0);
                            MapClass::Nearby_Location_38(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                _coord,
                                _force,
                            )
                        }),
                    )
                });
                self.Assign_Destination(_target)
            });
        } else {
            (unsafe { DriveClass::Scatter((self as *mut UnitClass), threat, forced, nokidding) });
        }
    }
}
impl UnitClass {
    unsafe fn Limbo(&mut self) -> bool {
        if (unsafe { DriveClass::Limbo((self as *mut UnitClass)) }) {
            if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
                    HouseClass::Flag_Attach_2(
                        &raw mut (*(unsafe { HouseClass::As_Pointer(self.Flagged) })),
                        _cell,
                        false,
                    )
                });
                self.Flagged = HousesType_HOUSE_NONE;
            }
            return (true);
        }
        return (false);
    }
}
impl UnitClass {
    pub unsafe fn Apply_Temporary_Jamming_Shroud(
        this: *mut Self,
        mut house_to_apply_for: *mut HouseClass,
    ) -> u32 {
        let mut shroud_bits_applied: u32 = 0_u32;
        if (!((*this).IsActive != 0)) || (!((*this).Strength != 0)) {
            return shroud_bits_applied;
        }
        if !((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsGapper
            != 0)
        {
            return shroud_bits_applied;
        }
        let mut shroud_center: i16 =
            (unsafe { Coord_Cell_72((unsafe { ObjectClass::Center_Coord(this) })) });
        let mut centerx: i32 = (unsafe { Cell_X_178(shroud_center) });
        let mut centery: i32 = (unsafe { Cell_Y_179(shroud_center) });
        let mut trycell: i16 = 0_i16;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (31)) {
                'for_body: {
                    shroud_bits_applied <<= 1;
                    trycell = (unsafe {
                        let _x: i32 = ((centerx)
                            + ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _GapShroudXTable_207,
                            ))[(index) as usize]));
                        let _y: i32 = ((centery)
                            + ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _GapShroudYTable_208,
                            ))[(index) as usize]));
                        XY_Cell_180(_x, _y)
                    });
                    if (unsafe {
                        CellClass::Is_Mapped(
                            &raw const (*(unsafe {
                                MapClass::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_119,
                                    )),
                                    trycell,
                                )
                            })),
                            house_to_apply_for,
                        )
                    }) {
                        (unsafe {
                            MapClass::Jam_Cell(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                trycell,
                                (unsafe {
                                    CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                                }),
                            )
                        });
                        shroud_bits_applied |= 1_u32;
                    }
                }
                index.postfix_inc();
            }
        }
        if (shroud_bits_applied != 0) {
            (unsafe {
                MapClass::Constrained_Look(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                    (*this).Coord,
                    (((5) * (256)) as u16),
                    house_to_apply_for,
                )
            });
        }
        return shroud_bits_applied;
    }
}
impl UnitClass {
    pub unsafe fn Unapply_Temporary_Jamming_Shroud(
        this: *mut Self,
        mut house_to_unapply_for: *mut HouseClass,
        mut shroud_bits_applied: u32,
    ) {
        if (!((*this).IsActive != 0)) || (!((*this).Strength != 0)) {
            return;
        }
        if !((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsGapper
            != 0)
        {
            return;
        }
        let mut shroud_center: i16 =
            (unsafe { Coord_Cell_72((unsafe { ObjectClass::Center_Coord(this) })) });
        let mut centerx: i32 = (unsafe { Cell_X_178(shroud_center) });
        let mut centery: i32 = (unsafe { Cell_Y_179(shroud_center) });
        let mut trycell: i16 = 0_i16;
        {
            let mut index: i32 = 30;
            'loop_: while ((index) >= (0)) && (shroud_bits_applied != 0) {
                'for_body: {
                    if (((shroud_bits_applied) & (1_u32)) != 0) {
                        trycell = (unsafe {
                            let _x: i32 = ((centerx)
                                + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _GapShroudXTable_207,
                                ))[(index) as usize]));
                            let _y: i32 = ((centery)
                                + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _GapShroudYTable_208,
                                ))[(index) as usize]));
                            XY_Cell_180(_x, _y)
                        });
                        (unsafe {
                            MapClass::UnJam_Cell(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                trycell,
                                (unsafe {
                                    CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                                }),
                            )
                        });
                        (unsafe {
                            MapClass::Map_Cell(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                trycell,
                                house_to_unapply_for,
                            )
                        });
                    }
                    shroud_bits_applied >>= 1;
                }
                index.postfix_dec();
            }
        }
    }
}
impl UnitClass {
    pub unsafe fn Shroud_Regen(this: *mut Self) {
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) })).IsGapper
            != 0)
        {
            let mut index: i32 = 0_i32;
            let mut centerx: i32 = 0_i32;
            let mut centery: i32 = 0_i32;
            let mut trycell: i16 = 0_i16;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                || (unsafe { Is_Legacy_Render_Enabled_218() })
            {
                if (((*this).ShroudBits) != (-1_i64 as u32)) {
                    centerx = (unsafe { Cell_X_178((*this).ShroudCenter) });
                    centery = (unsafe { Cell_Y_179((*this).ShroudCenter) });
                    index = 30;
                    'loop_: while ((index) >= (0)) && ((*this).ShroudBits != 0) {
                        'for_body: {
                            if ((((*this).ShroudBits) & (1_u32)) != 0) {
                                trycell = (unsafe {
                                    let _x: i32 = ((centerx)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _GapShroudXTable_207,
                                        ))[(index) as usize]));
                                    let _y: i32 = ((centery)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _GapShroudYTable_208,
                                        ))[(index) as usize]));
                                    XY_Cell_180(_x, _y)
                                });
                                (unsafe {
                                    MapClass::UnJam_Cell(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        trycell,
                                        (unsafe {
                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                &raw const (*this).House,
                                            )
                                        }),
                                    )
                                });
                                (unsafe {
                                    MapClass::Map_Cell(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        trycell,
                                        (unsafe {
                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                &raw const (*this).House,
                                            )
                                        }),
                                    )
                                });
                            }
                            (*this).ShroudBits >>= 1;
                        }
                        index.postfix_dec();
                    }
                }
                if ((*this).IsActive != 0) && ((*this).Strength != 0) {
                    (*this).ShroudBits = 0_u32;
                    (*this).ShroudCenter =
                        (unsafe { Coord_Cell_72((unsafe { ObjectClass::Center_Coord(this) })) });
                    centerx = (unsafe { Cell_X_178((*this).ShroudCenter) });
                    centery = (unsafe { Cell_Y_179((*this).ShroudCenter) });
                    index = 0;
                    'loop_: while ((index) < (31)) {
                        'for_body: {
                            (*this).ShroudBits <<= 1;
                            trycell = (unsafe {
                                let _x: i32 = ((centerx)
                                    + ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _GapShroudXTable_207,
                                    ))[(index) as usize]));
                                let _y: i32 = ((centery)
                                    + ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _GapShroudYTable_208,
                                    ))[(index) as usize]));
                                XY_Cell_180(_x, _y)
                            });
                            if (unsafe {
                                CellClass::Is_Mapped(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            trycell,
                                        )
                                    })),
                                    (unsafe {
                                        CCPtr_HouseClass_::to_pmutHouseClass(
                                            &raw const (*this).House,
                                        )
                                    }),
                                )
                            }) {
                                (unsafe {
                                    MapClass::Jam_Cell(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        trycell,
                                        (unsafe {
                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                &raw const (*this).House,
                                            )
                                        }),
                                    )
                                });
                                (*this).ShroudBits |= 1_u32;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                    .IsPlayerControl
                    != 0)
                {
                    (unsafe {
                        MapClass::Constrained_Look(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            (*this).Coord,
                            (((5) * (256)) as u16),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                        )
                    });
                }
            } else {
                if (unsafe { Is_Legacy_Render_Enabled_218() }) {
                    {
                        let mut i: i32 = 0;
                        'loop_: while ((i)
                            < (unsafe {
                                DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_125,
                                    ))
                                    .Players,
                                )
                            }))
                        {
                            'for_body: {
                                let mut player_house: *mut HouseClass = (unsafe {
                                    HouseClass::As_Pointer ( ( * ( * ( unsafe { DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ :: operator_index_14 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)) . Players , i , ) } ) ) ) . Player . ID , )
                                });
                                if ((*player_house).IsHuman != 0)
                                    && (unsafe {
                                        let _lvalue: *mut HouseClass = player_house;
                                        operator_ne_55(_lvalue, &(*this).House)
                                    })
                                {
                                    (unsafe {
                                        MapClass::Constrained_Look(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            (*this).Coord,
                                            (((5) * (256)) as u16),
                                            player_house,
                                        )
                                    });
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
            }
        }
    }
}
impl UnitClass {
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        assert!((self.IsActive != 0));
        if (((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_APC as i32)))
            && (!(unsafe { Target_Legal_185(self.TarCom) })))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) })))
            && (((unsafe {
                let _techno: *const TechnoClass = (self as *mut UnitClass);
                HouseClass::Which_Zone(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    _techno,
                )
            }) as i32)
                != (ZoneType_ZONE_NONE as i32)))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
                != 0))
        {
            let needed: i32 = ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    })),
                )
            }) - (unsafe { CargoClass::How_Many((self as *mut UnitClass)) }));
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((needed) == (0)) {
                            break 'loop_;
                        }
                        let infantry: *mut InfantryClass = (*(unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_131,
                                )),
                                index,
                            )
                        }));
                        if ((((((((!((infantry).is_null())) && ((*infantry).IsActive != 0))
                            && (!((*infantry).IsInLimbo != 0)))
                            && (((*infantry).Strength as i32) > (0)))
                            && (unsafe {
                                let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                                WeaklyEqualityComparableWithUnsafe::equal(
                                    &raw const (*infantry).House,
                                    _rvalue,
                                )
                            }))
                            && (!(unsafe { Target_Legal_185((*infantry).TarCom) })))
                            && (!(unsafe { Target_Legal_185((*infantry).NavCom) })))
                            && ((unsafe {
                                ObjectClass::Distance_25((self as *mut UnitClass), infantry)
                            }) < ((7) * (256))))
                            && ((((*infantry).Mission as i32)
                                == (MissionType_MISSION_GUARD as i32))
                                || (((*infantry).Mission as i32)
                                    == (MissionType_MISSION_GUARD_AREA as i32)))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*infantry),
                                    MissionType_MISSION_ENTER,
                                )
                            });
                            (*infantry).ArchiveTarget =
                                (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                            needed.postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (unsafe { FootClass::Mission_Guard_Area((self as *mut UnitClass)) });
    }
}
impl DefaultConstructibleUnsafe for CCPtr_HouseClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_HouseClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TeamClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_TeamClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_TriggerClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CCPtr_UnitTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_UnitTypeClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CreditClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_InfantryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_InfantryClass_ptr_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_UnitClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_UnitClass_ptr_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_UnitTypeClass_::default_constructor is never defined")
    }
}
impl PartiallyOrderedWithUnsafe for fixed {
    unsafe fn greater(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) > ((*rvalue).Data.Raw));
    }
    unsafe fn less_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) <= ((*rvalue).Data.Raw));
    }
    unsafe fn greater_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) >= ((*rvalue).Data.Raw));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_HouseClass_ {
    unsafe fn equal(this: *const Self, rvalue: *const CCPtr_HouseClass_) -> bool {
        return (((*this).Ptr) == ((*rvalue).Ptr));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const CCPtr_HouseClass_) -> bool {
        return (((*this).Ptr) != ((*rvalue).Ptr));
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TeamClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TeamClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TriggerClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TriggerClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_UnitTypeClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_UnitTypeClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for fixed {
    unsafe fn equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) == ((*rvalue).Data.Raw));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) != ((*rvalue).Data.Raw));
    }
}
unsafe impl AbstractTypeClass for ObjectTypeClass {}
unsafe impl DriveClass for UnitClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        return &(*(unsafe { CCPtr_UnitTypeClass_::operator_deref(&raw const self.Class) }));
    }
    unsafe fn Scatter(&mut self, threat: u32, forced: bool, nokidding: bool) {
        assert!((self.IsActive != 0));
        if (((self.Mission as i32) == (MissionType_MISSION_SLEEP as i32))
            || ((self.Mission as i32) == (MissionType_MISSION_STICKY as i32)))
            || ((self.Mission as i32) == (MissionType_MISSION_UNLOAD as i32))
        {
            return;
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
            [(self.Mission) as usize]
            .IsScatter
            != 0))
            && (!(forced))
        {
            return;
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            return;
        }
        if (unsafe { Target_Legal_185(self.NavCom) }) && (!(nokidding)) {
            return;
        }
        if ((threat) == (0_u32)) {
            (unsafe {
                let _target: u16 = (unsafe {
                    As_Target_186(
                        (unsafe {
                            let _coord: u32 = ((unsafe { Coord_Cell_72(self.Coord) }) as u32);
                            let _force: bool = ((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Speed
                                != 0);
                            MapClass::Nearby_Location_38(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                _coord,
                                _force,
                            )
                        }),
                    )
                });
                self.Assign_Destination(_target)
            });
        } else {
            (unsafe { DriveClass::Scatter((self as *mut UnitClass), threat, forced, nokidding) });
        }
    }
    unsafe fn Turret_Facing(&self) -> DirType {
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsTurretEquipped
            != 0)
        {
            return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
        }
        return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
    }
    unsafe fn Pip_Count(&self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                })),
            )
        }) > (0))
        {
            return (unsafe { CargoClass::How_Many((self as *const UnitClass)) });
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MINELAYER as i32))
        {
            let retval: i32 = 0;
            if ((self.Ammo) > (0)) {
                retval = (unsafe {
                    let _lvalue: i32 = (unsafe {
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Max_Pips()
                    });
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_4(
                        &raw mut _rvalue,
                        self.Ammo,
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .MaxAmmo,
                    );
                    operator_mul_17(_lvalue, &mut _rvalue)
                });
                if !(retval != 0) {
                    retval = 1;
                }
            }
            return (retval);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_HARVESTER as i32))
        {
            return (((self.Gold as i32) + (self.Gems as i32)) / (4));
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_CHRONOTANK as i32))
        {
            let fulldur: i32 = (unsafe {
                fixed::operator_mul_16(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut ChronoTankDuration_118,
                    )),
                    ((15) * (60)),
                )
            });
            return ((((fulldur as u32).wrapping_sub(
                (unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const self.MoebiusCountDown)
                }),
            ))
            .wrapping_div((((fulldur) / (5)) as u32))) as i32);
        }
        return (0);
    }
    unsafe fn Crew_Type(&self) -> InfantryType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .PrimaryWeapon)
            .is_null()
        {
            if (unsafe { Percent_Chance_187(50) }) {
                return (InfantryType_INFANTRY_C1);
            } else {
                return (InfantryType_INFANTRY_C7);
            }
        }
        return (unsafe { TechnoClass::Crew_Type((self as *const UnitClass)) });
    }
    unsafe fn Fire_Direction(&self) -> DirType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsTurretEquipped
            != 0)
        {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_V2_LAUNCHER as i32))
            {
                let diff1: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_E)
                });
                let diff2: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_W)
                });
                diff1 = (unsafe { ABS_112(diff1) });
                diff2 = (unsafe { ABS_112(diff2) });
                let diff: i32 = (if ((diff1) < (diff2)) {
                    (diff1)
                } else {
                    (diff2)
                });
                let adj: i32 = ((unsafe {
                    Fixed_To_Cardinal_110(
                        ((unsafe {
                            ABS_112(
                                (unsafe {
                                    FacingClass::Difference_13(
                                        &raw const self.SecondaryFacing,
                                        DirType_DIR_N,
                                    )
                                }),
                            )
                        }) as u32),
                        (((64) - (diff)) as u32),
                    )
                }) as i32);
                if ((unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_N)
                }) < (0))
                {
                    return ((((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) })
                        as i32)
                        - (((adj) as DirType) as i32)) as DirType);
                } else {
                    return (unsafe {
                        let _a: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) });
                        operator_add_111(_a, ((adj) as DirType))
                    });
                }
            }
            return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
        }
        return (unsafe { TechnoClass::Fire_Direction((self as *const UnitClass)) });
    }
    unsafe fn Ok_To_Move(&self, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsLockTurret
            != 0)
        {
            if (self.IsRotating != 0) {
                return (false);
            } else {
                if ((unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) })
                    != 0)
                {
                    (unsafe {
                        FacingClass::Set_Desired(
                            &raw mut (*((self as *const UnitClass) as *mut UnitClass))
                                .SecondaryFacing,
                            dir,
                        )
                    });
                    return (false);
                }
            }
        }
        return (true);
    }
    unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let dir: DirType = 0_u8;
        let diff: i32 = 0_i32;
        let fire: FireErrorType =
            (unsafe { TechnoClass::Can_Fire((self as *const UnitClass), target, which) });
        if ((fire as i32) == (FireErrorType_FIRE_OK as i32)) {
            let weapon: *const WeaponTypeClass = if ((which) == (0)) {
                (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .PrimaryWeapon
            } else {
                (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .SecondaryWeapon
            };
            if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsNoFireWhileMoving)
                != 0)
                && (unsafe { Target_Legal_185(self.NavCom) })
            {
                return (FireErrorType_FIRE_MOVING);
            }
            if ((!(self.IsFiring != 0)) && (self.IsRotating != 0))
                && (((*(*weapon).Bullet).ROT) == (0))
            {
                return (FireErrorType_FIRE_ROTATING);
            }
            dir = (unsafe { Direction_106(target) });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsTurretEquipped
                != 0)
            {
                diff =
                    (unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) });
            } else {
                diff = (unsafe { FacingClass::Difference_13(&raw const self.PrimaryFacing, dir) });
            }
            diff = (unsafe { ABS_112(diff) });
            if (((*(*weapon).Bullet).ROT) != (0)) {
                diff >>= 2;
            }
            if ((diff) < (8)) {
                return (unsafe {
                    TechnoClass::Can_Fire((self as *const UnitClass), target, which)
                });
            }
            return (FireErrorType_FIRE_FACING);
        }
        return (fire);
    }
    unsafe fn Tiberium_Load(&self, __return: *mut fixed) {
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_HARVESTER as i32))
        {
            __return.write(
                ({
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_4(
                        &raw mut __v,
                        self.Tiberium,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).BailCount,
                    );
                    __v
                }),
            );
            return;
        }
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, (0));
            __v
        });
        return;
    }
    unsafe fn Find_Best_Refinery(&self) -> *mut BuildingClass {
        if (unsafe { Target_Legal_185(self.TiberiumUnloadRefinery) }) {
            let refinery: *mut BuildingClass =
                (unsafe { TechnoClass::As_Building(self.TiberiumUnloadRefinery, true) });
            if (((((!((refinery).is_null()))
                && (unsafe {
                    let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                    WeaklyEqualityComparableWithUnsafe::equal(&raw const (*refinery).House, _rvalue)
                }))
                && (!((*refinery).IsInLimbo != 0)))
                && (((*refinery).Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*refinery), StructType_STRUCT_REFINERY)
                }))
                && (((*(unsafe {
                    MapClass::operator_index_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        (unsafe { ObjectClass::Center_Coord(&raw const (*refinery)) }),
                    )
                }))
                .Zones[((*(unsafe {
                    TechnoClass::Techno_Type_Class((self as *const UnitClass))
                }))
                .MZone) as usize] as i32)
                    == ((*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            (unsafe { ObjectClass::Center_Coord((self as *const UnitClass)) }),
                        )
                    }))
                    .Zones[((*(unsafe {
                        TechnoClass::Techno_Type_Class((self as *const UnitClass))
                    }))
                    .MZone) as usize] as i32))
            {
                return refinery;
            } else {
                (*(&raw const self.TiberiumUnloadRefinery).cast_mut()) = (0_u16);
            }
        }
        return (unsafe {
            TechnoClass::Find_Docking_Bay(
                (self as *const UnitClass),
                StructType_STRUCT_REFINERY,
                false,
            )
        });
    }
    unsafe fn Sort_Y(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        return (unsafe { Coord_Add_94(self.Coord, 8388608_u32) });
    }
    unsafe fn Limbo(&mut self) -> bool {
        if (unsafe { DriveClass::Limbo((self as *mut UnitClass)) }) {
            if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
                    HouseClass::Flag_Attach_2(
                        &raw mut (*(unsafe { HouseClass::As_Pointer(self.Flagged) })),
                        _cell,
                        false,
                    )
                });
                self.Flagged = HousesType_HOUSE_NONE;
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        dir = (unsafe { Facing_Dir_188((unsafe { Dir_Facing_189(dir) })) });
        if (unsafe { FootClass::Unlimbo((self as *mut UnitClass), coord, dir) }) {
            self.SecondaryFacing = {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                FacingClass::construct_2(&raw mut __v, dir);
                __v
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .UScan),
            ) {
                (__tmp_29, __tmp_30) => {
                    (*__tmp_30) = (((*__tmp_30) as i64) | __tmp_29) as u32;
                }
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ActiveUScan),
            ) {
                (__tmp_31, __tmp_32) => {
                    (*__tmp_32) = (((*__tmp_32) as i64) | __tmp_31) as u32;
                }
            };
            if (self.IsCloakable != 0) && (!(self.IsLocked != 0)) {
                self.Cloak = CloakType_CLOAKED;
            }
            (unsafe { StageClass::Set_Rate((self as *mut UnitClass), 0) });
            (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
            return (true);
        }
        return (false);
    }
    unsafe fn Overlap_List(&self, redraw: bool) -> *const i16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        redraw = redraw;
        let size: i32 = 256;
        if (redraw)
            && ((unsafe { ObjectClass::Is_Selected_By_Player((self as *const UnitClass)) })
                || (self.IsFiring != 0))
        {
            size += 24;
        }
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsGigundo
            != 0)
            || (self.IsAnimAttached != 0)
        {
            size = ((256) * (2));
        }
        return ((unsafe { Coord_Spillage_List_190(self.Coord, size) }).offset((1) as isize));
    }
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let shapenum: i32 = 0_i32;
        let shapefile: *const ::libc::c_void = std::ptr::null();
        let facing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }))
        });
        let tfacing: i32 = (unsafe {
            Dir_To_32_92((unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }))
        });
        let rotation: DirType = DirType_DIR_N;
        let scale: i32 = 256;
        shapefile = (unsafe { Get_Image_Data_191() }).cast_const();
        if (shapefile).is_null() {
            return;
        }
        let is_hidden: bool =
            (((unsafe { TechnoClass::Visual_Character((self as *const UnitClass), false) })
                as i32)
                == (VisualType_VISUAL_HIDDEN as i32))
                && ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32));
        if !(is_hidden) {
            shapenum = (unsafe { UnitClass::Shape_Number((self as *const UnitClass)) });
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_ARTY as i32))
                && (self.IsInRecoilState != 0)
            {
                (unsafe {
                    Recoil_Adjust_192(
                        (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        &mut x,
                        &mut y,
                    )
                });
            }
            (unsafe {
                TechnoClass::Techno_Draw_Object(
                    (self as *const UnitClass),
                    shapefile,
                    shapenum,
                    x,
                    y,
                    window,
                    rotation,
                    scale,
                )
            });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsRadarEquipped
                != 0)
            {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MGG as i32))
                {
                    let x2: i32 = x;
                    let y2: i32 = y;
                    shapenum =
                        ((32) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) & (7)));
                    (unsafe {
                        let _dir: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                        UnitTypeClass::Turret_Adjust(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })
                            .cast_const()),
                            _dir,
                            &mut x2,
                            &mut y2,
                        )
                    });
                    (unsafe {
                        TechnoClass::Techno_Draw_Object(
                            (self as *const UnitClass),
                            shapefile,
                            shapenum,
                            x2,
                            y2,
                            window,
                            DirType_DIR_N,
                            256,
                        )
                    });
                } else {
                    shapenum = ((32)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (32)));
                    if (((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_TESLATANK as i32))
                    {
                        (unsafe {
                            TechnoClass::Techno_Draw_Object(
                                (self as *const UnitClass),
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                DirType_DIR_N,
                                256,
                            )
                        });
                    } else {
                        (unsafe {
                            TechnoClass::Techno_Draw_Object(
                                (self as *const UnitClass),
                                shapefile,
                                shapenum,
                                x,
                                ((y) - (5)),
                                window,
                                DirType_DIR_N,
                                256,
                            )
                        });
                    }
                }
            }
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsTurretEquipped
                != 0)
            {
                let xx: i32 = x;
                let yy: i32 = y;
                shapenum = (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_58))
                    [(tfacing) as usize])
                    + (32));
                if (self.IsInRecoilState != 0) {
                    (unsafe {
                        Recoil_Adjust_192(
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }),
                            &mut xx,
                            &mut yy,
                        )
                    });
                }
                (unsafe {
                    let _dir: DirType =
                        (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) });
                    UnitTypeClass::Turret_Adjust(
                        &raw const (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        })
                        .cast_const()),
                        _dir,
                        &mut xx,
                        &mut yy,
                    )
                });
                (unsafe {
                    TechnoClass::Techno_Draw_Object(
                        (self as *const UnitClass),
                        shapefile,
                        shapenum,
                        xx,
                        yy,
                        window,
                        DirType_DIR_N,
                        256,
                    )
                });
            }
        }
        if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            shapefile = (unsafe { MFCD::Retrieve(c"FLAGFLY.SHP".as_ptr()) });
            let flag_x: i32 = (((x) + ((256) / (2))) - (2));
            let flag_y: i32 = (((y) + (((3) * (256)) / (4)))
                - (unsafe { Get_Build_Frame_Height_193(shapefile) }));
            (unsafe {
                let _object: *const ObjectClass = (self as *const UnitClass);
                let _remap: *const ::libc::c_void = (unsafe {
                    let _remap: RemapType =
                        (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Remap;
                    HouseClass::Remap_Table_19(
                        &raw const (*(unsafe { HouseClass::As_Pointer(self.Flagged) })
                            .cast_const()),
                        false,
                        _remap,
                    )
                });
                let _house: HousesType = self.Flagged;
                CC_Draw_Shape_194(
                    _object,
                    c"FLAGFLY".as_ptr(),
                    shapefile,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (14)),
                    flag_x,
                    flag_y,
                    window,
                    (((2) | (1)) | (16)),
                    _remap,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)).UnitShadow,
                    DirType_DIR_N,
                    256,
                    _house,
                )
            });
        }
        (unsafe { TechnoClass::Draw_It((self as *const UnitClass), x, y, window) });
    }
    unsafe fn What_Action_38(&self, cell: i16) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_22((self as *const UnitClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            && (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            cell,
                        )
                    })),
                )
            }) as i32)
                == (LandType_LAND_TIBERIUM as i32)))
            && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsToHarvest
                != 0)
        {
            return (ActionType_ACTION_HARVEST);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
    unsafe fn What_Action_39(&self, object: *const ObjectClass) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let action: ActionType =
            (unsafe { TechnoClass::What_Action_23((self as *const UnitClass), object) });
        if ((action as i32) == (ActionType_ACTION_NONE as i32))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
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
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (!(unsafe { TechnoClass::Can_Player_Fire((self as *const UnitClass)) }))
        {
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsCrusher
                != 0)
                && ((*(unsafe { ObjectClass::Class_Of(&raw const (*object)) })).IsCrushable != 0)
            {
                action = ActionType_ACTION_MOVE;
            } else {
                action = ActionType_ACTION_SELECT;
            }
        }
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                (unsafe {
                    ObjectClass::Mark(&raw mut (*(self as *const UnitClass)), MarkType_MARK_UP)
                });
                if !((unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                        })),
                        (unsafe {
                            Coord_Cell_72(
                                (unsafe {
                                    Adjacent_Cell_99(
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *const UnitClass))
                                        }),
                                        FacingType_FACING_NW,
                                    )
                                }),
                            )
                        }),
                    )
                }) != 0)
                {
                    action = ActionType_ACTION_NO_DEPLOY;
                }
                (unsafe {
                    ObjectClass::Mark(&raw mut (*(self as *const UnitClass)), MarkType_MARK_DOWN)
                });
            } else {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MINELAYER as i32))
                {
                    if ((!(self.Ammo != 0))
                        || (!(unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_9(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *const UnitClass))
                                        }),
                                    )
                                })),
                            )
                        })
                        .is_null()))
                        || ((((*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                (unsafe { ObjectClass::Center_Coord((self as *const UnitClass)) }),
                            )
                        }))
                        .Smudge as i32)
                            != (SmudgeType_SMUDGE_NONE as i32))
                            && ((*(unsafe {
                                SmudgeTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            (unsafe {
                                                ObjectClass::Center_Coord(
                                                    (self as *const UnitClass),
                                                )
                                            }),
                                        )
                                    }))
                                    .Smudge,
                                )
                            }))
                            .IsBib
                                != 0))
                    {
                        action = ActionType_ACTION_NO_DEPLOY;
                    }
                } else {
                    if (((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_CHRONOTANK as i32))
                        || (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_MAD as i32))
                    {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_CHRONOTANK as i32))
                        {
                            if ((unsafe {
                                CDTimerClass_FrameTimerClass_::to_u32(
                                    &raw const self.MoebiusCountDown,
                                )
                            }) != 0)
                                || (((self.IsOwnedByPlayer != 0)
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    }))
                                    .UnitToTeleport
                                        != 0))
                                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                                        .IsTargettingMode
                                        as i32)
                                        == (1)))
                            {
                                action = ActionType_ACTION_NO_DEPLOY;
                            }
                        }
                    } else {
                        if ((unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }) > (0))
                        {
                            if ((unsafe { CargoClass::How_Many((self as *const UnitClass)) })
                                == (0))
                            {
                                action = ActionType_ACTION_NO_DEPLOY;
                            }
                        } else {
                            action = ActionType_ACTION_NONE;
                        }
                    }
                }
            }
        }
        let is_player_controlled: bool =
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                ((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsPlayerControl
                    != 0)
                    && (((unsafe { (*object).Owner() }) as i32) != (HousesType_HOUSE_NONE as i32)))
                    && ((*(unsafe { HouseClass::As_Pointer((unsafe { (*object).Owner() })) }))
                        .IsPlayerControl
                        != 0))
            } else {
                ((unsafe {
                    TechnoClass::Is_Owned_By_Player(
                        (self as *const UnitClass),
                        std::ptr::null_mut(),
                    )
                }) && (((*(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .Class)
                    .House as i32)
                    == ((unsafe { (*object).Owner() }) as i32)))
            };
        if ((is_player_controlled)
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && (((unsafe {
                RadioClass::Transmit_Message_16(
                    &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (object as *mut TechnoClass),
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        if ((is_player_controlled) && ((action as i32) == (ActionType_ACTION_SELECT as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            let building: *mut BuildingClass = (object as *mut BuildingClass);
            if (((((*(*building).Class).Type as i32) == (StructType_STRUCT_REPAIR as i32))
                && (((unsafe {
                    RadioClass::Transmit_Message_16(
                        &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                        RadioMessageType_RADIO_CAN_LOAD,
                        building,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32)))
                && (!(unsafe { RadioClass::In_Radio_Contact(&raw const (*building)) })))
                && (!(unsafe { CargoClass::Is_Something_Attached(&raw const (*building)) }))
            {
                action = ActionType_ACTION_MOVE;
            }
        }
        if (((unsafe {
            HouseClass::Is_Ally_12(
                &raw const (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })
                    .cast_const()),
                object,
            )
        }) && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
            .IsPlayerControl
            != 0))
            && (unsafe { ObjectClass::Is_Techno(&raw const (*object)) }))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32))
        {
            'switch: {
                match {
                    ((unsafe {
                        RadioClass::Transmit_Message_16(
                            &raw mut (*((self as *const UnitClass) as *mut UnitClass)),
                            RadioMessageType_RADIO_CAN_LOAD,
                            (object as *mut TechnoClass),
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
                        action = ActionType_ACTION_NONE;
                        break 'switch;
                    }
                }
            };
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
    unsafe fn Active_Click_With_40(&mut self, action: ActionType, object: *mut ObjectClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((action as i32) != ((unsafe { self.What_Action_39((object).cast_const()) }) as i32)) {
            action = (unsafe { self.What_Action_39((object).cast_const()) });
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
                        break 'switch;
                    }
                }
            };
        }
        if ((object) == (self as *mut UnitClass))
            && ((action as i32) == (ActionType_ACTION_NOMOVE as i32))
        {
            return;
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
        } else {
            (unsafe { FootClass::Active_Click_With_18((self as *mut UnitClass), action, object) });
        }
    }
    unsafe fn Active_Click_With_41(&mut self, action: ActionType, cell: i16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MAD as i32))
            && ((self.IsDumping != 0) || (self.Gold != 0))
        {
        } else {
            (unsafe { FootClass::Active_Click_With_19((self as *mut UnitClass), action, cell) });
        }
    }
    unsafe fn Player_Assign_Mission(
        &mut self,
        mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((mission as i32) == (MissionType_MISSION_HARVEST as i32)) {
            self.ArchiveTarget = (0_u16);
        } else if ((mission as i32) == (MissionType_MISSION_ENTER as i32)) {
            let building: *mut BuildingClass =
                (unsafe { TechnoClass::As_Building(destination, true) });
            if ((!((building).is_null()))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*building), StructType_STRUCT_REFINERY)
                }))
                && (unsafe { RadioClass::In_Radio_Contact(&raw const (*building)) })
            {
                (unsafe {
                    RadioClass::Transmit_Message_17(
                        &raw mut (*building),
                        RadioMessageType_RADIO_OVER_OUT,
                    )
                });
            }
        }
        (unsafe {
            TechnoClass::Player_Assign_Mission(
                (self as *mut UnitClass),
                mission,
                target,
                destination,
            )
        });
    }
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
        forced: bool,
    ) -> ResultType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let res: ResultType = ResultType_RESULT_NONE;
        let select: bool =
            (unsafe { ObjectClass::Is_Selected_By_Player((self as *mut UnitClass)) });
        res = (unsafe {
            FootClass::Take_Damage(
                (self as *mut UnitClass),
                damage,
                distance,
                warhead,
                source,
                forced,
            )
        });
        if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
            (unsafe {
                FootClass::Death_Announcement((self as *mut UnitClass), (source).cast_const())
            });
            (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
            if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .Explosion as i32)
                != (AnimType_ANIM_NONE as i32))
            {
                let anim: AnimType =
                    (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Explosion;
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_V2_LAUNCHER as i32))
                    && (self.Ammo != 0)
                {
                    anim = AnimType_ANIM_NAPALM3;
                }
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(__p, anim, self.Coord);
                    __p
                };
                if ((self.Tiberium) > (0))
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                        .IsExplosiveHarvester
                        != 0)
                {
                    (unsafe {
                        let _coord: u32 = self.Coord;
                        let _damage: i32 = ((unsafe {
                            UnitClass::Credit_Load((self as *mut UnitClass).cast_const())
                        }) + ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MaxStrength as i32));
                        let _source: *mut TechnoClass = (self as *mut UnitClass);
                        Wide_Area_Damage_195(
                            _coord,
                            ((256) + ((256) / (2))),
                            _damage,
                            _source,
                            WarheadType_WARHEAD_HE,
                        )
                    });
                }
                if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .MaxStrength as i32)
                    > (400))
                {
                    (unsafe { Shake_The_Screen_196(3, ((unsafe { self.Owner() }) as u32)) });
                    if (!(source).is_null())
                        && (((unsafe { self.Owner() }) as i32)
                            != ((unsafe { (*(source).cast_const()).Owner() }) as i32))
                    {
                        (unsafe {
                            Shake_The_Screen_196(
                                3,
                                ((unsafe { (*(source).cast_const()).Owner() }) as u32),
                            )
                        });
                    }
                }
            }
            let cell: i16 = (unsafe {
                Coord_Cell_72((unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }))
            });
            (unsafe { FootClass::Mark((self as *mut UnitClass), MarkType_MARK_UP) });
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrew
                != 0)
                && ((unsafe {
                    TechnoTypeClass::Max_Passengers(
                        &raw const (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        })),
                    )
                }) == (0))
            {
                if (unsafe { Percent_Chance_187(50) }) {
                    let i: *mut InfantryClass = std::ptr::null_mut();
                    if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .PrimaryWeapon)
                        .is_null()
                    {
                        i = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_C1,
                                (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !((i).is_null()) {
                            (*i).IsTechnician = (true as u32);
                        }
                    } else {
                        i = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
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
                    }
                    if !((i).is_null()) {
                        if (unsafe { FootClass::Unlimbo(&raw mut (*i), self.Coord, DirType_DIR_N) })
                        {
                            (*i).Strength = ((unsafe {
                                Random_Pick_184(5, (((*(*i).Class).MaxStrength as i32) / (2)))
                            }) as i16);
                            (unsafe { ObjectClass::Scatter_31(&raw mut (*i), 0_u32, true) });
                            if !((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            }))
                            .IsHuman
                                != 0)
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*i),
                                        MissionType_MISSION_HUNT,
                                    )
                                });
                            } else {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*i),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                            }
                            if select {
                                (unsafe { TechnoClass::Select(&raw mut (*i), false) });
                            }
                        } else {
                            {
                                let __p = i;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            } else {
                'loop_: while (unsafe {
                    CargoClass::Is_Something_Attached((self as *mut UnitClass))
                }) {
                    let object: *mut FootClass =
                        (unsafe { CargoClass::Detach_Object((self as *mut UnitClass)) });
                    if (object).is_null() {
                        break;
                    }
                    if (unsafe { ObjectClass::Is_Infantry(&raw const (*object)) })
                        && (unsafe {
                            FootClass::Unlimbo(&raw mut (*object), self.Coord, DirType_DIR_N)
                        })
                    {
                        (unsafe { TechnoClass::Look(&raw mut (*object), false) });
                        (unsafe { ObjectClass::Scatter_31(&raw mut (*object), 0_u32, true) });
                        if select {
                            (unsafe { TechnoClass::Select(&raw mut (*object), false) });
                        }
                    } else {
                        (unsafe { TechnoClass::Record_The_Kill(&raw mut (*object), source) });
                        {
                            let __p = object;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_126)).IsTruckCrate != 0)
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_TRUCK as i32))
            {
                cell = (unsafe {
                    TechnoClass::Nearby_Location((self as *mut UnitClass), std::ptr::null(), 0)
                });
                if ((cell as i32) != (0)) {
                    {
                        let __p: *mut OverlayClass =
                            Box::leak(Box::new(<OverlayClass>::zero_init()));
                        OverlayClass::construct_2(__p, OverlayType_OVERLAY_WOOD_CRATE, cell);
                        __p
                    };
                }
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                if !(unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House) })
                    .is_null()
                {
                    (unsafe {
                        HouseClass::Check_Pertinent_Structures(
                            &raw mut (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })),
                        )
                    });
                }
            }
            {
                let __p = (self as *mut UnitClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        } else {
            if ({
                let mut __tmp_33: fixed = <fixed>::zero_init();
                (unsafe {
                    PartiallyOrderedWithUnsafe::less_equal(
                        &(*{
                            (unsafe {
                                ObjectClass::Health_Ratio(
                                    (self as *mut UnitClass),
                                    &raw mut __tmp_33,
                                )
                            });
                            &mut __tmp_33
                        }),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).ConditionYellow,
                    )
                })
            }) && (!(self.IsAnimAttached != 0))
            {
                if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_ANT1 as i32))
                    && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        != (UnitType_UNIT_ANT2 as i32)))
                    && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        != (UnitType_UNIT_ANT3 as i32))
                {
                    let anim: *mut AnimClass = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_SMOKE_M,
                            (unsafe {
                                Coord_Add_94(self.Coord, (unsafe { XYP_Coord_96(0, -8_i32) }))
                            }),
                        );
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To(&raw mut (*anim), (self as *mut UnitClass))
                        });
                    }
                }
            }
            if ((((!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }))
                && (!((source).is_null())))
                && (!(self.IsTethered != 0)))
                && (!(unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (source).cast_const(),
                    )
                })))
                && ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsHuman
                    != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IsAutoCrush
                        != 0))
            {
                if (unsafe {
                    UnitClass::Should_Crush_It(
                        (self as *mut UnitClass).cast_const(),
                        (source).cast_const(),
                    )
                }) {
                    (unsafe {
                        self.Assign_Destination(
                            (unsafe { ObjectClass::As_Target(&raw const (*source)) }),
                        )
                    });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                } else {
                    if ((((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_HARVESTER as i32))
                        && ((unsafe { self.Pip_Count() }) != 0))
                        && ({
                            let mut __tmp_34: fixed = <fixed>::zero_init();
                            (unsafe {
                                PartiallyOrderedWithUnsafe::less_equal(
                                    &(*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(
                                                (self as *mut UnitClass),
                                                &raw mut __tmp_34,
                                            )
                                        });
                                        &mut __tmp_34
                                    }),
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                        .ConditionYellow,
                                )
                            })
                        })
                    {
                        let building: *mut BuildingClass = (unsafe {
                            TechnoClass::Find_Docking_Bay(
                                (self as *mut UnitClass),
                                StructType_STRUCT_REFINERY,
                                false,
                            )
                        });
                        if (!((building).is_null()))
                            && (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    building,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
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
                && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsHuman
                    != 0)))
                && (!(source).is_null())
            {
                (unsafe {
                    TechnoClass::Base_Is_Attacked((self as *mut UnitClass), (source).cast_const())
                });
            }
        }
        return (res);
    }
    unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let bullet: *mut BulletClass = std::ptr::null_mut();
        let weap: *const WeaponTypeClass = if ((which) == (0)) {
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon
        } else {
            (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .SecondaryWeapon
        };
        if (weap).is_null() {
            return std::ptr::null_mut();
        }
        if (((unsafe { self.Can_Fire(target, which) }) as i32) == (FireErrorType_FIRE_OK as i32)) {
            bullet = (unsafe { TechnoClass::Fire_At((self as *mut UnitClass), target, which) });
            if !((bullet).is_null()) {
                if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .Type as i32)
                    == (UnitType_UNIT_DEMOTRUCK as i32))
                    && (self.IsActive != 0)
                {
                    {
                        let __p = (self as *mut UnitClass);
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_V2_LAUNCHER as i32))
                    && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Reload) })
                        == (0_u32))
                {
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_6(
                            &raw mut self.Reload,
                            (((15) * (30)) as u32),
                        )
                    });
                }
            }
        }
        return (bullet);
    }
    unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { FootClass::Start_Driver((self as *mut UnitClass), headto) })
            && (self.IsActive != 0)
        {
            (unsafe {
                DriveClass::Mark_Track((self as *mut UnitClass), (*headto), MarkType_MARK_DOWN)
            });
            return (true);
        }
        return (false);
    }
    unsafe fn Greatest_Threat(&self, threat: ThreatType) -> u16 {
        assert!((self.IsActive != 0));
        if !(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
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
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon),
                        )
                    }),
                )
            });
        }
        if !(((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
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
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .SecondaryWeapon),
                        )
                    }),
                )
            });
        }
        return (unsafe {
            FootClass::Greatest_Threat((self as *const UnitClass).cast_const(), threat)
        });
    }
    unsafe fn Desired_Load_Dir(&self, passenger: *mut ObjectClass, moveto: *mut i16) -> DirType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let faceto: DirType = 0_u8;
        if !((passenger).is_null()) {
            faceto = (unsafe { Direction_108((passenger).cast_const()) });
        } else {
            faceto = (unsafe {
                let _a: DirType = (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                operator_add_111(_a, DirType_DIR_S)
            });
        }
        let bestdir: FacingType = FacingType_FACING_N;
        let bestval: i32 = -1_i32;
        {
            let face: FacingType = FacingType_FACING_N;
            'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let value: i32 = 0;
                    let cellnum: i16 = ((unsafe {
                        Adjacent_Cell_99(((unsafe { Coord_Cell_72(self.Coord) }) as u32), face)
                    }) as i16);
                    if !((passenger).is_null()) {
                        value = if (((unsafe {
                            ObjectClass::Can_Enter_Cell(
                                &raw const (*(passenger).cast_const()),
                                cellnum,
                            )
                        }) == (MoveType_MOVE_OK as i32))
                            || (((unsafe { Coord_Cell_72((*passenger).Coord) }) as i32)
                                == (cellnum as i32)))
                        {
                            128
                        } else {
                            -128_i32
                        };
                    } else {
                        let cell: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                cellnum,
                            )
                        })) as *mut CellClass);
                        if ((((((*(unsafe {
                            GroundTypeRecorder::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Ground_113,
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
                                        &raw const (*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                        })
                                        .cast_const()),
                                        (unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(cell).cast_const()),
                                            )
                                        })
                                        .cast_const(),
                                    )
                                }))
                            {
                                value = -128_i32;
                            } else {
                                value = 128;
                            }
                        }
                    }
                    value -= ((unsafe {
                        ABS_112(
                            ((((unsafe { Facing_Dir_188((face as i32)) }) as i8) as i32)
                                - ((faceto as i8) as i32)),
                        )
                    }) as i32);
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
                    operator_post_inc_11(_value, 0)
                });
            }
        }
        (*moveto) = 0_i16;
        if ((bestval) > (0)) {
            (*moveto) = ((unsafe {
                Adjacent_Cell_99(((unsafe { Coord_Cell_72(self.Coord) }) as u32), bestdir)
            }) as i16);
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _desired_to_actual_197))
                [(bestdir) as usize]);
        }
        return (DirType_DIR_S);
    }
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_NEED_REPAIR as i32) => {
                    if ((!(self.IsDriving != 0)) && (!(unsafe { Target_Legal_185(self.NavCom) })))
                        && (({
                            let mut __tmp_35: fixed = <fixed>::zero_init();
                            (unsafe {
                                fixed::operator_ge_37(
                                    &(*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(
                                                (self as *mut UnitClass),
                                                &raw mut __tmp_35,
                                            )
                                        });
                                        &mut __tmp_35
                                    }),
                                    1,
                                )
                            })
                        }) && ((((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            != (UnitType_UNIT_MINELAYER as i32))
                            || ((self.Ammo)
                                >= ((*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .MaxAmmo))))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    if (((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })),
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
                        }))
                    {
                        return (RadioMessageType_RADIO_STATIC);
                    }
                    if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                        < (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_BACKUP_NOW as i32) => {
                    (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                    if (!(self.IsRotating != 0))
                        && (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                            as i32)
                            != (DirType_DIR_W as i32))
                    {
                        (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), DirType_DIR_W) });
                    } else {
                        if !(self.IsDriving != 0) {
                            let whom: *mut TechnoClass = (unsafe {
                                RadioClass::Contact_With_Whom((self as *mut UnitClass))
                            });
                            if (self.IsTethered != 0) && (!((whom).is_null())) {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*whom)) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                    && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                                {
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_16(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_IM_IN,
                                            whom,
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_ROGER as i32))
                                    {
                                        (unsafe {
                                            RadioClass::Transmit_Message_16(
                                                (self as *mut UnitClass),
                                                RadioMessageType_RADIO_UNLOADED,
                                                whom,
                                            )
                                        });
                                    }
                                }
                            }
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                        == (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }))
                    {
                        (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if (self.IsDriving != 0) || (unsafe { Target_Legal_185(self.NavCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) })
                        != (from))
                    {
                        if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                            >= (unsafe {
                                TechnoTypeClass::Max_Passengers(
                                    &raw const (*(unsafe {
                                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                    })),
                                )
                            }))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }) {
                            (unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    from,
                                )
                            });
                        } else {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    if ((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            })),
                        )
                    }) > (0))
                        && ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                            < (unsafe {
                                TechnoTypeClass::Max_Passengers(
                                    &raw const (*(unsafe {
                                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                    })),
                                )
                            }))
                    {
                        (unsafe {
                            FootClass::Receive_Message(
                                (self as *mut UnitClass),
                                from,
                                message,
                                param,
                            )
                        });
                        if ((!(self.IsDriving != 0)) && (!(self.IsRotating != 0)))
                            && (!(self.IsTethered != 0))
                        {
                            if (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let cell: i16 = 0_i16;
                                let dir: DirType =
                                    (unsafe { self.Desired_Load_Dir(from, &mut cell) });
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        RadioClass::Transmit_Message_16(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_198(cell) }) as i32);
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    if (((unsafe {
                                        UnitClass::to_UnitType(
                                            &raw const (*(self as *mut UnitClass)),
                                        )
                                    }) as i32)
                                        == (UnitType_UNIT_APC as i32))
                                    {
                                        if (self.IsRotating != 0) {
                                            if !(unsafe {
                                                DoorClass::Is_Door_Closed((self as *mut UnitClass))
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Close_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        } else {
                                            if !(unsafe {
                                                DoorClass::Is_Door_Open((self as *mut UnitClass))
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Open_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_15(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            param,
                                            from,
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        if (((unsafe {
                                            UnitClass::to_UnitType(
                                                &raw const (*(self as *mut UnitClass)),
                                            )
                                        }) as i32)
                                            != (UnitType_UNIT_APC as i32))
                                            || (unsafe {
                                                DoorClass::Is_Door_Open((self as *mut UnitClass))
                                            })
                                        {
                                            (*param) = ((unsafe {
                                                ObjectClass::As_Target((self as *mut UnitClass))
                                            })
                                                as i32);
                                            (unsafe {
                                                RadioClass::Transmit_Message_17(
                                                    (self as *mut UnitClass),
                                                    RadioMessageType_RADIO_TETHER,
                                                )
                                            });
                                            if (((unsafe {
                                                RadioClass::Transmit_Message_15(
                                                    (self as *mut UnitClass),
                                                    RadioMessageType_RADIO_MOVE_HERE,
                                                    param,
                                                    from,
                                                )
                                            })
                                                as i32)
                                                != (RadioMessageType_RADIO_ROGER as i32))
                                            {
                                                (unsafe {
                                                    RadioClass::Transmit_Message_16(
                                                        (self as *mut UnitClass),
                                                        RadioMessageType_RADIO_OVER_OUT,
                                                        from,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    TechnoClass::Unselect(
                                                        &raw mut (*(unsafe {
                                                            RadioClass::Contact_With_Whom(
                                                                (self as *mut UnitClass),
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
                    if (((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .IsToHarvest
                        != 0)
                        && (unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }))
                        && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    {
                        let contact: *mut TechnoClass =
                            (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(contact as *mut BuildingClass)),
                                    StructType_STRUCT_REFINERY,
                                )
                            })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                            self.TarCom =
                                (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    return (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_RETURN as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                (self as *mut UnitClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {}
            }
        };
        return (unsafe {
            FootClass::Receive_Message((self as *mut UnitClass), from, message, param)
        });
    }
    unsafe fn AI(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((((self.Height) == (0)) && (!(self.IsDumping != 0))) && (!(self.IsDriving != 0)))
            && (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
        }
        (unsafe { DriveClass::AI((self as *mut UnitClass)) });
        if (!(self.IsActive != 0)) || ((self.Height) > (0)) {
            return;
        }
        if ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32)) {
            self.IsHarvesting = (false as u32);
        }
        (unsafe { UnitClass::Firing_AI((self as *mut UnitClass)) });
        if !(self.IsActive != 0) {
            return;
        }
        (unsafe { UnitClass::Rotation_AI((self as *mut UnitClass)) });
        if ((((((!(self.IsTethered != 0)) && (!(self.IsFiring != 0)))
            && (!(self.IsDriving != 0)))
            && (!(self.IsRotating != 0)))
            && (((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))))
            && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
            && (!((unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            self.Coord,
                        )
                    })),
                )
            })
            .is_null()))
        {
            (unsafe { self.Scatter(0_u32, true, true) });
        }
        if (unsafe { UnitClass::Edge_Of_World_AI((self as *mut UnitClass)) }) {
            return;
        }
        (unsafe { UnitClass::Reload_AI((self as *mut UnitClass)) });
        if ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                })),
            )
        }) > (0))
        {
            if ((!(unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) }))
                && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32)))
                && (((unsafe {
                    RadioClass::Transmit_Message_17(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_TRYING_TO_LOAD,
                    )
                }) as i32)
                    != (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
            }
        }
        if ((!(self.IsDumping != 0)) && (!(self.IsDriving != 0)))
            && (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
        }
        if ((self.Cloak as i32) == (CloakType_CLOAKED as i32))
            && ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32))
        {
            (unsafe { TechnoClass::Do_Shimmer((self as *mut UnitClass)) });
        }
        if (((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsGapper
            != 0)
            && (!(self.IsDriving != 0)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (15)) == (0))
        {
            (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
        }
    }
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        assert!((self.IsActive != 0));
        if (((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_APC as i32)))
            && (!(unsafe { Target_Legal_185(self.TarCom) })))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) })))
            && (((unsafe {
                let _techno: *const TechnoClass = (self as *mut UnitClass);
                HouseClass::Which_Zone(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    _techno,
                )
            }) as i32)
                != (ZoneType_ZONE_NONE as i32)))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
                != 0))
        {
            let needed: i32 = ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    })),
                )
            }) - (unsafe { CargoClass::How_Many((self as *mut UnitClass)) }));
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((needed) == (0)) {
                            break 'loop_;
                        }
                        let infantry: *mut InfantryClass = (*(unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_131,
                                )),
                                index,
                            )
                        }));
                        if ((((((((!((infantry).is_null())) && ((*infantry).IsActive != 0))
                            && (!((*infantry).IsInLimbo != 0)))
                            && (((*infantry).Strength as i32) > (0)))
                            && (unsafe {
                                let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                                WeaklyEqualityComparableWithUnsafe::equal(
                                    &raw const (*infantry).House,
                                    _rvalue,
                                )
                            }))
                            && (!(unsafe { Target_Legal_185((*infantry).TarCom) })))
                            && (!(unsafe { Target_Legal_185((*infantry).NavCom) })))
                            && ((unsafe {
                                ObjectClass::Distance_25((self as *mut UnitClass), infantry)
                            }) < ((7) * (256))))
                            && ((((*infantry).Mission as i32)
                                == (MissionType_MISSION_GUARD as i32))
                                || (((*infantry).Mission as i32)
                                    == (MissionType_MISSION_GUARD_AREA as i32)))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*infantry),
                                    MissionType_MISSION_ENTER,
                                )
                            });
                            (*infantry).ArchiveTarget =
                                (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                            needed.postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (unsafe { FootClass::Mission_Guard_Area((self as *mut UnitClass)) });
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let dir: DirType = 0_u8;
        let cell: i16 = 0_i16;
        'switch: {
            match {
                ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).Type
                    as i32)
            } {
                __v if __v == (UnitType_UNIT_HARVESTER as i32) => {
                    if (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                        as i32)
                        != (DirType_DIR_W as i32))
                    {
                        if !(self.IsRotating != 0) {
                            (unsafe {
                                DriveClass::Do_Turn((self as *mut UnitClass), DirType_DIR_W)
                            });
                        }
                        return (5);
                    }
                    if !(self.IsDumping != 0) {
                        self.IsDumping = (true as u32);
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate,
                            )
                        });
                        break 'switch;
                    }
                    if (((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) as usize)
                        < ((((::std::mem::size_of::<[i32; 22]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                            as usize)
                            .wrapping_sub(1_usize)))
                    {
                        break 'switch;
                    }
                    self.IsDumping = (false as u32);
                    if (self.Tiberium != 0) {
                        self.Tiberium = 0;
                        let credits: i32 = (unsafe {
                            UnitClass::Credit_Load((self as *mut UnitClass).cast_const())
                        });
                        (unsafe {
                            HouseClass::Harvested(
                                &raw mut (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                })),
                                (credits as u32),
                            )
                        });
                        self.Tiberium = ({
                            self.Gold = {
                                self.Gems = 0_u32;
                                self.Gems
                            };
                            self.Gold
                        } as i32);
                    }
                    (unsafe {
                        RadioClass::Transmit_Message_17(
                            (self as *mut UnitClass),
                            RadioMessageType_RADIO_OVER_OUT,
                        )
                    });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_HARVEST,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_TRUCK as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = (unsafe {
                                    self.Desired_Load_Dir(std::ptr::null_mut(), &mut cell)
                                });
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                    && ((cell as i32) != (0))
                                {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                {
                                    let passenger: *mut FootClass = (unsafe {
                                        CargoClass::Detach_Object((self as *mut UnitClass))
                                    });
                                    if !((passenger).is_null()) {
                                        let toface: DirType = (unsafe {
                                            operator_add_111(
                                                DirType_DIR_S,
                                                (unsafe {
                                                    FacingClass::to_DirType(
                                                        &raw const self.PrimaryFacing,
                                                    )
                                                }),
                                            )
                                        });
                                        let placed: bool = false;
                                        {
                                            let face: FacingType = FacingType_FACING_N;
                                            'loop_: while ((face as i32)
                                                < (FacingType_FACING_COUNT as i32))
                                            {
                                                'for_body: {
                                                    let newface: DirType = (unsafe {
                                                        let _a: DirType = toface;
                                                        operator_add_111(
                                                            _a,
                                                            (unsafe {
                                                                Facing_Dir_188((face as i32))
                                                            }),
                                                        )
                                                    });
                                                    let newcell: i16 = (unsafe {
                                                        Adjacent_Cell_109(
                                                            (unsafe { Coord_Cell_72(self.Coord) }),
                                                            newface,
                                                        )
                                                    });
                                                    if (((unsafe {
                                                        FootClass::Can_Enter_Cell(
                                                            &raw const (*(passenger).cast_const()),
                                                            newcell,
                                                            FacingType_FACING_NONE,
                                                        )
                                                    })
                                                        as i32)
                                                        == (MoveType_MOVE_OK as i32))
                                                    {
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_inc();
                                                        (unsafe {
                                                            let _coord: u32 = (unsafe {
                                                                Coord_Move_46(
                                                                    self.Coord, newface, 128,
                                                                )
                                                            });
                                                            let _dir: DirType = newface;
                                                            FootClass::Unlimbo(
                                                                &raw mut (*passenger),
                                                                _coord,
                                                                _dir,
                                                            )
                                                        });
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_dec();
                                                        (unsafe {
                                                            MissionClass::Assign_Mission(
                                                                &raw mut (*passenger),
                                                                MissionType_MISSION_MOVE,
                                                            )
                                                        });
                                                        (unsafe {
                                                            FootClass::Assign_Destination(
                                                                &raw mut (*passenger),
                                                                (unsafe { As_Target_198(newcell) }),
                                                            )
                                                        });
                                                        placed = true;
                                                        break 'loop_;
                                                    }
                                                }
                                                (unsafe {
                                                    let _value: *mut FacingType = &mut face;
                                                    operator_post_inc_11(_value, 0)
                                                });
                                            }
                                        }
                                        if !(placed) {
                                            (unsafe {
                                                CargoClass::Attach(
                                                    (self as *mut UnitClass),
                                                    passenger,
                                                )
                                            });
                                            self.Status = (UnitMissionUnloadState_CLOSING_DOOR
                                                as libc::c_char);
                                        } else {
                                            (unsafe {
                                                TechnoClass::Look(&raw mut (*passenger), false)
                                            });
                                        }
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut UnitClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_APC as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = (unsafe {
                                    self.Desired_Load_Dir(std::ptr::null_mut(), &mut cell)
                                });
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                    && ((cell as i32) != (0))
                                {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    (unsafe { UnitClass::APC_Open_Door((self as *mut UnitClass)) });
                                    if (unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_OPENING_DOOR as libc::c_char);
                                        return (1);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_OPENING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                } else {
                                    if !(unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_INITIAL_CHECK as libc::c_char);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((unsafe { CargoClass::How_Many((self as *mut UnitClass)) })
                                    != 0)
                                {
                                    let passenger: *mut FootClass = (unsafe {
                                        CargoClass::Detach_Object((self as *mut UnitClass))
                                    });
                                    if !((passenger).is_null()) {
                                        let toface: DirType = (unsafe {
                                            operator_add_111(
                                                DirType_DIR_S,
                                                (unsafe {
                                                    FacingClass::to_DirType(
                                                        &raw const self.PrimaryFacing,
                                                    )
                                                }),
                                            )
                                        });
                                        let placed: bool = false;
                                        {
                                            let face: FacingType = FacingType_FACING_N;
                                            'loop_: while ((face as i32)
                                                < (FacingType_FACING_COUNT as i32))
                                            {
                                                'for_body: {
                                                    let newface: DirType = (unsafe {
                                                        let _a: DirType = toface;
                                                        operator_add_111(
                                                            _a,
                                                            (unsafe {
                                                                Facing_Dir_188((face as i32))
                                                            }),
                                                        )
                                                    });
                                                    let newcell: i16 = (unsafe {
                                                        Adjacent_Cell_109(
                                                            (unsafe { Coord_Cell_72(self.Coord) }),
                                                            newface,
                                                        )
                                                    });
                                                    if (((unsafe {
                                                        FootClass::Can_Enter_Cell(
                                                            &raw const (*(passenger).cast_const()),
                                                            newcell,
                                                            FacingType_FACING_NONE,
                                                        )
                                                    })
                                                        as i32)
                                                        == (MoveType_MOVE_OK as i32))
                                                    {
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_inc();
                                                        (unsafe {
                                                            let _coord: u32 = (unsafe {
                                                                Coord_Move_46(
                                                                    self.Coord, newface, 128,
                                                                )
                                                            });
                                                            let _dir: DirType = newface;
                                                            FootClass::Unlimbo(
                                                                &raw mut (*passenger),
                                                                _coord,
                                                                _dir,
                                                            )
                                                        });
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_123,
                                                        ))
                                                        .postfix_dec();
                                                        (unsafe {
                                                            MissionClass::Assign_Mission(
                                                                &raw mut (*passenger),
                                                                MissionType_MISSION_MOVE,
                                                            )
                                                        });
                                                        (unsafe {
                                                            FootClass::Assign_Destination(
                                                                &raw mut (*passenger),
                                                                (unsafe { As_Target_198(newcell) }),
                                                            )
                                                        });
                                                        placed = true;
                                                        break 'loop_;
                                                    }
                                                }
                                                (unsafe {
                                                    let _value: *mut FacingType = &mut face;
                                                    operator_post_inc_11(_value, 0)
                                                });
                                            }
                                        }
                                        if !(placed) {
                                            (unsafe {
                                                CargoClass::Attach(
                                                    (self as *mut UnitClass),
                                                    passenger,
                                                )
                                            });
                                            self.Status = (UnitMissionUnloadState_CLOSING_DOOR
                                                as libc::c_char);
                                        } else {
                                            (unsafe {
                                                TechnoClass::Look(&raw mut (*passenger), false)
                                            });
                                        }
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    (unsafe {
                                        UnitClass::APC_Close_Door((self as *mut UnitClass))
                                    });
                                }
                                if (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MCV as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == 0 => {
                                self.Path[(0) as usize] = FacingType_FACING_NONE;
                                self.Status = (1 as libc::c_char);
                                break 'switch;
                            }
                            __v if __v == 1 => {
                                if !(self.IsDriving != 0) {
                                    (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
                                    if (self.IsActive != 0) {
                                        if (self.IsDeploying != 0) {
                                            self.Status = (2 as libc::c_char);
                                        } else {
                                            if (!((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const self.House,
                                                )
                                            }))
                                            .IsHuman
                                                != 0))
                                                && (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Session_125,
                                                ))
                                                .Type
                                                    as i32)
                                                    != (GameEnum_GAME_NORMAL as i32))
                                            {
                                                (unsafe {
                                                    MissionClass::Assign_Mission(
                                                        (self as *mut UnitClass),
                                                        MissionType_MISSION_HUNT,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    MissionClass::Assign_Mission(
                                                        (self as *mut UnitClass),
                                                        MissionType_MISSION_GUARD,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == 2 => {
                                if !(self.IsDeploying != 0) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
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
                __v if __v == (UnitType_UNIT_MINELAYER as i32) => {
                    'switch: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = DirType_DIR_NE;
                                if ((self.Ammo) > (0)) {
                                    (unsafe { DriveClass::Do_Turn((self as *mut UnitClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as libc::c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.IsRotating != 0) {
                                    (unsafe { UnitClass::APC_Open_Door((self as *mut UnitClass)) });
                                    if (unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_OPENING_DOOR as libc::c_char);
                                        return (1);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_OPENING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as libc::c_char);
                                    return (1);
                                } else {
                                    if !(unsafe {
                                        DoorClass::Is_Door_Opening((self as *mut UnitClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_INITIAL_CHECK as libc::c_char);
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((self.Ammo) > (0)) {
                                    if !(!(unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_9(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_119,
                                                    )),
                                                    (unsafe {
                                                        ObjectClass::Center_Coord(
                                                            (self as *mut UnitClass),
                                                        )
                                                    }),
                                                )
                                            })),
                                        )
                                    })
                                    .is_null())
                                    {
                                        (unsafe {
                                            FootClass::Mark(
                                                (self as *mut UnitClass),
                                                MarkType_MARK_UP,
                                            )
                                        });
                                        let building: *mut BuildingClass = {
                                            let __p: *mut BuildingClass =
                                                Box::leak(Box::new(<BuildingClass>::zero_init()));
                                            BuildingClass::construct_1(
                                                __p,
                                                if (((((*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .ActLike
                                                    as i32)
                                                    == (HousesType_HOUSE_USSR as i32))
                                                    || (((*(unsafe {
                                                        CCPtr_HouseClass_::operator_arrow(
                                                            &raw const self.House,
                                                        )
                                                    }))
                                                    .ActLike
                                                        as i32)
                                                        == (HousesType_HOUSE_UKRAINE as i32)))
                                                    || (((*(unsafe {
                                                        CCPtr_HouseClass_::operator_arrow(
                                                            &raw const self.House,
                                                        )
                                                    }))
                                                    .ActLike
                                                        as i32)
                                                        == (HousesType_HOUSE_BAD as i32)))
                                                {
                                                    StructType_STRUCT_APMINE
                                                } else {
                                                    StructType_STRUCT_AVMINE
                                                },
                                                (*(*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .Class)
                                                    .House,
                                            );
                                            __p
                                        };
                                        if !((building).is_null()) {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            )) = (true as i32);
                                            if (unsafe {
                                                BuildingClass::Unlimbo(
                                                    &raw mut (*building),
                                                    self.Coord,
                                                )
                                            }) {
                                                (unsafe { Sound_Effect_199(4, self.Coord) });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ScenarioInit_123,
                                                )) = (false as i32);
                                                (unsafe {
                                                    TechnoClass::Revealed(
                                                        &raw mut (*building),
                                                        (unsafe {
                                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                                &raw const self.House,
                                                            )
                                                        }),
                                                    )
                                                });
                                                self.Ammo.postfix_dec();
                                            }
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            )) = (false as i32);
                                        }
                                        self.Status =
                                            (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                        (unsafe {
                                            FootClass::Mark(
                                                (self as *mut UnitClass),
                                                MarkType_MARK_DOWN,
                                            )
                                        });
                                    } else {
                                        self.Status =
                                            (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as libc::c_char);
                                }
                                break 'switch;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                if (unsafe { DoorClass::Is_Door_Open((self as *mut UnitClass)) }) {
                                    (unsafe {
                                        UnitClass::APC_Close_Door((self as *mut UnitClass))
                                    });
                                }
                                if (unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) })
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            (self as *mut UnitClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MAD as i32) => {
                    if (!(self.Gems != 0)) && (!(self.IsDumping != 0)) {
                        self.Gems = 1_u32;
                        self.Gold = 0_u32;
                        (unsafe {
                            let _set: u32 = ((unsafe {
                                let _lvalue: i32 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut QuakeDelay_117,
                                ));
                                operator_mul_17(
                                    _lvalue,
                                    &(*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    }))
                                    .ROFBias,
                                )
                            }) as u32);
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut self.Arm,
                                _set,
                            )
                        });
                        (unsafe {
                            Sound_Effect_199(
                                135,
                                (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                            )
                        });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate)
                                    * (2)),
                            )
                        });
                        self.IsDumping = (true as u32);
                        let crew: *mut InfantryClass = {
                            let __p: *mut InfantryClass =
                                Box::leak(Box::new(<InfantryClass>::zero_init()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_C1,
                                (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !((crew).is_null()) {
                            (*crew).IsTechnician = (true as u32);
                        }
                        if !((crew).is_null()) {
                            let toface: DirType = (unsafe {
                                operator_add_111(
                                    DirType_DIR_S,
                                    (unsafe {
                                        FacingClass::to_DirType(&raw const self.PrimaryFacing)
                                    }),
                                )
                            });
                            {
                                let face: FacingType = FacingType_FACING_N;
                                'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                                    'for_body: {
                                        let newface: DirType = (unsafe {
                                            let _a: DirType = toface;
                                            operator_add_111(
                                                _a,
                                                (unsafe { Facing_Dir_188((face as i32)) }),
                                            )
                                        });
                                        let newcell: i16 = (unsafe {
                                            Adjacent_Cell_109(
                                                (unsafe { Coord_Cell_72(self.Coord) }),
                                                newface,
                                            )
                                        });
                                        if (((unsafe {
                                            FootClass::Can_Enter_Cell(
                                                &raw const (*crew),
                                                newcell,
                                                FacingType_FACING_NONE,
                                            )
                                        }) as i32)
                                            == (MoveType_MOVE_OK as i32))
                                        {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            ))
                                            .postfix_inc();
                                            (unsafe {
                                                let _coord: u32 = (unsafe {
                                                    Coord_Move_46(self.Coord, newface, 128)
                                                });
                                                let _dir: DirType = newface;
                                                FootClass::Unlimbo(&raw mut (*crew), _coord, _dir)
                                            });
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioInit_123,
                                            ))
                                            .postfix_dec();
                                            (unsafe {
                                                MissionClass::Assign_Mission(
                                                    &raw mut (*crew),
                                                    MissionType_MISSION_MOVE,
                                                )
                                            });
                                            (unsafe {
                                                FootClass::Assign_Destination(
                                                    &raw mut (*crew),
                                                    (unsafe { As_Target_198(newcell) }),
                                                )
                                            });
                                            break 'loop_;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut face;
                                        operator_post_inc_11(_value, 0)
                                    });
                                }
                            }
                        }
                    }
                    if (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Arm) })
                        != 0)
                        && (!(self.Gold != 0)))
                        || ((unsafe {
                            CDTimerClass_FrameTimerClass_::to_u32(
                                &raw const self.IronCurtainCountDown,
                            )
                        }) != 0)
                    {
                        (unsafe {
                            let _stage: i32 =
                                ((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) })
                                    & (1));
                            StageClass::Set_Stage((self as *mut UnitClass), _stage)
                        });
                        return (1);
                    }
                    if !(self.Gold != 0) {
                        (unsafe {
                            Sound_Effect_199(
                                160,
                                (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                            )
                        });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        self.Gold = 1_u32;
                        return (1);
                    }
                    if ((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) < (7)) {
                        return (1);
                    }
                    self.IsDumping = (false as u32);
                    (unsafe {
                        Sound_Effect_199(
                            161,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                    self.Strength = 1_i16;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PendingTimeQuake_115)) = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuakeCenter_116)) = (unsafe {
                        As_Target_186(
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_CHRONOTANK as i32) => {
                    if (self.IsOwnedByPlayer != 0) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                            .IsTargettingMode = 1_u32;
                        let old_player_ptr: *mut HouseClass =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121));
                        (unsafe { Logic_Switch_Player_Context_200((self as *mut UnitClass)) });
                        (unsafe { Unselect_All_201() });
                        (unsafe {
                            On_Special_Weapon_Targetting_202(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119))
                                    .IsTargettingMode
                                    != 0),
                            )
                        });
                        (unsafe { Logic_Switch_Player_Context_203(old_player_ptr) });
                    }
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .UnitToTeleport =
                        (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
    unsafe fn Mission_Guard(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
            != 0))
            && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsToHarvest
                != 0))
            && ((unsafe {
                HouseClass::Get_Quantity(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    StructType_STRUCT_REFINERY,
                )
            }) > (0)))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .IsTiberiumShort
                != 0))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_HARVEST)
            });
            return (1);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .IsBaseBuilding
                != 0)
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_UNLOAD)
            });
            return ((unsafe {
                MissionControlEntry::Normal_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize],
                )
            }) + (unsafe { Random_Pick_184(0, 2) }));
        }
        return (unsafe { FootClass::Mission_Guard((self as *mut UnitClass)) });
    }
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if !((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsToHarvest
            != 0)
        {
            return ((15) * (30));
        }
        if !((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).ActiveBScan
            as i64)
            & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
            != 0)
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass), MissionType_MISSION_GUARD)
            });
            return (1);
        }
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (UnitMissionHarvestState_LOOKING as i32) => {
                    if (unsafe { Target_Legal_185(self.TarCom) }) {
                        (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16)) });
                        self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                        return (1);
                    }
                    if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                        (unsafe {
                            let _target: u16 = self.ArchiveTarget;
                            self.Assign_Destination(_target)
                        });
                        self.ArchiveTarget = 0_u16;
                    }
                    self.IsHarvesting = (false as u32);
                    if (unsafe {
                        UnitClass::Goto_Tiberium(
                            (self as *mut UnitClass),
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                .TiberiumLongScan)
                                / (256)),
                        )
                    }) {
                        self.IsHarvesting = (true as u32);
                        (unsafe { StageClass::Set_Rate((self as *mut UnitClass), 2) });
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        self.Status = (UnitMissionHarvestState_HARVESTING as libc::c_char);
                        self.ArchiveTarget =
                            (unsafe { As_Target_198((unsafe { Coord_Cell_72(self.Coord) })) });
                        return (1);
                    } else {
                        if !(unsafe { Target_Legal_185(self.NavCom) }) {
                            if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                                (unsafe {
                                    let _target: u16 = self.ArchiveTarget;
                                    self.Assign_Destination(_target)
                                });
                            } else {
                                self.Status = (UnitMissionHarvestState_GOINGTOIDLE as libc::c_char);
                                self.IsUseless = (true as u32);
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .IsTiberiumShort = (true as u32);
                                return ((15) * (7));
                            }
                        } else {
                            self.IsUseless = (false as u32);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HARVESTING as i32) => {
                    if ((unsafe { StageClass::Fetch_Rate((self as *mut UnitClass)) }) == (0)) {
                        (unsafe { StageClass::Set_Stage((self as *mut UnitClass), 0) });
                        (unsafe {
                            StageClass::Set_Rate(
                                (self as *mut UnitClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                    .OreDumpRate,
                            )
                        });
                    }
                    if (((unsafe { StageClass::Fetch_Stage((self as *mut UnitClass)) }) as usize)
                        < ((::std::mem::size_of::<[i32; 9]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                    {
                        return (1);
                    }
                    if !(unsafe { UnitClass::Harvesting((self as *mut UnitClass)) }) {
                        self.IsHarvesting = (false as u32);
                        if {
                            let mut __tmp_36: fixed = <fixed>::zero_init();
                            (unsafe {
                                fixed::operator_eq_38(
                                    &(*{
                                        (unsafe { self.Tiberium_Load(&raw mut __tmp_36) });
                                        &mut __tmp_36
                                    }),
                                    1,
                                )
                            })
                        } {
                            self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                        } else {
                            if (!(unsafe {
                                UnitClass::Goto_Tiberium(
                                    (self as *mut UnitClass),
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                                        .TiberiumShortScan)
                                        / (256)),
                                )
                            })) && (!(unsafe { Target_Legal_185(self.NavCom) }))
                            {
                                self.ArchiveTarget = (0_u16);
                                self.Status = (UnitMissionHarvestState_FINDHOME as libc::c_char);
                            } else {
                                self.Status = (UnitMissionHarvestState_HARVESTING as libc::c_char);
                                self.IsHarvesting = (true as u32);
                            }
                        }
                        return (1);
                    } else if (!(unsafe { Target_Legal_185(self.NavCom) }))
                        && ((self.ArchiveTarget as i32) == ((0_u16) as i32))
                    {
                        self.ArchiveTarget =
                            (unsafe { As_Target_198((unsafe { Coord_Cell_72(self.Coord) })) });
                    }
                    return (1);
                }
                __v if __v == (UnitMissionHarvestState_FINDHOME as i32) => {
                    if !(unsafe { Target_Legal_185(self.NavCom) }) {
                        let nearest: *mut BuildingClass = (unsafe { self.Find_Best_Refinery() });
                        if (!((nearest).is_null()))
                            && (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    nearest,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.Status = (UnitMissionHarvestState_HEADINGHOME as libc::c_char);
                            if (((unsafe {
                                CCPtr_HouseClass_::operator_eq_10(
                                    &raw const (*nearest).House,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)),
                                )
                            }) && ((((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_121,
                            )))
                            .Capacity)
                                - ((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .Tiberium))
                                < (300)))
                                && (((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .Capacity)
                                    > (500)))
                                && ((((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_121,
                                )))
                                .ActiveBScan as i64)
                                    & (((1_i64) << (StructType_STRUCT_REFINERY as i32))
                                        | ((1_i64) << (StructType_STRUCT_CONST as i32))))
                                    != 0)
                            {
                                (unsafe { Speak_204(VoxType_VOX_NEED_MO_CAPACITY) });
                            }
                        } else {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123))
                                .postfix_inc();
                            nearest = (unsafe { self.Find_Best_Refinery() });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123))
                                .postfix_dec();
                            if !((nearest).is_null()) {
                                (unsafe {
                                    let _target: u16 = (unsafe {
                                        As_Target_198(
                                            (unsafe {
                                                TechnoClass::Nearby_Location(
                                                    (self as *mut UnitClass),
                                                    nearest,
                                                    0,
                                                )
                                            }),
                                        )
                                    });
                                    self.Assign_Destination(_target)
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HEADINGHOME as i32) => {
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
                __v if __v == (UnitMissionHarvestState_GOINGTOIDLE as i32) => {
                    if (self.IsUseless != 0) {
                        if ((((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        }))
                        .ActiveBScan as i64)
                            & ((1_i64) << (StructType_STRUCT_REPAIR as i32)))
                            != 0)
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_REPAIR,
                                )
                            });
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HUNT,
                                )
                            });
                        }
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(
                            (self as *mut UnitClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (UnitMissionHuntState_FIND_SPOT as i32) => {
                        if (unsafe { UnitClass::Goto_Clear_Spot((self as *mut UnitClass)) }) {
                            if (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) }) {
                                self.Status = (UnitMissionHuntState_WAITING as libc::c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (UnitMissionHuntState_WAITING as i32) => {
                        if !(self.IsDeploying != 0) {
                            self.Status = (UnitMissionHuntState_FIND_SPOT as libc::c_char);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            return (unsafe { FootClass::Mission_Hunt((self as *mut UnitClass)) });
        }
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_184(0, 2) }));
    }
    unsafe fn Mission_Repair(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let nearest: *mut BuildingClass = (unsafe {
            TechnoClass::Find_Docking_Bay(
                (self as *mut UnitClass),
                StructType_STRUCT_REFINERY,
                true,
            )
        });
        self.IsHarvesting = (false as u32);
        if (nearest).is_null() {
            if !((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                .ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
                != 0)
            {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
        } else {
            if (((unsafe {
                RadioClass::Transmit_Message_16(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_HELLO,
                    nearest,
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission(
                        (self as *mut UnitClass),
                        MissionType_MISSION_ENTER,
                    )
                });
                return (1);
            }
        }
        return (unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                    [(self.Mission) as usize],
            )
        });
    }
    unsafe fn Mission_Move(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        self.IsHarvesting = (false as u32);
        if !(unsafe { DoorClass::Is_Door_Closed((self as *mut UnitClass)) }) {
            (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
        }
        return (unsafe { FootClass::Mission_Move((self as *mut UnitClass)) });
    }
    unsafe fn Mission_Enter(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsToHarvest
            != 0)
        {
            let contact: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if (contact).is_null() {
                contact = (unsafe { TechnoClass::As_Techno_2(self.ArchiveTarget, true) });
            }
            if ((!((contact).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(
                        &raw const (*(contact as *mut BuildingClass)),
                        StructType_STRUCT_REFINERY,
                    )
                })
            {
                self.TiberiumUnloadRefinery =
                    (unsafe { ObjectClass::As_Target(&raw const (*contact)) });
            }
        }
        return (unsafe { FootClass::Mission_Enter((self as *mut UnitClass)) });
    }
    unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_205(1033) }),
                Box::new([]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 47, 5) });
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
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%03".as_ptr(),
                Box::new([(self.Gems as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 7, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%03".as_ptr(),
                Box::new([(self.Gold as i32).into()]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                13,
                12,
                1,
                (if (self.IsDumping != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { DriveClass::Debug_Dump((self as *const UnitClass).cast_const(), mono) });
    }
    unsafe fn Assign_Destination(&mut self, target: u16) {
        assert!((self.IsActive != 0));
        if ((target as i32) == (self.NavCom as i32)) {
            return;
        }
        if ((unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) })
            && ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    })),
                )
            }) > (0)))
            && (unsafe {
                ObjectClass::Is_Infantry(
                    &raw const (*(unsafe {
                        RadioClass::Contact_With_Whom((self as *mut UnitClass))
                    })),
                )
            })
        {
            (unsafe {
                RadioClass::Transmit_Message_17(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_OVER_OUT,
                )
            });
        }
        let b: *mut BuildingClass = (unsafe { TechnoClass::As_Building(target, true) });
        if ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
            || ((self.MissionQueue as i32) == (MissionType_MISSION_ENTER as i32))
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }) {
                if !((b).is_null()) {
                    if (unsafe { RadioClass::In_Radio_Contact(&raw const (*b)) }) {
                        self.ArchiveTarget = target;
                        if (unsafe {
                            BuildingClass::operator_ne(&raw const (*b), StructType_STRUCT_REPAIR)
                        }) {
                            target = (0_u16);
                        }
                    } else {
                        if (((unsafe {
                            RadioClass::Transmit_Message_16(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_DOCKING,
                                b,
                            )
                        }) as i32)
                            != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_17(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            if (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*b),
                                    StructType_STRUCT_REPAIR,
                                )
                            }) {
                                self.ArchiveTarget = target;
                            }
                        }
                        if (unsafe {
                            BuildingClass::operator_ne(&raw const (*b), StructType_STRUCT_REPAIR)
                        }) {
                            self.ArchiveTarget = target;
                            target = (0_u16);
                        }
                    }
                } else {
                    let techno: *mut TechnoClass =
                        (unsafe { TechnoClass::As_Techno_2(target, true) });
                    if !((techno).is_null()) {
                        if (unsafe { RadioClass::In_Radio_Contact(&raw const (*techno)) }) {
                            self.ArchiveTarget = target;
                        } else {
                            if (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    (self as *mut UnitClass),
                                    RadioMessageType_RADIO_HELLO,
                                    techno,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (((unsafe {
                                    RadioClass::Transmit_Message_17(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_DOCKING,
                                    )
                                }) as i32)
                                    != (RadioMessageType_RADIO_ROGER as i32))
                                {
                                    (unsafe {
                                        RadioClass::Transmit_Message_17(
                                            (self as *mut UnitClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                } else {
                                    return;
                                }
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
        if (!((b).is_null()))
            && (unsafe { BuildingClass::operator_eq(&raw const (*b), StructType_STRUCT_REPAIR) })
        {
            if (unsafe { RadioClass::In_Radio_Contact(&raw const (*b)) })
                && ((unsafe { RadioClass::Contact_With_Whom(&raw const (*b)) })
                    != (self as *mut UnitClass))
            {
                self.ArchiveTarget = target;
            } else {
                if (((unsafe {
                    RadioClass::Transmit_Message_16(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_HELLO,
                        b,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32))
                {
                    let cell: i16 = ((((unsafe {
                        Coord_Cell_72((unsafe { ObjectClass::Center_Coord(&raw const (*b)) }))
                    }) as i32)
                        + (((1) << (6)) - (1))) as i16);
                    if (((*(unsafe {
                        GroundTypeRecorder::operator_index_1(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_113)),
                            ((unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            cell,
                                        )
                                    })),
                                )
                            }) as i32),
                        )
                    }))
                    .Cost[((*(unsafe {
                        TechnoClass::Techno_Type_Class((self as *mut UnitClass))
                    }))
                    .Speed) as usize])
                        > (0))
                    {
                        if (((unsafe {
                            RadioClass::Transmit_Message_17(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_DOCKING,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                FootClass::Assign_Destination((self as *mut UnitClass), target)
                            });
                            self.Path[(0) as usize] = FacingType_FACING_NONE;
                            return;
                        }
                        (unsafe {
                            RadioClass::Transmit_Message_17(
                                (self as *mut UnitClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                    }
                }
            }
        }
        (unsafe { DriveClass::Assign_Destination((self as *mut UnitClass), target) });
    }
    unsafe fn Overrun_Square(&mut self, cell: i16, threaten: bool) {
        assert!((self.IsActive != 0));
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass);
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrusher
            != 0)
        {
            if threaten {
                if ((((*cellptr).Flag.Composite as i32) & (31)) != 0) {
                    (unsafe { CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, false) });
                }
            } else {
                let object: *mut ObjectClass =
                    (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
                let crushed: i32 = (false as i32);
                'loop_: while !((object).is_null()) {
                    if (((*(unsafe {
                        ObjectClass::Class_Of(&raw const (*(object).cast_const()))
                    }))
                    .IsCrushable
                        != 0)
                        && (!(unsafe {
                            HouseClass::Is_Ally_12(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                })
                                .cast_const()),
                                (object).cast_const(),
                            )
                        })))
                        && ((unsafe {
                            ObjectClass::Distance_27(
                                (self as *mut UnitClass),
                                (unsafe {
                                    ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                                }),
                            )
                        }) < ((256) / (2)))
                    {
                        let next: *mut ObjectClass = (*object).Next;
                        crushed = (true as i32);
                        (unsafe { Sound_Effect_199(71, self.Coord) });
                        if (((*object).Height) == (0)) {
                            let anim: *mut AnimClass = {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CORPSE1,
                                    (unsafe {
                                        ObjectClass::Center_Coord(
                                            &raw const (*(object).cast_const()),
                                        )
                                    }),
                                );
                                __p
                            };
                            if !((anim).is_null()) {
                                (unsafe {
                                    AnimClass::Set_Owner(
                                        &raw mut (*anim),
                                        (unsafe { (*object).Owner() }),
                                    )
                                });
                            }
                        }
                        (unsafe {
                            ObjectClass::Record_The_Kill(
                                &raw mut (*object),
                                (self as *mut UnitClass),
                            )
                        });
                        (unsafe { ObjectClass::Mark(&raw mut (*object), MarkType_MARK_UP) });
                        (unsafe { ObjectClass::Limbo(&raw mut (*object)) });
                        {
                            let __p = object;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        object = next;
                    } else {
                        object = (*object).Next;
                    }
                }
                if (crushed != 0) {
                    (unsafe { TechnoClass::Do_Uncloak((self as *mut UnitClass)) });
                }
            }
        }
    }
    unsafe fn Approach_Target(&mut self) {
        assert!((self.IsActive != 0));
        if ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
            != 0))
            && (unsafe { Target_Legal_185(self.TarCom) }))
            && (!(unsafe { Target_Legal_185(self.NavCom) }))
        {
            let target: *mut TechnoClass = (unsafe { TechnoClass::As_Techno_2(self.TarCom, true) });
            if ((((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsCrusher
                != 0)
                && ((unsafe {
                    let _coord: u32 = (self.TarCom as u32);
                    ObjectClass::Distance_27((self as *mut UnitClass), _coord)
                }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124))
                    .CrushDistance)))
                && (!(target).is_null()))
                && ((*(unsafe { ObjectClass::Class_Of(&raw const (*target)) })).IsCrushable != 0)
            {
                (unsafe {
                    let _target: u16 = self.TarCom;
                    self.Assign_Destination(_target)
                });
                return;
            }
        }
        (unsafe { FootClass::Approach_Target((self as *mut UnitClass)) });
    }
    unsafe fn Offload_Tiberium_Bail(&mut self) -> i32 {
        assert!((self.IsActive != 0));
        if (self.Tiberium != 0) {
            self.Tiberium.postfix_dec();
        }
        return (0);
    }
    unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let order: MissionType = MissionType_MISSION_GUARD;
        if (self.IsToScatter != 0) {
            self.IsToScatter = (false as u32);
            (unsafe { self.Scatter(0_u32, true, false) });
        }
        if ((self.Mission as i32) == (MissionType_MISSION_MOVE as i32))
            && (!(unsafe { Target_Legal_185(self.NavCom) }))
        {
            (unsafe {
                RadioClass::Transmit_Message_17(
                    (self as *mut UnitClass),
                    RadioMessageType_RADIO_OVER_OUT,
                )
            });
        }
        (unsafe { FootClass::Handle_Navigation_List((self as *mut UnitClass)) });
        if (unsafe { Target_Legal_185(self.NavCom) }) {
            order = MissionType_MISSION_MOVE;
        } else {
            if !(unsafe { TechnoClass::Is_Weapon_Equipped((self as *mut UnitClass)) }) {
                if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsToHarvest
                    != 0)
                {
                    if ((!(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass)) }))
                        && ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32)))
                        && ((self.MissionQueue as i32) != (MissionType_MISSION_HARVEST as i32))
                    {
                        if ((initial)
                            || (!((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            }))
                            .IsHuman
                                != 0)))
                            || (((unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            self.Coord,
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
                        (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16)) });
                        (unsafe { self.Assign_Destination((0_u16)) });
                    } else {
                        return;
                    }
                } else {
                    if (((self.IsALoaner != 0)
                        && ((unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*(unsafe {
                                    CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                                })),
                            )
                        }) > (0)))
                        && (unsafe { CargoClass::Is_Something_Attached((self as *mut UnitClass)) }))
                        && (!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }))
                    {
                        order = MissionType_MISSION_UNLOAD;
                    } else {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_MAD as i32))
                            && ((self.Mission as i32) == (MissionType_MISSION_UNLOAD as i32))
                        {
                            order = MissionType_MISSION_UNLOAD;
                        } else {
                            order = MissionType_MISSION_GUARD;
                            (unsafe {
                                TechnoClass::Assign_Target((self as *mut UnitClass), (0_u16))
                            });
                            (unsafe { self.Assign_Destination((0_u16)) });
                        }
                    }
                }
            } else {
                if ((((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize]
                        .IsParalyzed
                        != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_77))
                        [(self.Mission) as usize]
                        .IsZombie
                        != 0)
                {
                    return;
                }
                if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IQ)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IQGuardArea))
                    || (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                {
                    order = MissionType_MISSION_GUARD;
                } else {
                    order = MissionType_MISSION_GUARD_AREA;
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut UnitClass), order) });
    }
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *const UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let cancrush: bool = false;
        let cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return (MoveType_MOVE_NO);
        }
        if (((!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_123)) != 0))
            && (!(unsafe {
                MapClass::In_Radar_21(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                    cell,
                )
            })))
            && (!(unsafe { FootClass::Is_Allowed_To_Leave_Map((self as *const UnitClass)) })))
            && (self.IsLocked != 0)
        {
            return (MoveType_MOVE_NO);
        }
        let retval: MoveType = MoveType_MOVE_OK;
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let optr: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if (((*optr).IsCrate != 0)
                && (!((if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type
                    as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .IsPlayerControl
                } else {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).IsHuman
                }) != 0)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_125)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))
            {
                return (MoveType_MOVE_NO);
            }
            if ((*optr).IsWall != 0) {
                if ((*optr).IsCrushable != 0)
                    && ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsCrusher
                        != 0)
                {
                    cancrush = !(unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*cellptr).Owner,
                        )
                    });
                }
                if (!(cancrush))
                    && (unsafe { TechnoClass::Is_Weapon_Equipped((self as *const UnitClass)) })
                {
                    let whead: *const WarheadTypeClass = (*(*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon)
                        .WarheadPtr;
                    if ((*whead).IsWallDestroyer != 0)
                        || (((*whead).IsWoodDestroyer != 0) && ((*optr).IsWooden != 0))
                    {
                        if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                            retval = MoveType_MOVE_DESTROYABLE;
                        }
                    } else {
                        return (MoveType_MOVE_NO);
                    }
                }
            }
        }
        let crushable: bool = false;
        let obj: *mut ObjectClass = (unsafe { CellClass::Cell_Occupier(&raw const (*cellptr)) });
        'loop_: while !((obj).is_null()) {
            if (((obj).cast_const()) != (self as *const UnitClass)) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32))
                    && ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).IsMineAware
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
                        })))
                {
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(obj as *mut BuildingClass)),
                            StructType_STRUCT_APMINE,
                        )
                    }) {
                        return (MoveType_MOVE_OK);
                    }
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(obj as *mut BuildingClass)),
                            StructType_STRUCT_AVMINE,
                        )
                    }) {
                        return (MoveType_MOVE_OK);
                    }
                }
                if ((obj) == (unsafe { RadioClass::Contact_With_Whom((self as *const UnitClass)) }))
                    && ((self.IsTethered != 0)
                        || ((((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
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
                if (((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    && (((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                        as i32)
                        == (self.NavCom as i32)))
                    && (self.IsTethered != 0)
                {
                    return (MoveType_MOVE_OK);
                }
                if ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))
                    && ((self.ArchiveTarget as i32)
                        == ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as i32))
                {
                    return (MoveType_MOVE_NO);
                }
                let is_moving: bool =
                    (unsafe { ObjectClass::Is_Foot(&raw const (*(obj).cast_const())) })
                        && (((unsafe { Target_Legal_185((*(obj as *mut FootClass)).NavCom) })
                            || ((unsafe {
                                FacingClass::Is_Rotating(
                                    &raw const (*(obj as *mut FootClass)).PrimaryFacing,
                                )
                            }) != 0))
                            || ((*(obj as *mut FootClass)).IsDriving != 0));
                if (unsafe {
                    HouseClass::Is_Ally_12(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (obj).cast_const(),
                    )
                }) {
                    if is_moving {
                        let face: i32 = (unsafe {
                            Dir_Facing_189(
                                (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }),
                            )
                        });
                        let techface: i32 = ((unsafe {
                            Dir_Facing_189(
                                (unsafe {
                                    FacingClass::to_DirType(
                                        &raw const (*(obj as *const FootClass)).PrimaryFacing,
                                    )
                                }),
                            )
                        }) ^ (4));
                        if ((face) == (techface))
                            && ((unsafe {
                                ObjectClass::Distance_1((self as *const UnitClass), obj)
                            }) <= (511))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_MOVING_BLOCK as i32)) {
                            retval = MoveType_MOVE_MOVING_BLOCK;
                        }
                    } else {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if (((*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                self.Coord,
                            )
                        }))
                        .Zones[((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MZone) as usize] as i32)
                            != ((*cellptr).Zones[((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .MZone) as usize] as i32))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_TEMP as i32)) {
                            retval = MoveType_MOVE_TEMP;
                        }
                    }
                } else {
                    if (!(unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        || (!(unsafe {
                            TechnoClass::Is_Cloaked_76(
                                &raw const (*(obj as *mut TechnoClass).cast_const()),
                                (self as *const UnitClass),
                                false,
                            )
                        }))
                    {
                        let crusher: bool = ((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .IsCrusher
                            != 0);
                        if (!(crusher))
                            || (!((*(unsafe {
                                ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                            }))
                            .IsCrushable
                                != 0))
                        {
                            if ((*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon)
                                .is_null()
                            {
                                return (MoveType_MOVE_NO);
                            }
                            'switch: {
                                match {
                                    ((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) })
                                        as i32)
                                } {
                                    __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                        return (MoveType_MOVE_NO);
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
        if ((!(cancrush)) && ((retval as i32) != (MoveType_MOVE_DESTROYABLE as i32)))
            && (((*(unsafe {
                GroundTypeRecorder::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_113)),
                    ((unsafe { CellClass::Land_Type(&raw const (*cellptr)) }) as i32),
                )
            }))
            .Cost[((*(unsafe {
                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .Speed) as usize])
                == (0))
        {
            return (MoveType_MOVE_NO);
        }
        if (((retval as i32) == (MoveType_MOVE_OK as i32)) && (!(crushable)))
            && ((((*cellptr).Flag.Composite as i32) & (63)) != (0))
        {
            if ((*cellptr).Flag.Occupy.Vehicle != 0) {
                retval = MoveType_MOVE_MOVING_BLOCK;
            } else {
                if (((*cellptr).InfType as i32) != (HousesType_HOUSE_NONE as i32))
                    && (unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*cellptr).InfType,
                        )
                    })
                {
                    retval = MoveType_MOVE_MOVING_BLOCK;
                } else {
                    if !((*(unsafe {
                        CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .IsCrusher
                        != 0)
                    {
                        if (!(((*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .PrimaryWeapon)
                            .is_null()))
                            && ((*(*(*(unsafe {
                                CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon)
                                .Bullet)
                                .IsAntiGround
                                != 0)
                        {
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
            if (!(!(unsafe { CellClass::Cell_Unit(&raw const (*cellptr)) }).is_null()))
                || (!((*(unsafe {
                    CCPtr_UnitTypeClass_::operator_arrow(
                        &raw const (*(unsafe { CellClass::Cell_Unit(&raw const (*cellptr)) }))
                            .Class,
                    )
                }))
                .IsCrushable
                    != 0))
            {
                return (MoveType_MOVE_MOVING_BLOCK);
            }
        }
        return (retval);
    }
    unsafe fn Per_Cell_Process(&mut self, why: PCPType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_UnitClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_130)),
                    ((self as *mut UnitClass) as *const ::libc::c_void),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
        let house: HousesType = (0 as libc::c_char);
        if ((why as i32) == (PCPType_PCP_END as i32))
            || ((why as i32) == (PCPType_PCP_ROTATION as i32))
        {
            if (self.IsDeploying != 0) {
                (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
                if !(self.IsActive != 0) {
                    return;
                }
            }
        }
        (unsafe { BStart_75(8) });
        if ((why as i32) == (PCPType_PCP_END as i32)) {
            let whom: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if (self.IsTethered != 0) && (!((whom).is_null())) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*whom)) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32))
                    && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                {
                    if ((whom)
                        == (unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_119,
                                        )),
                                        (((cell as i32) - ((1) << (6))) as i16),
                                    )
                                })),
                            )
                        }))
                    {
                        'switch: {
                            match {
                                ((unsafe {
                                    RadioClass::Transmit_Message_16(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_IM_IN,
                                        whom,
                                    )
                                }) as i32)
                            } {
                                __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                    break 'switch;
                                }
                                __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                    break 'switch;
                                }
                                _ => {
                                    (unsafe { self.Scatter(0_u32, true, false) });
                                    break 'switch;
                                }
                            }
                        };
                    }
                }
            }
            let techno: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
            if ((((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                && (!(techno).is_null()))
                && (((unsafe { Coord_Cell_72(self.Coord) }) as i32)
                    == ((unsafe { Coord_Cell_72((*techno).Coord) }) as i32)))
                && ((techno) == (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) }))
            {
                if (((unsafe {
                    RadioClass::Transmit_Message_17(
                        (self as *mut UnitClass),
                        RadioMessageType_RADIO_IM_IN,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ATTACH as i32))
                {
                    (unsafe { self.Limbo() });
                    (unsafe { CargoClass::Attach(&raw mut (*techno), (self as *mut UnitClass)) });
                }
                (unsafe { BEnd_76(8) });
                return;
            }
            if ((self.IsTethered != 0)
                && (((self.Mission as i32) != (MissionType_MISSION_ENTER as i32))
                    || ((!((unsafe { TechnoClass::As_Techno_2(self.NavCom, true) }).is_null()))
                        && ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) })
                            != (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) })))))
                && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
            {
                if (!((unsafe {
                    CellClass::Cell_Building(
                        &raw const (*(unsafe {
                            MapClass::operator_index_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                                self.Coord,
                            )
                        })),
                    )
                })
                .is_null()))
                    && (!(unsafe { Target_Legal_185(self.NavCom) }))
                {
                    (unsafe { self.Scatter(0_u32, true, true) });
                } else {
                    let contact: *mut TechnoClass =
                        (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass)) });
                    if (((unsafe {
                        RadioClass::Transmit_Message_17(
                            (self as *mut UnitClass),
                            RadioMessageType_RADIO_UNLOADED,
                        )
                    }) as i32)
                        == (RadioMessageType_RADIO_RUN_AWAY as i32))
                    {
                        if (((((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_HARVESTER as i32))
                            && (!(contact).is_null()))
                            && (((unsafe { AbstractClass::What_Am_I(&raw const (*contact)) })
                                as i32)
                                == (RTTIType_RTTI_BUILDING as i32)))
                            && (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*(contact as *mut BuildingClass)),
                                    StructType_STRUCT_REPAIR,
                                )
                            })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    (self as *mut UnitClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                        } else if !(unsafe { Target_Legal_185(self.NavCom) }) {
                            (unsafe { self.Scatter(0_u32, true, false) });
                        } else {
                            let techno: *mut TechnoClass =
                                (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) });
                            if !((techno).is_null()) {
                                (unsafe {
                                    RadioClass::Transmit_Message_16(
                                        (self as *mut UnitClass),
                                        RadioMessageType_RADIO_DOCKING,
                                        techno,
                                    )
                                });
                            }
                        }
                    } else {
                        if (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_HARVESTER as i32))
                        {
                            if (unsafe { Target_Legal_185(self.ArchiveTarget) }) {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        (self as *mut UnitClass),
                                        MissionType_MISSION_HARVEST,
                                    )
                                });
                                (unsafe {
                                    let _target: u16 = self.ArchiveTarget;
                                    self.Assign_Destination(_target)
                                });
                                self.ArchiveTarget = (0_u16);
                            } else {
                                if !(unsafe { Target_Legal_185(self.NavCom) }) {
                                    (unsafe { self.Scatter(0_u32, true, false) });
                                }
                            }
                        }
                    }
                }
            }
            if (unsafe { UnitClass::Edge_Of_World_AI((self as *mut UnitClass)) }) {
                (unsafe { BEnd_76(8) });
                return;
            }
            if (self.IsPlanningToLook != 0) {
                self.IsPlanningToLook = (false as u32);
                (unsafe { TechnoClass::Look((self as *mut UnitClass), false) });
            } else {
                (unsafe { TechnoClass::Look((self as *mut UnitClass), true) });
            }
            if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsGapper
                != 0)
                && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IsPlayerControl
                    != 0))
            {
                (unsafe { UnitClass::Shroud_Regen((self as *mut UnitClass)) });
            }
            if !(self.IsDumping != 0) {
                (unsafe { MissionClass::Commence((self as *mut UnitClass)) });
            }
            if (!(unsafe { Target_Legal_185(self.NavCom) }))
                && ((self.Path[(0) as usize] as i32) == (FacingType_FACING_NONE as i32))
            {
                if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsNoFireWhileMoving
                    != 0)
                {
                    (unsafe {
                        let _set: u32 = (((unsafe {
                            TechnoClass::Rearm_Delay((self as *mut UnitClass), true, 0)
                        }) / (4)) as u32);
                        CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut self.Arm, _set)
                    });
                }
            }
            if ((self.Flagged as i32) == (HousesType_HOUSE_NONE as i32)) {
                if ((*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                        cell,
                    )
                }))
                .IsFlagged
                    != 0)
                    && (!(unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })
                            .cast_const()),
                            (*(unsafe {
                                MapClass::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_119,
                                    )),
                                    cell,
                                )
                            }))
                            .Owner,
                        )
                    }))
                {
                    (unsafe {
                        HouseClass::Flag_Attach_3(
                            &raw mut (*(unsafe {
                                HouseClass::As_Pointer(
                                    (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_119,
                                            )),
                                            cell,
                                        )
                                    }))
                                    .Owner,
                                )
                            })),
                            (self as *mut UnitClass),
                            false,
                        )
                    });
                }
            }
            if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
                if (!(self.IsOwnedByPlayer != 0))
                    && ((self.Flagged as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_121)))
                            .Class)
                            .House as i32))
                {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
                        let _range: i32 = (*(unsafe {
                            CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .SightRange;
                        let _house: *mut HouseClass = (unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House)
                        });
                        MapClass::Sight_From(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            _cell,
                            _range,
                            _house,
                            true,
                        )
                    });
                }
                if ((cell as i32)
                    == ((*(unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) })).FlagHome
                        as i32))
                {
                    house = self.Flagged;
                    (unsafe {
                        HouseClass::Flag_Remove(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                            (unsafe { ObjectClass::As_Target((self as *mut UnitClass)) }),
                            true,
                        )
                    });
                    (unsafe {
                        HouseClass::Flag_To_Die(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                        )
                    });
                }
            }
            let bldng: *mut BuildingClass = (unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            cell,
                        )
                    })),
                )
            });
            if ((!((bldng).is_null()))
                && ((unsafe {
                    BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_AVMINE)
                }) || (unsafe {
                    BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_APMINE)
                })))
                && (!(unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*bldng).House)
                        })
                        .cast_const()),
                        (self as *mut UnitClass),
                    )
                }))
            {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_MINELAYER as i32))
                    || (unsafe {
                        let _rvalue: *const CCPtr_HouseClass_ = &self.House;
                        WeaklyEqualityComparableWithUnsafe::not_equal(
                            &raw const (*bldng).House,
                            _rvalue,
                        )
                    })
                {
                    let blcoord: u32 = (unsafe { ObjectClass::Center_Coord(&raw const (*bldng)) });
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_1(__p, AnimType_ANIM_MINE_EXP1, blcoord);
                        __p
                    };
                    if (unsafe {
                        BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_AVMINE)
                    }) {
                        let damage: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_124)).AVMineDamage;
                        (unsafe {
                            self.Take_Damage(
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                false,
                            )
                        });
                    } else {
                        let damage: i32 = 10;
                        (unsafe {
                            self.Take_Damage(
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                false,
                            )
                        });
                    }
                    {
                        let __p = bldng;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    if !(self.IsActive != 0) {
                        (unsafe { BEnd_76(8) });
                        return;
                    }
                }
            }
            let land: LandType = (unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                            self.Coord,
                        )
                    })),
                )
            });
            if ((!(self.IsDriving != 0)) && (self.IsMovingOntoBridge != 0))
                && ((((land as i32) == (LandType_LAND_ROCK as i32))
                    || ((land as i32) == (LandType_LAND_WATER as i32)))
                    || ((land as i32) == (8)))
            {
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(
                        __p,
                        (unsafe {
                            Combat_Anim_206((self.Strength as i32), WarheadType_WARHEAD_AP, land)
                        }),
                        self.Coord,
                    );
                    __p
                };
                let damage: i32 = (self.Strength as i32);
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
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_119)),
                cell,
            )
        })) as *mut CellClass);
        if ((*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const self.Class) })).IsCrusher
            != 0)
            && (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
        {
            let optr: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if ((*optr).IsCrushable != 0) {
                if (((*optr).Type as i32) == (OverlayType_OVERLAY_SANDBAG_WALL as i32)) {
                    (unsafe {
                        Sound_Effect_199(
                            33,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                } else {
                    (unsafe {
                        Sound_Effect_199(
                            106,
                            (unsafe { ObjectClass::Center_Coord((self as *mut UnitClass)) }),
                        )
                    });
                }
                (unsafe { CellClass::Reduce_Wall(&raw mut (*cellptr), -1_i32) });
            }
        }
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_72(self.Coord) });
            self.Overrun_Square(_cell, false)
        });
        if !(self.IsActive != 0) {
            (unsafe { BEnd_76(8) });
            return;
        }
        (unsafe { DriveClass::Per_Cell_Process((self as *mut UnitClass), why) });
        (unsafe { BEnd_76(8) });
    }
}
unsafe impl RadioClass for TechnoClass {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_16);
    std::cell::LazyCell::force(&*&raw const Facing32__91);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord__98);
    std::cell::LazyCell::force(&*&raw const _GapShroudXTable_207);
    std::cell::LazyCell::force(&*&raw const _GapShroudYTable_208);
}
