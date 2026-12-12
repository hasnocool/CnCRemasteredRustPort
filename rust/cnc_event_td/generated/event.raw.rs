extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub unsafe fn Is_Target_Cell_2(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_CELL as i32));
}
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
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub const ThemeType_THEME_80MX: ThemeType = 1;
pub const ThemeType_THEME_CHRG: ThemeType = 2;
pub const ThemeType_THEME_CREP: ThemeType = 3;
pub const ThemeType_THEME_DRIL: ThemeType = 4;
pub const ThemeType_THEME_DRON: ThemeType = 5;
pub const ThemeType_THEME_FIST: ThemeType = 6;
pub const ThemeType_THEME_RECON: ThemeType = 7;
pub const ThemeType_THEME_VOICE: ThemeType = 8;
pub const ThemeType_THEME_HEAVYG: ThemeType = 9;
pub const ThemeType_THEME_J1: ThemeType = 10;
pub const ThemeType_THEME_JDI_V2: ThemeType = 11;
pub const ThemeType_THEME_RADIO: ThemeType = 12;
pub const ThemeType_THEME_RAIN: ThemeType = 13;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_CCTHANG: ThemeType = 15;
pub const ThemeType_THEME_DIE: ThemeType = 16;
pub const ThemeType_THEME_FWP: ThemeType = 17;
pub const ThemeType_THEME_IND: ThemeType = 18;
pub const ThemeType_THEME_IND2: ThemeType = 19;
pub const ThemeType_THEME_JUSTDOIT: ThemeType = 20;
pub const ThemeType_THEME_LINEFIRE: ThemeType = 21;
pub const ThemeType_THEME_MARCH: ThemeType = 22;
pub const ThemeType_THEME_MECHMAN: ThemeType = 23;
pub const ThemeType_THEME_NOMERCY: ThemeType = 24;
pub const ThemeType_THEME_OTP: ThemeType = 25;
pub const ThemeType_THEME_PRP: ThemeType = 26;
pub const ThemeType_THEME_ROUT: ThemeType = 27;
pub const ThemeType_THEME_HEART: ThemeType = 28;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 29;
pub const ThemeType_THEME_TROUBLE: ThemeType = 30;
pub const ThemeType_THEME_WARFARE: ThemeType = 31;
pub const ThemeType_THEME_BFEARED: ThemeType = 32;
pub const ThemeType_THEME_IAM: ThemeType = 33;
pub const ThemeType_THEME_WIN1: ThemeType = 34;
pub const ThemeType_THEME_MAP1: ThemeType = 35;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 36;
pub const ThemeType_THEME_COUNT: ThemeType = 37;
pub const ThemeType_THEME_LAST: ThemeType = 32;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type SpecialWeaponType = u8;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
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
pub type SpecialDialogType = u32;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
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
pub struct SpecialClass {
    pub IsEasy: u32,
    pub IsDifficult: u32,
    pub IsSpeedBuild: u32,
    pub IsSeparate: u32,
    pub IsDefenderAdvantage: u32,
    pub IsNamed: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisibleTarget: u32,
    pub IsJuvenile: u32,
    pub IsSmartDefense: u32,
    pub IsTreeTarget: u32,
    pub IsMCVDeploy: u32,
    pub IsVisceroids: u32,
    pub IsMonoEnabled: u32,
    pub IsInert: u32,
    pub IsShowPath: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsTFast: u32,
    pub IsRoad: u32,
    pub IsScatter: u32,
    pub IsJurassic: u32,
    pub IsVariation: u32,
    pub IsGross: u32,
    pub IsScrollMod: u32,
    pub IsFromWChat: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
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
pub struct FILETIME {
    pub dwLowDateTime: u32,
    pub dwHighDateTime: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Name: [libc::c_char; 32],
    pub RemapColor: i32,
    pub Resigned: u32,
    pub Index: i32,
    pub AllyMask: i32,
    pub MakeAllyCalls: i32,
    pub LastMakeAlly: i32,
    pub MakeEnemyCalls: i32,
    pub LastMakeEnemy: i32,
    pub FlagDieCalls: i32,
    pub SellWallCalls: i32,
    pub LastSellCell: i32,
    pub PlaceObjectCalls: i32,
    pub LastPlaceType: i32,
    pub LastPlaceCell: i32,
    pub BeginProdCalls: i32,
    pub LastBeginType: i32,
    pub LastBeginId: i32,
    pub SuspendCalls: i32,
    pub LastSuspendType: i32,
    pub AbandonCalls: i32,
    pub LastAbandonType: i32,
    pub PlaceBlastCalls: i32,
    pub LastBlastId: i32,
    pub LastBlastCell: i32,
}
impl HouseClass {
    pub unsafe fn Is_Ally_2(this: *const Self, mut house: *const HouseClass) -> bool {
        if ((house) == (this)) {
            return (true);
        }
        if ((!(!(house).is_null())) || (((*house).Index) < (0))) || (((*house).Index) > (30)) {
            return (false);
        }
        return (((((*this).AllyMask) >> ((*house).Index)) & (1)) != (0));
    }
    pub unsafe fn Make_Ally(this: *mut Self, mut house: HousesType) {
        (*this).MakeAllyCalls.postfix_inc();
        (*this).LastMakeAlly = (house as i32);
        if ((house as i32) >= (0)) && ((house as i32) <= (30)) {
            (*this).AllyMask |= ((1) << (house as i32));
        }
    }
    pub unsafe fn Make_Enemy(this: *mut Self, mut house: HousesType) {
        (*this).MakeEnemyCalls.postfix_inc();
        (*this).LastMakeEnemy = (house as i32);
        if ((house as i32) >= (0)) && ((house as i32) <= (30)) {
            (*this).AllyMask &= !((1) << (house as i32));
        }
    }
    pub unsafe fn Flag_To_Die(this: *mut Self) -> bool {
        (*this).FlagDieCalls.postfix_inc();
        return (true);
    }
    pub unsafe fn Sell_Wall(this: *mut Self, mut cell: i16) {
        (*this).SellWallCalls.postfix_inc();
        (*this).LastSellCell = (cell as i32);
    }
    pub unsafe fn Place_Object(this: *mut Self, mut type_: RTTIType, mut cell: i16) -> bool {
        (*this).PlaceObjectCalls.postfix_inc();
        (*this).LastPlaceType = (type_ as i32);
        (*this).LastPlaceCell = (cell as i32);
        return (true);
    }
    pub unsafe fn Begin_Production(this: *mut Self, mut type_: RTTIType, mut id: i32) -> i32 {
        (*this).BeginProdCalls.postfix_inc();
        (*this).LastBeginType = (type_ as i32);
        (*this).LastBeginId = id;
        return (0);
    }
    pub unsafe fn Suspend_Production(this: *mut Self, mut type_: RTTIType) -> i32 {
        (*this).SuspendCalls.postfix_inc();
        (*this).LastSuspendType = (type_ as i32);
        return (0);
    }
    pub unsafe fn Abandon_Production(this: *mut Self, mut type_: RTTIType) -> i32 {
        (*this).AbandonCalls.postfix_inc();
        (*this).LastAbandonType = (type_ as i32);
        return (0);
    }
    pub unsafe fn Place_Special_Blast(
        this: *mut Self,
        mut id: SpecialWeaponType,
        mut cell: i16,
    ) -> bool {
        (*this).PlaceBlastCalls.postfix_inc();
        (*this).LastBlastId = (id as i32);
        (*this).LastBlastCell = (cell as i32);
        return (true);
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Resigned).write(0_u32);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).AllyMask).write(0);
        (&raw mut (*this).MakeAllyCalls).write(0);
        (&raw mut (*this).LastMakeAlly).write(0);
        (&raw mut (*this).MakeEnemyCalls).write(0);
        (&raw mut (*this).LastMakeEnemy).write(0);
        (&raw mut (*this).FlagDieCalls).write(0);
        (&raw mut (*this).SellWallCalls).write(0);
        (&raw mut (*this).LastSellCell).write(0);
        (&raw mut (*this).PlaceObjectCalls).write(0);
        (&raw mut (*this).LastPlaceType).write(0);
        (&raw mut (*this).LastPlaceCell).write(0);
        (&raw mut (*this).BeginProdCalls).write(0);
        (&raw mut (*this).LastBeginType).write(0);
        (&raw mut (*this).LastBeginId).write(0);
        (&raw mut (*this).SuspendCalls).write(0);
        (&raw mut (*this).LastSuspendType).write(0);
        (&raw mut (*this).AbandonCalls).write(0);
        (&raw mut (*this).LastAbandonType).write(0);
        (&raw mut (*this).PlaceBlastCalls).write(0);
        (&raw mut (*this).LastBlastId).write(0);
        (&raw mut (*this).LastBlastCell).write(0);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseHeap {
    pub Slots: [HouseClass; 10],
    pub ActiveCount: i32,
}
impl HouseHeap {
    pub unsafe fn ID(this: *const Self, mut pointer: *const HouseClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((&(*this).Slots[(i) as usize] as *const HouseClass) == (pointer)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Raw_Ptr_3(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut HouseClass);
    }
    pub unsafe fn Raw_Ptr_4(this: *const Self, mut index: i32) -> *const HouseClass {
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            return std::ptr::null();
        }
        return (&(*this).Slots[(index) as usize] as *const HouseClass);
    }
}
impl DefaultConstructibleUnsafe for HouseHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Slots).write(std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for HouseHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseHeap = <HouseHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Rtti: RTTIType,
    pub IsActive: u32,
    pub ClickedCalls: i32,
    pub LastClickedBy: HousesType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Rtti);
    }
    pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType) {
        (*this).ClickedCalls.postfix_inc();
        (*this).LastClickedBy = house;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rtti).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).ClickedCalls).write(0);
        (&raw mut (*this).LastClickedBy).write(HousesType_HOUSE_NONE);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Removed: i32,
}
impl TeamClass {
    pub unsafe fn Remove(this: *mut Self, mut foot: *mut ::libc::c_void) {
        (*this).Removed.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Removed).write(0);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub Rtti: RTTIType,
    pub IsActive: u32,
    pub IsInLimbo: u32,
    pub IsTethered: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub RepairCalls: i32,
    pub SellBackCalls: i32,
    pub AssignMissionCalls: i32,
    pub LastMission: i32,
    pub AssignTargetCalls: i32,
    pub LastTarget: i32,
    pub AssignDestinationCalls: i32,
    pub LastDestination: i32,
    pub EnterIdleCalls: i32,
    pub ScatterCalls: i32,
    pub LastScatterSource: u32,
    pub LastScatterForced: i32,
    pub TransmitCalls: i32,
    pub LastRadio: i32,
    pub LastRadioTarget: *mut ::libc::c_void,
}
impl TechnoClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Rtti);
    }
    pub unsafe fn Repair(this: *mut Self, mut control: i32) {
        (*this).RepairCalls.postfix_inc();
    }
    pub unsafe fn Sell_Back(this: *mut Self, mut control: i32) {
        (*this).SellBackCalls.postfix_inc();
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut mission: MissionType) {
        (*this).AssignMissionCalls.postfix_inc();
        (*this).LastMission = (mission as i32);
    }
    pub unsafe fn Assign_Target(this: *mut Self, mut target: u16) {
        (*this).AssignTargetCalls.postfix_inc();
        (*this).LastTarget = (target as i32);
    }
    pub unsafe fn Assign_Destination(this: *mut Self, mut target: u16) {
        (*this).AssignDestinationCalls.postfix_inc();
        (*this).LastDestination = (target as i32);
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self, mut initial: bool) {
        (*this).EnterIdleCalls.postfix_inc();
    }
    pub unsafe fn Scatter(this: *mut Self, mut source: u32, mut forced: bool) {
        (*this).ScatterCalls.postfix_inc();
        (*this).LastScatterSource = (source as u32);
        (*this).LastScatterForced = if forced { 1 } else { 0 };
    }
    pub unsafe fn Transmit_Message(
        this: *mut Self,
        mut message: i32,
        mut target: *mut ::libc::c_void,
    ) -> i32 {
        (*this).TransmitCalls.postfix_inc();
        (*this).LastRadio = message;
        (*this).LastRadioTarget = target;
        return (0);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rtti).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsTethered).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).RepairCalls).write(0);
        (&raw mut (*this).SellBackCalls).write(0);
        (&raw mut (*this).AssignMissionCalls).write(0);
        (&raw mut (*this).LastMission).write((MissionType_MISSION_NONE as i32));
        (&raw mut (*this).AssignTargetCalls).write(0);
        (&raw mut (*this).LastTarget).write(((0_u16) as i32));
        (&raw mut (*this).AssignDestinationCalls).write(0);
        (&raw mut (*this).LastDestination).write(((0_u16) as i32));
        (&raw mut (*this).EnterIdleCalls).write(0);
        (&raw mut (*this).ScatterCalls).write(0);
        (&raw mut (*this).LastScatterSource).write(0_u32);
        (&raw mut (*this).LastScatterForced).write(0);
        (&raw mut (*this).TransmitCalls).write(0);
        (&raw mut (*this).LastRadio).write(0);
        (&raw mut (*this).LastRadioTarget).write(std::ptr::null_mut());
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
impl HouseClass {
    pub unsafe fn Is_Ally_3(this: *const Self, mut techno: *const TechnoClass) -> bool {
        return ((!(techno).is_null())
            && (unsafe { HouseClass::Is_Ally_2(this, ((*techno).House).cast_const()) }));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Rtti: RTTIType,
    pub IsActive: u32,
    pub ClickedCalls: i32,
    pub LastClickedBy: HousesType,
    pub Type: StructType,
    pub ToggleCalls: i32,
}
impl BuildingClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Rtti);
    }
    pub unsafe fn Toggle_Primary(this: *mut Self) -> bool {
        (*this).ToggleCalls.postfix_inc();
        return (true);
    }
    pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rtti).write(RTTIType_RTTI_BUILDING);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).ClickedCalls).write(0);
        (&raw mut (*this).LastClickedBy).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).ToggleCalls).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FootClass {
    pub Rtti: RTTIType,
    pub IsActive: u32,
    pub IsInLimbo: u32,
    pub IsTethered: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rtti).write(RTTIType_RTTI_UNIT);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsTethered).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Team).write(std::ptr::null_mut());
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
pub struct AnimClass {}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut type_: AnimType, mut coord: u32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Created_17)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastType_18)) = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_19)) = (coord as u32);
    }
    pub unsafe fn Set_Owner(this: *mut Self, mut owner: HousesType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastOwner_20)) = (owner as i32);
    }
    pub unsafe fn Set_Visible_Flags(this: *mut Self, mut flags: u32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastVisible_21)) = flags;
    }
    pub unsafe fn Kill_At(this: *mut Self, mut when: u64) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_23)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastKillTime_22)) = when;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessageList {
    pub Calls: i32,
    pub LastColor: i32,
    pub LastStyle: i32,
    pub LastTimeout: i32,
    pub LastExtra1: i32,
    pub LastExtra2: i32,
    pub LastText: [libc::c_char; 128],
}
impl MessageList {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut txt: *mut libc::c_char,
        mut color: i32,
        mut style: i32,
        mut timeout: i32,
        mut extra1: i32,
        mut extra2: i32,
    ) {
        (*this).Calls.postfix_inc();
        (*this).LastColor = color;
        (*this).LastStyle = style;
        (*this).LastTimeout = timeout;
        (*this).LastExtra1 = extra1;
        (*this).LastExtra2 = extra2;
        if !(txt).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char = (*this).LastText.as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
                strncpy_24(___dest, (txt).cast_const(), ___n)
            });
            (*this).LastText
                [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                ('\0' as libc::c_char);
        }
    }
}
impl DefaultConstructibleUnsafe for MessageList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Calls).write(0);
        (&raw mut (*this).LastColor).write(0);
        (&raw mut (*this).LastStyle).write(0);
        (&raw mut (*this).LastTimeout).write(0);
        (&raw mut (*this).LastExtra1).write(0);
        (&raw mut (*this).LastExtra2).write(0);
        (&raw mut (*this).LastText).write([(0 as libc::c_char); 128]);
        (*this).LastText[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for MessageList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageList = <MessageList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub RedrawCalls: i32,
    pub LastRedraw: i32,
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*this).RedrawCalls.postfix_inc();
        (*this).LastRedraw = if redraw { 1 } else { 0 };
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RedrawCalls).write(0);
        (&raw mut (*this).LastRedraw).write(0);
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
pub struct ThemeControl {
    pub QueueCalls: i32,
    pub LastSong: ThemeType,
}
impl ThemeControl {
    pub unsafe fn Queue_Song(this: *mut Self, mut song: ThemeType) {
        (*this).QueueCalls.postfix_inc();
        (*this).LastSong = song;
    }
}
impl DefaultConstructibleUnsafe for ThemeControl {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).QueueCalls).write(0);
        (&raw mut (*this).LastSong).write(ThemeType_THEME_NONE);
    }
}
impl Default for ThemeControl {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeControl = <ThemeControl>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DDEServerClass {
    pub Heartbeat: i32,
}
impl DDEServerClass {
    pub unsafe fn Time_Since_Heartbeat(this: *const Self) -> i32 {
        return ((*this).Heartbeat);
    }
}
impl DefaultConstructibleUnsafe for DDEServerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Heartbeat).write(0);
    }
}
impl Default for DDEServerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OptionsClass {
    pub GameSpeed: u32,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0_u32);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn As_Techno_41(mut target: u16, mut check_active: bool) -> *mut TechnoClass {
    let mut id: u32 = ((target as u32) & ((!((!0) << (12))) as u32));
    return (if ((id) < (64_u32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Technos_38))[(id) as usize]
    } else {
        std::ptr::null_mut()
    });
}
pub unsafe fn As_Building_42(mut target: u16, mut check_active: bool) -> *mut BuildingClass {
    let mut id: u32 = ((target as u32) & ((!((!0) << (12))) as u32));
    return (if ((id) < (64_u32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Buildings_39))[(id) as usize]
    } else {
        std::ptr::null_mut()
    });
}
pub unsafe fn As_Object_43(mut target: u16, mut check_active: bool) -> *mut ObjectClass {
    let mut id: u32 = ((target as u32) & ((!((!0) << (12))) as u32));
    return (if ((id) < (64_u32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Objects_40))[(id) as usize]
    } else {
        std::ptr::null_mut()
    });
}
pub unsafe fn As_Cell_44(mut target: u16) -> i16 {
    return (((target as u32) & ((!((!0) << (12))) as u32)) as i16);
}
pub unsafe fn Target_Legal_45(mut target: u16) -> bool {
    return ((target as i32) != ((0_u16) as i32));
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
pub const EventClass_EventType_FRAMESYNC: EventClass_EventType = 20;
pub const EventClass_EventType_MESSAGE: EventClass_EventType = 21;
pub const EventClass_EventType_RESPONSE_TIME: EventClass_EventType = 22;
pub const EventClass_EventType_FRAMEINFO: EventClass_EventType = 23;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 24;
pub const EventClass_EventType_TIMING: EventClass_EventType = 25;
pub const EventClass_EventType_PROCESS_TIME: EventClass_EventType = 26;
pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 27;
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
pub struct anon_49 {
    pub Data: SpecialClass,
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
pub struct anon_50 {
    pub Whom: u16,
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
pub struct anon_51 {
    pub What: AnimType,
    pub Owner: HousesType,
    pub Where: u32,
    pub Visible: i32,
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
pub struct anon_52 {
    pub Value: i32,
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
pub struct anon_53 {
    pub Whom: u16,
    pub Mission: MissionType,
    pub Target: u16,
    pub Destination: u16,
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
pub struct anon_54 {
    pub Whom: u16,
    pub Mission: MissionType,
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
pub struct anon_55 {
    pub Whom: u16,
    pub Where: u16,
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
pub struct anon_56 {
    pub Whom: u16,
    pub Target: u16,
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
pub struct anon_57 {
    pub Type: RTTIType,
    pub ID: i32,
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
pub struct anon_58 {
    pub Type: RTTIType,
    pub Cell: i16,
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
pub struct anon_59 {
    pub ID: i32,
    pub Cell: i16,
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
pub struct anon_60 {
    pub CRC: u32,
    pub CommandCount: u16,
    pub Delay: u8,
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
pub struct anon_61 {
    pub DesiredFrameRate: u16,
    pub MaxAhead: u16,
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
pub struct anon_62 {
    pub AverageTicks: u16,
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
pub union anon_48 {
    pub Options: anon_49,
    pub Target: anon_50,
    pub Anim: anon_51,
    pub General: anon_52,
    pub MegaMission: anon_53,
    pub Mission: anon_54,
    pub NavCom: anon_55,
    pub TarCom: anon_56,
    pub Specific: anon_57,
    pub Place: anon_58,
    pub Special: anon_59,
    pub FrameInfo: anon_60,
    pub Timing: anon_61,
    pub ProcessTime: anon_62,
}
impl Default for anon_48 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(SpecialClass, construct_1, value)]
#[cpp_from(EventClass_EventType, construct_2, value)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub IsExecuted: u32,
    pub MPlayerID: u8,
    pub Data: anon_48,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = EventClass_EventType_SPECIAL;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Options.Data = data;
    }
    pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType, mut target: u16) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Target.Whom = target;
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
    }
    pub unsafe fn construct_4(this: *mut Self, mut type_: EventClass_EventType, mut val: i32) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Data.General.Value = val;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
    }
    pub unsafe fn construct_5(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut src: u16,
        mut dest: u16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.NavCom.Whom = src;
        (*this).Data.NavCom.Where = dest;
    }
    pub unsafe fn construct_6(
        this: *mut Self,
        mut src: u16,
        mut mission: MissionType,
        mut target: u16,
        mut destination: u16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = EventClass_EventType_MEGAMISSION;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.MegaMission.Whom = src;
        (*this).Data.MegaMission.Mission = mission;
        (*this).Data.MegaMission.Target = target;
        (*this).Data.MegaMission.Destination = destination;
    }
    pub unsafe fn construct_7(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut object: RTTIType,
        mut id: i32,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Specific.Type = object;
        (*this).Data.Specific.ID = id;
    }
    pub unsafe fn construct_8(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut object: RTTIType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Place.Type = object;
        (*this).Data.Place.Cell = cell;
    }
    pub unsafe fn construct_9(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut id: i32,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Special.ID = id;
        (*this).Data.Special.Cell = cell;
    }
    pub unsafe fn construct_10(
        this: *mut Self,
        mut anim: AnimType,
        mut owner: HousesType,
        mut coord: u32,
        mut visible: i32,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).ID = ((unsafe {
            HouseHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4)).cast_const(),
            )
        }) as u32);
        (*this).Type = EventClass_EventType_ANIMATION;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3)) as u32);
        (*this).Data.Anim.What = anim;
        (*this).Data.Anim.Owner = owner;
        (*this).Data.Anim.Where = coord;
        (*this).Data.Anim.Visible = visible;
    }
    pub unsafe fn operator_eq(this: *mut Self, q: *mut EventClass) -> i32 {
        return ((({
            let sa = core::slice::from_raw_parts(
                (this as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<EventClass>(),
            );
            let sb = core::slice::from_raw_parts(
                ((q) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<EventClass>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32);
    }
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).Type = EventClass_EventType_EMPTY;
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
pub static mut EventLength_46: std::cell::LazyCell<[u8; 27]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8,
            (::std::mem::size_of::<anon_52>() as u8),
            (::std::mem::size_of::<anon_53>() as u8),
            (::std::mem::size_of::<anon_50>() as u8),
            (::std::mem::size_of::<anon_50>() as u8),
            0_u8,
            0_u8,
            (::std::mem::size_of::<anon_58>() as u8),
            0_u8,
            (::std::mem::size_of::<anon_52>() as u8),
            (::std::mem::size_of::<anon_57>() as u8),
            (::std::mem::size_of::<RTTIType>() as u8),
            (::std::mem::size_of::<RTTIType>() as u8),
            (::std::mem::size_of::<anon_50>() as u8),
            (::std::mem::size_of::<anon_59>() as u8),
            0_u8,
            (::std::mem::size_of::<anon_51>() as u8),
            (::std::mem::size_of::<anon_50>() as u8),
            (::std::mem::size_of::<anon_50>() as u8),
            (::std::mem::size_of::<anon_49>() as u8),
            0_u8,
            0_u8,
            (::std::mem::size_of::<u8>() as u8),
            (::std::mem::size_of::<anon_60>() as u8),
            (::std::mem::size_of::<anon_55>() as u8),
            (::std::mem::size_of::<anon_61>() as u8),
            (::std::mem::size_of::<anon_62>() as u8),
        ]
    });
pub static mut EventNames_47: std::cell::LazyCell<[*mut libc::c_char; 27]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"EMPTY".as_ptr()).cast_mut(),
            (c"ALLY".as_ptr()).cast_mut(),
            (c"MEGAMISSION".as_ptr()).cast_mut(),
            (c"IDLE".as_ptr()).cast_mut(),
            (c"SCATTER".as_ptr()).cast_mut(),
            (c"DESTRUCT".as_ptr()).cast_mut(),
            (c"DEPLOY".as_ptr()).cast_mut(),
            (c"PLACE".as_ptr()).cast_mut(),
            (c"OPTIONS".as_ptr()).cast_mut(),
            (c"GAMESPEED".as_ptr()).cast_mut(),
            (c"PRODUCE".as_ptr()).cast_mut(),
            (c"SUSPEND".as_ptr()).cast_mut(),
            (c"ABANDON".as_ptr()).cast_mut(),
            (c"PRIMARY".as_ptr()).cast_mut(),
            (c"SPECIAL_PLACE".as_ptr()).cast_mut(),
            (c"EXIT".as_ptr()).cast_mut(),
            (c"ANIMATION".as_ptr()).cast_mut(),
            (c"REPAIR".as_ptr()).cast_mut(),
            (c"SELL".as_ptr()).cast_mut(),
            (c"SPECIAL".as_ptr()).cast_mut(),
            (c"FRAMESYNC".as_ptr()).cast_mut(),
            (c"MESSAGE".as_ptr()).cast_mut(),
            (c"RESPONSE_TIME".as_ptr()).cast_mut(),
            (c"FRAMEINFO".as_ptr()).cast_mut(),
            (c"ARCHIVE".as_ptr()).cast_mut(),
            (c"TIMING".as_ptr()).cast_mut(),
            (c"PROCESS_TIME".as_ptr()).cast_mut(),
        ]
    });
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {
    pub unsafe fn Execute(this: *mut Self) {
        let mut techno: *mut TechnoClass = std::ptr::null_mut();
        let mut anim: *mut AnimClass = std::ptr::null_mut();
        let mut house: *mut HouseClass = std::ptr::null_mut();
        let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
        let mut i: i32 = 0_i32;
        if (((*this).Type as i32) < (0))
            || (((*this).Type as i32) > (EventClass_EventType_PROCESS_TIME as i32))
        {
            let mut tempbuf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_63(
                    tempbuf.as_mut_ptr(),
                    c"Packet type %d received\n".as_ptr(),
                    Box::new([((*this).Type as i32).into()]),
                )
            });
            (unsafe { CCDebugString_64(tempbuf.as_mut_ptr()) });
            (unsafe {
                sprintf_63(
                    tempbuf.as_mut_ptr(),
                    c"\tID = %d\n".as_ptr(),
                    Box::new([((*this).ID as i32).into()]),
                )
            });
            (unsafe { CCDebugString_64(tempbuf.as_mut_ptr()) });
            (unsafe {
                sprintf_63(
                    tempbuf.as_mut_ptr(),
                    c"\tFrame = %d\n".as_ptr(),
                    Box::new([((*this).Frame as i32).into()]),
                )
            });
            (unsafe { CCDebugString_64(tempbuf.as_mut_ptr()) });
            (unsafe {
                sprintf_63(
                    tempbuf.as_mut_ptr(),
                    c"\tMPlayer ID = %d\n".as_ptr(),
                    Box::new([((*this).MPlayerID as i32).into()]),
                )
            });
            (unsafe { CCDebugString_64(tempbuf.as_mut_ptr()) });
        }
        'switch: {
            match { ((*this).Type as i32) } {
                __v if __v == (EventClass_EventType_ARCHIVE as i32) => {
                    techno = (unsafe { As_Techno_41((*this).Data.NavCom.Whom, true) });
                    if (!(techno).is_null()) && ((*techno).IsActive != 0) {
                        (*techno).ArchiveTarget = (*this).Data.NavCom.Where;
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_ALLY as i32) => {
                    house = (unsafe {
                        HouseHeap::Raw_Ptr_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                            (*this).Data.General.Value,
                        )
                    });
                    if (unsafe {
                        HouseClass::Is_Ally_2(
                            &raw const (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })
                            .cast_const()),
                            (house).cast_const(),
                        )
                    }) {
                        (unsafe {
                            let _house: HousesType = (((*this).Data.General.Value) as HousesType);
                            HouseClass::Make_Enemy(
                                &raw mut (*(unsafe {
                                    HouseHeap::Raw_Ptr_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Houses_16,
                                        )),
                                        ((*this).ID as i32),
                                    )
                                })),
                                _house,
                            )
                        });
                    } else {
                        (unsafe {
                            let _house: HousesType = (((*this).Data.General.Value) as HousesType);
                            HouseClass::Make_Ally(
                                &raw mut (*(unsafe {
                                    HouseHeap::Raw_Ptr_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Houses_16,
                                        )),
                                        ((*this).ID as i32),
                                    )
                                })),
                                _house,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_DESTRUCT as i32) => {
                    (unsafe {
                        CCDebugString_64(
                            (c"C&C95 - Resignation packet received\n".as_ptr()).cast_mut(),
                        )
                    });
                    (unsafe {
                        HouseClass::Flag_To_Die(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                        )
                    });
                    (*(unsafe {
                        HouseHeap::Raw_Ptr_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                            ((*this).ID as i32),
                        )
                    }))
                    .Resigned = (true as u32);
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_SPECIAL as i32) => {
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)) =
                            (*this).Data.Options.Data;
                        let mut house: *mut HouseClass = (unsafe {
                            HouseHeap::Raw_Ptr_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_16,
                                )),
                                ((*this).ID as i32),
                            )
                        });
                        (unsafe {
                            sprintf_63(
                                txt.as_mut_ptr(),
                                (unsafe { Text_String_65(686) }),
                                Box::new([((*house).Name.as_mut_ptr()).into()]),
                            )
                        });
                        (unsafe {
                            MessageList::Add_Message(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_25,
                                )),
                                txt.as_mut_ptr(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_26))
                                    [((*house).RemapColor) as usize],
                                (((TextPrintType_TPF_6PT_GRAD as i32)
                                    | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                                    | (TextPrintType_TPF_FULLSHADOW as i32)),
                                1200,
                                0,
                                0,
                            )
                        });
                        (unsafe {
                            MapClass::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                                false,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_REPAIR as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Repair packet received\n".as_ptr()).cast_mut())
                    });
                    techno = (unsafe { As_Techno_41((*this).Data.Target.Whom, true) });
                    if (!(techno).is_null()) && ((*techno).IsActive != 0) {
                        (unsafe { TechnoClass::Repair(&raw mut (*techno), -1_i32) });
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_SELL as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Sell packet received\n".as_ptr()).cast_mut())
                    });
                    techno = (unsafe { As_Techno_41((*this).Data.Target.Whom, true) });
                    if ((!(techno).is_null()) && ((*techno).IsActive != 0))
                        && (((*techno).House)
                            == (unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            }))
                    {
                        (unsafe { TechnoClass::Sell_Back(&raw mut (*techno), -1_i32) });
                    } else {
                        if (unsafe { Is_Target_Cell_2((*this).Data.Target.Whom) }) {
                            (unsafe {
                                let _cell: i16 = (unsafe { As_Cell_44((*this).Data.Target.Whom) });
                                HouseClass::Sell_Wall(
                                    &raw mut (*(unsafe {
                                        HouseHeap::Raw_Ptr_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Houses_16,
                                            )),
                                            ((*this).ID as i32),
                                        )
                                    })),
                                    _cell,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_ANIMATION as i32) => {
                    anim = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(__p, (*this).Data.Anim.What, (*this).Data.Anim.Where);
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Set_Owner(&raw mut (*anim), (*this).Data.Anim.Owner)
                        });
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6))
                            .IsVisibleTarget
                            != 0)
                        {
                            (unsafe {
                                AnimClass::Set_Visible_Flags(&raw mut (*anim), (-1_i32 as u32))
                            });
                        } else {
                            (unsafe {
                                AnimClass::Set_Visible_Flags(
                                    &raw mut (*anim),
                                    ((*this).Data.Anim.Visible as u32),
                                )
                            });
                        }
                        if (((*this).Data.Anim.What as i32) == (AnimType_ANIM_BEACON as i32)) {
                            let mut ft: FILETIME = <FILETIME>::default();
                            (unsafe { GetSystemTimeAsFileTime_66((&mut ft as *mut FILETIME)) });
                            let mut kill_time: u64 = ((ft.dwLowDateTime as u64)
                                .wrapping_add(((ft.dwHighDateTime as u64) << (32_u64))))
                            .wrapping_add((300000000_u64 as u64));
                            (unsafe { AnimClass::Kill_At(&raw mut (*anim), kill_time) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_PLACE as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Place packet received\n".as_ptr()).cast_mut())
                    });
                    (unsafe {
                        let _type_: RTTIType = (*this).Data.Place.Type;
                        let _cell: i16 = (*this).Data.Place.Cell;
                        HouseClass::Place_Object(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                            _type_,
                            _cell,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_PRODUCE as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Produce packet received\n".as_ptr()).cast_mut())
                    });
                    (unsafe {
                        let _type_: RTTIType = (*this).Data.Specific.Type;
                        let _id: i32 = (*this).Data.Specific.ID;
                        HouseClass::Begin_Production(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                            _type_,
                            _id,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_SUSPEND as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Suspend packet received\n".as_ptr()).cast_mut())
                    });
                    (unsafe {
                        let _type_: RTTIType = (*this).Data.Specific.Type;
                        HouseClass::Suspend_Production(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                            _type_,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_ABANDON as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Abandon packet received\n".as_ptr()).cast_mut())
                    });
                    (unsafe {
                        let _type_: RTTIType = (*this).Data.Specific.Type;
                        HouseClass::Abandon_Production(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                            _type_,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_PRIMARY as i32) => {
                    {
                        (unsafe {
                            CCDebugString_64(
                                (c"C&C95 - Primary building packet received\n".as_ptr()).cast_mut(),
                            )
                        });
                        let mut building: *mut BuildingClass =
                            (unsafe { As_Building_42((*this).Data.Target.Whom, true) });
                        if (!(building).is_null()) && ((*building).IsActive != 0) {
                            (unsafe { BuildingClass::Toggle_Primary(&raw mut (*building)) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_MEGAMISSION as i32) => {
                    techno = (unsafe { As_Techno_41((*this).Data.MegaMission.Whom, true) });
                    if (!(techno).is_null()) && ((*techno).IsActive != 0) {
                        let mut object: *mut ObjectClass = std::ptr::null_mut();
                        if (unsafe { Target_Legal_45((*this).Data.MegaMission.Target) }) {
                            object =
                                (unsafe { As_Object_43((*this).Data.MegaMission.Target, true) });
                        } else {
                            object = (unsafe {
                                As_Object_43((*this).Data.MegaMission.Destination, true)
                            });
                        }
                        if !((*techno).IsTethered != 0) {
                            (unsafe {
                                TechnoClass::Transmit_Message(
                                    &raw mut (*techno),
                                    (RadioMessageType_RADIO_OVER_OUT as i32),
                                    std::ptr::null_mut(),
                                )
                            });
                        }
                        'switch: {
                            match {
                                ((unsafe {
                                    TechnoClass::What_Am_I(&raw const (*(techno).cast_const()))
                                }) as i32)
                            } {
                                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                                {
                                    if !((*(techno as *mut FootClass)).Team).is_null() {
                                        (unsafe {
                                            let _foot: *mut ::libc::c_void =
                                                ((techno as *mut FootClass) as *mut ::libc::c_void);
                                            TeamClass::Remove(
                                                &raw mut (*(*(techno as *mut FootClass)).Team),
                                                _foot,
                                            )
                                        });
                                    }
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        if !(object).is_null() {
                            let mut house: *mut HouseClass = (unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            });
                            let mut is_allied: bool = (!((house).is_null()))
                                && (unsafe {
                                    HouseClass::Is_Ally_3(
                                        &raw const (*(house).cast_const()),
                                        (techno).cast_const(),
                                    )
                                });
                            if (is_allied)
                                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6))
                                    .IsVisibleTarget
                                    != 0)
                            {
                                (unsafe {
                                    ObjectClass::Clicked_As_Target(
                                        &raw mut (*object),
                                        (((*this).ID) as HousesType),
                                    )
                                });
                            }
                        }
                        (unsafe {
                            TechnoClass::Assign_Mission(
                                &raw mut (*techno),
                                (*this).Data.MegaMission.Mission,
                            )
                        });
                        if (((*this).Data.MegaMission.Mission as i32)
                            == (MissionType_MISSION_GUARD_AREA as i32))
                            && (((((unsafe {
                                TechnoClass::What_Am_I(&raw const (*(techno).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_INFANTRY as i32))
                                || (((unsafe {
                                    TechnoClass::What_Am_I(&raw const (*(techno).cast_const()))
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32)))
                                || (((unsafe {
                                    TechnoClass::What_Am_I(&raw const (*(techno).cast_const()))
                                }) as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32)))
                        {
                            (*techno).ArchiveTarget = (*this).Data.MegaMission.Target;
                            (unsafe { TechnoClass::Assign_Target(&raw mut (*techno), (0_u16)) });
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    &raw mut (*techno),
                                    (*this).Data.MegaMission.Target,
                                )
                            });
                        } else if (((((*this).Data.MegaMission.Mission as i32)
                            == (MissionType_MISSION_ENTER as i32))
                            && (!((object).is_null())))
                            && (((unsafe {
                                ObjectClass::What_Am_I(&raw const (*(object).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32)))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(object as *mut BuildingClass)),
                                    StructType_STRUCT_REFINERY,
                                )
                            })
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message(
                                    &raw mut (*techno),
                                    (RadioMessageType_RADIO_HELLO as i32),
                                    ((object as *mut BuildingClass) as *mut ::libc::c_void),
                                )
                            });
                            (unsafe {
                                TechnoClass::Assign_Destination(&raw mut (*techno), (0_u16))
                            });
                        } else {
                            (unsafe {
                                TechnoClass::Assign_Target(
                                    &raw mut (*techno),
                                    (*this).Data.MegaMission.Target,
                                )
                            });
                            (unsafe {
                                TechnoClass::Assign_Destination(
                                    &raw mut (*techno),
                                    (*this).Data.MegaMission.Destination,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_IDLE as i32) => {
                    techno = (unsafe { As_Techno_41((*this).Data.Target.Whom, true) });
                    if (((!(techno).is_null()) && ((*techno).IsActive != 0))
                        && (!((*techno).IsInLimbo != 0)))
                        && (!((*techno).IsTethered != 0))
                    {
                        (unsafe { TechnoClass::Assign_Destination(&raw mut (*techno), (0_u16)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*techno), (0_u16)) });
                        (unsafe { TechnoClass::Enter_Idle_Mode(&raw mut (*techno), false) });
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_SCATTER as i32) => {
                    techno = (unsafe { As_Techno_41((*this).Data.Target.Whom, true) });
                    if (((!(techno).is_null()) && ((*techno).IsActive != 0))
                        && (!((*techno).IsInLimbo != 0)))
                        && (!((*techno).IsTethered != 0))
                    {
                        (unsafe { TechnoClass::Scatter(&raw mut (*techno), 0_u32, true) });
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_SPECIAL_PLACE as i32) => {
                    (unsafe {
                        CCDebugString_64(
                            (c"C&C95 - Special blast packet received\n".as_ptr()).cast_mut(),
                        )
                    });
                    (unsafe {
                        let _id: SpecialWeaponType =
                            (((*this).Data.Special.ID) as SpecialWeaponType);
                        let _cell: i16 = (*this).Data.Special.Cell;
                        HouseClass::Place_Special_Blast(
                            &raw mut (*(unsafe {
                                HouseHeap::Raw_Ptr_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    ((*this).ID as i32),
                                )
                            })),
                            _id,
                            _cell,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_EXIT as i32) => {
                    (unsafe {
                        CCDebugString_64(
                            (c"C&C95 - Exit game packet received\n".as_ptr()).cast_mut(),
                        )
                    });
                    (unsafe {
                        ThemeControl::Queue_Song(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_28)),
                            ThemeType_THEME_NONE,
                        )
                    });
                    (unsafe { Stop_Speaking_67() });
                    (unsafe { Speak_68(VoxType_VOX_CONTROL_EXIT, std::ptr::null_mut(), 0_u32) });
                    'loop_: while (unsafe { Is_Speaking_69() }) {
                        (unsafe { Call_Back_70() });
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_5)) = false;
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_OPTIONS as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_7)) =
                        SpecialDialogType_SDLG_OPTIONS;
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_GAMESPEED as i32) => {
                    (unsafe {
                        CCDebugString_64(
                            (c"C&C95 - Game speed packet received\n".as_ptr()).cast_mut(),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_30)).GameSpeed =
                        ((*this).Data.General.Value as u32);
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_RESPONSE_TIME as i32) => {
                    let mut flip: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                    (unsafe {
                        sprintf_63(
                            flip.as_mut_ptr(),
                            c"C&C95 - Changing MaxAhead to %d frames\n".as_ptr(),
                            Box::new([((*this).Data.FrameInfo.Delay as i32).into()]),
                        )
                    });
                    (unsafe { CCDebugString_64(flip.as_mut_ptr()) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) =
                        ((*this).Data.FrameInfo.Delay as u32);
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_TIMING as i32) => {
                    (unsafe {
                        CCDebugString_64((c"C&C95 - Timing packet received\n".as_ptr()).cast_mut())
                    });
                    if (((*this).Data.Timing.MaxAhead as u32)
                        > (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_32)) =
                            ((*this).Frame as i32);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_33)) =
                            (((*this).Frame as i32) + ((*this).Data.Timing.MaxAhead as i32));
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_34)) =
                        ((*this).Data.Timing.DesiredFrameRate as i32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) =
                        ((*this).Data.Timing.MaxAhead as u32);
                    (unsafe {
                        sprintf_63(
                            flip.as_mut_ptr(),
                            c"C&C95 -  Timing packet: DesiredFrameRate = %d\n".as_ptr(),
                            Box::new([((*this).Data.Timing.DesiredFrameRate as i32).into()]),
                        )
                    });
                    (unsafe { CCDebugString_64(flip.as_mut_ptr()) });
                    (unsafe {
                        sprintf_63(
                            flip.as_mut_ptr(),
                            c"C&C95 -  Timing packet: MaxAhead = %d\n".as_ptr(),
                            Box::new([((*this).Data.Timing.MaxAhead as i32).into()]),
                        )
                    });
                    (unsafe { CCDebugString_64(flip.as_mut_ptr()) });
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromWChat
                        != 0)
                    {
                        {
                            let __tmp_0 = (((unsafe {
                                DDEServerClass::Time_Since_Heartbeat(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DDEServer_29,
                                    )),
                                )
                            }) / ((70) * (60))) as u32);
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31))
                                    .wrapping_add(__tmp_0)
                        };
                    }
                    break 'switch;
                }
                __v if __v == (EventClass_EventType_PROCESS_TIME as i32) => {
                    i = 0;
                    'loop_: while ((i)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_35)))
                    {
                        'for_body: {
                            if (((*this).MPlayerID as i32)
                                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_36))
                                    [(i) as usize] as i32))
                            {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TheirProcessTime_37,
                                ))[(i) as usize] = ((*this).Data.ProcessTime.AverageTicks as i32);
                                let mut flip: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                                (unsafe {
                                    sprintf_63(
                                        flip.as_mut_ptr(),
                                        c"C&C95 - Received PROCESS_TIME packet of %04x ticks\n"
                                            .as_ptr(),
                                        Box::new([
                                            ((*this).Data.ProcessTime.AverageTicks as i32).into()
                                        ]),
                                    )
                                });
                                (unsafe { CCDebugString_64(flip.as_mut_ptr()) });
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
impl WeaklyEqualityComparableWithUnsafe for EventClass {
    unsafe fn equal(this: *const Self, q: *const Self) -> bool {
        ((EventClass::operator_eq(this.cast_mut(), q.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const EventLength_46);
    std::cell::LazyCell::force(&*&raw const EventNames_47);
}
