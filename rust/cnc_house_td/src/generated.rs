use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `HOUSE.CPP` names the map, the house/team/object collections, the type
// tables, the multiplayer score globals and the BuildChoice heap;
// `function.h`/`EXTERNS.H` supply them in the shipped tree. They are defined
// here so the shipped bodies keep their spelling; `lib.rs` drives them
// through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/house_td/housestub.cpp`.
// ---------------------------------------------------------------------------

pub static mut Frame_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_18: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Houses_19: std::cell::LazyCell<DynamicVectorClass_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_20: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut BuildLevel_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_23: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_26: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Triggers_27: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_28: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_29: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_30: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_31: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_32: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Debug_Cheat_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Flag_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut IsV107_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerWins_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerLoses_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut EndCountDown_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut AreThingiesEnabled_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerTColors_40: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerID_41: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_42: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerNames_43: std::cell::LazyCell<[[c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MPlayerName_44: std::cell::LazyCell<[c_char; 12]> =
    std::cell::LazyCell::new(|| [0; 12]);
pub static mut MPlayerMax_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCount_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerUnitCount_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerObiWan_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerNumScores_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerWinner_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCurGame_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Factories_52: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTriggers_53: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Logic_54: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MPlayerScore_55: std::cell::LazyCell<[MPlayerScoreType; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_56: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_57: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ipx_58: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HiddenPage_59: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RemapRed_60: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapLtBlue_61: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapGreen_62: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapGold_63: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapBlue_64: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapOrange_65: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut Base_66: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Messages_67: std::cell::LazyCell<MessagesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_70: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_71: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_72: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_73: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_74: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TeamTypes_75: std::cell::LazyCell<DynamicVectorClass_TeamTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_76: std::cell::LazyCell<[OverlayTypeClass; 30]> =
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
pub unsafe fn operator_post_inc_2(mut value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_3(mut value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_4(mut value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_5(mut value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(mut value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(mut value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_10(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_11(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(mut value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_13(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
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
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
pub type anon_15 = u32;
pub const anon_15_ANIMATION_STAGES: anon_15 = 102;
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
    pub unsafe fn As_Techno(this: *const Self) -> *mut TechnoClass {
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
pub struct DynamicVectorClass_HouseClass_ptr_ {
    Items: [*mut HouseClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_HouseClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut HouseClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut HouseClass)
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut *mut HouseClass {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut c_void =
            cnc_malloc(::std::mem::size_of::<HouseClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut HouseClass);
        (*this).ActiveCount.postfix_inc();
        return (mem as *mut *mut HouseClass);
    }
    pub unsafe fn Free(this: *mut Self, mut object: *mut HouseClass) {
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
impl Default for DynamicVectorClass_HouseClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_HouseClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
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
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut TeamClass {
        return &mut ((*this).Items[(index) as usize]);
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    Items: [*mut TriggerClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut TriggerClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_13(this: *mut Self, mut index: i32) -> *mut *mut TriggerClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_TriggerClass_ptr_ {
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_FactoryClass_ {
    Items: [FactoryClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_FactoryClass_ {
    pub unsafe fn Raw_Ptr_8(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        return (&mut (*this).Items[(index) as usize] as *mut FactoryClass);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const FactoryClass)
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
            DynamicVectorClass_ObjectClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TeamTypeClass_ptr_ {
    Items: [*mut TeamTypeClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_TeamTypeClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut TeamTypeClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_TeamTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_TeamTypeClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    Storage: [u8; 4096],
    ActiveCount: i32,
}
impl TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    pub unsafe fn Alloc(this: *mut Self) -> *mut HouseClass_BuildChoiceClass {
        if (((*this).ActiveCount) >= (64)) {
            return std::ptr::null_mut();
        }
        let mut slot: *mut HouseClass_BuildChoiceClass = (((*this).Storage.as_mut_ptr().offset(
            (((*this).ActiveCount as usize)
                .wrapping_mul((::std::mem::size_of::<HouseClass_BuildChoiceClass>() as usize)))
                as isize,
        ))
            as *mut HouseClass_BuildChoiceClass);
        (*this).ActiveCount.postfix_inc();
        return (slot);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Set_Heap(this: *mut Self, mut size: i32) {}
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_8(this: *mut Self, mut index: i32) -> *mut HouseClass_BuildChoiceClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize)
                .wrapping_mul((::std::mem::size_of::<HouseClass_BuildChoiceClass>() as usize)))
                as isize,
        )) as *mut HouseClass_BuildChoiceClass);
    }
}
impl Default for TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_BuildChoiceClass_ =
                    std::mem::zeroed();

                __v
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
pub struct anon_17 {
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
pub union anon_16 {
    pub Occupy: anon_17,
    pub Composite: u8,
}
impl Default for anon_16 {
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
    pub Flag: anon_16,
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
pub unsafe fn Coord_X_77(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_78(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_79(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_80(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_81(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_82(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_83(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_79(cell) });
        let _y: i32 = (unsafe { Cell_Y_80(cell) });
        XY_Coord_82(_x, _y)
    });
}
pub unsafe fn Coord_Cell_84(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_85(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_77(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_78(coord) }) + (y));
        XY_Coord_82(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_86(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_87(mut low: UnitType, mut high: UnitType) -> UnitType {
    return (low);
}
pub unsafe fn Random_Pick_88(mut low: ZoneType, mut high: ZoneType) -> ZoneType {
    return (low);
}
pub unsafe fn Random_Pick_89(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Random_Pick_90(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_71))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_72))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_73))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_74))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_70))
            [(house as i32) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_76))
            [(type_ as i32) as usize]);
    }
}
pub type HouseClass_SpeakDelayEnum = u32;
pub const HouseClass_SpeakDelayEnum_SPEAK_DELAY: HouseClass_SpeakDelayEnum = 1800;
pub const HouseClass_SpeakDelayEnum_TEAM_DELAY: HouseClass_SpeakDelayEnum = 90;
pub const HouseClass_SpeakDelayEnum_DAMAGE_DELAY: HouseClass_SpeakDelayEnum = 900;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_92 {
    pub AirDefense: i32,
    pub ArmorDefense: i32,
    pub InfantryDefense: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass_BuildChoiceClass {
    pub Urgency: UrgencyType,
    pub Structure: StructType,
}
impl HouseClass_BuildChoiceClass {
    pub unsafe fn operator_new(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
    pub unsafe fn construct(this: *mut Self, mut u: UrgencyType, mut s: StructType) {
        (&raw mut (*this).Urgency).write(u);
        (&raw mut (*this).Structure).write(s);
    }
    pub unsafe fn Save(this: *const Self, _a0: *mut FileClass) -> i32 {
        return ((true) as i32);
    }
    pub unsafe fn Load(this: *mut Self, _a0: *mut FileClass) -> i32 {
        return ((true) as i32);
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {}
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    pub ActLike: HousesType,
    /// Packed bitfields: IsActive bits 0..1, IsHuman bits 1..2, WasHuman bits 2..3, IsStarted bits 3..4, IsAlerted bits 4..5, IsDiscovered bits 5..6, IsMaxedOut bits 6..7, IsDefeated bits 7..8, IsToDie bits 8..9, IsToWin bits 9..10, IsToLose bits 10..11, IsCivEvacuated bits 11..12, IsRecalcNeeded bits 12..13, IsVisionary bits 13..14, IsAirstrikePending bits 14..15, NukePieces bits 15..18, IsFreeHarvester bits 18..19.
    pub Bits_IsActive: u32,
    pub FreeHarvester: TCountDownTimerClass,
    pub IonCannon: SuperClass,
    pub AirStrike: SuperClass,
    pub NukeStrike: SuperClass,
    pub JustBuilt: StructType,
    pub Blockage: i32,
    pub AlertTime: TCountDownTimerClass,
    pub BorrowedTime: TCountDownTimerClass,
    pub BScan: u32,
    pub ActiveBScan: u32,
    pub NewBScan: u32,
    pub NewActiveBScan: u32,
    pub OldBScan: u32,
    pub UScan: u32,
    pub ActiveUScan: u32,
    pub NewUScan: u32,
    pub NewActiveUScan: u32,
    pub IScan: u32,
    pub ActiveIScan: u32,
    pub NewIScan: u32,
    pub NewActiveIScan: u32,
    pub AScan: u32,
    pub ActiveAScan: u32,
    pub NewAScan: u32,
    pub NewActiveAScan: u32,
    pub CreditsSpent: u32,
    pub HarvestedCredits: u32,
    pub CurUnits: u32,
    pub CurBuildings: u32,
    pub CurInfantry: u32,
    pub CurAircraft: u32,
    pub MaxUnit: u32,
    pub MaxBuilding: u32,
    pub MaxInfantry: u32,
    pub MaxAircraft: u32,
    pub Tiberium: i32,
    pub Credits: i32,
    pub InitialCredits: i32,
    pub Capacity: i32,
    /// Packed bitfields: Resigned bits 0..1, IGaveUp bits 1..2.
    pub Bits_Resigned: u32,
    pub AircraftTotals: *mut UnitTrackerClass,
    pub InfantryTotals: *mut UnitTrackerClass,
    pub UnitTotals: *mut UnitTrackerClass,
    pub BuildingTotals: *mut UnitTrackerClass,
    pub DestroyedAircraft: *mut UnitTrackerClass,
    pub DestroyedInfantry: *mut UnitTrackerClass,
    pub DestroyedUnits: *mut UnitTrackerClass,
    pub DestroyedBuildings: *mut UnitTrackerClass,
    pub CapturedBuildings: *mut UnitTrackerClass,
    pub TotalCrates: *mut UnitTrackerClass,
    pub AircraftFactories: i32,
    pub InfantryFactories: i32,
    pub UnitFactories: i32,
    pub BuildingFactories: i32,
    pub SpecialFactories: i32,
    pub Power: i32,
    pub Drain: i32,
    pub Edge: SourceType,
    pub AircraftFactory: i32,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub BuildingFactory: i32,
    pub SpecialFactory: i32,
    pub Radar: RadarEnum,
    pub FlagLocation: u16,
    pub FlagHome: i16,
    pub RemapTable: *const u8,
    pub RemapColor: PlayerColorType,
    pub Name: [c_char; 12],
    pub UnitsKilled: [u32; 10],
    pub UnitsLost: u32,
    pub BuildingsKilled: [u32; 10],
    pub BuildingsLost: u32,
    pub WhoLastHurtMe: HousesType,
    pub StartLocationOverride: i32,
    pub Regions: [RegionClass; 324],
    pub BlitzTime: TCountDownTimerClass,
    pub NukeDest: i16,
    pub VisibleCredits: CreditClass,
    pub DebugUnlockBuildables: bool,
    pub ScreenShakeTime: TCountDownTimerClass,
    pub Allies: u32,
    DamageTime: TCountDownTimerClass,
    TeamTime: TCountDownTimerClass,
    TriggerTime: TCountDownTimerClass,
    SpeakAttackDelay: TCountDownTimerClass,
    SpeakPowerDelay: TCountDownTimerClass,
    SpeakMoneyDelay: TCountDownTimerClass,
    SpeakMaxedDelay: TCountDownTimerClass,
    pub Center: u32,
    pub Radius: i32,
    pub ZoneInfo: [anon_92; 5],
    pub LATime: i32,
    pub LAType: RTTIType,
    pub LAZone: ZoneType,
    pub LAEnemy: HousesType,
    pub ToCapture: u16,
    pub RadarSpied: i32,
    pub PointTotal: i32,
    pub BQuantity: [i32; 65],
    pub UQuantity: [i32; 22],
    pub IQuantity: [i32; 20],
    pub AQuantity: [i32; 5],
    Attack: TCountDownTimerClass,
    pub Enemy: HousesType,
    pub AITimer: TCountDownTimerClass,
    pub BuildStructure: StructType,
    pub BuildUnit: UnitType,
    pub BuildInfantry: InfantryType,
    pub BuildAircraft: AircraftType,
    pub State: StateType,
    /// Packed bitfields: IsBaseBuilding bits 0..1, IsTiberiumShort bits 1..2, IsParanoid bits 2..3.
    pub Bits_IsBaseBuilding: u32,
    pub IQ: i32,
    pub Difficulty: DiffType,
    pub SaveLoadPadding: [u8; 256],
}
impl HouseClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsHuman(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHuman(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_WasHuman(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_WasHuman(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsStarted(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStarted(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsAlerted(&self) -> u32 {
        (((self.Bits_IsActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAlerted(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsDiscovered(&self) -> u32 {
        (((self.Bits_IsActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscovered(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsMaxedOut(&self) -> u32 {
        (((self.Bits_IsActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMaxedOut(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDefeated(&self) -> u32 {
        (((self.Bits_IsActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDefeated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsToDie(&self) -> u32 {
        (((self.Bits_IsActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDie(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsToWin(&self) -> u32 {
        (((self.Bits_IsActive >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToWin(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsToLose(&self) -> u32 {
        (((self.Bits_IsActive >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToLose(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsCivEvacuated(&self) -> u32 {
        (((self.Bits_IsActive >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCivEvacuated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsRecalcNeeded(&self) -> u32 {
        (((self.Bits_IsActive >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecalcNeeded(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsVisionary(&self) -> u32 {
        (((self.Bits_IsActive >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisionary(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsAirstrikePending(&self) -> u32 {
        (((self.Bits_IsActive >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAirstrikePending(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_NukePieces(&self) -> u32 {
        (((self.Bits_IsActive >> 15) & 0x7u32) as u32)
    }

    #[inline]
    pub fn set_NukePieces(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x7u32) << 15)) | ((((value & 0x7u32) as u32)) << 15);
    }

    #[inline]
    pub fn get_IsFreeHarvester(&self) -> u32 {
        (((self.Bits_IsActive >> 18) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFreeHarvester(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 18)) | ((((value & 0x1u32) as u32)) << 18);
    }

    #[inline]
    pub fn get_Resigned(&self) -> u32 {
        (((self.Bits_Resigned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Resigned(&mut self, value: u32) {
        self.Bits_Resigned = (self.Bits_Resigned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IGaveUp(&self) -> u32 {
        (((self.Bits_Resigned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IGaveUp(&mut self, value: u32) {
        self.Bits_Resigned = (self.Bits_Resigned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsBaseBuilding(&self) -> u32 {
        (((self.Bits_IsBaseBuilding >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBaseBuilding(&mut self, value: u32) {
        self.Bits_IsBaseBuilding = (self.Bits_IsBaseBuilding & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTiberiumShort(&self) -> u32 {
        (((self.Bits_IsBaseBuilding >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTiberiumShort(&mut self, value: u32) {
        self.Bits_IsBaseBuilding = (self.Bits_IsBaseBuilding & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsParanoid(&self) -> u32 {
        (((self.Bits_IsBaseBuilding >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParanoid(&mut self, value: u32) {
        self.Bits_IsBaseBuilding = (self.Bits_IsBaseBuilding & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

impl HouseClass {
pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).Class).write((unsafe { HouseTypeClass::As_Reference(house) }));
        (&raw mut (*this).FirepowerBias).write(0_f32);
        (&raw mut (*this).GroundspeedBias).write(0_f32);
        (&raw mut (*this).AirspeedBias).write(0_f32);
        (&raw mut (*this).ArmorBias).write(0_f32);
        (&raw mut (*this).ROFBias).write(0_f32);
        (&raw mut (*this).CostBias).write(0_f32);
        (&raw mut (*this).BuildSpeedBias).write(0_f32);
        (&raw mut (*this).RepairDelay).write(0_f32);
        (&raw mut (*this).BuildDelay).write(0_f32);
        (&raw mut (*this).ActLike).write((0 as c_char));
        (*this).set_IsActive(0_u32);
        (*this).set_IsHuman(0_u32);
        (*this).set_WasHuman(0_u32);
        (*this).set_IsStarted(0_u32);
        (*this).set_IsAlerted(0_u32);
        (*this).set_IsDiscovered(0_u32);
        (*this).set_IsMaxedOut(0_u32);
        (*this).set_IsDefeated(0_u32);
        (*this).set_IsToDie(0_u32);
        (*this).set_IsToWin(0_u32);
        (*this).set_IsToLose(0_u32);
        (*this).set_IsCivEvacuated(0_u32);
        (*this).set_IsRecalcNeeded(0_u32);
        (*this).set_IsVisionary(0_u32);
        (*this).set_IsAirstrikePending(0_u32);
        (*this).set_NukePieces(0_u32);
        (*this).set_IsFreeHarvester(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).FreeHarvester, 0);
        SuperClass::construct(
            &raw mut (*this).IonCannon,
            ((10) * ((15) * (60))),
            VoxType_VOX_ION_READY,
            VoxType_VOX_ION_CHARGING,
            VoxType_VOX_ION_CHARGING,
            VoxType_VOX_NO_POWER,
        );
        SuperClass::construct(
            &raw mut (*this).AirStrike,
            ((8) * ((15) * (60))),
            VoxType_VOX_AIRSTRIKE_READY,
            VoxType_VOX_NONE,
            VoxType_VOX_NOT_READY,
            VoxType_VOX_NOT_READY,
        );
        SuperClass::construct(
            &raw mut (*this).NukeStrike,
            ((14) * ((15) * (60))),
            VoxType_VOX_NUKE_AVAILABLE,
            VoxType_VOX_NONE,
            VoxType_VOX_NOT_READY,
            VoxType_VOX_NO_POWER,
        );
        (&raw mut (*this).JustBuilt).write((0 as c_char));
        (&raw mut (*this).Blockage).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).AlertTime, 0);
        TCountDownTimerClass::construct(&raw mut (*this).BorrowedTime, 0);
        (&raw mut (*this).BScan).write(0_u32);
        (&raw mut (*this).ActiveBScan).write(0_u32);
        (&raw mut (*this).NewBScan).write(0_u32);
        (&raw mut (*this).NewActiveBScan).write(0_u32);
        (&raw mut (*this).OldBScan).write(0_u32);
        (&raw mut (*this).UScan).write(0_u32);
        (&raw mut (*this).ActiveUScan).write(0_u32);
        (&raw mut (*this).NewUScan).write(0_u32);
        (&raw mut (*this).NewActiveUScan).write(0_u32);
        (&raw mut (*this).IScan).write(0_u32);
        (&raw mut (*this).ActiveIScan).write(0_u32);
        (&raw mut (*this).NewIScan).write(0_u32);
        (&raw mut (*this).NewActiveIScan).write(0_u32);
        (&raw mut (*this).AScan).write(0_u32);
        (&raw mut (*this).ActiveAScan).write(0_u32);
        (&raw mut (*this).NewAScan).write(0_u32);
        (&raw mut (*this).NewActiveAScan).write(0_u32);
        (&raw mut (*this).CreditsSpent).write(0_u32);
        (&raw mut (*this).HarvestedCredits).write(0_u32);
        (&raw mut (*this).CurUnits).write(0_u32);
        (&raw mut (*this).CurBuildings).write(0_u32);
        (&raw mut (*this).CurInfantry).write(0_u32);
        (&raw mut (*this).CurAircraft).write(0_u32);
        (&raw mut (*this).MaxUnit).write(0_u32);
        (&raw mut (*this).MaxBuilding).write(0_u32);
        (&raw mut (*this).MaxInfantry).write(0_u32);
        (&raw mut (*this).MaxAircraft).write(0_u32);
        (&raw mut (*this).Tiberium).write(0_i32);
        (&raw mut (*this).Credits).write(0_i32);
        (&raw mut (*this).InitialCredits).write(0_i32);
        (&raw mut (*this).Capacity).write(0_i32);
        (*this).set_Resigned(0_u32);
        (*this).set_IGaveUp(0_u32);
        (&raw mut (*this).AircraftTotals).write(std::ptr::null_mut());
        (&raw mut (*this).InfantryTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).BuildingTotals).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedAircraft).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedInfantry).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedUnits).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).CapturedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).TotalCrates).write(std::ptr::null_mut());
        (&raw mut (*this).AircraftFactories).write(0_i32);
        (&raw mut (*this).InfantryFactories).write(0_i32);
        (&raw mut (*this).UnitFactories).write(0_i32);
        (&raw mut (*this).BuildingFactories).write(0_i32);
        (&raw mut (*this).SpecialFactories).write(0_i32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).Edge).write((0 as c_char));
        (&raw mut (*this).AircraftFactory).write(0_i32);
        (&raw mut (*this).InfantryFactory).write(0_i32);
        (&raw mut (*this).UnitFactory).write(0_i32);
        (&raw mut (*this).BuildingFactory).write(0_i32);
        (&raw mut (*this).SpecialFactory).write(0_i32);
        (&raw mut (*this).Radar).write(0_u8);
        (&raw mut (*this).FlagLocation).write(0_u16);
        (&raw mut (*this).FlagHome).write(0_i16);
        (&raw mut (*this).RemapTable).write(std::ptr::null());
        (&raw mut (*this).RemapColor).write((0 as c_char));
        (&raw mut (*this).Name).write([(0 as c_char); 12]);
        (&raw mut (*this).UnitsKilled).write([0_u32; 10]);
        (&raw mut (*this).UnitsLost).write(0_u32);
        (&raw mut (*this).BuildingsKilled).write([0_u32; 10]);
        (&raw mut (*this).BuildingsLost).write(0_u32);
        (&raw mut (*this).WhoLastHurtMe).write((0 as c_char));
        (&raw mut (*this).StartLocationOverride).write(0_i32);
        (&raw mut (*this).Regions).write(std::array::from_fn::<_, 324, _>(|_| {
            let mut __v: RegionClass = std::mem::zeroed();

            __v
        }));
        TCountDownTimerClass::construct(&raw mut (*this).BlitzTime, 0);
        (&raw mut (*this).NukeDest).write(0_i16);

        (&raw mut (*this).DebugUnlockBuildables).write(false);
        TCountDownTimerClass::construct(&raw mut (*this).ScreenShakeTime, 0);
        (&raw mut (*this).Allies).write(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).DamageTime, 0);
        TCountDownTimerClass::construct(&raw mut (*this).TeamTime, 0);
        TCountDownTimerClass::construct(&raw mut (*this).TriggerTime, 0);
        TCountDownTimerClass::construct(&raw mut (*this).SpeakAttackDelay, 0);
        TCountDownTimerClass::construct(&raw mut (*this).SpeakPowerDelay, 0);
        TCountDownTimerClass::construct(&raw mut (*this).SpeakMoneyDelay, 0);
        TCountDownTimerClass::construct(&raw mut (*this).SpeakMaxedDelay, 0);
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).Radius).write(0_i32);
        (&raw mut (*this).ZoneInfo).write([<anon_92>::default(); 5]);
        (&raw mut (*this).LATime).write(0_i32);
        (&raw mut (*this).LAType).write(0_u8);
        (&raw mut (*this).LAZone).write((0 as c_char));
        (&raw mut (*this).LAEnemy).write((0 as c_char));
        (&raw mut (*this).ToCapture).write(0_u16);
        (&raw mut (*this).RadarSpied).write(0_i32);
        (&raw mut (*this).PointTotal).write(0_i32);
        (&raw mut (*this).BQuantity).write([0_i32; 65]);
        (&raw mut (*this).UQuantity).write([0_i32; 22]);
        (&raw mut (*this).IQuantity).write([0_i32; 20]);
        (&raw mut (*this).AQuantity).write([0_i32; 5]);
        TCountDownTimerClass::construct(&raw mut (*this).Attack, 0);
        (&raw mut (*this).Enemy).write((0 as c_char));
        TCountDownTimerClass::construct(&raw mut (*this).AITimer, 0);
        (&raw mut (*this).BuildStructure).write((0 as c_char));
        (&raw mut (*this).BuildUnit).write((0 as c_char));
        (&raw mut (*this).BuildInfantry).write((0 as c_char));
        (&raw mut (*this).BuildAircraft).write((0 as c_char));
        (&raw mut (*this).State).write(0_u8);
        (*this).set_IsBaseBuilding(0_u32);
        (*this).set_IsTiberiumShort(0_u32);
        (*this).set_IsParanoid(0_u32);
        (&raw mut (*this).IQ).write(0_i32);
        (&raw mut (*this).Difficulty).write(0_u8);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 256]);
        {
            let mut i: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((i as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (*this).UnitsKilled[(i) as usize] = 0_u32;
                    (*this).BuildingsKilled[(i) as usize] = 0_u32;
                }
                (unsafe {
                    let _value: *mut HousesType = &mut i;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
        (*this).WhoLastHurtMe = house;
        (*this).set_IsVisionary( (false as u32));
        (*this).set_IsFreeHarvester( (false as u32));
        (*this).Blockage = 0;
        (*this).UnitsLost = 0_u32;
        (*this).BuildingsLost = 0_u32;
        (*this).NewActiveBScan = 0_u32;
        (*this).ActiveBScan = 0_u32;
        (*this).NewActiveUScan = 0_u32;
        (*this).ActiveUScan = 0_u32;
        (*this).NewActiveIScan = 0_u32;
        (*this).ActiveIScan = 0_u32;
        (*this).NewActiveAScan = 0_u32;
        (*this).ActiveAScan = 0_u32;
        (unsafe { cnc_strcpy((*this).Name.as_mut_ptr(), c"Computer".as_ptr()) });
        (*this).JustBuilt = StructType_STRUCT_NONE;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).AlertTime = _arg0;
        });
        (*this).set_IsAlerted( (false as u32));
        (*this).set_IsAirstrikePending( (false as u32));
        (*this).AircraftFactory = -1_i32;
        (*this).AircraftFactories = 0;
        (*this).ActLike = (*(*this).Class).House;
        (*this).Allies = 0_u32;
        (*this).AScan = 0_u32;
        (*this).NukeDest = 0_i16;
        (unsafe { TCountDownTimerClass::Clear(&raw mut (*this).BlitzTime) });
        (unsafe { TCountDownTimerClass::Clear(&raw mut (*this).ScreenShakeTime) });
        (*this).BScan = 0_u32;
        (*this).BuildingFactories = 0;
        (*this).BuildingFactory = -1_i32;
        (*this).Capacity = 0;
        (*this).Credits = 0;
        (*this).CreditsSpent = 0_u32;
        (*this).CurBuildings = 0_u32;
        (*this).CurUnits = 0_u32;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(
                &raw mut _arg0,
                (HouseClass_SpeakDelayEnum_DAMAGE_DELAY as i32),
            );
            (*this).DamageTime = _arg0;
        });
        (*this).Drain = 0;
        (*this).Edge = SourceType_SOURCE_NORTH;
        (*this).FlagHome = 0_i16;
        (*this).FlagLocation = (0_u16);
        (*this).HarvestedCredits = 0_u32;
        (unsafe {
            DynamicVectorClass_TriggerClass_ptr_::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_53))
                    [(house) as usize],
            )
        });
        (*this).set_IGaveUp( (false as u32));
        (*this).InfantryFactories = 0;
        (*this).InfantryFactory = -1_i32;
        (*this).InitialCredits = 0;
        (*this).InitialCredits = 0;
        (*this).IScan = 0_u32;
        (*this).set_IsRecalcNeeded( (true as u32));
        (*this).set_IsCivEvacuated( (false as u32));
        (*this).set_IsDefeated( (false as u32));
        (*this).set_IsDiscovered( (false as u32));
        (*this).set_IsHuman( (false as u32));
        (*this).set_WasHuman( (false as u32));
        (*this).set_IsMaxedOut( (false as u32));
        (*this).set_IsStarted( (false as u32));
        (*this).set_IsToDie( (false as u32));
        (*this).set_IsToLose( (false as u32));
        (*this).set_IsToWin( (false as u32));
        (unsafe { HouseClass::Make_Ally_22(this, house) });
        (*this).MaxBuilding = 0_u32;
        (*this).MaxUnit = 0_u32;
        (*this).NewAScan = 0_u32;
        (*this).NewBScan = 0_u32;
        (*this).NewIScan = 0_u32;
        (*this).NewUScan = 0_u32;
        (*this).set_NukePieces( 7_u32);
        (*this).Power = 0;
        (*this).Radar = RadarEnum_RADAR_NONE;
        (*this).RemapTable = (*(*this).Class).RemapTable;
        (*this).RemapColor = (*(*this).Class).RemapColor;
        (*this).set_Resigned( (false as u32));
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 1);
            (*this).SpeakAttackDelay = _arg0;
        });
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 1);
            (*this).SpeakMaxedDelay = _arg0;
        });
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 1);
            (*this).SpeakMoneyDelay = _arg0;
        });
        (unsafe {
            TCountDownTimerClass::Set(
                &raw mut (*this).SpeakMoneyDelay,
                (unsafe {
                    GameOptionsClass::Normalize_Delay(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_56)),
                        (HouseClass_SpeakDelayEnum_SPEAK_DELAY as i32),
                    )
                }),
            )
        });
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 1);
            (*this).SpeakPowerDelay = _arg0;
        });
        (*this).SpecialFactories = 0;
        (*this).SpecialFactory = -1_i32;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(
                &raw mut _arg0,
                (HouseClass_SpeakDelayEnum_TEAM_DELAY as i32),
            );
            (*this).TeamTime = _arg0;
        });
        (*this).Tiberium = 0;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).TriggerTime = _arg0;
        });
        (*this).UnitFactories = 0;
        (*this).UnitFactory = -1_i32;
        (*this).UScan = 0_u32;
        {
            let mut __tmp_4 = {
                ((&mut (*this).Regions[(0) as usize] as *mut RegionClass) as *mut c_void)
            };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RegionClass; 324]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        (unsafe { HouseClass::Init_Unit_Trackers(this) });
        (*this).DebugUnlockBuildables = false;
        (*this).StartLocationOverride = -1_i32;
        (*this).set_IsBaseBuilding( (true as u32));
        (*this).Center = 0_u32;
        (*this).Radius = 0;
        {
            let mut zone: ZoneType = ZoneType_ZONE_FIRST;
            'loop_: while ((zone as i32) < (ZoneType_ZONE_COUNT as i32)) {
                'for_body: {
                    (*this).ZoneInfo[(zone) as usize].AirDefense = 0;
                    (*this).ZoneInfo[(zone) as usize].ArmorDefense = 0;
                    (*this).ZoneInfo[(zone) as usize].InfantryDefense = 0;
                }
                (unsafe {
                    let _value: *mut ZoneType = &mut zone;
                    operator_post_inc_7(_value, 0)
                });
            }
        }
        (*this).LATime = 0;
        (*this).LAType = RTTIType_RTTI_NONE;
        (*this).LAZone = ZoneType_ZONE_NONE;
        (*this).LAEnemy = HousesType_HOUSE_NONE;
        (*this).ToCapture = (0_u16);
        (*this).RadarSpied = 0;
        (*this).PointTotal = 0;
        {
            let mut __tmp_5 = { ((*this).BQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 65]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_5
        };
        {
            let mut __tmp_6 = { ((*this).UQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 22]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_6
        };
        {
            let mut __tmp_7 = { ((*this).IQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 20]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_7
        };
        {
            let mut __tmp_8 = { ((*this).AQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_8 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 5]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_8
        };
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).Attack = _arg0;
        });
        (*this).Enemy = HousesType_HOUSE_NONE;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).AITimer = _arg0;
        });
        (*this).BuildStructure = StructType_STRUCT_NONE;
        (*this).BuildUnit = UnitType_UNIT_NONE;
        (*this).BuildInfantry = InfantryType_INFANTRY_NONE;
        (*this).BuildAircraft = AircraftType_AIRCRAFT_NONE;
        (*this).State = StateType_STATE_BUILDUP;
        (*this).set_IsTiberiumShort( (false as u32));
        (*this).IQ = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).MaxIQ;
        (*this).set_IsParanoid( (false as u32));
        (*this).OldBScan = 0_u32;
        (unsafe { HouseClass::Assign_Handicap(this, DiffType_DIFF_NORMAL) });
    }
pub unsafe fn Make_Ally_23(this: *mut Self, mut object: *mut ObjectClass) {
        if !(object).is_null() {
            (unsafe { HouseClass::Make_Ally_22(this, (unsafe { (*object).Owner() })) });
        }
    }
pub unsafe fn Make_Enemy_25(this: *mut Self, mut object: *mut ObjectClass) {
        if !(object).is_null() {
            (unsafe { HouseClass::Make_Enemy_24(this, (unsafe { (*object).Owner() })) });
        }
    }
pub unsafe fn Get_Allies(this: *const Self) -> u32 {
        return (*this).Allies;
    }
pub unsafe fn Tiberium_Fraction(this: *mut Self) -> i32 {
        return (if (!((*this).Tiberium != 0)) {
            0_u32
        } else {
            (unsafe {
                let _base: u32 = ((*this).Capacity as u32);
                let _cardinal: u32 = ((*this).Tiberium as u32);
                Cardinal_To_Fixed_94(_base, _cardinal)
            })
        } as i32);
    }
pub unsafe fn Begin_Production_48(this: *mut Self) {
        (*this).set_IsStarted( (true as u32));
    }
pub unsafe fn Can_Make_Money(this: *const Self) -> bool {
        return (((unsafe { HouseClass::Available_Money(this) }) > (300))
            || ((((*this).BScan as i64) & ((1_i64) << (StructType_STRUCT_REFINERY as i32))) != 0));
    }
pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = (unsafe {
            DynamicVectorClass_HouseClass_ptr_::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                (this as *const c_void),
            )
        });
        if ((num) < (0)) || ((num) >= (12)) {
            (unsafe { Validate_Error_95(c"HOUSE".as_ptr()) });
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn to_HousesType_6(this: *const Self) -> HousesType {
        (unsafe { HouseClass::Validate(this) });
        return ((*(*this).Class).House);
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_HouseClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                    )
                }))
            {
                'for_body: {
                    if (((*(*(*(unsafe {
                        DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                            index,
                        )
                    })))
                    .Class)
                        .House as i32)
                        == (house as i32))
                    {
                        return (*(unsafe {
                            DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_19,
                                )),
                                index,
                            )
                        }));
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn One_Time() {
        (unsafe {
            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Set_Heap(
                &raw mut (*BuildChoice_91_get_mut()),
                (StructType_STRUCT_COUNT as i32),
            )
        });
    }
pub unsafe fn Assign_Handicap(this: *mut Self, mut handicap: DiffType) -> DiffType {
        let mut old: DiffType = (*this).Difficulty;
        (*this).Difficulty = handicap;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            let mut hptr: *const HouseTypeClass =
                (unsafe { HouseTypeClass::As_Reference((*this).ActLike) });
            (*this).FirepowerBias = (((*hptr).FirepowerBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .FirepowerBias));
            (*this).GroundspeedBias = (((*hptr).GroundspeedBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .GroundspeedBias));
            (*this).AirspeedBias = (((*hptr).AirspeedBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .AirspeedBias));
            (*this).ArmorBias = (((*hptr).ArmorBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .ArmorBias));
            (*this).ROFBias = (((*hptr).ROFBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .ROFBias));
            (*this).CostBias = (((*hptr).CostBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .CostBias));
            (*this).RepairDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .RepairDelay;
            (*this).BuildDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .BuildDelay;
            (*this).BuildSpeedBias = (((*hptr).BuildSpeedBias)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                    [(handicap) as usize]
                    .BuildSpeedBias));
        } else {
            (*this).FirepowerBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .FirepowerBias;
            (*this).GroundspeedBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23))
                .Diff[(handicap) as usize]
                .GroundspeedBias;
            (*this).AirspeedBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .AirspeedBias;
            (*this).ArmorBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .ArmorBias;
            (*this).ROFBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .ROFBias;
            (*this).CostBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .CostBias;
            (*this).RepairDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .RepairDelay;
            (*this).BuildDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .BuildDelay;
            (*this).BuildSpeedBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).Diff
                [(handicap) as usize]
                .BuildSpeedBias;
        }
        return (old);
    }
pub unsafe fn Debug_Dump(this: *const Self, mut _a0: *mut MonoClass) {
        (unsafe { HouseClass::Validate(this) });
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            DynamicVectorClass_HouseClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
            )
        }) as *mut c_void);
        if !(ptr).is_null() {
            (*(ptr as *mut HouseClass)).set_IsActive( (true as u32));
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut HouseClass)).set_IsActive( (false as u32));
        }
        (unsafe {
            DynamicVectorClass_HouseClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                (ptr as *mut HouseClass),
            )
        });
    }
pub unsafe fn Can_Build_36(
        this: *const Self,
        mut type_: *const TechnoTypeClass,
        mut house: HousesType,
    ) -> bool {
        (unsafe { HouseClass::Validate(this) });
        if ((!(!(type_).is_null())) || (!((*type_).get_IsBuildable() != 0)))
            || (!((((1_i64) << (house as i32)) & ((*type_).Ownable as i64)) != 0))
        {
            return (false);
        }
        if (!((*this).get_IsHuman() != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
        {
            return (true);
        }
        let mut flags: i32 = ((*this).ActiveBScan as i32);
        if !((*this).get_IsHuman() != 0) {
            flags = 0;
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (32)) {
                    'for_body: {
                        if (((*this).BQuantity[(i) as usize]) > (0)) {
                            flags |= ((1) << (i));
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        let mut pre: i32 = (*type_).Pre;
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_POWER as i32))) as i32;
        }
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_HAND as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_BARRACKS as i32))) as i32;
        }
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_OBELISK as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_ATOWER as i32))) as i32;
        }
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_TEMPLE as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_EYE as i32))) as i32;
        }
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_WEAP as i32))) as i32;
        }
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_SAM as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_HELIPAD as i32))) as i32;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsJurassic() != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_39)) != 0))
        {
            if (*this).DebugUnlockBuildables {
                return true;
            }
            return ((((pre) & (flags)) == (pre))
                && (((*type_).Level as u32)
                    <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21))));
        }
        let mut level: i32 =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21)) as i32);
        if ((((house as i32) == (HousesType_HOUSE_BAD as i32))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32)))
            && (((*(type_ as *const UnitTypeClass)).Type as i32) == (UnitType_UNIT_STANK as i32)))
            && ((level) == (11))
        {
            pre = (((1_i64) << (StructType_STRUCT_MISSION as i32)) as i32);
            level = ((*type_).Scenario as i32);
        }
        if ((((house as i32) == (HousesType_HOUSE_GOOD as i32))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_INFANTRYTYPE as i32)))
            && (((*(type_ as *const InfantryTypeClass)).Type as i32)
                == (InfantryType_INFANTRY_E3 as i32)))
            && ((level) < (7))
        {
            return (false);
        }
        if ((((house as i32) == (HousesType_HOUSE_GOOD as i32))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32)))
            && (((*(type_ as *const UnitTypeClass)).Type as i32) == (UnitType_UNIT_MLRS as i32)))
            && ((level) < (9))
        {
            return (false);
        }
        if (((house as i32) == (HousesType_HOUSE_BAD as i32))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32)))
            && (((*(type_ as *const UnitTypeClass)).Type as i32) == (UnitType_UNIT_APC as i32))
        {
            return (false);
        }
        if ((((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
            == (RTTIType_RTTI_BUILDINGTYPE as i32))
            && ((((*(type_ as *const BuildingTypeClass)).Type as i32)
                == (StructType_STRUCT_TEMPLE as i32))
                || (((*(type_ as *const BuildingTypeClass)).Type as i32)
                    == (StructType_STRUCT_OBELISK as i32))))
            && (((*(*this).Class).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            return (false);
        }
        if ((((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
            == (RTTIType_RTTI_UNITTYPE as i32))
            && (((*(type_ as *const UnitTypeClass)).Type as i32) == (UnitType_UNIT_MLRS as i32)))
            && (((*(*this).Class).House as i32) == (HousesType_HOUSE_BAD as i32))
        {
            return (false);
        }
        if ((((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
            == (RTTIType_RTTI_BUILDINGTYPE as i32))
            && (((*(type_ as *const BuildingTypeClass)).Type as i32)
                == (StructType_STRUCT_EYE as i32)))
            && (((*(*this).Class).House as i32) == (HousesType_HOUSE_BAD as i32))
        {
            return (false);
        }
        if ((((house as i32) == (HousesType_HOUSE_BAD as i32)) && ((level) >= (12)))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32)))
            && (((*(type_ as *const BuildingTypeClass)).Type as i32)
                == (StructType_STRUCT_ADVANCED_POWER as i32))
        {
            level = ((*type_).Scenario as i32);
        }
        if (((house as i32) == (HousesType_HOUSE_BAD as i32))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32)))
            && (((*(type_ as *const BuildingTypeClass)).Type as i32)
                == (StructType_STRUCT_HELIPAD as i32))
        {
            return (false);
        }
        if ((((house as i32) == (HousesType_HOUSE_GOOD as i32)) && ((level) < (8)))
            && (((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32)))
            && (((*(type_ as *const BuildingTypeClass)).Type as i32)
                == (StructType_STRUCT_SANDBAG_WALL as i32))
        {
            return (false);
        }
        if ((house as i32) == (HousesType_HOUSE_GOOD as i32)) && ((level) == (2)) {
            level = 1;
        }
        if (*this).DebugUnlockBuildables {
            level = 98;
            pre = 0;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Cheat_33)) {
            level = 98;
        }
        return ((((pre) & (flags)) == (pre)) && (((*type_).Scenario as i32) <= (level)));
    }
pub unsafe fn Can_Build_32(
        this: *const Self,
        mut s: StructType,
        mut house: HousesType,
    ) -> bool {
        (unsafe { HouseClass::Validate(this) });
        return (unsafe {
            HouseClass::Can_Build_36(this, ((unsafe { BuildingTypeClass::As_Reference(s) }) as *const TechnoTypeClass), house)
        });
    }
pub unsafe fn Can_Build_33(
        this: *const Self,
        mut infantry: InfantryType,
        mut house: HousesType,
    ) -> bool {
        (unsafe { HouseClass::Validate(this) });
        return (unsafe {
            HouseClass::Can_Build_36(this, ((unsafe { InfantryTypeClass::As_Reference(infantry) }) as *const TechnoTypeClass),
                house,
            )
        });
    }
pub unsafe fn Can_Build_34(
        this: *const Self,
        mut unit: UnitType,
        mut house: HousesType,
    ) -> bool {
        (unsafe { HouseClass::Validate(this) });
        return (unsafe {
            HouseClass::Can_Build_36(this, ((unsafe { UnitTypeClass::As_Reference(unit) }) as *const TechnoTypeClass), house)
        });
    }
pub unsafe fn Can_Build_35(
        this: *const Self,
        mut aircraft: AircraftType,
        mut house: HousesType,
    ) -> bool {
        (unsafe { HouseClass::Validate(this) });
        return (unsafe {
            HouseClass::Can_Build_36(this, ((unsafe { AircraftTypeClass::As_Reference(aircraft) }) as *const TechnoTypeClass),
                house,
            )
        });
    }
pub unsafe fn Init() {
        (unsafe {
            DynamicVectorClass_HouseClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
            )
        });
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_53,
                            ))[(index) as usize],
                        )
                    });
                }
                (unsafe {
                    let _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn AI(this: *mut Self) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        (unsafe { Logic_Switch_Player_Context_96(this) });
        (*this).IScan = (*this).NewIScan;
        (*this).BScan = (*this).NewBScan;
        (*this).UScan = (*this).NewUScan;
        (*this).AScan = (*this).NewAScan;
        (*this).ActiveIScan = (*this).NewActiveIScan;
        (*this).ActiveBScan = (*this).NewActiveBScan;
        (*this).ActiveUScan = (*this).NewActiveUScan;
        (*this).ActiveAScan = (*this).NewActiveAScan;
        (*this).NewIScan = 0_u32;
        (*this).NewBScan = 0_u32;
        (*this).NewUScan = 0_u32;
        (*this).NewAScan = 0_u32;
        (*this).NewActiveIScan = 0_u32;
        (*this).NewActiveBScan = 0_u32;
        (*this).NewActiveUScan = 0_u32;
        (*this).NewActiveAScan = 0_u32;
        if ((!((*this).get_IsHuman() != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                != (GameEnum_GAME_NORMAL as i32)))
            && (((*this).get_IsBaseBuilding() != 0)
                || (((*this).IQ)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).IQProduction)))
        {
            (*this).set_IsBaseBuilding( (true as u32));
            (*this).set_IsStarted( (true as u32));
            (*this).set_IsAlerted( (true as u32));
        }
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*this).get_IsToWin() != 0))
            && ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).BorrowedTime) }) != 0))
            && (((*this).Blockage) <= (0))
        {
            (*this).set_IsToWin( (false as u32));
            if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_36)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_37)) = true;
            }
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*this).get_IsToLose() != 0))
            && ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).BorrowedTime) }) != 0)
        {
            (*this).set_IsToLose( (false as u32));
            if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_37)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_36)) = true;
            }
        }
        if ((*this).get_IsToDie() != 0)
            && ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).BorrowedTime) }) != 0)
        {
            (*this).set_IsToDie( (false as u32));
            (unsafe { HouseClass::Blowup_All(this) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                (unsafe { HouseClass::MPlayer_Defeated(this) });
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*this).Power = (if (((*this).Power) > (0)) {
                ((*this).Power)
            } else {
                (0)
            });
            (*this).Drain = (if (((*this).Drain) > (0)) {
                ((*this).Drain)
            } else {
                (0)
            });
        }
        if ((*this).get_IsAlerted() != 0)
            && ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).AlertTime) }) != 0)
        {
            let mut maxteams: i32 = (unsafe {
                Random_Pick_90(
                    2,
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21))
                        .wrapping_sub(1_u32))
                    .wrapping_div(3_u32))
                    .wrapping_add(1_u32)) as i32),
                )
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (maxteams)) {
                    'for_body: {
                        let mut ttype: *const TeamTypeClass =
                            (unsafe { HouseClass::Suggested_New_Team(this, true) });
                        if !(ttype).is_null() {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22))
                                .postfix_inc();
                            (unsafe { TeamTypeClass::Create_One_Of(&raw const (*ttype)) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22))
                                .postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))).Difficulty
                    as i32)
                    == (DiffType_DIFF_HARD as i32))
            {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(
                        &raw mut _arg0,
                        (((15) * (60)) * (unsafe { Random_Pick_90(4, 10) })),
                    );
                    (*this).AlertTime = _arg0;
                });
            } else {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                    && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
                        .Difficulty as i32)
                        == (DiffType_DIFF_EASY as i32))
                {
                    (unsafe {
                        let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                        TCountDownTimerClass::construct(
                            &raw mut _arg0,
                            (((15) * (60)) * (unsafe { Random_Pick_90(16, 40) })),
                        );
                        (*this).AlertTime = _arg0;
                    });
                } else {
                    (unsafe {
                        let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                        TCountDownTimerClass::construct(
                            &raw mut _arg0,
                            (((15) * (60)) * (unsafe { Random_Pick_90(5, 20) })),
                        );
                        (*this).AlertTime = _arg0;
                    });
                }
            }
        }
        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).TeamTime) }) != 0) {
            let mut ttype: *const TeamTypeClass =
                (unsafe { HouseClass::Suggested_New_Team(this, false) });
            if !(ttype).is_null() {
                (unsafe { TeamTypeClass::Create_One_Of(&raw const (*ttype)) });
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsCaptureTheFlag() != 0)
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    != (GameEnum_GAME_NORMAL as i32))
            {
                let mut techno: *mut TechnoClass = std::ptr::null_mut();
                let mut moving: i32 = 0_i32;
                if ((*this).FlagHome != 0) {
                    techno = (unsafe {
                        CellClass::Cell_Techno(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    (*this).FlagHome,
                                )
                            })),
                        )
                    });
                    if !(techno).is_null() {
                        moving = (false as i32);
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                            || (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                        {
                            if (unsafe { Target_Legal_97((*(techno as *mut FootClass)).NavCom) }) {
                                moving = (true as i32);
                            }
                        }
                        if !(moving != 0) {
                            (unsafe {
                                TechnoClass::Scatter(&raw mut (*techno), 0_u32, true, true)
                            });
                        }
                    }
                }
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                != (GameEnum_GAME_NORMAL as i32))
                && (((*(*this).Class).House as i32) == (HousesType_HOUSE_JP as i32))
            {
                let mut rlimit: i32 = 0_i32;
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsJurassic() != 0)
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_39))
                        != 0)
                {
                    rlimit = 450;
                } else {
                    rlimit = 1000;
                }
                if ((unsafe { IRandom_98(0, rlimit) }) <= (5)) {
                    let mut obj: *mut UnitClass = std::ptr::null_mut();
                    let mut cell: i16 = 0_i16;
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsJurassic()
                        != 0)
                        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_39))
                            != 0)
                    {
                        obj = {
                            let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                            UnitClass::construct_1(
                                __p,
                                (unsafe { Random_Pick_87(UnitType_UNIT_TRIC, UnitType_UNIT_STEG) }),
                                HousesType_HOUSE_JP,
                            );
                            __p
                        };
                    } else if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsVisceroids()
                        != 0)
                    {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21))
                            >= (7_u32))
                        {
                            if !((((*this).UScan as i64)
                                & ((1_i64) << (UnitType_UNIT_VICE as i32)))
                                != 0)
                            {
                                obj = {
                                    let mut __p: *mut UnitClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    UnitClass::construct_1(
                                        __p,
                                        UnitType_UNIT_VICE,
                                        HousesType_HOUSE_JP,
                                    );
                                    __p
                                };
                            }
                        }
                    }
                    if !(obj).is_null() {
                        cell = (unsafe {
                            let _x: i32 =
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellX)
                                    + (unsafe {
                                        Random_Pick_90(
                                            0,
                                            (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_18,
                                            ))
                                            .MapCellWidth)
                                                - (1)),
                                        )
                                    }));
                            let _y: i32 =
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellY)
                                    + (unsafe {
                                        Random_Pick_90(
                                            0,
                                            (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_18,
                                            ))
                                            .MapCellHeight)
                                                - (1)),
                                        )
                                    }));
                            XY_Cell_81(_x, _y)
                        });
                        if !(unsafe { Scan_Place_Object_99((obj as *mut ObjectClass), cell) }) {
                            {
                                let mut __p = obj;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            }
            (unsafe {
                TCountDownTimerClass::Set(
                    &raw mut (*this).TeamTime,
                    (HouseClass_SpeakDelayEnum_TEAM_DELAY as i32),
                )
            });
        }
        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).DamageTime) }) != 0) {
            if ((*this).get_IsFreeHarvester() != 0)
                && ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).FreeHarvester) })
                    != 0)
            {
                (*this).set_IsFreeHarvester( (false as u32));
                (unsafe {
                    Create_Special_Reinforcement_100(this, ((unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) }) as *const TechnoTypeClass),
                        std::ptr::null_mut(),
                    )
                });
            }
            if ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256)) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut b: *mut BuildingClass = &mut (*(*(unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_28,
                                    )),
                                    index,
                                )
                            })));
                            if (((*b).House) == (this))
                                && ((unsafe { BuildingClass::Health_Ratio(&raw const (*b)) })
                                    > (128))
                            {
                                if ((*(*b).Class).Drain != 0) {
                                    let mut damage: i32 = 1;
                                    (unsafe {
                                        TechnoClass::Take_Damage(&raw mut (*(b as *mut TechnoClass)),
                                            damage,
                                            0,
                                            WarheadType_WARHEAD_AP,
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
            }
            (unsafe {
                TCountDownTimerClass::Set(
                    &raw mut (*this).DamageTime,
                    (HouseClass_SpeakDelayEnum_DAMAGE_DELAY as i32),
                )
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this))
            && (!((*this).BScan != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).get_IsSellMode() != 0)
        {
            (unsafe {
                MapClass::Sell_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    0,
                )
            });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
            if (((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SpeakMoneyDelay) })
                != 0)
                && ((unsafe { HouseClass::Available_Money((this).cast_const()) }) < (100)))
                && (((((*this).UnitFactories) + ((*this).BuildingFactories))
                    + ((*this).InfantryFactories))
                    > (0))
            {
                (unsafe { Speak_101(VoxType_VOX_NO_CASH) });
                (unsafe {
                    TCountDownTimerClass::Set(
                        &raw mut (*this).SpeakMoneyDelay,
                        (unsafe {
                            GameOptionsClass::Normalize_Delay(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_56,
                                )),
                                (HouseClass_SpeakDelayEnum_SPEAK_DELAY as i32),
                            )
                        }),
                    )
                });
                let mut text_id: i32 = 756;
                let mut text: *const c_char = (unsafe { Text_String_102(756) });
                if !((text).is_null()) {
                    (unsafe { On_Message_103(text, 35_f32, (text_id as i64)) });
                }
            }
            if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SpeakMaxedDelay) }) != 0)
                && ((*this).get_IsMaxedOut() != 0)
            {
                (*this).set_IsMaxedOut( (false as u32));
                if (((((*this).Capacity) - ((*this).Tiberium)) < (300))
                    && (((*this).Capacity) > (500)))
                    && ((((*this).BScan as i64)
                        & (((1_i64) << (StructType_STRUCT_REFINERY as i32))
                            | ((1_i64) << (StructType_STRUCT_CONST as i32))))
                        != 0)
                {
                    (unsafe { Speak_101(VoxType_VOX_NEED_MO_CAPACITY) });
                    (unsafe {
                        TCountDownTimerClass::Set(
                            &raw mut (*this).SpeakMaxedDelay,
                            (unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_56,
                                    )),
                                    (HouseClass_SpeakDelayEnum_SPEAK_DELAY as i32),
                                )
                            }),
                        )
                    });
                }
            }
            if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SpeakPowerDelay) }) != 0)
                && ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256))
            {
                if ((((*this).BScan as i64) & ((1_i64) << (StructType_STRUCT_CONST as i32))) != 0) {
                    (unsafe { Speak_101(VoxType_VOX_LOW_POWER) });
                    (unsafe {
                        TCountDownTimerClass::Set(
                            &raw mut (*this).SpeakPowerDelay,
                            (unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_56,
                                    )),
                                    (HouseClass_SpeakDelayEnum_SPEAK_DELAY as i32),
                                )
                            }),
                        )
                    });
                    let mut text_id: i32 = 755;
                    let mut text: *const c_char = (unsafe { Text_String_102(755) });
                    if !((text).is_null()) {
                        (unsafe { On_Message_103(text, 35_f32, (text_id as i64)) });
                    }
                }
            }
        }
        if (unsafe { Target_Legal_97((*this).FlagLocation) }) {
            let mut unit: *mut UnitClass = (unsafe { As_Unit_104((*this).FlagLocation) });
            if !(unit).is_null() {
                (unsafe { UnitClass::Mark(&raw mut (*unit), MarkType_MARK_CHANGE) });
            } else {
                let mut cell: i16 = (unsafe { As_Cell_105((*this).FlagLocation) });
                (unsafe {
                    CellClass::Flag_Update(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                cell,
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                cell,
                            )
                        })),
                    )
                });
            }
        }
        let mut is_time: bool = false;
        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).TriggerTime) }) != 0) {
            is_time = true;
            (unsafe {
                let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(&raw mut _arg0, (((15) * (60)) / (10)));
                (*this).TriggerTime = _arg0;
            });
        }
        if (unsafe { SuperClass::Is_Present(&raw const (*this).IonCannon) }) {
            if (!((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_EYE as i32)))
                != 0))
                && (!(unsafe { SuperClass::Is_One_Time(&raw const (*this).IonCannon) }))
            {
                if (unsafe { SuperClass::Remove(&raw mut (*this).IonCannon, false) }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                (unsafe {
                    let _on: bool =
                        ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256));
                    SuperClass::Suspend(&raw mut (*this).IonCannon, _on)
                });
                if (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                    SuperClass::AI(&raw mut (*this).IonCannon, _player)
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
            if (unsafe { SuperClass::Is_Ready(&raw const (*this).IonCannon) })
                && (!((*this).get_IsHuman() != 0))
            {
                (unsafe { HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_ION_CANNON) });
            }
        } else {
            if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AllowSuperWeapons))
                && ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_EYE as i32)))
                    != 0))
                && ((((*this).ActLike as i32) == (HousesType_HOUSE_GOOD as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))))
                && (((*this).get_IsHuman() != 0)
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                        != (GameEnum_GAME_NORMAL as i32)))
            {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                    let _quiet: bool =
                        ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256));
                    SuperClass::Enable(&raw mut (*this).IonCannon, false, _player, _quiet)
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_106(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_ION_CANNON as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_ION_CANNON as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe { SuperClass::Is_Present(&raw const (*this).NukeStrike) }) {
            if (!((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_TEMPLE as i32)))
                != 0))
                && ((!(unsafe { SuperClass::Is_One_Time(&raw const (*this).NukeStrike) }))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
            {
                if (unsafe { SuperClass::Remove(&raw mut (*this).NukeStrike, true) }) {
                    (*this).set_IsRecalcNeeded( (true as u32));
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            } else {
                (unsafe {
                    let _on: bool =
                        ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256));
                    SuperClass::Suspend(&raw mut (*this).NukeStrike, _on)
                });
                if (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                    SuperClass::AI(&raw mut (*this).NukeStrike, _player)
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
            if (unsafe { SuperClass::Is_Ready(&raw const (*this).NukeStrike) })
                && (!((*this).get_IsHuman() != 0))
            {
                (unsafe {
                    HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_NUCLEAR_BOMB)
                });
            }
        } else {
            if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AllowSuperWeapons))
                && ((((*this).ActiveBScan as i64)
                    & ((1_i64) << (StructType_STRUCT_TEMPLE as i32)))
                    != 0))
                && (unsafe { HouseClass::Has_Nuke_Device(this) }))
                && ((*this).get_IsHuman() != 0)
            {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                    SuperClass::Enable(
                        &raw mut (*this).NukeStrike,
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                            == (GameEnum_GAME_NORMAL as i32)),
                        _player,
                        false,
                    )
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_106(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe { SuperClass::Is_Present(&raw const (*this).AirStrike) }) {
            if (unsafe {
                let _player: bool =
                    ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                SuperClass::AI(&raw mut (*this).AirStrike, _player)
            }) {
                if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                    (unsafe {
                        SidebarClass_SidebarColumn::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                .Column[(1) as usize],
                        )
                    });
                }
            }
            if (unsafe { SuperClass::Is_Ready(&raw const (*this).AirStrike) })
                && (!((*this).get_IsHuman() != 0))
            {
                (unsafe { HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_AIR_STRIKE) });
            }
        }
        if ((*this).get_IsAirstrikePending() != 0) {
            (*this).set_IsAirstrikePending( (false as u32));
            if (unsafe {
                let _player: bool =
                    ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                SuperClass::Enable(&raw mut (*this).AirStrike, false, _player, false)
            }) {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                    SuperClass::Forced_Charge(&raw mut (*this).AirStrike, _player)
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_106(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_AIR_STRIKE as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_AIR_STRIKE as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (((*(*this).Class).House as i32) != (HousesType_HOUSE_JP as i32))
        {
            (unsafe { HouseClass::Check_Pertinent_Structures(this) });
        }
        if ((((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (!((*this).get_IsDefeated() != 0)))
            && (!((*this).ActiveBScan != 0)))
            && (!((*this).ActiveAScan != 0)))
            && (!((*this).UScan != 0)))
            && (!((*this).ActiveIScan != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14)) > (0))
        {
            (unsafe { HouseClass::MPlayer_Defeated(this) });
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_53,
                        ))[((*(*this).Class).House) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut t: *mut TriggerClass = (*(unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_53,
                            ))[((*(*this).Class).House) as usize],
                            index,
                        )
                    }));
                    if (((*this).JustBuilt as i32) != (StructType_STRUCT_NONE as i32)) {
                        if (unsafe {
                            let _house: HousesType = (*(*this).Class).House;
                            let _value: i32 = ((*this).JustBuilt as i32);
                            TriggerClass::Spring_4(
                                &raw mut (*t),
                                EventType_EVENT_BUILD,
                                _house,
                                _value,
                            )
                        }) {
                            (*this).JustBuilt = StructType_STRUCT_NONE;
                            break 'for_body;
                        }
                    }
                    if ((*this).get_IsCivEvacuated() != 0)
                        && (unsafe {
                            TriggerClass::Spring_3(
                                &raw mut (*t),
                                EventType_EVENT_EVAC_CIVILIAN,
                                (*(*this).Class).House,
                            )
                        })
                    {
                        break 'for_body;
                    }
                    if (unsafe {
                        let _house: HousesType = (*(*this).Class).House;
                        let _value: i32 = ((*this).BuildingsLost as i32);
                        TriggerClass::Spring_4(
                            &raw mut (*t),
                            EventType_EVENT_NBUILDINGS_DESTROYED,
                            _house,
                            _value,
                        )
                    }) {
                        break 'for_body;
                    }
                    if (unsafe {
                        let _house: HousesType = (*(*this).Class).House;
                        let _value: i32 = ((*this).UnitsLost as i32);
                        TriggerClass::Spring_4(
                            &raw mut (*t),
                            EventType_EVENT_NUNITS_DESTROYED,
                            _house,
                            _value,
                        )
                    }) {
                        break 'for_body;
                    }
                    if ((*this).get_IsDiscovered() != 0)
                        && (unsafe {
                            TriggerClass::Spring_3(
                                &raw mut (*t),
                                EventType_EVENT_HOUSE_DISCOVERED,
                                (*(*this).Class).House,
                            )
                        })
                    {
                        (*this).set_IsDiscovered( (false as u32));
                        break 'for_body;
                    }
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_38)) != 0) {
                        if !((*this).ActiveBScan != 0) {
                            if (unsafe {
                                TriggerClass::Spring_3(
                                    &raw mut (*t),
                                    EventType_EVENT_BUILDINGS_DESTROYED,
                                    (*(*this).Class).House,
                                )
                            }) {
                                break 'for_body;
                            }
                        }
                        if !((((((*this).ActiveUScan as i64)
                            & (!((1_i64) << (UnitType_UNIT_GUNBOAT as i32))))
                            | ((*this).IScan as i64))
                            | (((*this).ActiveAScan as i64)
                                & (!((((1_i64) << (AircraftType_AIRCRAFT_TRANSPORT as i32))
                                    | ((1_i64) << (AircraftType_AIRCRAFT_CARGO as i32)))
                                    | ((1_i64) << (AircraftType_AIRCRAFT_A10 as i32))))))
                            != 0)
                        {
                            if (unsafe {
                                TriggerClass::Spring_3(
                                    &raw mut (*t),
                                    EventType_EVENT_UNITS_DESTROYED,
                                    (*(*this).Class).House,
                                )
                            }) {
                                break 'for_body;
                            }
                        }
                        if !((((((*this).ActiveBScan as i64)
                            | (((*this).ActiveUScan as i64)
                                & (!((1_i64) << (UnitType_UNIT_GUNBOAT as i32)))))
                            | ((*this).IScan as i64))
                            | (((*this).ActiveAScan as i64)
                                & (!((((1_i64) << (AircraftType_AIRCRAFT_TRANSPORT as i32))
                                    | ((1_i64) << (AircraftType_AIRCRAFT_CARGO as i32)))
                                    | ((1_i64) << (AircraftType_AIRCRAFT_A10 as i32))))))
                            != 0)
                        {
                            if (unsafe {
                                TriggerClass::Spring_3(
                                    &raw mut (*t),
                                    EventType_EVENT_ALL_DESTROYED,
                                    (*(*this).Class).House,
                                )
                            }) {
                                break 'for_body;
                            }
                        }
                    }
                    if (unsafe {
                        let _house: HousesType = (*(*this).Class).House;
                        let _value: i32 = (*this).Credits;
                        TriggerClass::Spring_4(
                            &raw mut (*t),
                            EventType_EVENT_CREDITS,
                            _house,
                            _value,
                        )
                    }) {
                        break 'for_body;
                    }
                    if (is_time)
                        && (unsafe {
                            TriggerClass::Spring_3(
                                &raw mut (*t),
                                EventType_EVENT_TIME,
                                (*(*this).Class).House,
                            )
                        })
                    {
                        break 'for_body;
                    }
                    if (!((((*this).BScan as i64)
                        & (((((1_i64) << (StructType_STRUCT_AIRSTRIP as i32))
                            | ((1_i64) << (StructType_STRUCT_HAND as i32)))
                            | ((1_i64) << (StructType_STRUCT_WEAP as i32)))
                            | ((1_i64) << (StructType_STRUCT_BARRACKS as i32))))
                        != 0))
                        && (unsafe {
                            TriggerClass::Spring_3(
                                &raw mut (*t),
                                EventType_EVENT_NOFACTORIES,
                                (*(*this).Class).House,
                            )
                        })
                    {
                        break 'for_body;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
            if (unsafe {
                MapClass::Is_Radar_Active(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                )
            }) {
                if ((((*this).BScan as i64)
                    & (((1_i64) << (StructType_STRUCT_RADAR as i32))
                        | ((1_i64) << (StructType_STRUCT_EYE as i32))))
                    != 0)
                {
                    if ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) < (256)) {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                0,
                            )
                        });
                    }
                } else {
                    (unsafe {
                        MapClass::Radar_Activate(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            0,
                        )
                    });
                }
            } else {
                if ((((*this).BScan as i64)
                    & (((1_i64) << (StructType_STRUCT_RADAR as i32))
                        | ((1_i64) << (StructType_STRUCT_EYE as i32))))
                    != 0)
                {
                    if ((unsafe { HouseClass::Power_Fraction((this).cast_const()) }) >= (256)) {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                1,
                            )
                        });
                    }
                } else {
                    if (unsafe {
                        MapClass::Is_Radar_Existing(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                4,
                            )
                        });
                    }
                }
            }
            if !((((*this).BScan as i64)
                & (((1_i64) << (StructType_STRUCT_RADAR as i32))
                    | ((1_i64) << (StructType_STRUCT_EYE as i32))))
                != 0)
            {
                (*this).Radar = RadarEnum_RADAR_NONE;
            } else {
                (*this).Radar = if ((unsafe {
                    MapClass::Is_Radar_Active(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    )
                }) || (unsafe {
                    MapClass::Is_Radar_Activating(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    )
                })) {
                    RadarEnum_RADAR_ON
                } else {
                    RadarEnum_RADAR_OFF
                };
            }
        }
        (unsafe {
            let _player_ptr: *mut HouseClass = this;
            CreditClass::AI(&raw mut (*this).VisibleCredits, false, _player_ptr, true)
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            && (((*this).get_IsHuman() as i32) == (false as i32))
        {
            if ((*this).get_IsBaseBuilding() != 0)
                && ((unsafe { TCountDownTimerClass::to_i32(&raw const (*this).AITimer) }) == (0))
            {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(
                        &raw mut _arg0,
                        (unsafe { HouseClass::Expert_AI(this) }),
                    );
                    (*this).AITimer = _arg0;
                });
            }
            if (!((*this).get_IsBaseBuilding() != 0))
                && (((*this).State as i32) == (StateType_STATE_ENDGAME as i32))
            {
                (unsafe { HouseClass::Fire_Sale(this) });
                (unsafe { HouseClass::Do_All_To_Hunt((this).cast_const()) });
            }
            (unsafe { HouseClass::AI_Building(this) });
            (unsafe { HouseClass::AI_Unit(this) });
            (unsafe { HouseClass::AI_Vessel(this) });
            (unsafe { HouseClass::AI_Infantry(this) });
            (unsafe { HouseClass::AI_Aircraft(this) });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this))
            && ((*this).get_IsRecalcNeeded() != 0)
        {
            (*this).set_IsRecalcNeeded( (false as u32));
            (unsafe {
                MapClass::Recalc(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)))
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }));
                        if (!(building).is_null())
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((*(*this).Class).House as i32))
                        {
                            (unsafe { BuildingClass::Update_Specials(&raw mut (*building)) });
                            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))
                                == ((*building).House))
                            {
                                (unsafe { BuildingClass::Update_Buildables(&raw mut (*building)) });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
            (unsafe { Recalculate_Placement_Distances_107() });
        }
    }
pub unsafe fn Attacked(this: *mut Self, mut source: *mut BuildingClass) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SpeakAttackDelay) }) != 0)
            && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))).Class).House
                as i32)
                == ((*(*this).Class).House as i32))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    Speak_108(
                        VoxType_VOX_BASE_UNDER_ATTACK,
                        std::ptr::null_mut(),
                        if !(source).is_null() {
                            (unsafe { ObjectClass::Center_Coord(&raw const (*(source as *const ObjectClass))) })
                        } else {
                            0_u32
                        },
                    )
                });
            } else {
                (unsafe { Speak_109(VoxType_VOX_BASE_UNDER_ATTACK, this) });
            }
            (unsafe {
                TCountDownTimerClass::Set(
                    &raw mut (*this).SpeakAttackDelay,
                    (unsafe {
                        GameOptionsClass::Normalize_Delay(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_56)),
                            ((((15) * (60)) / (2)) + ((15) * (5))),
                        )
                    }),
                )
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_53,
                            ))[((*(*this).Class).House) as usize],
                        )
                    }))
                {
                    'for_body: {
                        (unsafe {
                            let _house: HousesType = (*(*this).Class).House;
                            TriggerClass::Spring_3(
                                &raw mut (*(*(unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HouseTriggers_53,
                                        ))
                                            [((*(*this).Class).House) as usize],
                                        index,
                                    )
                                }))),
                                EventType_EVENT_ATTACKED,
                                _house,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Harvested(this: *mut Self, mut tiberium: u32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut oldtib: i32 = (*this).Tiberium;
        (*this).Tiberium = (((*this).Tiberium as u32).wrapping_add(tiberium)) as i32;
        if (((*this).Tiberium) > ((*this).Capacity)) {
            (*this).Tiberium = (*this).Capacity;
            (*this).set_IsMaxedOut( (true as u32));
        }
        (*this).HarvestedCredits = ((*this).HarvestedCredits).wrapping_add(tiberium);
        (unsafe {
            let _oldcap: i32 = (*this).Capacity;
            HouseClass::Silo_Redraw_Check(this, oldtib, _oldcap)
        });
    }
pub unsafe fn Available_Money(this: *const Self) -> i32 {
        (unsafe { HouseClass::Validate(this) });
        return (((*this).Tiberium) + ((*this).Credits));
    }
pub unsafe fn Spend_Money(this: *mut Self, mut money: u32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut oldtib: i32 = (*this).Tiberium;
        if ((money as i32) > ((*this).Tiberium)) {
            money = (money).wrapping_sub(((*this).Tiberium as u32));
            (*this).Tiberium = 0;
            (*this).Credits = (((*this).Credits as u32).wrapping_sub(money)) as i32;
        } else {
            (*this).Tiberium = (((*this).Tiberium as u32).wrapping_sub(money)) as i32;
        }
        (unsafe {
            let _oldcap: i32 = (*this).Capacity;
            HouseClass::Silo_Redraw_Check(this, oldtib, _oldcap)
        });
        (*this).CreditsSpent = ((*this).CreditsSpent).wrapping_add(money);
    }
pub unsafe fn Refund_Money(this: *mut Self, mut money: u32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        (*this).Credits = (((*this).Credits as u32).wrapping_add(money)) as i32;
    }
pub unsafe fn Adjust_Capacity(this: *mut Self, mut adjust: i32, mut inanger: bool) -> i32 {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut oldcap: i32 = (*this).Capacity;
        let mut retval: i32 = 0;
        (*this).Capacity += adjust;
        (*this).Capacity = ((if ((((*this).Capacity) as i64) > (0_i64)) {
            (((*this).Capacity) as i64)
        } else {
            (0_i64)
        }) as i32);
        if (((*this).Tiberium) > ((*this).Capacity)) {
            retval = (((*this).Tiberium) - ((*this).Capacity));
            (*this).Tiberium = (*this).Capacity;
            if !(inanger) {
                (unsafe { HouseClass::Refund_Money(this, (retval as u32)) });
                retval = 0;
            } else {
                (*this).set_IsMaxedOut( (true as u32));
            }
        }
        (unsafe {
            let _oldtib: i32 = (*this).Tiberium;
            HouseClass::Silo_Redraw_Check(this, _oldtib, oldcap)
        });
        return (retval);
    }
unsafe fn Silo_Redraw_Check(this: *mut Self, mut oldtib: i32, mut oldcap: i32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut oldratio: i32 = 0;
        if (oldcap != 0) {
            oldratio = (((oldtib) * (5)) / (oldcap));
        }
        let mut newratio: i32 = 0;
        if ((*this).Capacity != 0) {
            newratio = ((((*this).Tiberium) * (5)) / ((*this).Capacity));
        }
        if ((oldratio) != (newratio)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }));
                        if (((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0)))
                            && (((*b).House) == (this)))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*b),
                                    StructType_STRUCT_STORAGE,
                                )
                            })
                        {
                            (unsafe { BuildingClass::Mark(&raw mut (*b), MarkType_MARK_CHANGE) });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut p: *mut HouseClass = std::ptr::null_mut();
        let mut hname: *const c_char = std::ptr::null();
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    hname = (*(unsafe { HouseTypeClass::As_Reference(index) })).IniName;
                    let mut maxunit: i32 = (unsafe {
                        WWGetPrivateProfileInt_110(
                            hname,
                            c"MaxUnit".as_ptr(),
                            ((500) / (4)),
                            buffer,
                        )
                    });
                    maxunit = (if ((maxunit) > (150)) {
                        (maxunit)
                    } else {
                        (150)
                    });
                    let mut maxbuilding: i32 = (unsafe {
                        WWGetPrivateProfileInt_110(
                            hname,
                            c"MaxBuilding".as_ptr(),
                            ((500) / (4)),
                            buffer,
                        )
                    });
                    maxbuilding = (if ((maxbuilding) > (150)) {
                        (maxbuilding)
                    } else {
                        (150)
                    });
                    let mut credits: i32 = (unsafe {
                        WWGetPrivateProfileInt_110(hname, c"Credits".as_ptr(), 0, buffer)
                    });
                    p = {
                        let mut __p: *mut HouseClass = HouseClass::operator_new(::std::mem::size_of::<HouseClass>()) as *mut HouseClass;
                        HouseClass::construct_1(__p, index);
                        __p
                    };
                    (*p).MaxBuilding = (maxbuilding as u32);
                    (*p).MaxUnit = (maxunit as u32);
                    (*p).Credits = ((credits as i32) * (100));
                    (*p).InitialCredits = (*p).Credits;
                    (unsafe {
                        let _retbuffer: *mut c_char = buf.as_mut_ptr();
                        let _retlen: i32 =
                            (((::std::mem::size_of::<[c_char; 128]>() as usize)
                                .wrapping_sub(1_usize)) as i32);
                        WWGetPrivateProfileString_111(
                            hname,
                            c"Edge".as_ptr(),
                            c"".as_ptr(),
                            _retbuffer,
                            _retlen,
                            buffer,
                        )
                    });
                    (*p).Edge = (unsafe { Source_From_Name_112((buf.as_mut_ptr()).cast_const()) });
                    if (((*p).Edge as i32) == (SourceType_SOURCE_NONE as i32)) {
                        (*p).Edge = SourceType_SOURCE_NORTH;
                    }
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                        == (GameEnum_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            let _retbuffer: *mut c_char = buf.as_mut_ptr();
                            let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>()
                                as usize)
                                .wrapping_sub(1_usize))
                                as i32);
                            WWGetPrivateProfileString_111(
                                hname,
                                c"Allies".as_ptr(),
                                c"".as_ptr(),
                                _retbuffer,
                                _retlen,
                                buffer,
                            )
                        });
                        if (cnc_strlen((buf.as_mut_ptr()).cast_const()) != 0) {
                            let mut tok: *mut c_char =
                                (unsafe { strtok_113(buf.as_mut_ptr(), c", \t".as_ptr()) });
                            'loop__2: while !(tok).is_null() {
                                let mut h: HousesType =
                                    (unsafe { HouseTypeClass::From_Name((tok).cast_const()) });
                                (unsafe { HouseClass::Make_Ally_22(&raw mut (*p), h) });
                                tok =
                                    (unsafe { strtok_113(std::ptr::null_mut(), c", \t".as_ptr()) });
                            }
                        } else {
                            if (((*(*p).Class).House as i32) == (HousesType_HOUSE_GOOD as i32)) {
                                (unsafe {
                                    HouseClass::Make_Ally_22(
                                        &raw mut (*p),
                                        HousesType_HOUSE_NEUTRAL,
                                    )
                                });
                            }
                        }
                    }
                }
                (unsafe {
                    let _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        {
            let mut i: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((i as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut p: *mut HouseClass = (unsafe { HouseClass::As_Pointer(i) });
                    if !(p).is_null() {
                        (unsafe {
                            let _section: *const c_char = (*(*p).Class).IniName;
                            let _value: i32 = (((*p).Credits) / (100));
                            WWWritePrivateProfileInt_114(
                                _section,
                                c"Credits".as_ptr(),
                                _value,
                                buffer,
                            )
                        });
                        (unsafe {
                            let _section: *const c_char = (*(*p).Class).IniName;
                            let _string: *const c_char =
                                (unsafe { Name_From_Source_115((*p).Edge) });
                            WWWritePrivateProfileString_116(
                                _section,
                                c"Edge".as_ptr(),
                                _string,
                                buffer,
                            )
                        });
                        (unsafe {
                            let _section: *const c_char = (*(*p).Class).IniName;
                            let _value: i32 = ((*p).MaxUnit as i32);
                            WWWritePrivateProfileInt_114(
                                _section,
                                c"MaxUnit".as_ptr(),
                                _value,
                                buffer,
                            )
                        });
                        (unsafe {
                            let _section: *const c_char = (*(*p).Class).IniName;
                            let _value: i32 = ((*p).MaxBuilding as i32);
                            WWWritePrivateProfileInt_114(
                                _section,
                                c"MaxBuilding".as_ptr(),
                                _value,
                                buffer,
                            )
                        });
                        let mut first: bool = true;
                        let mut sbuffer: [c_char; 100] = [0 as c_char; 100];
                        {
                            let mut house: HousesType = HousesType_HOUSE_FIRST;
                            'loop__3: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                                'for_body_2: {
                                    if (unsafe {
                                        HouseClass::Is_Ally_26(
                                            &raw const (*(p).cast_const()),
                                            house,
                                        )
                                    }) {
                                        if !(first) {
                                            (unsafe {
                                                cnc_strcat(sbuffer.as_mut_ptr(), c",".as_ptr())
                                            });
                                        }
                                        (unsafe {
                                            cnc_strcat(
                                                sbuffer.as_mut_ptr(),
                                                (*(*(unsafe { HouseClass::As_Pointer(house) }))
                                                    .Class)
                                                    .IniName,
                                            )
                                        });
                                        first = false;
                                    }
                                }
                                (unsafe {
                                    let _value: *mut HousesType = &mut house;
                                    operator_post_inc_2(_value, 0)
                                });
                            }
                        }
                        (unsafe {
                            WWWritePrivateProfileString_116(
                                (*(*p).Class).IniName,
                                c"Allies".as_ptr(),
                                (sbuffer.as_mut_ptr()).cast_const(),
                                buffer,
                            )
                        });
                    }
                }
                (unsafe {
                    let _value: *mut HousesType = &mut i;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn Is_Ally_26(this: *const Self, mut house: HousesType) -> bool {
        (unsafe { HouseClass::Validate(this) });
        if ((house as i32) != (HousesType_HOUSE_NONE as i32)) {
            return (((((1) << (house as i32)) as u32) & ((*this).Allies)) != (0_u32));
        }
        return (false);
    }
pub unsafe fn Is_Ally_27(this: *const Self, mut house: *const HouseClass) -> bool {
        (unsafe { HouseClass::Validate(this) });
        if !(house).is_null() {
            return (unsafe { HouseClass::Is_Ally_26(this, (*(*house).Class).House) });
        }
        return (false);
    }
pub unsafe fn Is_Ally_28(this: *const Self, mut object: *const ObjectClass) -> bool {
        (unsafe { HouseClass::Validate(this) });
        if !(object).is_null() {
            return (unsafe { HouseClass::Is_Ally_26(this, (unsafe { (*object).Owner() })) });
        }
        return (false);
    }
pub unsafe fn Make_Ally_22(this: *mut Self, mut house: HousesType) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((house as i32) != (HousesType_HOUSE_NONE as i32))
            && (!(unsafe { HouseClass::Is_Ally_26((this).cast_const(), house) }))
        {
            if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22)) != 0))
                && (((*this).get_IsDefeated() != 0) || ((house as i32) == (HousesType_HOUSE_JP as i32)))
            {
                return;
            }
            (*this).Allies |= (((1) << (house as i32)) as u32);
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_34)) {
                let mut enemy: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (!(enemy).is_null())
                    && (!(unsafe {
                        HouseClass::Is_Ally_27(
                            &raw const (*(enemy).cast_const()),
                            (this).cast_const(),
                        )
                    }))
                {
                    (unsafe {
                        HouseClass::Make_Ally_22(&raw mut (*enemy), (*(*this).Class).House)
                    });
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_34))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    != (GameEnum_GAME_NORMAL as i32)))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22)) != 0))
            {
                let mut buffer: [c_char; 80] = [(0 as c_char); 80];
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Logic_54,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut object: *mut ObjectClass = (*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Logic_54,
                                    )),
                                    index,
                                )
                            }));
                            if ((!(object).is_null()) && (!((*object).get_IsInLimbo() != 0)))
                                && (((unsafe { (*object).Owner() }) as i32)
                                    == ((*(*this).Class).House as i32))
                            {
                                let mut target: u16 = (*(object as *mut TechnoClass)).TarCom;
                                if (unsafe { Target_Legal_97(target) })
                                    && (!(unsafe { As_Techno_118(target) }).is_null())
                                {
                                    if (unsafe {
                                        HouseClass::Is_Ally_28((this).cast_const(), ((unsafe { As_Techno_118(target) }) as *const ObjectClass),
                                        )
                                    }) {
                                        (*(object as *mut TechnoClass)).TarCom = (0_u16);
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                (unsafe {
                    cnc_sprintf(
                        buffer.as_mut_ptr(),
                        (unsafe { Text_String_102(673) }),
                        Box::new([
                            CrtArg::Str(((*this).Name.as_mut_ptr()).cast_const()),
                            CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).Name.as_mut_ptr()).cast_const()),
                        ]),
                    )
                });
                (unsafe {
                    MessagesClass::Add_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_67)),
                        (buffer.as_mut_ptr()).cast_const(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_40))
                            [((*this).RemapColor) as usize],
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        false,
                    )
                });
            }
        }
    }
pub unsafe fn Make_Enemy_24(this: *mut Self, mut house: HousesType) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((house as i32) != (HousesType_HOUSE_NONE as i32))
            && (unsafe { HouseClass::Is_Ally_26((this).cast_const(), house) })
        {
            let mut enemy: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
            (*this).Allies &= (!((1) << (house as i32)) as u32);
            if (!(enemy).is_null())
                && (unsafe {
                    HouseClass::Is_Ally_27(&raw const (*(enemy).cast_const()), (this).cast_const())
                })
            {
                (*enemy).Allies &= (!((1) << ((*(*this).Class).House as i32)) as u32);
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_34))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    != (GameEnum_GAME_NORMAL as i32)))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22)) != 0))
            {
                let mut buffer: [c_char; 80] = [(0 as c_char); 80];
                (unsafe {
                    cnc_sprintf(
                        buffer.as_mut_ptr(),
                        (unsafe { Text_String_102(674) }),
                        Box::new([
                            CrtArg::Str(((*this).Name.as_mut_ptr()).cast_const()),
                            CrtArg::Str(((*enemy).Name.as_mut_ptr()).cast_const()),
                        ]),
                    )
                });
                (unsafe {
                    MessagesClass::Add_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_67)),
                        (buffer.as_mut_ptr()).cast_const(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_40))
                            [((*this).RemapColor) as usize],
                        (((TextPrintType_TPF_6PT_GRAD as i32)
                            | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                            | (TextPrintType_TPF_FULLSHADOW as i32)),
                        600,
                        0,
                        0,
                    )
                });
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        false,
                    )
                });
            }
        }
    }
pub unsafe fn Remap_Table(this: *const Self, mut blushing: bool, mut unit: bool) -> *const u8 {
        (unsafe { HouseClass::Validate(this) });
        if blushing {
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).FadingLight
                [(0) as usize] as *mut u8)
                .cast_const();
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if (!(unit)) && (((*(*this).Class).House as i32) == (HousesType_HOUSE_BAD as i32)) {
                return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapRed_60)).as_ptr();
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsJurassic() != 0)
                && (((*(*this).Class).House as i32) == (HousesType_HOUSE_MULTI4 as i32))
            {
                return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapLtBlue_61)).as_ptr();
            }
            return ((*(*this).Class).RemapTable);
        } else {
            return ((*this).RemapTable);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Suggested_New_Team(
        this: *mut Self,
        mut alertcheck: bool,
    ) -> *const TeamTypeClass {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        return (unsafe {
            let _house: *mut HouseClass = this;
            let _uscan: u32 = (*this).UScan;
            let _iscan: u32 = (*this).IScan;
            let _alertcheck: bool = ((*this).get_IsAlerted() != 0) && (alertcheck);
            TeamTypeClass::Suggested_New_Team(_house, _uscan, _iscan, _alertcheck)
        });
    }
pub unsafe fn Adjust_Threat(this: *mut Self, mut region: i32, mut threat: i32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut neg: i32 = 0_i32;
        let mut val: *mut i32 = (&mut (*_val_120_get_mut())
            [(0) as usize] as *mut i32);
        let mut thr: *mut i32 = (&mut (*_thr_121_get_mut())
            [(0) as usize] as *mut i32);
        if ((threat) < (0)) {
            threat = -threat;
            neg = (true as i32);
        } else {
            neg = (false as i32);
        }
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (9)) {
                'for_body: {
                    (unsafe {
                        RegionClass::Adjust_Threat(
                            &raw mut (*this).Regions[((region) + (*val)) as usize],
                            ((threat) >> (*thr)),
                            (neg != 0),
                        )
                    });
                    val.postfix_inc();
                    thr.postfix_inc();
                }
                lp.postfix_inc();
            }
        }
    }
pub unsafe fn Begin_Production_7(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
    ) -> ProdFailType {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut factory: *mut i32 = std::ptr::null_mut();
        let mut result: i32 = (true as i32);
        let mut initial_start: bool = false;
        let mut fptr: *mut FactoryClass = std::ptr::null_mut();
        let mut tech: *const TechnoTypeClass = (unsafe { Fetch_Techno_Type_122(type_, id) });
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    factory = (&mut (*this).AircraftFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    factory = (&mut (*this).UnitFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    factory = (&mut (*this).BuildingFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    factory = (&mut (*this).InfantryFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                    factory = (&mut (*this).SpecialFactory as *mut i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        if !(!(factory).is_null()) {
            return (ProdFailType_PROD_ILLEGAL);
        }
        if ((*factory) != (-1_i32)) {
            fptr = (unsafe {
                DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                    (*factory),
                )
            });
            if (unsafe { FactoryClass::Is_Building(&raw const (*(fptr).cast_const())) }) {
                return (ProdFailType_PROD_CANT);
            }
        } else {
            fptr = {
                let mut __p: *mut FactoryClass = Box::leak(Box::new(std::mem::zeroed()));

                __p
            };
            if !(!(fptr).is_null()) {
                return (ProdFailType_PROD_CANT);
            }
            (*factory) = (unsafe {
                DynamicVectorClass_FactoryClass_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                    (fptr as *const c_void),
                )
            });
            result = (if !(tech).is_null() {
                (unsafe { FactoryClass::Set_6(&raw mut (*fptr), &(*tech), &mut (*this)) })
            } else {
                (unsafe { FactoryClass::Set_7(&raw mut (*fptr), &id, &mut (*this)) })
            } as i32);
            initial_start = true;
            if !(result != 0) {
                {
                    let mut __p = fptr;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                fptr = std::ptr::null_mut();
                (*factory) = -1_i32;
            }
        }
        if (result != 0) {
            (unsafe { FactoryClass::Start(&raw mut (*fptr)) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*this).get_IsHuman() != 0) {
                    (unsafe { Sidebar_Glyphx_Factory_Link_123((*factory), type_, id, this) });
                }
            } else {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
                    (unsafe {
                        MapClass::Factory_Link(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            (*factory),
                            type_,
                            id,
                        )
                    });
                }
            }
            return (ProdFailType_PROD_OK);
        }
        return (ProdFailType_PROD_CANT);
    }
pub unsafe fn Suspend_Production(this: *mut Self, mut type_: RTTIType) -> ProdFailType {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut factory: *mut i32 = std::ptr::null_mut();
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    factory = (&mut (*this).AircraftFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    factory = (&mut (*this).UnitFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    factory = (&mut (*this).BuildingFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    factory = (&mut (*this).InfantryFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                    factory = (&mut (*this).SpecialFactory as *mut i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        if !(!(factory).is_null()) {
            return (ProdFailType_PROD_ILLEGAL);
        }
        if ((*factory) == (-1_i32)) {
            return (ProdFailType_PROD_CANT);
        }
        let mut fptr: *mut FactoryClass = (unsafe {
            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                (*factory),
            )
        });
        if !(!(fptr).is_null()) {
            return (ProdFailType_PROD_CANT);
        }
        (unsafe { FactoryClass::Suspend(&raw mut (*fptr)) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).set_IsToRedraw( (true as u32));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).Column[(0) as usize].set_IsToRedraw( (true as u32));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).Column[(1) as usize].set_IsToRedraw( (true as u32));
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    false,
                )
            });
        }
        return (ProdFailType_PROD_OK);
    }
pub unsafe fn Abandon_Production(this: *mut Self, mut type_: RTTIType) -> ProdFailType {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut factory: *mut i32 = std::ptr::null_mut();
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    factory = (&mut (*this).AircraftFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    factory = (&mut (*this).UnitFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    factory = (&mut (*this).BuildingFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    factory = (&mut (*this).InfantryFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                    factory = (&mut (*this).SpecialFactory as *mut i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        if !(!(factory).is_null()) {
            return (ProdFailType_PROD_ILLEGAL);
        }
        if ((*factory) == (-1_i32)) {
            return (ProdFailType_PROD_CANT);
        }
        let mut fptr: *mut FactoryClass = (unsafe {
            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                (*factory),
            )
        });
        if !(!(fptr).is_null()) {
            return (ProdFailType_PROD_CANT);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((*this).get_IsHuman() != 0) {
                (unsafe { Sidebar_Glyphx_Abandon_Production_124(type_, (*factory), this) });
                if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
                    || (((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
                        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                            .PendingObjectPtr)
                            .is_null()))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObjectPtr =
                        std::ptr::null_mut();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObject =
                        std::ptr::null();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingHouse =
                        HousesType_HOUSE_NONE;
                    (unsafe {
                        MapClass::Set_Cursor_Shape_15(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            0,
                        )
                    });
                }
            }
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
                (unsafe {
                    MapClass::Abandon_Production(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        type_,
                        (*factory),
                    )
                });
                if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
                    || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObjectPtr =
                        std::ptr::null_mut();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObject =
                        std::ptr::null();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingHouse =
                        HousesType_HOUSE_NONE;
                    (unsafe {
                        MapClass::Set_Cursor_Shape_15(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            0,
                        )
                    });
                }
            }
        }
        (unsafe { FactoryClass::Abandon(&raw mut (*fptr)) });
        {
            let mut __p = fptr;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*factory) = -1_i32;
        return (ProdFailType_PROD_OK);
    }
pub unsafe fn Special_Weapon_AI(this: *mut Self, mut id: SpecialWeaponType) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut bestptr: *mut BuildingClass = std::ptr::null_mut();
        let mut best: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            index,
                        )
                    }));
                    if (((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0))) && ((*b).Strength != 0))
                        && (!(unsafe { HouseClass::Is_Ally_28((this).cast_const(), (b as *const ObjectClass)) }))
                    {
                        if ((unsafe { BuildingClass::Value(&raw const (*(b).cast_const())) })
                            > (best))
                            || ((best) == (-1_i32))
                        {
                            best =
                                (unsafe { BuildingClass::Value(&raw const (*(b).cast_const())) });
                            bestptr = b;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(bestptr).is_null() {
            let mut cell: i16 = (unsafe {
                Coord_Cell_84((unsafe { ObjectClass::Center_Coord(&raw const (*(bestptr as *const ObjectClass))) }))
            });
            (unsafe { HouseClass::Place_Special_Blast(this, id, cell) });
        }
    }
pub unsafe fn Place_Special_Blast(
        this: *mut Self,
        mut id: SpecialWeaponType,
        mut cell: i16,
    ) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut launchsite: *mut BuildingClass = std::ptr::null_mut();
        let mut anim: *mut AnimClass = std::ptr::null_mut();
        let mut fired: bool = false;
        let mut what: *const c_char = std::ptr::null();
        let mut index: i32 = 0_i32;
        'switch: {
            match { (id as i32) } {
                __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                    if (unsafe { SuperClass::Is_Ready(&raw const (*this).IonCannon) }) {
                        anim = {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_ION_CANNON,
                                (unsafe { Cell_Coord_83(cell) }),
                            );
                            __p
                        };
                        if !(anim).is_null() {
                            (unsafe {
                                AnimClass::Set_Owner(&raw mut (*anim), (*(*this).Class).House)
                            });
                        }
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).set_IsTargettingMode( (false as u32));
                        }
                        (unsafe {
                            let _player: bool =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))
                                    == (this));
                            SuperClass::Discharged(&raw mut (*this).IonCannon, _player)
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"ION".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                    if (unsafe { SuperClass::Is_Ready(&raw const (*this).NukeStrike) }) {
                        index = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_28,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut b: *mut BuildingClass = (*(unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_28,
                                        )),
                                        index,
                                    )
                                }));
                                if (((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0)))
                                    && (((*b).House) == (this)))
                                    && (unsafe {
                                        BuildingClass::operator_eq(
                                            &raw const (*b),
                                            StructType_STRUCT_TEMPLE,
                                        )
                                    })
                                {
                                    launchsite = b;
                                    break 'loop_;
                                }
                            }
                            index.postfix_inc();
                        }
                        if !(launchsite).is_null() {
                            (unsafe {
                                MissionClass::Assign_Mission(&raw mut (*(launchsite as *mut MissionClass)),
                                    MissionType_MISSION_MISSILE,
                                )
                            });
                            (unsafe { BuildingClass::Commence(&raw mut (*launchsite)) });
                            (*this).NukeDest = cell;
                            (*this).set_NukePieces( 0_u32);
                        } else {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32))
                                as i32)
                                == (GameEnum_GAME_NORMAL as i32))
                            {
                                return (false);
                            }
                            let mut bullet: *mut BulletClass = {
                                let mut __p: *mut BulletClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BulletClass::construct_1(__p, BulletType_BULLET_NUKE_DOWN);
                                __p
                            };
                            if !(bullet).is_null() {
                                let mut start: u32 = (unsafe {
                                    Cell_Coord_83(
                                        (unsafe { XY_Cell_81((unsafe { Cell_X_79(cell) }), 0) }),
                                    )
                                });
                                (unsafe {
                                    BulletClass::Assign_Target(
                                        &raw mut (*bullet),
                                        (unsafe { As_Target_125(cell) }),
                                    )
                                });
                                (*bullet).Payback = std::ptr::null_mut();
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
                                (unsafe { Speak_101(VoxType_VOX_INCOMING_NUKE) });
                                (unsafe {
                                    Sound_Effect_126((VocType_VOC_NUKE_FIRE as i32), start)
                                });
                            }
                        }
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).set_IsTargettingMode( (false as u32));
                        }
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                            SuperClass::Discharged(&raw mut (*this).NukeStrike, _player)
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"NUKE".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                    if (unsafe { SuperClass::Is_Ready(&raw const (*this).AirStrike) }) {
                        let mut strike: i32 = 1;
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                        {
                            strike = (unsafe {
                                Bound_127(
                                    (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BuildLevel_21,
                                    ))
                                    .wrapping_div(3_u32))
                                        as i32),
                                    1,
                                    3,
                                )
                            });
                        } else {
                            strike = (unsafe {
                                Bound_127(
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerUnitCount_47,
                                    )) / (5)),
                                    1,
                                    3,
                                )
                            });
                        }
                        (unsafe {
                            Create_Air_Reinforcement_128(
                                this,
                                AircraftType_AIRCRAFT_A10,
                                strike,
                                MissionType_MISSION_HUNT,
                                (unsafe { As_Target_125(cell) }),
                                (0_u16),
                            )
                        });
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).set_IsTargettingMode( (false as u32));
                        }
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)));
                            SuperClass::Discharged(&raw mut (*this).AirStrike, _player)
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"AIR".as_ptr();
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        if (((*this).get_IsHuman() != 0) && (fired)) && (!(what).is_null()) {
            (unsafe { On_Achievement_Event_129(this, c"SUPERWEAPON_FIRED".as_ptr(), what) });
        }
        return (true);
    }
pub unsafe fn Place_Object(this: *mut Self, mut type_: RTTIType, mut cell: i16) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut tech: *mut TechnoClass = std::ptr::null_mut();
        let mut factory: *mut FactoryClass = std::ptr::null_mut();
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    if (((*this).AircraftFactory) != (-1_i32)) {
                        factory = (unsafe {
                            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Factories_52,
                                )),
                                (*this).AircraftFactory,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    if (((*this).InfantryFactory) != (-1_i32)) {
                        factory = (unsafe {
                            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Factories_52,
                                )),
                                (*this).InfantryFactory,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    if (((*this).UnitFactory) != (-1_i32)) {
                        factory = (unsafe {
                            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Factories_52,
                                )),
                                (*this).UnitFactory,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    if (((*this).BuildingFactory) != (-1_i32)) {
                        factory = (unsafe {
                            DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Factories_52,
                                )),
                                (*this).BuildingFactory,
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        if (!(factory).is_null()) && (unsafe { FactoryClass::Has_Completed(&raw mut (*factory)) }) {
            tech = (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
            if ((cell as i32) == (-1_i32)) {
                let mut pending: *mut TechnoClass =
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                if !(pending).is_null() {
                    let mut builder: *mut TechnoClass = (unsafe {
                        TechnoClass::Who_Can_Build_Me(&raw mut (*pending), false, false)
                    });
                    let mut object_type: *const TechnoTypeClass = (unsafe {
                        TechnoClass::Techno_Type_Class(&raw const (*(pending).cast_const()))
                    });
                    if (!(builder).is_null())
                        && (unsafe { TechnoClass::Exit_Object(&raw mut (*builder), pending) })
                    {
                        (unsafe { FactoryClass::Set_Is_Blocked(&raw mut (*factory), false) });
                        (unsafe { FactoryClass::Completed(&raw mut (*factory)) });
                        (unsafe { HouseClass::Abandon_Production(this, type_) });
                        if ((*this).get_IsHuman() != 0) {
                            if !(object_type).is_null() {
                                (unsafe {
                                    On_Achievement_Event_129(
                                        this,
                                        c"UNIT_CONSTRUCTED".as_ptr(),
                                        (*object_type).IniName.as_ptr(),
                                    )
                                });
                            }
                            if ((*pending).get_IsActive() != 0) {
                                (unsafe {
                                    On_Ping_130(
                                        (this).cast_const(),
                                        (unsafe {
                                            ObjectClass::Center_Coord(&raw const (*(pending as *const ObjectClass)))
                                        }),
                                    )
                                });
                            }
                        }
                    } else {
                        (unsafe { FactoryClass::Set_Is_Blocked(&raw mut (*factory), true) });
                        return (false);
                    }
                }
            } else {
                if !(tech).is_null() {
                    let mut builder: *mut TechnoClass =
                        (unsafe { TechnoClass::Who_Can_Build_Me(&raw mut (*tech), false, false) });
                    if !(builder).is_null() {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_BUILDING as i32))
                            || (unsafe {
                                BuildingClass::Passes_Proximity_Check(
                                    &raw mut (*(tech as *mut BuildingClass)),
                                    cell,
                                )
                            })
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_12(
                                    &raw mut (*builder),
                                    RadioMessageType_RADIO_HELLO,
                                    tech,
                                )
                            });
                            if (unsafe {
                                ObjectClass::Unlimbo_4(&raw mut (*(tech as *mut ObjectClass)),
                                    (unsafe { Cell_Coord_83(cell) }),
                                )
                            }) {
                                (unsafe { FactoryClass::Completed(&raw mut (*factory)) });
                                (unsafe { HouseClass::Abandon_Production(this, type_) });
                                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))
                                    == (this))
                                {
                                    (unsafe { Sound_Effect_131((VocType_VOC_SLAM as i32)) });
                                    (unsafe {
                                        MapClass::Set_Cursor_Shape_15(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_18,
                                            )),
                                            0,
                                        )
                                    });
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .PendingObjectPtr = std::ptr::null_mut();
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .PendingObject = std::ptr::null();
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .PendingHouse = HousesType_HOUSE_NONE;
                                }
                                return (true);
                            } else {
                                if ((this)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_20,
                                    )))
                                {
                                    (unsafe { Speak_101(VoxType_VOX_DEPLOY) });
                                }
                            }
                            (unsafe {
                                TechnoClass::Transmit_Message_13(
                                    &raw mut (*builder),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                    }
                    return (false);
                } else {
                    return (false);
                }
            }
        }
        return (true);
    }
pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut object: *mut BuildingClass,
    ) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
            && (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObject)
                .is_null())))
            && (!(builder).is_null()))
            && (!(object).is_null())
        {
            (unsafe { Unselect_All_132() });
            (unsafe {
                MapClass::Repair_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    0,
                )
            });
            (unsafe {
                MapClass::Sell_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    0,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObject = ((*object).Class as *const TechnoTypeClass);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingObjectPtr = (object as *mut TechnoClass);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).PendingHouse =
                (*(*this).Class).House;
            (unsafe {
                MapClass::Set_Cursor_Shape_16(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    (unsafe { TechnoClass::Occupy_List(&raw const (*(object as *const TechnoClass)), true) }),
                )
            });
            (unsafe {
                MapClass::Set_Cursor_Pos(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    ((unsafe { Coord_Cell_84((*builder).Coord) }) as u32),
                )
            });
            (unsafe { BuildingClass::Mark(&raw mut (*builder), MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Clobber_All(this: *mut Self) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_31,
                                )),
                                i,
                            )
                        }));
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                                i,
                            )
                        }));
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_30,
                                )),
                                i,
                            )
                        }));
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_BuildingClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                i,
                            )
                        }));
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_TeamTypeClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_75)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_75)),
                        i,
                    )
                })))
                .House as i32)
                    == ((*(*this).Class).House as i32))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TeamTypes_75,
                                )),
                                i,
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_27)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_27)),
                        i,
                    )
                })))
                .House as i32)
                    == ((*(*this).Class).House as i32))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_27,
                                )),
                                i,
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        {
            let mut __p = this;
            if !__p.is_null() {

                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
pub unsafe fn Add_Nuke_Piece(this: *mut Self, mut piece: i32) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((piece) == (-1_i32)) {
            piece = 1;
            if !((((*this).get_NukePieces() as i32) & (1)) != 0) {
                piece = 1;
            }
            if !((((*this).get_NukePieces() as i32) & (2)) != 0) {
                piece = 2;
            }
            if !((((*this).get_NukePieces() as i32) & (4)) != 0) {
                piece = 3;
            }
        }
        (*this).set_NukePieces( (((*this).get_NukePieces() as i32) | ((1) << ((piece) - (1)))) as u32);
    }
pub unsafe fn Detach(this: *mut Self, mut _a0: u16, mut _a1: bool) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
    }
pub unsafe fn Does_Enemy_Building_Exist(this: *const Self, mut btype: StructType) -> bool {
        (unsafe { HouseClass::Validate(this) });
        let mut bflag: i32 = (((1_i64) << (btype as i32)) as i32);
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut house: *mut HouseClass = (unsafe { HouseClass::As_Pointer(index) });
                    if ((!(house).is_null())
                        && (!(unsafe { HouseClass::Is_Ally_27(this, (house).cast_const()) })))
                        && ((((*house).BScan) & (bflag as u32)) != (0_u32))
                    {
                        return (true);
                    }
                }
                (unsafe {
                    let _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
        return (false);
    }
pub unsafe fn Suggest_New_Object(
        this: *const Self,
        mut objecttype: RTTIType,
    ) -> *const TechnoTypeClass {
        (unsafe { HouseClass::Validate(this) });
        let mut techno: *const TechnoTypeClass = std::ptr::null();
        if (!((*this).get_IsHuman() != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                != (GameEnum_GAME_NORMAL as i32))
        {
            'switch: {
                match { (objecttype as i32) } {
                    __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                    {
                        if (((*this).BuildAircraft as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                            return ((unsafe { AircraftTypeClass::As_Reference((*this).BuildAircraft) }) as *const TechnoTypeClass);
                        }
                        return std::ptr::null();
                    }
                    __v if __v == (RTTIType_RTTI_UNIT as i32)
                        || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                    {
                        if (((*this).BuildUnit as i32) != (UnitType_UNIT_NONE as i32)) {
                            return ((unsafe { UnitTypeClass::As_Reference((*this).BuildUnit) }) as *const TechnoTypeClass);
                        }
                        return std::ptr::null();
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                        || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                    {
                        if (((*this).BuildInfantry as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                            return ((unsafe { InfantryTypeClass::As_Reference((*this).BuildInfantry) }) as *const TechnoTypeClass);
                        }
                        return std::ptr::null();
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32)
                        || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                    {
                        if (((*this).BuildStructure as i32) != (StructType_STRUCT_NONE as i32)) {
                            return ((unsafe { BuildingTypeClass::As_Reference((*this).BuildStructure) }) as *const TechnoTypeClass);
                        }
                        return std::ptr::null();
                    }
                    _ => {}
                }
            };
            return std::ptr::null();
        }
        'switch: {
            match { (objecttype as i32) } {
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    if (((*this).CurUnits) < ((*this).MaxUnit)) {
                        if (((!((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)))
                                .Difficulty as i32)
                                == (DiffType_DIFF_EASY as i32))))
                            && (!((*this).get_IsHuman() != 0)))
                            && ((((*this).ActiveBScan as i64)
                                & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
                                != 0))
                            && (!((((*this).UScan as i64)
                                & ((1_i64) << (UnitType_UNIT_HARVESTER as i32)))
                                != 0))
                        {
                            techno = ((unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) }) as *const TechnoTypeClass);
                            if (((*techno).Scenario as u32)
                                <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21)))
                            {
                                break 'switch;
                            }
                            techno = std::ptr::null();
                        }
                        let mut counter: [i32; 22] = [0_i32; 22];
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                        {
                            {
                                let mut __tmp_9 = { (counter.as_mut_ptr() as *mut c_void) };
                                let mut byte_0 = __tmp_9 as *mut u8;
                                for offset in 0..::std::mem::size_of::<[i32; 22]>() {
                                    *byte_0.offset(offset as isize) = 0 as u8;
                                }
                                __tmp_9
                            };
                        } else {
                            {
                                let mut index: UnitType = UnitType_UNIT_FIRST;
                                'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                                    'for_body: {
                                        if (unsafe {
                                            let _house: HousesType = (*(*this).Class).House;
                                            HouseClass::Can_Build_34(this, index, _house)
                                        }) && (((*(unsafe {
                                            UnitTypeClass::As_Reference(index)
                                        }))
                                        .Level
                                            as u32)
                                            <= (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut BuildLevel_21,
                                            )))
                                        {
                                            counter[(index) as usize] = 16;
                                        } else {
                                            counter[(index) as usize] = 0;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut UnitType = &mut index;
                                        operator_post_inc_4(_value, 0)
                                    });
                                }
                            }
                        }
                        let mut index: i32 = 0_i32;
                        index = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_TeamClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Teams_26,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut tptr: *mut TeamClass = (*(unsafe {
                                    DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Teams_26,
                                        )),
                                        index,
                                    )
                                }));
                                if !(tptr).is_null() {
                                    let mut team: *const TeamTypeClass = (*tptr).Class;
                                    if (!((*tptr).get_IsFullStrength() != 0))
                                        && (((*team).House as i32)
                                            == ((*(*this).Class).House as i32))
                                    {
                                        {
                                            let mut subindex: i32 = 0;
                                            'loop__4: while ((subindex) < ((*team).ClassCount as i32))
                                            {
                                                'for_body_3: {
                                                    if (((unsafe {
                                                        AbstractTypeClass::What_Am_I(&raw const (*((*team).Class[(subindex) as usize] as *const AbstractTypeClass)))
                                                    })
                                                        as i32)
                                                        == (RTTIType_RTTI_UNITTYPE as i32))
                                                    {
                                                        counter[((*(((*team).Class
                                                            [(subindex) as usize])
                                                            as *const UnitTypeClass))
                                                            .Type)
                                                            as usize] = 1;
                                                    }
                                                }
                                                subindex.postfix_inc();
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
                                DynamicVectorClass_TeamTypeClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_75,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut team: *const TeamTypeClass = (*(unsafe {
                                    DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TeamTypes_75,
                                        )),
                                        index,
                                    )
                                }))
                                .cast_const();
                                if !(team).is_null() {
                                    if ((((*team).House as i32) == ((*(*this).Class).House as i32))
                                        && ((*team).get_IsPrebuilt() != 0))
                                        && ((!((*team).get_IsAutocreate() != 0))
                                            || ((*this).get_IsAlerted() != 0))
                                    {
                                        {
                                            let mut subindex: i32 = 0;
                                            'loop__5: while ((subindex) < ((*team).ClassCount as i32))
                                            {
                                                'for_body_4: {
                                                    if (((unsafe {
                                                        AbstractTypeClass::What_Am_I(&raw const (*((*team).Class[(subindex) as usize] as *const AbstractTypeClass)))
                                                    })
                                                        as i32)
                                                        == (RTTIType_RTTI_UNITTYPE as i32))
                                                    {
                                                        let mut subtype: i32 = ((*(((*team).Class
                                                            [(subindex) as usize])
                                                            as *const UnitTypeClass))
                                                            .Type
                                                            as i32);
                                                        counter[(subtype) as usize] = (if ((counter
                                                            [(subtype) as usize])
                                                            > ((*team).DesiredNum
                                                                [(subindex) as usize]
                                                                as i32))
                                                        {
                                                            (counter[(subtype) as usize])
                                                        } else {
                                                            ((*team).DesiredNum[(subindex) as usize]
                                                                as i32)
                                                        });
                                                    }
                                                }
                                                subindex.postfix_inc();
                                            }
                                        }
                                    }
                                }
                            }
                            index.postfix_inc();
                        }
                        {
                            let mut uindex: i32 = 0;
                            'loop_: while ((uindex)
                                < (unsafe {
                                    DynamicVectorClass_UnitClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Units_29,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut unit: *mut UnitClass = (*(unsafe {
                                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_29,
                                            )),
                                            uindex,
                                        )
                                    }));
                                    if (((!(unit).is_null()) && (!(!((*unit).Team).is_null())))
                                        && ((((*unit).House).cast_const()) == (this)))
                                        && ((((((*unit).Mission as i32)
                                            != (MissionType_MISSION_GUARD_AREA as i32))
                                            && (((*unit).Mission as i32)
                                                != (MissionType_MISSION_HUNT as i32)))
                                            && (((*unit).Mission as i32)
                                                != (MissionType_MISSION_STICKY as i32)))
                                            && (((*unit).Mission as i32)
                                                != (MissionType_MISSION_SLEEP as i32)))
                                    {
                                        counter[((*(*unit).Class).Type) as usize].postfix_dec();
                                    }
                                }
                                uindex.postfix_inc();
                            }
                        }
                        let mut bestval: i32 = -1_i32;
                        let mut bestcount: i32 = 0;
                        let mut bestlist: [UnitType; 22] = [(0 as c_char); 22];
                        {
                            let mut utype: UnitType = UnitType_UNIT_FIRST;
                            'loop_: while ((utype as i32) < (UnitType_UNIT_COUNT as i32)) {
                                'for_body: {
                                    if (((counter[(utype) as usize]) > (0))
                                        && (unsafe {
                                            let _house: HousesType = (*(*this).Class).House;
                                            HouseClass::Can_Build_34(this, utype, _house)
                                        }))
                                        && ((unsafe {
                                            TechnoTypeClass::Cost_Of(&raw const (*(unsafe { UnitTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                                        }) <= (unsafe { HouseClass::Available_Money(this) }))
                                    {
                                        if ((bestval) == (-1_i32))
                                            || ((bestval) < (counter[(utype) as usize]))
                                        {
                                            bestval = counter[(utype) as usize];
                                            bestcount = 0;
                                        }
                                        bestlist[(bestcount.postfix_inc()) as usize] = utype;
                                    }
                                }
                                (unsafe {
                                    let _value: *mut UnitType = &mut utype;
                                    operator_post_inc_4(_value, 0)
                                });
                            }
                        }
                        if (bestcount != 0) {
                            techno = ((unsafe {
                                UnitTypeClass::As_Reference(
                                    bestlist[(unsafe { Random_Pick_90(0, ((bestcount) - (1))) })
                                        as usize],
                                )
                            }) as *const TechnoTypeClass);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    if (((*this).CurUnits) < ((*this).MaxUnit)) {
                        let mut counter: [i32; 20] = [0_i32; 20];
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                        {
                            {
                                let mut __tmp_10 =
                                    { (counter.as_mut_ptr() as *mut c_void) };
                                let mut byte_0 = __tmp_10 as *mut u8;
                                for offset in 0..::std::mem::size_of::<[i32; 20]>() {
                                    *byte_0.offset(offset as isize) = 0 as u8;
                                }
                                __tmp_10
                            };
                        } else {
                            {
                                let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
                                'loop_: while ((index as i32)
                                    < (InfantryType_INFANTRY_COUNT as i32))
                                {
                                    'for_body: {
                                        if (unsafe {
                                            let _house: HousesType = (*(*this).Class).House;
                                            HouseClass::Can_Build_33(this, index, _house)
                                        }) && (((*(unsafe {
                                            InfantryTypeClass::As_Reference(index)
                                        }))
                                        .Level
                                            as u32)
                                            <= (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut BuildLevel_21,
                                            )))
                                        {
                                            counter[(index) as usize] = 16;
                                        } else {
                                            counter[(index) as usize] = 0;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut InfantryType = &mut index;
                                        operator_post_inc_5(_value, 0)
                                    });
                                }
                            }
                        }
                        let mut index: i32 = 0_i32;
                        index = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_TeamClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Teams_26,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut tptr: *mut TeamClass = (*(unsafe {
                                    DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Teams_26,
                                        )),
                                        index,
                                    )
                                }));
                                if !(tptr).is_null() {
                                    let mut team: *const TeamTypeClass = (*tptr).Class;
                                    if (((*team).get_IsReinforcable() != 0)
                                        || (!((*tptr).get_IsFullStrength() != 0)))
                                        && (((*team).House as i32)
                                            == ((*(*this).Class).House as i32))
                                    {
                                        {
                                            let mut subindex: i32 = 0;
                                            'loop__6: while ((subindex) < ((*team).ClassCount as i32))
                                            {
                                                'for_body_5: {
                                                    if (((unsafe {
                                                        AbstractTypeClass::What_Am_I(&raw const (*((*team).Class[(subindex) as usize] as *const AbstractTypeClass)))
                                                    })
                                                        as i32)
                                                        == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                                    {
                                                        counter[((*(((*team).Class
                                                            [(subindex) as usize])
                                                            as *const InfantryTypeClass))
                                                            .Type)
                                                            as usize] += (((*team).DesiredNum
                                                            [(subindex) as usize]
                                                            as i32)
                                                            + (1));
                                                    }
                                                }
                                                subindex.postfix_inc();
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
                                DynamicVectorClass_TeamTypeClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_75,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut team: *const TeamTypeClass = (*(unsafe {
                                    DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TeamTypes_75,
                                        )),
                                        index,
                                    )
                                }))
                                .cast_const();
                                if !(team).is_null() {
                                    if ((((*team).House as i32) == ((*(*this).Class).House as i32))
                                        && ((*team).get_IsPrebuilt() != 0))
                                        && ((!((*team).get_IsAutocreate() != 0))
                                            || ((*this).get_IsAlerted() != 0))
                                    {
                                        {
                                            let mut subindex: i32 = 0;
                                            'loop__7: while ((subindex) < ((*team).ClassCount as i32))
                                            {
                                                'for_body_6: {
                                                    if (((unsafe {
                                                        AbstractTypeClass::What_Am_I(&raw const (*((*team).Class[(subindex) as usize] as *const AbstractTypeClass)))
                                                    })
                                                        as i32)
                                                        == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                                    {
                                                        let mut subtype: i32 = ((*(((*team).Class
                                                            [(subindex) as usize])
                                                            as *const InfantryTypeClass))
                                                            .Type
                                                            as i32);
                                                        counter[(subtype) as usize] = (if ((counter
                                                            [(subtype) as usize])
                                                            > ((*team).DesiredNum
                                                                [(subindex) as usize]
                                                                as i32))
                                                        {
                                                            (counter[(subtype) as usize])
                                                        } else {
                                                            ((*team).DesiredNum[(subindex) as usize]
                                                                as i32)
                                                        });
                                                        counter[(subtype) as usize] = (if ((counter
                                                            [(subtype) as usize])
                                                            < (5))
                                                        {
                                                            (counter[(subtype) as usize])
                                                        } else {
                                                            (5)
                                                        });
                                                    }
                                                }
                                                subindex.postfix_inc();
                                            }
                                        }
                                    }
                                }
                            }
                            index.postfix_inc();
                        }
                        {
                            let mut uindex: i32 = 0;
                            'loop_: while ((uindex)
                                < (unsafe {
                                    DynamicVectorClass_InfantryClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Infantry_30,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut infantry: *mut InfantryClass = (*(unsafe {
                                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_30,
                                            )),
                                            uindex,
                                        )
                                    }));
                                    if (((!(infantry).is_null())
                                        && (!(!((*infantry).Team).is_null())))
                                        && ((((*infantry).House).cast_const()) == (this)))
                                        && ((((((*infantry).Mission as i32)
                                            != (MissionType_MISSION_GUARD_AREA as i32))
                                            && (((*infantry).Mission as i32)
                                                != (MissionType_MISSION_HUNT as i32)))
                                            && (((*infantry).Mission as i32)
                                                != (MissionType_MISSION_STICKY as i32)))
                                            && (((*infantry).Mission as i32)
                                                != (MissionType_MISSION_SLEEP as i32)))
                                    {
                                        counter[((*(*infantry).Class).Type) as usize].postfix_dec();
                                    }
                                }
                                uindex.postfix_inc();
                            }
                        }
                        let mut bestval: i32 = -1_i32;
                        let mut bestcount: i32 = 0;
                        let mut bestlist: [InfantryType; 20] = [(0 as c_char); 20];
                        {
                            let mut utype: InfantryType = InfantryType_INFANTRY_FIRST;
                            'loop_: while ((utype as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                                'for_body: {
                                    if (((counter[(utype) as usize]) > (0))
                                        && (unsafe {
                                            let _house: HousesType = (*(*this).Class).House;
                                            HouseClass::Can_Build_33(this, utype, _house)
                                        }))
                                        && ((unsafe {
                                            TechnoTypeClass::Cost_Of(&raw const (*(unsafe { InfantryTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                                        }) <= (unsafe { HouseClass::Available_Money(this) }))
                                    {
                                        if ((bestval) == (-1_i32))
                                            || ((bestval) < (counter[(utype) as usize]))
                                        {
                                            bestval = counter[(utype) as usize];
                                            bestcount = 0;
                                        }
                                        bestlist[(bestcount.postfix_inc()) as usize] = utype;
                                    }
                                }
                                (unsafe {
                                    let _value: *mut InfantryType = &mut utype;
                                    operator_post_inc_5(_value, 0)
                                });
                            }
                        }
                        if (bestcount != 0) {
                            techno = ((unsafe {
                                InfantryTypeClass::As_Reference(
                                    bestlist[(unsafe { Random_Pick_90(0, ((bestcount) - (1))) })
                                        as usize],
                                )
                            }) as *const TechnoTypeClass);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    if (((*this).CurBuildings) < ((*this).MaxBuilding)) {
                        let mut node: *mut BaseNodeClass = (unsafe {
                            BaseClass::Next_Buildable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_66)),
                            )
                        });
                        if !(node).is_null() {
                            techno = ((unsafe { BuildingTypeClass::As_Reference((*node).Type) }) as *const TechnoTypeClass);
                        }
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (techno);
    }
pub unsafe fn Flag_Remove(this: *mut Self, mut target: u16, mut set_home: bool) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut rc: bool = false;
        if (unsafe { Target_Legal_97(target) }) {
            let mut object: *mut UnitClass = (unsafe { As_Unit_104(target) });
            if !(object).is_null() {
                rc = (unsafe { UnitClass::Flag_Remove(&raw mut (*object)) });
                if (rc) && (((*this).FlagLocation as i32) == (target as i32)) {
                    (*this).FlagLocation = (0_u16);
                }
            } else {
                let mut cell: i16 = (unsafe { As_Cell_105(target) });
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        cell,
                    )
                }) {
                    rc = (unsafe {
                        CellClass::Flag_Remove(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    cell,
                                )
                            })),
                        )
                    });
                    if (rc) && (((*this).FlagLocation as i32) == (target as i32)) {
                        (*this).FlagLocation = (0_u16);
                    }
                }
            }
            if set_home {
                if ((*this).FlagHome != 0) {
                    (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            (*this).FlagHome,
                        )
                    }))
                    .Overlay = OverlayType_OVERLAY_NONE;
                    (unsafe {
                        MapClass::Flag_Cell(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            (*this).FlagHome,
                        )
                    });
                    (*this).FlagHome = 0_i16;
                }
            }
        }
        return (rc);
    }
pub unsafe fn Flag_Attach_14(this: *mut Self, mut cell: i16, mut set_home: bool) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut rc: bool = false;
        let mut clockwise: bool = false;
        let mut rot: FacingType = (0 as c_char);
        let mut fcounter: FacingType = (0 as c_char);
        clockwise = ((unsafe { IRandom_98(0, 1) }) != 0);
        if (unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                cell,
            )
        }) {
            (unsafe {
                let _target: u16 = (*this).FlagLocation;
                HouseClass::Flag_Remove(this, _target, set_home)
            });
            let mut newcell: i16 = cell;
            rc = (unsafe {
                CellClass::Flag_Place(
                    &raw mut (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            newcell,
                        )
                    })),
                    (*(*this).Class).House,
                )
            });
            if !(rc) {
                {
                    let mut dist: i32 = 1;
                    'loop_: while ((dist) < (32)) {
                        'for_body: {
                            if clockwise {
                                rot = ((unsafe {
                                    IRandom_98(
                                        (FacingType_FACING_N as i32),
                                        (FacingType_FACING_NW as i32),
                                    )
                                }) as FacingType);
                                fcounter = FacingType_FACING_N;
                                'loop__8: while ((fcounter as i32) <= (FacingType_FACING_NW as i32)) {
                                    'for_body_7: {
                                        newcell = (unsafe {
                                            Coord_Cell_84(
                                                (unsafe {
                                                    Coord_Move_85(
                                                        (unsafe { Cell_Coord_83(cell) }),
                                                        ((unsafe { Facing_Dir_133((rot as i32)) })
                                                            as i32),
                                                        ((dist) * (256)),
                                                    )
                                                }),
                                            )
                                        });
                                        if (unsafe {
                                            MapClass::In_Radar_9(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_18,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Flag_Place(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_18,
                                                        )),
                                                        newcell,
                                                    )
                                                })),
                                                (*(*this).Class).House,
                                            )
                                        }) {
                                            dist = 32;
                                            rc = true;
                                            break 'loop__8;
                                        }
                                        (unsafe {
                                            let _value: *mut FacingType = &mut rot;
                                            operator_post_inc_9(_value, 0)
                                        });
                                        if ((rot as i32) > (FacingType_FACING_NW as i32)) {
                                            rot = FacingType_FACING_N;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut fcounter;
                                        operator_post_inc_9(_value, 0)
                                    });
                                }
                            } else {
                                rot = ((unsafe {
                                    IRandom_98(
                                        (FacingType_FACING_N as i32),
                                        (FacingType_FACING_NW as i32),
                                    )
                                }) as FacingType);
                                fcounter = FacingType_FACING_NW;
                                'loop__9: while ((fcounter as i32) >= (FacingType_FACING_N as i32)) {
                                    'for_body_8: {
                                        newcell = (unsafe {
                                            Coord_Cell_84(
                                                (unsafe {
                                                    Coord_Move_85(
                                                        (unsafe { Cell_Coord_83(cell) }),
                                                        ((unsafe { Facing_Dir_133((rot as i32)) })
                                                            as i32),
                                                        ((dist) * (256)),
                                                    )
                                                }),
                                            )
                                        });
                                        if (unsafe {
                                            MapClass::In_Radar_9(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_18,
                                                )),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Flag_Place(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_18,
                                                        )),
                                                        newcell,
                                                    )
                                                })),
                                                (*(*this).Class).House,
                                            )
                                        }) {
                                            dist = 32;
                                            rc = true;
                                            break 'loop__9;
                                        }
                                        (unsafe {
                                            let _value: *mut FacingType = &mut rot;
                                            operator_post_dec_10(_value, 0)
                                        });
                                        if ((rot as i32) < (FacingType_FACING_N as i32)) {
                                            rot = FacingType_FACING_NW;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut fcounter;
                                        operator_post_dec_10(_value, 0)
                                    });
                                }
                            }
                        }
                        dist.postfix_inc();
                    }
                }
            }
            if rc {
                (*this).FlagLocation = (unsafe { As_Target_125(newcell) });
                if (set_home) || (((*this).FlagHome as i32) == (0)) {
                    (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            newcell,
                        )
                    }))
                    .Overlay = OverlayType_OVERLAY_FLAG_SPOT;
                    (*this).FlagHome = newcell;
                }
            } else if (((*this).FlagHome as i32) != (0)) {
                rc = (unsafe {
                    let _house: HousesType = (*(*this).Class).House;
                    CellClass::Flag_Place(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                (*this).FlagHome,
                            )
                        })),
                        _house,
                    )
                });
            }
            return (rc);
        }
        return (false);
    }
pub unsafe fn Flag_Attach_15(
        this: *mut Self,
        mut object: *mut UnitClass,
        mut set_home: bool,
    ) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if (!(object).is_null()) && (!((*object).get_IsInLimbo() != 0)) {
            (unsafe {
                let _target: u16 = (*this).FlagLocation;
                HouseClass::Flag_Remove(this, _target, set_home)
            });
            (unsafe { UnitClass::Flag_Attach(&raw mut (*object), (*(*this).Class).House) });
            (*this).FlagLocation = (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) });
            return (true);
        }
        return (false);
    }
pub unsafe fn MPlayer_Defeated(this: *mut Self) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut txt: [c_char; 80] = [(0 as c_char); 80];
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut k: i32 = 0_i32;
        let mut id: u8 = 0_u8;
        let mut house: HousesType = (0 as c_char);
        let mut hptr: *mut HouseClass = std::ptr::null_mut();
        let mut hptr2: *mut HouseClass = std::ptr::null_mut();
        let mut num_alive: i32 = 0_i32;
        let mut num_humans: i32 = 0_i32;
        let mut all_allies: i32 = 0_i32;
        let mut max_index: i32 = 0_i32;
        let mut max_count: i32 = 0_i32;
        let mut count: i32 = 0_i32;
        let mut score_index: [i32; 6] = [0_i32; 6];
        (*this).set_IsDefeated( (true as u32));
        if ((((*this).IQ) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).MaxIQ))
            && (!((*this).get_IsHuman() != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).IsComputerParanoid)
        {
            (unsafe { HouseClass::Computer_Paranoid() });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsCaptureTheFlag() != 0) {
            if ((*this).FlagLocation != 0) {
                (unsafe {
                    let _target: u16 = (*this).FlagLocation;
                    HouseClass::Flag_Remove(this, _target, true)
                });
            } else {
                if ((*this).FlagHome != 0) {
                    (unsafe {
                        let _target: u16 = ((*this).FlagHome as u16);
                        HouseClass::Flag_Remove(this, _target, true)
                    });
                }
            }
        }
        (unsafe { SuperClass::Remove(&raw mut (*this).IonCannon, true) });
        (unsafe { SuperClass::Remove(&raw mut (*this).AirStrike, true) });
        (unsafe { SuperClass::Remove(&raw mut (*this).NukeStrike, true) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20)) == (this)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerObiWan_48)) = 1;
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_59)),
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    true,
                )
            });
            (unsafe {
                cnc_sprintf(
                    txt.as_mut_ptr(),
                    (unsafe { Text_String_102(298) }),
                    Box::new([
                        CrtArg::Str(((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_44)).as_mut_ptr()).cast_const()),
                    ]),
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    false,
                )
            });
            let mut timeout: i32 = 600;
            (unsafe {
                On_Defeated_Message_134(
                    (txt.as_mut_ptr()).cast_const(),
                    (((timeout as f32) * (60_f32)) / (((15) * (60)) as f32)),
                )
            });
        } else {
            if ((*this).get_IsHuman() != 0) {
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        (unsafe { Text_String_102(298) }),
                        Box::new([CrtArg::Str(unsafe { Text_String_102(691) })]),
                    )
                });
                id = 0_u8;
                i = 0;
                'loop_: while ((i)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_46)))
                {
                    'for_body: {
                        house = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_42))
                            [(i) as usize];
                        if ((unsafe { HouseClass::As_Pointer(house) }) == (this)) {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr(),
                                    (unsafe { Text_String_102(298) }),
                                    Box::new([CrtArg::Str(((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_43))[(i) as usize].as_mut_ptr()).cast_const())]),
                                )
                            });
                            id = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_41))
                                [(i) as usize];
                        }
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    MessagesClass::Add_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_67)),
                        (txt.as_mut_ptr()).cast_const(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_40))
                            [(unsafe { MPlayerID_To_ColorIndex_135((id as i32)) }) as usize],
                        (((TextPrintType_TPF_6PT_GRAD as i32)
                            | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                            | (TextPrintType_TPF_FULLSHADOW as i32)),
                        600,
                        0,
                        0,
                    )
                });
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        false,
                    )
                });
            }
        }
        num_alive = 0;
        num_humans = 0;
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_45))) {
            'for_body: {
                hptr = (unsafe {
                    HouseClass::As_Pointer((((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType))
                });
                if (!(hptr).is_null()) && (((*hptr).get_IsDefeated() as i32) == (0)) {
                    if ((*hptr).get_IsHuman() != 0) {
                        num_humans.postfix_inc();
                    }
                    num_alive.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        all_allies = 1;
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_45))) {
            'for_body: {
                hptr = (unsafe {
                    HouseClass::As_Pointer((((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType))
                });
                if (!(!(hptr).is_null())) || ((*hptr).get_IsDefeated() != 0) {
                    break 'for_body;
                }
                j = 0;
                'loop__10: while ((j)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_45)))
                {
                    'for_body_9: {
                        hptr2 = (unsafe {
                            HouseClass::As_Pointer(
                                (((HousesType_HOUSE_MULTI1 as i32) + (j)) as HousesType),
                            )
                        });
                        if !(!(hptr2).is_null()) {
                            break 'for_body_9;
                        }
                        if (!((*hptr2).get_IsDefeated() != 0))
                            && (!(unsafe {
                                HouseClass::Is_Ally_27(
                                    &raw const (*(hptr).cast_const()),
                                    (hptr2).cast_const(),
                                )
                            }))
                        {
                            all_allies = 0;
                            break 'loop__10;
                        }
                    }
                    j.postfix_inc();
                }
                if !(all_allies != 0) {
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if (all_allies != 0) {
            num_alive = 1;
        }
        if ((num_alive) == (1)) || ((num_humans) == (0)) {
            if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))).get_IsDefeated() != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_37)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_36)) = true;
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_46)))
            {
                'for_body: {
                    score_index[(i) as usize] = -1_i32;
                    j = 0;
                    'loop__11: while ((j)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNumScores_49)))
                    {
                        'for_body_10: {
                            if !((unsafe {
                                stricmp_136(
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerNames_43,
                                    ))[(i) as usize]
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerScore_55,
                                    ))[(j) as usize]
                                        .Name
                                        .as_mut_ptr())
                                    .cast_const(),
                                )
                            }) != 0)
                            {
                                score_index[(i) as usize] = j;
                                break 'loop__11;
                            }
                        }
                        j.postfix_inc();
                    }
                    if ((score_index[(i) as usize]) == (-1_i32)) {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNumScores_49))
                            < (8))
                        {
                            score_index[(i) as usize] = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerNumScores_49,
                            ));
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNumScores_49))
                                .postfix_inc();
                        } else {
                            max_index = 0;
                            max_count = 0;
                            j = 0;
                            'loop__12: while ((j)
                                < (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerNumScores_49,
                                )))
                            {
                                'for_body_11: {
                                    count = 0;
                                    k = ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerNumScores_49,
                                    )) - (1));
                                    'loop__13: while ((k) >= (0)) {
                                        'for_body_12: {
                                            if (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerScore_55,
                                            ))[(j) as usize]
                                                .Kills
                                                [(k) as usize])
                                                == (-1_i32))
                                            {
                                                count.postfix_inc();
                                            } else {
                                                break 'loop__13;
                                            }
                                        }
                                        k.postfix_dec();
                                    }
                                    if ((count) > (max_count)) {
                                        max_count = count;
                                        max_index = j;
                                    }
                                }
                                j.postfix_inc();
                            }
                            score_index[(i) as usize] = max_index;
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                            [(score_index[(i) as usize]) as usize]
                            .Wins = 0;
                        (unsafe {
                            let ___dest: *mut c_char =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                    [(score_index[(i) as usize]) as usize]
                                    .Name
                                    .as_mut_ptr();
                            let ___src: *const c_char =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_43))
                                    [(i) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                            cnc_strcpy(___dest, ___src)
                        });
                        j = 0;
                        'loop__14: while ((j) < (4)) {
                            'for_body_13: {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                    [(score_index[(i) as usize]) as usize]
                                    .Kills[(j) as usize] = -1_i32;
                            }
                            j.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                        [(score_index[(i) as usize]) as usize]
                        .Kills[(*std::cell::LazyCell::force_mut(
                        &mut *&raw mut MPlayerCurGame_51,
                    )) as usize] = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                        [(score_index[(i) as usize]) as usize]
                        .Color = (unsafe {
                        MPlayerID_To_ColorIndex_135(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_41))
                                [(i) as usize] as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_46)))
            {
                'for_body: {
                    hptr = (unsafe {
                        HouseClass::As_Pointer(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_42))
                                [(i) as usize],
                        )
                    });
                    if !((*hptr).get_IsDefeated() != 0) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                            [(score_index[(i) as usize]) as usize]
                            .Wins
                            .postfix_inc();
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerWinner_50)) =
                            score_index[(i) as usize];
                    }
                    house = HousesType_HOUSE_FIRST;
                    'loop__15: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                        'for_body_14: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                [(score_index[(i) as usize]) as usize]
                                .Kills[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCurGame_51,
                            )) as usize] =
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                    [(score_index[(i) as usize]) as usize]
                                    .Kills
                                    [(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerCurGame_51,
                                    )) as usize] as u32)
                                    .wrapping_add((*hptr).UnitsKilled[(house) as usize]))
                                    as i32;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                [(score_index[(i) as usize]) as usize]
                                .Kills[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCurGame_51,
                            )) as usize] =
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScore_55))
                                    [(score_index[(i) as usize]) as usize]
                                    .Kills
                                    [(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerCurGame_51,
                                    )) as usize] as u32)
                                    .wrapping_add((*hptr).BuildingsKilled[(house) as usize]))
                                    as i32;
                        }
                        (unsafe {
                            let _value: *mut HousesType = &mut house;
                            operator_post_inc_2(_value, 0)
                        });
                    }
                }
                i.postfix_inc();
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                == (GameEnum_GAME_IPX as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
                    == (GameEnum_GAME_INTERNET as i32))
            {
                i = 0;
                'loop_: while ((unsafe {
                    IPXManagerClass::Num_Connections(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_58)),
                    )
                }) != 0)
                    && ((i.postfix_inc()) < (1000))
                {
                    id = ((unsafe {
                        IPXManagerClass::Connection_ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_58)),
                            0,
                        )
                    }) as u8);
                    (unsafe {
                        IPXManagerClass::Delete_Connection(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_58)),
                            (id as i32),
                        )
                    });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_46)) = 0;
            }
        }
    }
pub unsafe fn Blowup_All(this: *mut Self) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        let mut i: i32 = 0_i32;
        let mut damage: i32 = 0_i32;
        let mut uptr: *mut UnitClass = std::ptr::null_mut();
        let mut iptr: *mut InfantryClass = std::ptr::null_mut();
        let mut bptr: *mut BuildingClass = std::ptr::null_mut();
        let mut count: i32 = 0_i32;
        let mut warhead: WarheadType = (0 as c_char);
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    uptr = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                            i,
                        )
                    }));
                    count = 0;
                    'loop__16: while ((*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                            i,
                        )
                    })) == (uptr))
                        && ((*uptr).Strength != 0)
                    {
                        damage = 32767;
                        (unsafe {
                            Explosion_Damage_137(
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(uptr as *const ObjectClass))) }),
                                damage,
                                std::ptr::null_mut(),
                                WarheadType_WARHEAD_HE,
                            )
                        });
                        count.postfix_inc();
                        if ((count) > (5)) {
                            {
                                let mut __p = uptr;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            break;
                        }
                    }
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    let mut aptr: *mut AircraftClass = (*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                            i,
                        )
                    }));
                    damage = 32767;
                    (unsafe {
                        TechnoClass::Take_Damage(&raw mut (*(aptr as *mut TechnoClass)),
                            damage,
                            0,
                            WarheadType_WARHEAD_HE,
                            std::ptr::null_mut(),
                            false,
                        )
                    });
                    if !((*aptr).get_IsActive() != 0) {
                        i.postfix_dec();
                    }
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_BuildingClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    bptr = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            i,
                        )
                    }));
                    count = 0;
                    (*bptr).set_IsSurvivorless( (true as u32));
                    'loop__17: while ((*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            i,
                        )
                    })) == (bptr))
                        && ((*bptr).Strength != 0)
                    {
                        damage = 32767;
                        (unsafe {
                            Explosion_Damage_137(
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(bptr as *const ObjectClass))) }),
                                damage,
                                std::ptr::null_mut(),
                                WarheadType_WARHEAD_HE,
                            )
                        });
                        count.postfix_inc();
                        if ((count) > (5)) {
                            {
                                let mut __p = bptr;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            break;
                        }
                    }
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    iptr = (*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                            i,
                        )
                    }));
                    count = 0;
                    'loop__18: while ((*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                            i,
                        )
                    })) == (iptr))
                        && ((*iptr).Strength != 0)
                    {
                        damage = 32767;
                        warhead = ((unsafe {
                            IRandom_98(
                                (WarheadType_WARHEAD_SA as i32),
                                (WarheadType_WARHEAD_FIRE as i32),
                            )
                        }) as WarheadType);
                        (unsafe {
                            Explosion_Damage_137(
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(iptr as *const ObjectClass))) }),
                                damage,
                                std::ptr::null_mut(),
                                warhead,
                            )
                        });
                        if ((*iptr).get_IsActive() != 0) {
                            damage = 32767;
                            (unsafe {
                                TechnoClass::Take_Damage(&raw mut (*(iptr as *mut TechnoClass)),
                                    damage,
                                    0,
                                    warhead,
                                    std::ptr::null_mut(),
                                    false,
                                )
                            });
                        }
                        count.postfix_inc();
                        if ((count) > (5)) {
                            {
                                let mut __p = iptr;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            break;
                        }
                    }
                }
            }
            i.postfix_inc();
        }
    }
pub unsafe fn Flag_To_Die(this: *mut Self) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((!((*this).get_IsToWin() != 0)) && (!((*this).get_IsToDie() != 0))) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToDie( (true as u32));
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_35)) {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                    (*this).BorrowedTime = _arg0;
                });
            } else {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (1)));
                    (*this).BorrowedTime = _arg0;
                });
            }
        }
        return (((*this).get_IsToDie()) != 0);
    }
pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((!((*this).get_IsToWin() != 0)) && (!((*this).get_IsToDie() != 0))) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToWin( (true as u32));
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_35)) {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                    (*this).BorrowedTime = _arg0;
                });
            } else {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (1)));
                    (*this).BorrowedTime = _arg0;
                });
            }
        }
        return (((*this).get_IsToWin()) != 0);
    }
pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        (*this).set_IsToWin( (false as u32));
        if (!((*this).get_IsToDie() != 0)) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToLose( (true as u32));
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_35)) {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                    (*this).BorrowedTime = _arg0;
                });
            } else {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (1)));
                    (*this).BorrowedTime = _arg0;
                });
            }
        }
        return (((*this).get_IsToLose()) != 0);
    }
pub unsafe fn Init_Data(
        this: *mut Self,
        mut color: PlayerColorType,
        mut house: HousesType,
        mut credits: i32,
    ) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        (*this).Credits = {
            (*this).InitialCredits = credits;
            (*this).InitialCredits
        };
        (*this).VisibleCredits.Current = (*this).Credits;
        (*this).ActLike = house;
        (*this).RemapColor = color;
        'switch: {
            match { (color as i32) } {
                __v if __v == (PlayerColorType_REMAP_GOLD as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapGold_63)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 157_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 5_u8;
                    break 'switch;
                }
                __v if __v == (PlayerColorType_REMAP_RED as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapRed_60)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 123_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 127_u8;
                    break 'switch;
                }
                __v if __v == (PlayerColorType_REMAP_LTBLUE as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapLtBlue_61)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 135_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 2_u8;
                    break 'switch;
                }
                __v if __v == (PlayerColorType_REMAP_ORANGE as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapOrange_65)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 26_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 24_u8;
                    break 'switch;
                }
                __v if __v == (PlayerColorType_REMAP_GREEN as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapGreen_62)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 167_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 159_u8;
                    break 'switch;
                }
                __v if __v == (PlayerColorType_REMAP_BLUE as i32) => {
                    (*this).RemapTable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapBlue_64)).as_ptr();
                    (*(&raw const (*(*this).Class).Color).cast_mut()) = 203_u8;
                    (*(&raw const (*(*this).Class).BrightColor).cast_mut()) = 201_u8;
                    break 'switch;
                }
                _ => {}
            }
        };
    }
pub unsafe fn Power_Fraction(this: *const Self) -> i32 {
        (unsafe { HouseClass::Validate(this) });
        if ((*this).Power != 0) {
            if ((*this).Drain != 0) {
                return ((unsafe {
                    let _base: u32 = ((*this).Drain as u32);
                    let _cardinal: u32 = ((*this).Power as u32);
                    Cardinal_To_Fixed_94(_base, _cardinal)
                }) as i32);
            } else {
                return (256);
            }
        }
        return (0);
    }
pub unsafe fn Has_Nuke_Device(this: *mut Self) -> bool {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            || (!((*this).get_IsHuman() != 0))
        {
            return (true);
        }
        return ((((*this).get_NukePieces() as i32) & (7)) == (7));
    }
pub unsafe fn Sell_Wall(this: *mut Self, mut cell: i16) {
        (unsafe { HouseClass::Validate((this).cast_const()) });
        if ((cell as u32) > (0_u32)) {
            let mut overlay: OverlayType = (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    cell,
                )
            }))
            .Overlay;
            if ((overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
                && (((*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        cell,
                    )
                }))
                .Owner as i32)
                    == ((*(*this).Class).House as i32))
            {
                let optr: *const OverlayTypeClass =
                    (unsafe { OverlayTypeClass::As_Reference(overlay) });
                if ((*optr).get_IsWall() != 0) {
                    let mut btype: *const BuildingTypeClass = std::ptr::null();
                    'switch: {
                        match { (overlay as i32) } {
                            __v if __v == (OverlayType_OVERLAY_SANDBAG_WALL as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_SANDBAG_WALL)
                                });
                                break 'switch;
                            }
                            __v if __v == (OverlayType_OVERLAY_CYCLONE_WALL as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_CYCLONE_WALL)
                                });
                                break 'switch;
                            }
                            __v if __v == (OverlayType_OVERLAY_BRICK_WALL as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_BRICK_WALL)
                                });
                                break 'switch;
                            }
                            __v if __v == (OverlayType_OVERLAY_BARBWIRE_WALL as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_BARBWIRE_WALL)
                                });
                                break 'switch;
                            }
                            __v if __v == (OverlayType_OVERLAY_WOOD_WALL as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_WOOD_WALL)
                                });
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    if (!((btype).is_null())) && (!((*btype).get_IsUnsellable() != 0)) {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_20))
                            == (this))
                        {
                            (unsafe { Sound_Effect_131((VocType_VOC_CASHTURN as i32)) });
                        }
                        (unsafe {
                            HouseClass::Refund_Money(
                                this,
                                (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(btype as *const TechnoTypeClass))) }) / (2))
                                    as u32),
                            )
                        });
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                cell,
                            )
                        }))
                        .Overlay = OverlayType_OVERLAY_NONE;
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                cell,
                            )
                        }))
                        .OverlayData = 0_u8;
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                                cell,
                            )
                        }))
                        .Owner = HousesType_HOUSE_NONE;
                        (unsafe {
                            CellClass::Wall_Update(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                            )
                        });
                        let mut ncell: *mut CellClass = (unsafe {
                            CellClass::Adjacent_Cell(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                                FacingType_FACING_N,
                            )
                        });
                        if !(ncell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ncell)) });
                        }
                        let mut wcell: *mut CellClass = (unsafe {
                            CellClass::Adjacent_Cell(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                                FacingType_FACING_W,
                            )
                        });
                        if !(wcell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*wcell)) });
                        }
                        let mut scell: *mut CellClass = (unsafe {
                            CellClass::Adjacent_Cell(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                                FacingType_FACING_S,
                            )
                        });
                        if !(scell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*scell)) });
                        }
                        let mut ecell: *mut CellClass = (unsafe {
                            CellClass::Adjacent_Cell(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                                FacingType_FACING_E,
                            )
                        });
                        if !(ecell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ecell)) });
                        }
                        (unsafe {
                            CellClass::Recalc_Attributes(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                            )
                        });
                        (unsafe {
                            CellClass::Redraw_Objects(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_18,
                                        )),
                                        cell,
                                    )
                                })),
                            )
                        });
                        (unsafe {
                            ObjectClass::Detach_This_From_All(
                                (unsafe { As_Target_125(cell) }),
                                true,
                            )
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Check_Pertinent_Structures(this: *mut Self) {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).get_IsEarlyWin() != 0) {
            return;
        }
        if (((*this).get_IsToDie() != 0) || ((*this).get_IsToWin() != 0)) || ((*this).get_IsToLose() != 0) {
            return;
        }
        if ((*this).get_IsDefeated() != 0) {
            return;
        }
        let mut any_good_buildings: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            index,
                        )
                    }));
                    if ((!(b).is_null()) && ((*b).get_IsActive() != 0)) && (((*b).House) == (this)) {
                        if !((*(*b).Class).get_IsWall() != 0) {
                            if (!((*b).get_IsInLimbo() != 0)) && (((*b).Strength as i32) > (0)) {
                                any_good_buildings = true;
                                break 'loop_;
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(any_good_buildings) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        )
                    }))
                {
                    'for_body: {
                        let mut unit: *mut UnitClass = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                                index,
                            )
                        }));
                        if (((!(unit).is_null()) && ((*unit).get_IsActive() != 0))
                            && (unsafe {
                                UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_MCV)
                            }))
                            && (((*unit).House) == (this))
                        {
                            if (!((*unit).get_IsInLimbo() != 0)) && (((*unit).Strength as i32) > (0)) {
                                any_good_buildings = true;
                                break 'loop_;
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if !(any_good_buildings) {
            (unsafe { HouseClass::Flag_To_Die(this) });
        }
    }
pub unsafe fn Init_Unit_Trackers(this: *mut Self) {
        (*this).AircraftTotals = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (AircraftType_AIRCRAFT_COUNT as i32));
            __p
        };
        (*this).InfantryTotals = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (InfantryType_INFANTRY_COUNT as i32));
            __p
        };
        (*this).UnitTotals = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (UnitType_UNIT_COUNT as i32));
            __p
        };
        (*this).BuildingTotals = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
            __p
        };
        (*this).DestroyedAircraft = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (AircraftType_AIRCRAFT_COUNT as i32));
            __p
        };
        (*this).DestroyedInfantry = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (InfantryType_INFANTRY_COUNT as i32));
            __p
        };
        (*this).DestroyedUnits = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (UnitType_UNIT_COUNT as i32));
            __p
        };
        (*this).DestroyedBuildings = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
            __p
        };
        (*this).CapturedBuildings = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
            __p
        };
        (*this).TotalCrates = {
            let mut __p: *mut UnitTrackerClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitTrackerClass::construct_1(__p, 15);
            __p
        };
    }
pub unsafe fn Free_Unit_Trackers(this: *mut Self) {
        if !((*this).AircraftTotals).is_null() {
            {
                let mut __p = (*this).AircraftTotals;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).AircraftTotals = std::ptr::null_mut();
        }
        if !((*this).InfantryTotals).is_null() {
            {
                let mut __p = (*this).InfantryTotals;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).InfantryTotals = std::ptr::null_mut();
        }
        if !((*this).UnitTotals).is_null() {
            {
                let mut __p = (*this).UnitTotals;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).UnitTotals = std::ptr::null_mut();
        }
        if !((*this).BuildingTotals).is_null() {
            {
                let mut __p = (*this).BuildingTotals;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).BuildingTotals = std::ptr::null_mut();
        }
        if !((*this).DestroyedAircraft).is_null() {
            {
                let mut __p = (*this).DestroyedAircraft;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).DestroyedAircraft = std::ptr::null_mut();
        }
        if !((*this).DestroyedInfantry).is_null() {
            {
                let mut __p = (*this).DestroyedInfantry;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).DestroyedInfantry = std::ptr::null_mut();
        }
        if !((*this).DestroyedUnits).is_null() {
            {
                let mut __p = (*this).DestroyedUnits;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).DestroyedUnits = std::ptr::null_mut();
        }
        if !((*this).DestroyedBuildings).is_null() {
            {
                let mut __p = (*this).DestroyedBuildings;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).DestroyedBuildings = std::ptr::null_mut();
        }
        if !((*this).CapturedBuildings).is_null() {
            {
                let mut __p = (*this).CapturedBuildings;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).CapturedBuildings = std::ptr::null_mut();
        }
        if !((*this).TotalCrates).is_null() {
            {
                let mut __p = (*this).TotalCrates;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).TotalCrates = std::ptr::null_mut();
        }
    }
pub unsafe fn Suggest_New_Building(this: *const Self) -> *const BuildingTypeClass {
        if (((*this).BuildStructure as i32) != (StructType_STRUCT_NONE as i32)) {
            return ((unsafe { BuildingTypeClass::As_Reference((*this).BuildStructure) }));
        }
        return std::ptr::null();
    }
pub unsafe fn Find_Building(
        this: *const Self,
        mut type_: StructType,
        mut zone: ZoneType,
    ) -> *mut BuildingClass {
        if (((*this).BQuantity[(type_) as usize]) > (0)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }));
                        if (((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0)))
                            && ((((*b).House).cast_const()) == (this)))
                            && (unsafe { BuildingClass::operator_eq(&raw const (*b), type_) })
                        {
                            if ((zone as i32) == (ZoneType_ZONE_NONE as i32))
                                || (((unsafe { HouseClass::Which_Zone_114(this, (b as *const ObjectClass)) }) as i32)
                                    == (zone as i32))
                            {
                                return (b);
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Find_Build_Location(this: *const Self, mut building: *mut BuildingClass) -> u32 {
        let mut zonerating: [i32; 5] = [0_i32; 5];
        let mut zoneinfo: anon_141 = anon_141 {
            AntiAir: 0,
            AntiArmor: 0,
            AntiInfantry: 0,
        };
        let mut antiair: i32 =
            (unsafe { BuildingClass::Anti_Air(&raw const (*(building).cast_const())) });
        let mut antiarmor: i32 =
            (unsafe { BuildingClass::Anti_Armor(&raw const (*(building).cast_const())) });
        let mut antiinfantry: i32 =
            (unsafe { BuildingClass::Anti_Infantry(&raw const (*(building).cast_const())) });
        let mut adj: bool = true;
        if ((antiair != 0) || (antiarmor != 0)) || (antiinfantry != 0) {
            adj = false;
        }
        let mut z: ZoneType = (0 as c_char);
        z = ZoneType_ZONE_NORTH;
        'loop_: while ((z as i32) < (ZoneType_ZONE_COUNT as i32)) {
            'for_body: {
                zoneinfo.AntiAir += (*this).ZoneInfo[(z) as usize].AirDefense;
                zoneinfo.AntiArmor += (*this).ZoneInfo[(z) as usize].ArmorDefense;
                zoneinfo.AntiInfantry += (*this).ZoneInfo[(z) as usize].InfantryDefense;
            }
            (unsafe {
                let _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        zoneinfo.AntiAir /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        zoneinfo.AntiArmor /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        zoneinfo.AntiInfantry /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        {
            let mut __tmp_11 =
                { ((&mut zonerating[(0) as usize] as *mut i32) as *mut c_void) };
            let mut byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 5]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_11
        };
        z = ZoneType_ZONE_FIRST;
        'loop_: while ((z as i32) < (ZoneType_ZONE_COUNT as i32)) {
            'for_body: {
                let mut diff: i32 = 0_i32;
                diff = ((zoneinfo.AntiAir) - ((*this).ZoneInfo[(z) as usize].AirDefense));
                if ((z as i32) == (ZoneType_ZONE_CORE as i32)) {
                    diff /= 2;
                }
                if ((diff) > (0)) {
                    zonerating[(z) as usize] += (if ((antiair) < (diff)) {
                        (antiair)
                    } else {
                        (diff)
                    });
                }
                diff = ((zoneinfo.AntiArmor) - ((*this).ZoneInfo[(z) as usize].ArmorDefense));
                if ((z as i32) == (ZoneType_ZONE_CORE as i32)) {
                    diff /= 2;
                }
                if ((diff) > (0)) {
                    zonerating[(z) as usize] += (if ((antiarmor) < (diff)) {
                        (antiarmor)
                    } else {
                        (diff)
                    });
                }
                diff = ((zoneinfo.AntiInfantry) - ((*this).ZoneInfo[(z) as usize].InfantryDefense));
                if ((z as i32) == (ZoneType_ZONE_CORE as i32)) {
                    diff /= 2;
                }
                if ((diff) > (0)) {
                    zonerating[(z) as usize] += (if ((antiinfantry) < (diff)) {
                        (antiinfantry)
                    } else {
                        (diff)
                    });
                }
            }
            (unsafe {
                let _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        let mut zone: ZoneType =
            (unsafe { Random_Pick_88(ZoneType_ZONE_FIRST, ZoneType_ZONE_WEST) });
        let mut largest: i32 = 0;
        z = ZoneType_ZONE_FIRST;
        'loop_: while ((z as i32) < (ZoneType_ZONE_COUNT as i32)) {
            'for_body: {
                if ((zonerating[(z) as usize]) > (largest)) {
                    zone = z;
                    largest = zonerating[(z) as usize];
                }
            }
            (unsafe {
                let _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        let mut zcell: i16 = (unsafe { HouseClass::Find_Cell_In_Zone(this, (building as *const TechnoClass), zone) });
        if (zcell != 0) {
            return (unsafe { Cell_Coord_83(zcell) });
        };
        let mut start: i32 = (unsafe {
            Random_Pick_90(
                0_i32,
                (((((::std::mem::size_of::<[ZoneType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<ZoneType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        });
        {
            let mut zz: i32 = 0;
            'loop_: while ((zz as usize)
                < ((::std::mem::size_of::<[ZoneType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<ZoneType>() as usize))))
            {
                'for_body: {
                    let mut tryzone: ZoneType =
                        (*_zones_142_get_mut())[((((zz)
                            + (start))
                            as usize)
                            .wrapping_rem(
                                (((::std::mem::size_of::<[ZoneType; 5]>() as usize)
                                    .wrapping_div((::std::mem::size_of::<ZoneType>() as usize)))
                                    as usize),
                            ))];
                    zcell = (unsafe { HouseClass::Find_Cell_In_Zone(this, (building as *const TechnoClass), tryzone) });
                    if (zcell != 0) {
                        return ((zcell) as u32);
                    }
                }
                zz.postfix_inc();
            }
        }
        return (0_u32);
    }
pub unsafe fn Recalc_Center(this: *mut Self) {
        (*this).Center = 0_u32;
        (*this).Radius = 0;
        {
            let mut zone: ZoneType = ZoneType_ZONE_FIRST;
            'loop_: while ((zone as i32) < (ZoneType_ZONE_COUNT as i32)) {
                'for_body: {
                    (*this).ZoneInfo[(zone) as usize].AirDefense = 0;
                    (*this).ZoneInfo[(zone) as usize].ArmorDefense = 0;
                    (*this).ZoneInfo[(zone) as usize].InfantryDefense = 0;
                }
                (unsafe {
                    let _value: *mut ZoneType = &mut zone;
                    operator_post_inc_7(_value, 0)
                });
            }
        }
        if (((*this).CurBuildings) > (0_u32)) {
            let mut x: i32 = 0;
            let mut y: i32 = 0;
            let mut count: i32 = 0;
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *const BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                            index,
                        )
                    }))
                    .cast_const();
                    if (((!((b).is_null())) && (!((*b).get_IsInLimbo() != 0)))
                        && (((*b).House as *mut HouseClass) == (this)))
                        && (((*b).Strength as i32) > (0))
                    {
                        let mut weight: i32 =
                            (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*((*b).Class as *const TechnoTypeClass))) })
                                / (1000))
                                + (1));
                        {
                            let mut i: i32 = 0;
                            'loop__19: while ((i) < (weight)) {
                                'for_body_15: {
                                    x += (unsafe {
                                        Coord_X_77(
                                            (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                        )
                                    });
                                    y += (unsafe {
                                        Coord_Y_78(
                                            (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                        )
                                    });
                                    count.postfix_inc();
                                }
                                i.postfix_inc();
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
            if ((count) > (0)) {
                x /= count;
                y /= count;
                (*this).Center = (unsafe { XY_Coord_82(x, y) });
            }
            if ((count) > (1)) {
                let mut radius: i32 = 0;
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *const BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }))
                        .cast_const();
                        if (((!((b).is_null())) && (!((*b).get_IsInLimbo() != 0)))
                            && (((*b).House as *mut HouseClass) == (this)))
                            && (((*b).Strength as i32) > (0))
                        {
                            radius += (unsafe {
                                Distance_143(
                                    (*this).Center,
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
                (*this).Radius = (if (((radius) / (count)) > ((2) * (256))) {
                    ((radius) / (count))
                } else {
                    ((2) * (256))
                });
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *const BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }))
                        .cast_const();
                        if (((!((b).is_null())) && (!((*b).get_IsInLimbo() != 0)))
                            && (((*b).House as *mut HouseClass) == (this)))
                            && (((*b).Strength as i32) > (0))
                        {
                            let mut z: ZoneType =
                                (unsafe { HouseClass::Which_Zone_114((this).cast_const(), (b as *const ObjectClass)) });
                            if ((z as i32) != (ZoneType_ZONE_NONE as i32)) {
                                (*this).ZoneInfo[(z) as usize].ArmorDefense +=
                                    (unsafe { BuildingClass::Anti_Armor(&raw const (*b)) });
                                (*this).ZoneInfo[(z) as usize].AirDefense +=
                                    (unsafe { BuildingClass::Anti_Air(&raw const (*b)) });
                                (*this).ZoneInfo[(z) as usize].InfantryDefense +=
                                    (unsafe { BuildingClass::Anti_Infantry(&raw const (*b)) });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            } else {
                (*this).Radius = 512;
            }
        }
    }
pub unsafe fn Expert_AI(this: *mut Self) -> i32 {
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        let mut stop: bool = false;
        let mut time: i32 = ((15) * (10));
        if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
            let mut h: *mut HouseClass = (unsafe { HouseClass::As_Pointer((*this).Enemy) });
            if (((((h).is_null()) || (!((*h).get_IsActive() != 0))) || ((*h).get_IsDefeated() != 0))
                || (unsafe { HouseClass::Is_Ally_27((this).cast_const(), (h).cast_const()) }))
                || (((*h).BScan) == (0_u32))
            {
                (*this).Enemy = HousesType_HOUSE_NONE;
            }
        }
        if (((*this).ActiveBScan != 0) && ((*this).Center != 0))
            && ((unsafe { TCountDownTimerClass::to_i32(&raw const (*this).Attack) }) == (0))
        {
            let mut close: i32 = 0;
            let mut enemy: HousesType = HousesType_HOUSE_NONE;
            let mut maxunit: i32 = 0;
            let mut maxinfantry: i32 = 0;
            let mut maxvessel: i32 = 0;
            let mut maxaircraft: i32 = 0;
            let mut maxbuilding: i32 = 0;
            let mut enemycount: i32 = 0;
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut h: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                        if (((!((h).is_null())) && ((*h).get_IsActive() != 0))
                            && (!((*h).get_IsDefeated() != 0)))
                            && (!(unsafe {
                                HouseClass::Is_Ally_27((this).cast_const(), (h).cast_const())
                            }))
                        {
                            if !((*h).get_IsStarted() != 0) {
                                enemy = HousesType_HOUSE_NONE;
                                break 'loop_;
                            }
                            maxunit = ((maxunit as u32).wrapping_add((*h).CurUnits)) as i32;
                            maxbuilding =
                                ((maxbuilding as u32).wrapping_add((*h).CurBuildings)) as i32;
                            maxinfantry =
                                ((maxinfantry as u32).wrapping_add((*h).CurInfantry)) as i32;
                            maxaircraft =
                                ((maxaircraft as u32).wrapping_add((*h).CurAircraft)) as i32;
                            enemycount.postfix_inc();
                            let mut value: i32 = ((((1) << (6)) * (2))
                                - (unsafe {
                                    let _from: u32 = (*this).Center;
                                    let _to: u32 = (*h).Center;
                                    Distance_143(_from, _to)
                                }));
                            value *= 2;
                            value = ((value as u32).wrapping_add(
                                ((*h).BuildingsKilled[((*(*this).Class).House) as usize])
                                    .wrapping_mul(5_u32),
                            )) as i32;
                            value = ((value as u32)
                                .wrapping_add((*h).UnitsKilled[((*(*this).Class).House) as usize]))
                                as i32;
                            value = ((value as u32)
                                .wrapping_add(((*h).CurUnits).wrapping_sub((*this).CurUnits)))
                                as i32;
                            value = ((value as u32).wrapping_add(
                                ((*h).CurBuildings).wrapping_sub((*this).CurBuildings),
                            )) as i32;
                            value = ((value as u32).wrapping_add(
                                (((*h).CurInfantry).wrapping_sub((*this).CurInfantry))
                                    .wrapping_div(4_u32),
                            )) as i32;
                            if ((house as i32) == ((*this).LAEnemy as i32)) {
                                value += 100;
                            }
                            if ((value) > (close)) {
                                enemy = house;
                                close = value;
                            }
                        }
                    }
                    (unsafe {
                        let _value: *mut HousesType = &mut house;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
            (*this).Enemy = enemy;
            if (enemycount != 0) {
                maxunit /= enemycount;
                maxbuilding /= enemycount;
                maxinfantry /= enemycount;
                maxvessel /= enemycount;
                maxaircraft /= enemycount;
            }
            if (((*this).MaxBuilding) < ((maxbuilding as u32).wrapping_add(10_u32))) {
                (*this).MaxBuilding = (((maxbuilding) + (10)) as u32);
            }
            if (((*this).MaxUnit) < ((maxunit as u32).wrapping_add(10_u32))) {
                (*this).MaxUnit = (((maxunit) + (10)) as u32);
            }
            if (((*this).MaxInfantry) < ((maxinfantry as u32).wrapping_add(10_u32))) {
                (*this).MaxInfantry = (((maxinfantry) + (10)) as u32);
            }
            if (((*this).MaxAircraft) < ((maxaircraft as u32).wrapping_add(10_u32))) {
                (*this).MaxAircraft = (((maxaircraft) + (10)) as u32);
            }
        }
        if (((*this).State as i32) == (StateType_STATE_ENDGAME as i32)) {
            (unsafe { HouseClass::Fire_Sale(this) });
            (unsafe { HouseClass::Do_All_To_Hunt((this).cast_const()) });
        } else {
            if (((*this).State as i32) == (StateType_STATE_BUILDUP as i32)) {
                if ((unsafe { HouseClass::Available_Money((this).cast_const()) }) < (25)) {
                    (*this).State = StateType_STATE_BROKE;
                }
            }
            if (((*this).State as i32) == (StateType_STATE_BROKE as i32)) {
                if ((unsafe { HouseClass::Available_Money((this).cast_const()) }) >= (25)) {
                    (*this).State = StateType_STATE_BUILDUP;
                }
            }
            if (((*this).State as i32) == (StateType_STATE_ATTACKED as i32))
                && ((((*this).LATime) + ((15) * (60)))
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14)))
            {
                (*this).State = StateType_STATE_BUILDUP;
            }
            if (((*this).State as i32) != (StateType_STATE_ATTACKED as i32))
                && ((((*this).LATime) + ((15) * (60)))
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14)))
            {
                (*this).State = StateType_STATE_ATTACKED;
            }
        }
        let mut urgency: [UrgencyType; 10] = [0_u8; 10];
        let mut strat: StrategyType = 0_u8;
        strat = StrategyType_STRATEGY_FIRST;
        'loop_: while ((strat as i32) < (StrategyType_STRATEGY_COUNT as i32)) {
            'for_body: {
                urgency[(strat) as usize] = UrgencyType_URGENCY_NONE;
                'switch: {
                    match { (strat as i32) } {
                        __v if __v == (StrategyType_STRATEGY_BUILD_POWER as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Build_Power((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_BUILD_DEFENSE as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Build_Defense((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_BUILD_INCOME as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Build_Income((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_FIRE_SALE as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Fire_Sale((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_BUILD_ENGINEER as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Build_Engineer((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_BUILD_OFFENSE as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Build_Offense((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_RAISE_MONEY as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Raise_Money((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_RAISE_POWER as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Raise_Power((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_LOWER_POWER as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Lower_Power((this).cast_const()) });
                            break 'switch;
                        }
                        __v if __v == (StrategyType_STRATEGY_ATTACK as i32) => {
                            urgency[(strat) as usize] =
                                (unsafe { HouseClass::Check_Attack((this).cast_const()) });
                            break 'switch;
                        }
                        _ => {
                            urgency[(strat) as usize] = UrgencyType_URGENCY_NONE;
                            break 'switch;
                        }
                    }
                };
            }
            (unsafe {
                let _value: *mut StrategyType = &mut strat;
                operator_post_inc_12(_value, 0)
            });
        }
        {
            let mut u: UrgencyType = UrgencyType_URGENCY_CRITICAL;
            'loop_: while ((u as i32) >= (UrgencyType_URGENCY_LOW as i32)) {
                'for_body: {
                    let mut acted: bool = false;
                    strat = StrategyType_STRATEGY_FIRST;
                    'loop__20: while ((strat as i32) < (StrategyType_STRATEGY_COUNT as i32)) {
                        'for_body_16: {
                            if ((urgency[(strat) as usize] as i32) == (u as i32)) {
                                'switch: {
                                    match { (strat as i32) } {
                                        __v if __v
                                            == (StrategyType_STRATEGY_BUILD_POWER as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Build_Power(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_BUILD_DEFENSE as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Build_Defense(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_BUILD_INCOME as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Build_Income(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v == (StrategyType_STRATEGY_FIRE_SALE as i32) => {
                                            acted = ((acted as i32)
                                                | ((unsafe { HouseClass::AI_Fire_Sale(this, u) })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_BUILD_ENGINEER as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Build_Engineer(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_BUILD_OFFENSE as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Build_Offense(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_RAISE_MONEY as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Raise_Money(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_RAISE_POWER as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Raise_Power(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (StrategyType_STRATEGY_LOWER_POWER as i32) =>
                                        {
                                            acted = ((acted as i32)
                                                | ((unsafe {
                                                    HouseClass::AI_Lower_Power(
                                                        (this).cast_const(),
                                                        u,
                                                    )
                                                })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        __v if __v == (StrategyType_STRATEGY_ATTACK as i32) => {
                                            acted = ((acted as i32)
                                                | ((unsafe { HouseClass::AI_Attack(this, u) })
                                                    as i32))
                                                != 0;
                                            break 'switch;
                                        }
                                        _ => {
                                            break 'switch;
                                        }
                                    }
                                };
                            }
                        }
                        (unsafe {
                            let _value: *mut StrategyType = &mut strat;
                            operator_post_inc_12(_value, 0)
                        });
                    }
                }
                (unsafe {
                    let _value: *mut UrgencyType = &mut u;
                    operator_post_dec_11(_value, 0)
                });
            }
        }
        return (((15) * (5)) + (unsafe { Random_Pick_90(1, ((15) / (2))) }));
    }
pub unsafe fn Check_Build_Power(this: *const Self) -> UrgencyType {
        let mut frac: i32 = (unsafe { HouseClass::Power_Fraction(this) });
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if ((frac) < (256)) && (unsafe { HouseClass::Can_Make_Money(this) }) {
            urgency = UrgencyType_URGENCY_LOW;
            if ((frac) < (192)) {
                urgency = UrgencyType_URGENCY_MEDIUM;
            }
        }
        return (urgency);
    }
pub unsafe fn Check_Build_Defense(this: *const Self) -> UrgencyType {
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Build_Offense(this: *const Self) -> UrgencyType {
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Attack(this: *const Self) -> UrgencyType {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14)) > ((15) * (60)))
            && ((unsafe { TCountDownTimerClass::to_i32(&raw const (*this).Attack) }) == (0))
        {
            if (((*this).State as i32) == (StateType_STATE_ATTACKED as i32)) {
                return (UrgencyType_URGENCY_LOW);
            }
            return (UrgencyType_URGENCY_CRITICAL);
        }
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Build_Income(this: *const Self) -> UrgencyType {
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Fire_Sale(this: *const Self) -> UrgencyType {
        if ((((*this).State as i32) != (StateType_STATE_ATTACKED as i32))
            && ((*this).CurBuildings != 0))
            && (!((((*this).ActiveBScan as i64)
                & ((((((1_i64) << (StructType_STRUCT_BARRACKS as i32))
                    | ((1_i64) << (StructType_STRUCT_CONST as i32)))
                    | ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                    | ((1_i64) << (StructType_STRUCT_WEAP as i32)))
                    | ((1_i64) << (StructType_STRUCT_HELIPAD as i32))))
                != 0))
        {
            return (UrgencyType_URGENCY_CRITICAL);
        }
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Build_Engineer(this: *const Self) -> UrgencyType {
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Raise_Money(this: *const Self) -> UrgencyType {
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if ((unsafe { HouseClass::Available_Money(this) }) < (100)) {
            urgency = UrgencyType_URGENCY_LOW;
        }
        if ((unsafe { HouseClass::Available_Money(this) }) < (2000))
            && (!(unsafe { HouseClass::Can_Make_Money(this) }))
        {
            (unsafe {
                let _value: *mut UrgencyType = &mut urgency;
                operator_post_inc_8(_value, 0)
            });
        }
        return (urgency);
    }
pub unsafe fn Check_Lower_Power(this: *const Self) -> UrgencyType {
        if (((*this).Power) > (((*this).Drain) + (300))) {
            return (UrgencyType_URGENCY_LOW);
        }
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Raise_Power(this: *const Self) -> UrgencyType {
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if ((unsafe { HouseClass::Power_Fraction(this) })
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).PowerEmergencyFraction
                as i32))
            && (((*this).Power) < (((*this).Drain) - (400)))
        {
            urgency = UrgencyType_URGENCY_MEDIUM;
            if (((*this).State as i32) == (StateType_STATE_ATTACKED as i32)) {
                (unsafe {
                    let _value: *mut UrgencyType = &mut urgency;
                    operator_post_inc_8(_value, 0)
                });
            }
        }
        return (urgency);
    }
pub unsafe fn AI_Attack(this: *mut Self, mut _a0: UrgencyType) -> bool {
        let mut shuffle: bool = !((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_14))
            > ((15) * (60)))
            && (!((*this).CurBuildings != 0)))
            || (unsafe { Percent_Chance_138(33) }));
        let mut forced: bool = (((*this).CurBuildings) == (0_u32));
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                )
            }))
        {
            'for_body: {
                let mut a: *mut AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                        index,
                    )
                }));
                if (((!((a).is_null())) && (!((*a).get_IsInLimbo() != 0))) && (((*a).House) == (this)))
                    && (((*a).Strength as i32) > (0))
                {
                    if ((!(shuffle))
                        && (unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(a as *const TechnoClass))) }))
                        && ((forced) || (unsafe { Percent_Chance_138(75) }))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(a as *mut MissionClass)), MissionType_MISSION_HUNT)
                        });
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                )
            }))
        {
            'for_body: {
                let mut u: *mut UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        index,
                    )
                }));
                if (((!((u).is_null())) && (!((*u).get_IsInLimbo() != 0))) && (((*u).House) == (this)))
                    && (((*u).Strength as i32) > (0))
                {
                    if ((!(shuffle))
                        && (unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(u as *const TechnoClass))) }))
                        && ((forced) || (unsafe { Percent_Chance_138(75) }))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(u as *mut MissionClass)), MissionType_MISSION_HUNT)
                        });
                    } else {
                        if ((unsafe { Percent_Chance_138(20) })
                            && (((*u).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                            && (((unsafe { HouseClass::Which_Zone_114((this).cast_const(), (u as *const ObjectClass)) })
                                as i32)
                                != (ZoneType_ZONE_NONE as i32))
                        {
                            (*u).ArchiveTarget = (unsafe {
                                As_Target_125(
                                    (unsafe { HouseClass::Where_To_Go((this).cast_const(), (u as *const FootClass)) }),
                                )
                            });
                        }
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                )
            }))
        {
            'for_body: {
                let mut i: *mut InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                        index,
                    )
                }));
                if (((!((i).is_null())) && (!((*i).get_IsInLimbo() != 0))) && (((*i).House) == (this)))
                    && (((*i).Strength as i32) > (0))
                {
                    if ((!(shuffle))
                        && ((unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(i as *const TechnoClass))) })
                            || (unsafe {
                                InfantryClass::operator_eq(
                                    &raw const (*i),
                                    InfantryType_INFANTRY_E7,
                                )
                            })))
                        && ((forced) || (unsafe { Percent_Chance_138(75) }))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(i as *mut MissionClass)), MissionType_MISSION_HUNT)
                        });
                    } else {
                        if ((unsafe { Percent_Chance_138(20) })
                            && (((*i).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                            && (((unsafe { HouseClass::Which_Zone_114((this).cast_const(), (i as *const ObjectClass)) })
                                as i32)
                                != (ZoneType_ZONE_NONE as i32))
                        {
                            (*i).ArchiveTarget = (unsafe {
                                As_Target_125(
                                    (unsafe { HouseClass::Where_To_Go((this).cast_const(), (i as *const FootClass)) }),
                                )
                            });
                        }
                    }
                }
            }
            index.postfix_inc();
        }
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(
                &raw mut _arg0,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AttackInterval)
                    * (unsafe { Random_Pick_90((((15) * (60)) / (2)), (((15) * (60)) * (2))) })),
            );
            (*this).Attack = _arg0;
        });
        return (true);
    }
pub unsafe fn AI_Build_Power(this: *const Self, mut _a0: UrgencyType) -> bool {
        return (false);
    }
pub unsafe fn AI_Build_Defense(this: *const Self, mut _a0: UrgencyType) -> bool {
        return (false);
    }
pub unsafe fn AI_Build_Offense(this: *const Self, mut _a0: UrgencyType) -> bool {
        return (false);
    }
pub unsafe fn AI_Build_Income(this: *const Self, mut _a0: UrgencyType) -> bool {
        return (false);
    }
pub unsafe fn AI_Fire_Sale(this: *mut Self, mut urgency: UrgencyType) -> bool {
        if ((*this).CurBuildings != 0)
            && ((urgency as i32) == (UrgencyType_URGENCY_CRITICAL as i32))
        {
            (unsafe { HouseClass::Fire_Sale(this) });
            (unsafe { HouseClass::Do_All_To_Hunt((this).cast_const()) });
            return (true);
        }
        return (false);
    }
pub unsafe fn AI_Build_Engineer(this: *const Self, mut _a0: UrgencyType) -> bool {
        return (false);
    }
pub unsafe fn AI_Lower_Power(this: *const Self, mut _a0: UrgencyType) -> bool {
        let mut b: *mut BuildingClass = (unsafe {
            HouseClass::Find_Building(this, StructType_STRUCT_POWER, ZoneType_ZONE_NONE)
        });
        if !((b).is_null()) {
            (unsafe { BuildingClass::Sell_Back(&raw mut (*b), 1) });
            return (true);
        }
        b = (unsafe {
            HouseClass::Find_Building(this, StructType_STRUCT_ADVANCED_POWER, ZoneType_ZONE_NONE)
        });
        if !((b).is_null()) {
            (unsafe { BuildingClass::Sell_Back(&raw mut (*b), 1) });
            return (true);
        }
        return (false);
    }
pub unsafe fn AI_Raise_Power(this: *const Self, mut urgency: UrgencyType) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[anon_144; 8]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_144>() as usize))))
            {
                'for_body: {
                    if ((urgency as i32)
                        >= ((*_types_145_get_mut())
                            [(i) as usize]
                            .Urgency as i32))
                    {
                        let mut b: *mut BuildingClass = (unsafe {
                            HouseClass::Find_Building(
                                this,
                                (*_types_145_get_mut())
                                    [(i) as usize]
                                    .Structure,
                                ZoneType_ZONE_NONE,
                            )
                        });
                        if !((b).is_null()) {
                            (unsafe { BuildingClass::Sell_Back(&raw mut (*b), 1) });
                            return (true);
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn AI_Raise_Money(this: *const Self, mut urgency: UrgencyType) -> bool {
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[anon_146; 13]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_146>() as usize))))
            {
                'for_body: {
                    if ((urgency as i32)
                        >= ((*_types_147_get_mut())
                            [(i) as usize]
                            .Urgency as i32))
                    {
                        b = (unsafe {
                            HouseClass::Find_Building(
                                this,
                                (*_types_147_get_mut())
                                    [(i) as usize]
                                    .Structure,
                                ZoneType_ZONE_NONE,
                            )
                        });
                        if !((b).is_null()) {
                            (unsafe { BuildingClass::Sell_Back(&raw mut (*b), 1) });
                            return (true);
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn AI_Building(this: *mut Self) -> i32 {
        if (((*this).BuildStructure as i32) != (StructType_STRUCT_NONE as i32)) {
            return (15);
        }
        if ((*this).get_IsBaseBuilding() != 0) {
            let mut quant: u32 = 0_u32;
            {
                let mut h: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut hptr: *const HouseClass =
                            (unsafe { HouseClass::As_Pointer(h) }).cast_const();
                        if (((!((hptr).is_null())) && ((*hptr).get_IsActive() != 0))
                            && ((*hptr).get_IsHuman() != 0))
                            && ((quant) < ((*hptr).CurBuildings))
                        {
                            quant = (*hptr).CurBuildings;
                        }
                    }
                    (unsafe {
                        let _value: *mut HousesType = &mut h;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
            quant = (quant).wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).BaseSizeAdd as u32),
            );
            (unsafe {
                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Free_All(
                    &raw mut (*BuildChoice_91_get_mut()),
                )
            });
            let mut choiceptr: *mut HouseClass_BuildChoiceClass = std::ptr::null_mut();
            let mut stype: StructType = StructType_STRUCT_NONE;
            let mut money: i32 = (unsafe { HouseClass::Available_Money((this).cast_const()) });
            let mut hasincome: bool =
                (((((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize]) > (0))
                    && (!((*this).get_IsTiberiumShort() != 0)))
                    && (((*this).UQuantity[(UnitType_UNIT_HARVESTER) as usize]) > (0)));
            let mut b: *const BuildingTypeClass = std::ptr::null();
            let mut enemy: *const HouseClass = std::ptr::null();
            if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
                enemy = (unsafe { HouseClass::As_Pointer((*this).Enemy) }).cast_const();
            }
            b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_ADVANCED_POWER) });
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
            }) && (((*this).Power)
                <= (((*this).Drain)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).PowerSurplus))))
                && ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
            {
                choiceptr = (unsafe {
                    TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                        &raw mut (*BuildChoice_91_get_mut()),
                    )
                });
                if !((choiceptr).is_null()) {
                    (*choiceptr) = {
                        let mut __v: HouseClass_BuildChoiceClass =
                            std::mem::zeroed();
                        HouseClass_BuildChoiceClass::construct(
                            &raw mut __v,
                            if (((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize]) == (0)) {
                                UrgencyType_URGENCY_LOW
                            } else {
                                UrgencyType_URGENCY_MEDIUM
                            },
                            (*b).Type,
                        );
                        __v
                    };
                }
            } else {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_POWER) });
                if ((unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((*this).Power)
                    <= (((*this).Drain)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23))
                            .PowerSurplus))))
                    && ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if (((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize])
                                    == (0))
                                {
                                    UrgencyType_URGENCY_LOW
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            let mut current: u32 =
                ((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize] as u32);
            if ((!((*this).get_IsTiberiumShort() != 0))
                && ((current)
                    < ((unsafe {
                        Round_Up_139(
                            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23))
                                .RefineryRatio as i32)
                                * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                                as u16),
                        )
                    }) as u32)))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).RefineryLimit
                        as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_REFINERY) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((money) > (unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if (((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize])
                                    == (0))
                                {
                                    UrgencyType_URGENCY_HIGH
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((((*this).BQuantity[(StructType_STRUCT_BARRACKS) as usize])
                + ((*this).BQuantity[(StructType_STRUCT_HAND) as usize]))
                as u32);
            if (((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).BarracksRatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).BarracksLimit
                        as u32)))
                && (((money) > (300)) || (hasincome))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_BARRACKS) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if ((current) > (0_u32)) {
                                    UrgencyType_URGENCY_LOW
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                } else {
                    b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_HAND) });
                    if (unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome))
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_91_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct(
                                    &raw mut __v,
                                    if ((current) > (0_u32)) {
                                        UrgencyType_URGENCY_LOW
                                    } else {
                                        UrgencyType_URGENCY_MEDIUM
                                    },
                                    (*b).Type,
                                );
                                __v
                            };
                        }
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_WEAP) as usize] as u32);
            if (((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).WarRatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).WarLimit as u32)))
                && (((money) > (2000)) || (hasincome))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if ((current) > (0_u32)) {
                                    UrgencyType_URGENCY_LOW
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((((*this).BQuantity[(StructType_STRUCT_TURRET) as usize])
                + ((*this).BQuantity[(StructType_STRUCT_OBELISK) as usize]))
                as u32);
            if ((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).DefenseRatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).DefenseLimit
                        as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_OBELISK) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                } else {
                    b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_TURRET) });
                    if (unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome))
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_91_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct(
                                    &raw mut __v,
                                    UrgencyType_URGENCY_MEDIUM,
                                    (*b).Type,
                                );
                                __v
                            };
                        }
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_SAM) as usize] as u32);
            if ((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AARatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AALimit as u32))
            {
                let mut airthreat: bool = false;
                let mut threat_quantity: i32 = 0;
                if (!((enemy).is_null())) && (((*enemy).AScan) != (0_u32)) {
                    airthreat = true;
                    threat_quantity = ((*enemy).CurAircraft as i32);
                }
                if !(airthreat) {
                    {
                        let mut house: HousesType = HousesType_HOUSE_FIRST;
                        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                            'for_body: {
                                let mut h: *mut HouseClass =
                                    (unsafe { HouseClass::As_Pointer(house) });
                                if ((!((h).is_null()))
                                    && (!(unsafe {
                                        HouseClass::Is_Ally_26((this).cast_const(), house)
                                    })))
                                    && (((*h).AScan) != (0_u32))
                                {
                                    airthreat = true;
                                    break 'loop_;
                                }
                            }
                            (unsafe {
                                let _value: *mut HousesType = &mut house;
                                operator_post_inc_2(_value, 0)
                            });
                        }
                    }
                }
                if airthreat {
                    if (((*this).BQuantity[(StructType_STRUCT_RADAR) as usize]) == (0)) {
                        b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_RADAR) });
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                        }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) })
                            < (money))
                            || (hasincome))
                        {
                            choiceptr = (unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                    &raw mut (*BuildChoice_91_get_mut()),
                                )
                            });
                            if !((choiceptr).is_null()) {
                                (*choiceptr) = {
                                    let mut __v: HouseClass_BuildChoiceClass =
                                        std::mem::zeroed();
                                    HouseClass_BuildChoiceClass::construct(
                                        &raw mut __v,
                                        UrgencyType_URGENCY_HIGH,
                                        (*b).Type,
                                    );
                                    __v
                                };
                            }
                        }
                    }
                    b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_SAM) });
                    if (unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome))
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_91_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct(
                                    &raw mut __v,
                                    if ((current) < (threat_quantity as u32)) {
                                        UrgencyType_URGENCY_HIGH
                                    } else {
                                        UrgencyType_URGENCY_MEDIUM
                                    },
                                    (*b).Type,
                                );
                                __v
                            };
                        }
                    } else {
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_HELIPAD) as usize] as u32);
            if ((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).HelipadRatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).HelipadLimit
                        as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_HELIPAD) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        let mut threat_quantity: i32 = 0;
                        if !((enemy).is_null()) {
                            threat_quantity = ((*enemy).CurAircraft as i32);
                        }
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if (((*this).CurAircraft) < (threat_quantity as u32)) {
                                    UrgencyType_URGENCY_HIGH
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize] as u32);
            if ((current)
                < ((unsafe {
                    Round_Up_139(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AirstripRatio
                            as i32)
                            * ((unsafe { fixed_140(((*this).CurBuildings as i32)) }) as i32))
                            as u16),
                    )
                }) as u32))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).AirstripLimit
                        as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_AIRSTRIP) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_36((this).cast_const(), (b as *const TechnoTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_91_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        let mut threat_quantity: i32 = 0;
                        if !((enemy).is_null()) {
                            threat_quantity = ((*enemy).CurAircraft as i32);
                        }
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct(
                                &raw mut __v,
                                if (((*this).CurAircraft) < (threat_quantity as u32)) {
                                    UrgencyType_URGENCY_HIGH
                                } else {
                                    UrgencyType_URGENCY_MEDIUM
                                },
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            let mut best: UrgencyType = UrgencyType_URGENCY_NONE;
            let mut bestindex: i32 = 0_i32;
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Count(
                            &raw const (*BuildChoice_91_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_8(
                                &raw mut (*BuildChoice_91_get_mut()),
                                index,
                            )
                        }))
                        .Urgency as i32)
                            > (best as i32))
                        {
                            bestindex = index;
                            best = (*(unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_8(
                                    &raw mut (*BuildChoice_91_get_mut()),
                                    index,
                                )
                            }))
                            .Urgency;
                        }
                    }
                    index.postfix_inc();
                }
            }
            if ((best as i32) != (UrgencyType_URGENCY_NONE as i32)) {
                (*this).BuildStructure = (*(unsafe {
                    TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_8(
                        &raw mut (*BuildChoice_91_get_mut()),
                        bestindex,
                    )
                }))
                .Structure;
            }
        }
        return (15);
    }
pub unsafe fn AI_Unit(this: *mut Self) -> i32 {
        if (((*this).BuildUnit as i32) != (UnitType_UNIT_NONE as i32)) {
            return (15);
        }
        if (((*this).CurUnits) >= ((*this).MaxUnit)) {
            return (15);
        }
        if ((((((*this).IQ)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).IQHarvester))
            && (!((*this).get_IsTiberiumShort() != 0)))
            && (!((*this).get_IsHuman() != 0)))
            && (((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize])
                > ((*this).UQuantity[(UnitType_UNIT_HARVESTER) as usize])))
            && (((*this).Difficulty as i32) != (DiffType_DIFF_HARD as i32))
        {
            if (((*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) })).Level as u32)
                <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21)))
            {
                (*this).BuildUnit = UnitType_UNIT_HARVESTER;
                return (15);
            }
        }
        let mut counter: [i32; 22] = [0_i32; 22];
        {
            let mut __tmp_12 = { (counter.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 22]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_TeamClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_26)),
                )
            }))
        {
            'for_body: {
                let mut tptr: *mut TeamClass = (*(unsafe {
                    DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_26)),
                        index,
                    )
                }));
                if !((tptr).is_null()) {
                    let mut team: *const TeamTypeClass = (*tptr).Class;
                    if ((((*team).get_IsReinforcable() != 0) && (!((*tptr).get_IsFullStrength() != 0)))
                        || (((!((*tptr).get_IsForcedActive() != 0)) && (!((*tptr).get_IsHasBeen() != 0)))
                            && (!((*tptr).get_IsAltered() != 0))))
                        && (((*team).House as i32) == ((*(*this).Class).House as i32))
                    {
                        {
                            let mut subindex: i32 = 0;
                            'loop__21: while ((subindex) < ((*team).ClassCount as i32)) {
                                'for_body_17: {
                                    let mut memtype: *const TechnoTypeClass =
                                        (*team).Class[(subindex) as usize];
                                    if (((unsafe {
                                        AbstractTypeClass::What_Am_I(&raw const (*(memtype as *const AbstractTypeClass)))
                                    }) as i32)
                                        == (RTTIType_RTTI_UNITTYPE as i32))
                                    {
                                        counter[((*(memtype as *const UnitTypeClass)).Type)
                                            as usize] = 1;
                                    }
                                }
                                subindex.postfix_inc();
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
                DynamicVectorClass_TeamTypeClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_75)),
                )
            }))
        {
            'for_body: {
                let mut team: *const TeamTypeClass = (*(unsafe {
                    DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_75)),
                        index,
                    )
                }))
                .cast_const();
                if (((!((team).is_null()))
                    && (((*team).House as i32) == ((*(*this).Class).House as i32)))
                    && ((*team).get_IsPrebuilt() != 0))
                    && ((!((*team).get_IsAutocreate() != 0)) || ((*this).get_IsAlerted() != 0))
                {
                    {
                        let mut subindex: i32 = 0;
                        'loop__22: while ((subindex) < ((*team).ClassCount as i32)) {
                            'for_body_18: {
                                let mut memtype: *const TechnoTypeClass =
                                    (*team).Class[(subindex) as usize];
                                if (((unsafe {
                                    AbstractTypeClass::What_Am_I(&raw const (*(memtype as *const AbstractTypeClass)))
                                }) as i32)
                                    == (RTTIType_RTTI_UNITTYPE as i32))
                                {
                                    let mut subtype: i32 =
                                        ((*(memtype as *const UnitTypeClass)).Type as i32);
                                    counter[(subtype) as usize] =
                                        (if ((counter[(subtype) as usize]) > (1)) {
                                            (counter[(subtype) as usize])
                                        } else {
                                            (1)
                                        });
                                }
                            }
                            subindex.postfix_inc();
                        }
                    }
                }
            }
            index.postfix_inc();
        }
        {
            let mut uindex: i32 = 0;
            'loop_: while ((uindex)
                < (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                            uindex,
                        )
                    }));
                    if (!((unit).is_null())) && ((counter[((*(*unit).Class).Type) as usize]) > (0))
                    {
                        counter[((*(*unit).Class).Type) as usize].postfix_dec();
                    }
                }
                uindex.postfix_inc();
            }
        }
        let mut bestval: i32 = -1_i32;
        let mut bestcount: i32 = 0;
        let mut bestlist: [UnitType; 22] = [(0 as c_char); 22];
        {
            let mut utype: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((utype as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    if (((counter[(utype) as usize]) > (0))
                        && (unsafe {
                            let _house: HousesType = (*(*this).Class).House;
                            HouseClass::Can_Build_36((this).cast_const(), ((unsafe { UnitTypeClass::As_Reference(utype) }) as *const TechnoTypeClass),
                                _house,
                            )
                        }))
                        && ((unsafe {
                            TechnoTypeClass::Cost_Of(&raw const (*(unsafe { UnitTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                        }) <= (unsafe { HouseClass::Available_Money((this).cast_const()) }))
                    {
                        if ((bestval) == (-1_i32)) || ((bestval) < (counter[(utype) as usize])) {
                            bestval = counter[(utype) as usize];
                            bestcount = 0;
                        }
                        bestlist[(bestcount.postfix_inc()) as usize] = utype;
                    }
                }
                (unsafe {
                    let _value: *mut UnitType = &mut utype;
                    operator_post_inc_4(_value, 0)
                });
            }
        }
        if (bestcount != 0) {
            (*this).BuildUnit =
                bestlist[(unsafe { Random_Pick_90(0, ((bestcount) - (1))) }) as usize];
        }
        if ((*this).get_IsBaseBuilding() != 0) {
            let mut counter: [i32; 22] = [0_i32; 22];
            let mut total: i32 = 0;
            let mut index: UnitType = (0 as c_char);
            index = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let mut utype: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    if (unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_36((this).cast_const(), (utype as *const TechnoTypeClass), _house)
                    }) && (((*utype).Type as i32) != (UnitType_UNIT_HARVESTER as i32))
                    {
                        if (((*utype).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                            counter[(index) as usize] = 20;
                        } else {
                            counter[(index) as usize] = 1;
                        }
                    } else {
                        counter[(index) as usize] = 0;
                    }
                    total += counter[(index) as usize];
                }
                (unsafe {
                    let _value: *mut UnitType = &mut index;
                    operator_post_inc_4(_value, 0)
                });
            }
            if ((total) > (0)) {
                let mut choice: i32 = (unsafe { Random_Pick_90(0, ((total) - (1))) });
                index = UnitType_UNIT_FIRST;
                'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                    'for_body: {
                        if ((choice) < (counter[(index) as usize])) {
                            (*this).BuildUnit = index;
                            break 'loop_;
                        }
                        choice -= counter[(index) as usize];
                    }
                    (unsafe {
                        let _value: *mut UnitType = &mut index;
                        operator_post_inc_4(_value, 0)
                    });
                }
            }
        }
        return (15);
    }
pub unsafe fn AI_Vessel(this: *mut Self) -> i32 {
        return (15);
    }
pub unsafe fn AI_Infantry(this: *mut Self) -> i32 {
        if (((*this).BuildInfantry as i32) != (InfantryType_INFANTRY_NONE as i32)) {
            return (15);
        }
        if (((*this).CurInfantry) >= ((*this).MaxInfantry)) {
            return (15);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {}
        if ((*this).get_IsBaseBuilding() != 0) {
            let mut enemy: *const HouseClass = std::ptr::null();
            if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
                enemy = (unsafe { HouseClass::As_Pointer((*this).Enemy) }).cast_const();
            }
            let mut typetrack: [anon_148; 20] = [<anon_148>::default(); 20];
            let mut count: i32 = 0;
            let mut total: i32 = 0;
            {
                let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_36((this).cast_const(), ((unsafe { InfantryTypeClass::As_Reference(index) }) as *const TechnoTypeClass),
                                _house,
                            )
                        }) && (((*(unsafe { InfantryTypeClass::As_Reference(index) })).Level
                            as u32)
                            <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21)))
                        {
                            typetrack[(count) as usize].Value = 0;
                            if (((!((enemy).is_null()))
                                && (((*enemy).IQuantity[(index) as usize])
                                    > ((*this).IQuantity[(index) as usize])))
                                || ((unsafe { HouseClass::Available_Money((this).cast_const()) })
                                    > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23))
                                        .InfantryReserve)))
                                || (((*this).CurInfantry)
                                    < (((*this).CurBuildings).wrapping_mul(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23))
                                            .InfantryBaseMult
                                            as u32),
                                    )))
                            {
                                'switch: {
                                    match { (index as i32) } {
                                        __v if __v == (InfantryType_INFANTRY_E1 as i32) => {
                                            typetrack[(count) as usize].Value = 3;
                                            break 'switch;
                                        }
                                        __v if __v == (InfantryType_INFANTRY_E2 as i32) => {
                                            typetrack[(count) as usize].Value = 5;
                                            break 'switch;
                                        }
                                        __v if __v == (InfantryType_INFANTRY_E3 as i32) => {
                                            typetrack[(count) as usize].Value = 2;
                                            break 'switch;
                                        }
                                        __v if __v == (InfantryType_INFANTRY_E4 as i32) => {
                                            typetrack[(count) as usize].Value = 5;
                                            break 'switch;
                                        }
                                        __v if __v == (InfantryType_INFANTRY_E7 as i32) => {
                                            if (((*this).CurInfantry) > (5_u32)) {
                                                typetrack[(count) as usize].Value = ((1)
                                                    - (if (((*this).IQuantity[(index) as usize])
                                                        > (0))
                                                    {
                                                        ((*this).IQuantity[(index) as usize])
                                                    } else {
                                                        (0)
                                                    }));
                                            }
                                            break 'switch;
                                        }
                                        _ => {
                                            typetrack[(count) as usize].Value = 0;
                                            break 'switch;
                                        }
                                    }
                                };
                            }
                            if ((typetrack[(count) as usize].Value) > (0)) {
                                typetrack[(count) as usize].Type = index;
                                total += typetrack[(count) as usize].Value;
                                count.postfix_inc();
                            }
                        }
                    }
                    (unsafe {
                        let _value: *mut InfantryType = &mut index;
                        operator_post_inc_5(_value, 0)
                    });
                }
            }
            if ((count) > (0)) {
                let mut pick: i32 = (unsafe { Random_Pick_90(0, ((total) - (1))) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            if ((pick) < (typetrack[(index) as usize].Value)) {
                                (*this).BuildInfantry = typetrack[(index) as usize].Type;
                                break 'loop_;
                            }
                            pick -= typetrack[(index) as usize].Value;
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        return (15);
    }
pub unsafe fn AI_Aircraft(this: *mut Self) -> i32 {
        if (!((*this).get_IsHuman() != 0))
            && (((*this).IQ)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_23)).IQAircraft))
        {
            if (((*this).BuildAircraft as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                return (15);
            }
            if (((*this).CurAircraft) >= ((*this).MaxAircraft)) {
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_36((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HELICOPTER) }) as *const TechnoTypeClass),
                    _house,
                )
            }) && (((*(unsafe {
                AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HELICOPTER)
            }))
            .Level as u32)
                <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21))))
                && (((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_HELICOPTER) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_ORCA) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_HELICOPTER;
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_36((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) }) as *const TechnoTypeClass),
                    _house,
                )
            }) && (((*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) }))
                .Level as u32)
                <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_21))))
                && (((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_ORCA) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_HELICOPTER) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_ORCA;
                return (15);
            }
        }
        return (15);
    }
pub unsafe fn Production_Begun(this: *mut Self, mut product: *const TechnoClass) {
        if !((product).is_null()) {
            'switch: {
                match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(product as *const AbstractClass))) }) as i32) } {
                    __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                        if (unsafe {
                            UnitClass::operator_eq(
                                &raw const (*(product as *mut UnitClass)),
                                (*this).BuildUnit,
                            )
                        }) {
                            (*this).BuildUnit = UnitType_UNIT_NONE;
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                        if (unsafe {
                            InfantryClass::operator_eq(
                                &raw const (*(product as *mut InfantryClass)),
                                (*this).BuildInfantry,
                            )
                        }) {
                            (*this).BuildInfantry = InfantryType_INFANTRY_NONE;
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*(product as *mut BuildingClass)),
                                (*this).BuildStructure,
                            )
                        }) {
                            (*this).BuildStructure = StructType_STRUCT_NONE;
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                        if (unsafe {
                            AircraftClass::operator_eq(
                                &raw const (*(product as *mut AircraftClass)),
                                (*this).BuildAircraft,
                            )
                        }) {
                            (*this).BuildAircraft = AircraftType_AIRCRAFT_NONE;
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
pub unsafe fn Tracking_Remove(this: *mut Self, mut techno: *const TechnoClass) {
        let mut type_: i32 = 0_i32;
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*this).CurBuildings.postfix_dec();
                    (*this).BQuantity[((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const BuildingTypeClass)).Type) as usize]
                        .postfix_dec();
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*this).CurAircraft.postfix_dec();
                    (*this).AQuantity[((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const AircraftTypeClass)).Type) as usize]
                        .postfix_dec();
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*this).CurInfantry.postfix_dec();
                    if !((*(techno as *mut InfantryClass)).get_IsTechnician() != 0) {
                        type_ = ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type as i32); (*this).IQuantity[(type_) as usize].postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*this).CurUnits.postfix_dec();
                    type_ = ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type as i32); (*this).UQuantity[(type_) as usize].postfix_dec();
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Tracking_Add(this: *mut Self, mut techno: *const TechnoClass) {
        let mut building: StructType = (0 as c_char);
        let mut aircraft: AircraftType = (0 as c_char);
        let mut infantry: InfantryType = (0 as c_char);
        let mut unit: UnitType = (0 as c_char);
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*this).CurBuildings.postfix_inc();
                    building = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const BuildingTypeClass)).Type;
                    (*this).BQuantity[(building) as usize].postfix_inc();
                    (*this).BScan =
                        (((*this).BScan as i64) | ((1_i64) << (building as i32))) as u32;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*this).CurAircraft.postfix_inc();
                    aircraft = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const AircraftTypeClass)).Type;
                    (*this).AQuantity[(aircraft) as usize].postfix_inc();
                    (*this).AScan =
                        (((*this).AScan as i64) | ((1_i64) << (aircraft as i32))) as u32;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*this).CurInfantry.postfix_inc();
                    infantry = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type;
                    if !((*(techno as *mut InfantryClass)).get_IsTechnician() != 0) {
                        (*this).IQuantity[(infantry) as usize].postfix_inc();
                        (*this).IScan =
                            (((*this).IScan as i64) | ((1_i64) << (infantry as i32))) as u32;
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*this).CurUnits.postfix_inc();
                    unit = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type;
                    (*this).UQuantity[(unit) as usize].postfix_inc();
                    (*this).UScan = (((*this).UScan as i64) | ((1_i64) << (unit as i32))) as u32;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Factory_Counter(this: *mut Self, mut rtti: RTTIType) -> *mut i32 {
        'switch: {
            match { (rtti as i32) } {
                __v if __v == (RTTIType_RTTI_UNITTYPE as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    return (&mut (*this).UnitFactories as *mut i32);
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                {
                    return (&mut (*this).AircraftFactories as *mut i32);
                }
                __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                    || __v == (RTTIType_RTTI_INFANTRY as i32) =>
                {
                    return (&mut (*this).InfantryFactories as *mut i32);
                }
                __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32)
                    || __v == (RTTIType_RTTI_BUILDING as i32) =>
                {
                    return (&mut (*this).BuildingFactories as *mut i32);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return std::ptr::null_mut();
    }
pub unsafe fn Active_Remove(this: *mut Self, mut techno: *const TechnoClass) {
        if (techno).is_null() {
            return;
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_BUILDING as i32))
        {
            let mut fptr: *mut i32 = (unsafe {
                HouseClass::Factory_Counter(
                    this,
                    (*(*(techno as *mut BuildingClass)).Class).ToBuild,
                )
            });
            if !((fptr).is_null()) {
                (*fptr) = ((*fptr) - (1));
            }
        }
    }
pub unsafe fn Active_Add(this: *mut Self, mut techno: *const TechnoClass) {
        if (techno).is_null() {
            return;
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_BUILDING as i32))
        {
            let mut fptr: *mut i32 = (unsafe {
                HouseClass::Factory_Counter(
                    this,
                    (*(*(techno as *mut BuildingClass)).Class).ToBuild,
                )
            });
            if !((fptr).is_null()) {
                (*fptr) = ((*fptr) + (1));
            }
        }
    }
pub unsafe fn Which_Zone_113(this: *const Self, mut coord: u32) -> ZoneType {
        if ((coord) == (0_u32)) {
            return (ZoneType_ZONE_NONE);
        }
        let mut distance: i32 = (unsafe { Distance_143((*this).Center, coord) });
        if ((distance) <= ((*this).Radius)) {
            return (ZoneType_ZONE_CORE);
        }
        if ((distance) > (((*this).Radius) * (4))) {
            return (ZoneType_ZONE_NONE);
        }
        let mut facing: DirType = (unsafe { Direction_149((*this).Center, coord) });
        if ((facing as i32) < (DirType_DIR_NE as i32))
            || ((facing as i32) > (DirType_DIR_NW as i32))
        {
            return (ZoneType_ZONE_NORTH);
        }
        if ((facing as i32) >= (DirType_DIR_NE as i32))
            && ((facing as i32) < (DirType_DIR_SE as i32))
        {
            return (ZoneType_ZONE_EAST);
        }
        if ((facing as i32) >= (DirType_DIR_SE as i32))
            && ((facing as i32) < (DirType_DIR_SW as i32))
        {
            return (ZoneType_ZONE_SOUTH);
        }
        return (ZoneType_ZONE_WEST);
    }
pub unsafe fn Which_Zone_114(this: *const Self, mut object: *const ObjectClass) -> ZoneType {
        if !(!(object).is_null()) {
            return (ZoneType_ZONE_NONE);
        }
        return (unsafe {
            HouseClass::Which_Zone_113(
                this,
                (unsafe { ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass))) }),
            )
        });
    }
pub unsafe fn Which_Zone_115(this: *const Self, mut cell: i16) -> ZoneType {
        return (unsafe { HouseClass::Which_Zone_113(this, (unsafe { Cell_Coord_83(cell) })) });
    }
pub unsafe fn Recalc_Attributes() {
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_HouseClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                )
            }))
        {
            'for_body: {
                let mut house: *mut HouseClass = (*(unsafe {
                    DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_19)),
                        index,
                    )
                }));
                if !((house).is_null()) {
                    (*house).BScan = 0_u32;
                    (*house).ActiveBScan = 0_u32;
                    (*house).IScan = 0_u32;
                    (*house).ActiveIScan = 0_u32;
                    (*house).UScan = 0_u32;
                    (*house).ActiveUScan = 0_u32;
                    (*house).AScan = 0_u32;
                    (*house).ActiveAScan = 0_u32;
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                )
            }))
        {
            'for_body: {
                let mut unit: *const UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        index,
                    )
                }))
                .cast_const();
                (*(*unit).House).UScan = (((*(*unit).House).UScan as i64)
                    | ((1_i64) << ((*(*unit).Class).Type as i32)))
                    as u32;
                if ((*unit).get_IsLocked() != 0) {
                    if !((*unit).get_IsInLimbo() != 0) {
                        (*(*unit).House).ActiveUScan = (((*(*unit).House).ActiveUScan as i64)
                            | ((1_i64) << ((*(*unit).Class).Type as i32)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                )
            }))
        {
            'for_body: {
                let mut infantry: *const InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                        index,
                    )
                }))
                .cast_const();
                (*(*infantry).House).IScan = (((*(*infantry).House).IScan as i64)
                    | ((1_i64) << ((*(*infantry).Class).Type as i32)))
                    as u32;
                if ((*infantry).get_IsLocked() != 0) {
                    if !((*infantry).get_IsInLimbo() != 0) {
                        (*(*infantry).House).ActiveIScan = (((*(*infantry).House).ActiveIScan
                            as i64)
                            | ((1_i64) << ((*(*infantry).Class).Type as i32)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                )
            }))
        {
            'for_body: {
                let mut aircraft: *const AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                        index,
                    )
                }))
                .cast_const();
                (*(*aircraft).House).AScan = (((*(*aircraft).House).AScan as i64)
                    | ((1_i64) << ((*(*aircraft).Class).Type as i32)))
                    as u32;
                if ((*aircraft).get_IsLocked() != 0) {
                    if !((*aircraft).get_IsInLimbo() != 0) {
                        (*(*aircraft).House).ActiveAScan = (((*(*aircraft).House).ActiveAScan
                            as i64)
                            | ((1_i64) << ((*(*aircraft).Class).Type as i32)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_BuildingClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                )
            }))
        {
            'for_body: {
                let mut building: *const BuildingClass = (*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_28)),
                        index,
                    )
                }))
                .cast_const();
                if (((*(*building).Class).Type as i32) < (32)) {
                    (*(*building).House).BScan = (((*(*building).House).BScan as i64)
                        | ((1_i64) << ((*(*building).Class).Type as i32)))
                        as u32;
                    if ((*building).get_IsLocked() != 0) {
                        if !((*building).get_IsInLimbo() != 0) {
                            (*(*building).House).ActiveBScan = (((*(*building).House).ActiveBScan
                                as i64)
                                | ((1_i64) << ((*(*building).Class).Type as i32)))
                                as u32;
                            (*(*building).House).OldBScan = (((*(*building).House).OldBScan as i64)
                                | ((1_i64) << ((*(*building).Class).Type as i32)))
                                as u32;
                        }
                    }
                }
            }
            index.postfix_inc();
        }
    }
pub unsafe fn Zone_Cell(this: *const Self, mut zone: ZoneType) -> i16 {
        'switch: {
            match { (zone as i32) } {
                __v if __v == (ZoneType_ZONE_CORE as i32) => {
                    return (unsafe { Coord_Cell_84((*this).Center) });
                }
                __v if __v == (ZoneType_ZONE_NORTH as i32) => {
                    return (unsafe {
                        Coord_Cell_84(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_85(_coord, (DirType_DIR_N as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_EAST as i32) => {
                    return (unsafe {
                        Coord_Cell_84(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_85(_coord, (DirType_DIR_E as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_WEST as i32) => {
                    return (unsafe {
                        Coord_Cell_84(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_85(_coord, (DirType_DIR_W as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_SOUTH as i32) => {
                    return (unsafe {
                        Coord_Cell_84(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_85(_coord, (DirType_DIR_S as i32), _y)
                            }),
                        )
                    });
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((0) as i16);
    }
pub unsafe fn Where_To_Go(this: *const Self, mut object: *const FootClass) -> i16 {
        let mut zone: ZoneType = (0 as c_char);
        if ((((unsafe { TechnoClass::Anti_Air(&raw const (*(object as *const TechnoClass))) })
            + (unsafe { TechnoClass::Anti_Armor(&raw const (*(object as *const TechnoClass))) }))
            + (unsafe { TechnoClass::Anti_Infantry(&raw const (*(object as *const TechnoClass))) }))
            == (0))
        {
            zone = ZoneType_ZONE_CORE;
        } else {
            zone = (unsafe { Random_Pick_88(ZoneType_ZONE_NORTH, ZoneType_ZONE_WEST) });
        }
        let mut cell: i16 = (unsafe { HouseClass::Random_Cell_In_Zone(this, zone) });
        return ((unsafe {
            MapClass::Nearby_Location_27(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                cell,
            )
        }) as i16);
    }
pub unsafe fn Find_Juicy_Target(this: *const Self, mut coord: u32) -> u16 {
        let mut best: *mut UnitClass = std::ptr::null_mut();
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                            index,
                        )
                    }));
                    if (((!(unit).is_null()) && (!((*unit).get_IsInLimbo() != 0)))
                        && (!(unsafe { HouseClass::Is_Ally_28(this, (unit as *const ObjectClass)) })))
                        && (((unsafe {
                            let _object: *const ObjectClass = (unit as *const ObjectClass);
                            HouseClass::Which_Zone_114(
                                &raw const (*((*unit).House).cast_const()),
                                _object,
                            )
                        }) as i32)
                            == (ZoneType_ZONE_NONE as i32))
                    {
                        let mut val: i32 = (unsafe {
                            Distance_143(
                                coord,
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }),
                            )
                        });
                        if ((unsafe { TechnoClass::Anti_Air(&raw const (*(unit as *const TechnoClass))) }) != 0) {
                            val *= 2;
                        }
                        if (unsafe {
                            UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_HARVESTER)
                        }) {
                            val /= 2;
                        }
                        if ((value) == (0)) || ((val) < (value)) {
                            value = val;
                            best = unit;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(best).is_null() {
            return (unsafe { ObjectClass::As_Target(&raw const (*(best as *const ObjectClass))) });
        }
        return (0_u16);
    }
pub unsafe fn Get_Quantity_118(this: *mut Self, mut aircraft: AircraftType) -> i32 {
        return ((*this).AQuantity[(aircraft) as usize]);
    }
pub unsafe fn Fetch_Factory(this: *const Self, mut rtti: RTTIType) -> *mut FactoryClass {
        let mut factory_index: i32 = -1_i32;
        'switch: {
            match { (rtti as i32) } {
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    factory_index = (*this).InfantryFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    factory_index = (*this).UnitFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    factory_index = (*this).BuildingFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    factory_index = (*this).AircraftFactory;
                    break 'switch;
                }
                _ => {
                    factory_index = -1_i32;
                    break 'switch;
                }
            }
        };
        if ((factory_index) != (-1_i32)) {
            return (unsafe {
                DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                    factory_index,
                )
            });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Set_Factory(this: *mut Self, mut rtti: RTTIType, mut factory: *mut FactoryClass) {
        let mut factory_index: *mut i32 = std::ptr::null_mut();
        'switch: {
            match { (rtti as i32) } {
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_UNITTYPE as i32) =>
                {
                    factory_index = (&mut (*this).UnitFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                {
                    factory_index = (&mut (*this).InfantryFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32)
                    || __v == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                {
                    factory_index = (&mut (*this).BuildingFactory as *mut i32);
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    factory_index = (&mut (*this).AircraftFactory as *mut i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        if !((factory).is_null()) {
            (*factory_index) = (unsafe {
                DynamicVectorClass_FactoryClass_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_52)),
                    (factory as *const c_void),
                )
            });
        } else {
            (*factory_index) = -1_i32;
        }
    }
pub unsafe fn Factory_Count(this: *const Self, mut rtti: RTTIType) -> i32 {
        let mut ptr: *const i32 =
            (unsafe { HouseClass::Factory_Counter(&raw mut (*(this as *mut HouseClass)), rtti) })
                .cast_const();
        if !((ptr).is_null()) {
            return (*ptr);
        }
        return (0);
    }
pub unsafe fn Get_Quantity_119(this: *mut Self, mut building: StructType) -> i32 {
        return ((*this).BQuantity[(building) as usize]);
    }
pub unsafe fn Fire_Sale(this: *mut Self) -> bool {
        if (((*this).CurBuildings) > (0_u32)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_28,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_28,
                                )),
                                index,
                            )
                        }));
                        if (((!((b).is_null())) && (!((*b).get_IsInLimbo() != 0)))
                            && (((*b).House) == (this)))
                            && (((*b).Strength as i32) > (0))
                        {
                            (unsafe { BuildingClass::Sell_Back(&raw mut (*b), 1) });
                        }
                    }
                    index.postfix_inc();
                }
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Do_All_To_Hunt(this: *const Self) {
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                )
            }))
        {
            'for_body: {
                let mut unit: *mut UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_29)),
                        index,
                    )
                }));
                if (((((*unit).House).cast_const()) == (this)) && ((*unit).get_IsDown() != 0))
                    && (!((*unit).get_IsInLimbo() != 0))
                {
                    if !((*unit).Team).is_null() {
                        (unsafe {
                            let _unit: *mut UnitClass = unit;
                            TeamClass::Remove_2(&raw mut (*(*unit).Team), _unit)
                        });
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_HUNT)
                    });
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                )
            }))
        {
            'for_body: {
                let mut infantry: *mut InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_30)),
                        index,
                    )
                }));
                if (((((*infantry).House).cast_const()) == (this)) && ((*infantry).get_IsDown() != 0))
                    && (!((*infantry).get_IsInLimbo() != 0))
                {
                    if !((*infantry).Team).is_null() {
                        (unsafe {
                            let _infantry: *mut InfantryClass = infantry;
                            TeamClass::Remove_3(&raw mut (*(*infantry).Team), _infantry)
                        });
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(infantry as *mut MissionClass)), MissionType_MISSION_HUNT)
                    });
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                )
            }))
        {
            'for_body: {
                let mut aircraft: *mut AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_31)),
                        index,
                    )
                }));
                if (((((*aircraft).House).cast_const()) == (this)) && ((*aircraft).get_IsDown() != 0))
                    && (!((*aircraft).get_IsInLimbo() != 0))
                {
                    if !((*aircraft).Team).is_null() {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = aircraft;
                            TeamClass::Remove_4(&raw mut (*(*aircraft).Team), _aircraft)
                        });
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(aircraft as *mut MissionClass)), MissionType_MISSION_HUNT)
                    });
                }
            }
            index.postfix_inc();
        }
    }
pub unsafe fn Is_Allowed_To_Ally(this: *const Self, mut house: HousesType) -> bool {
        if ((house as i32) == (HousesType_HOUSE_NONE as i32)) {
            return (false);
        }
        if (unsafe { HouseClass::Is_Ally_26(this, house) }) {
            return (false);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_22)) != 0) {
            return (true);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return (false);
        }
        if ((*this).get_IsDefeated() != 0) {
            return (false);
        }
        let mut housecount: i32 = 0;
        let mut allycount: i32 = 0;
        {
            let mut house2: HousesType = HousesType_HOUSE_MULTI1;
            'loop_: while ((house2 as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house2) });
                    if ((!((hptr).is_null())) && ((*hptr).get_IsActive() != 0))
                        && (!((*hptr).get_IsDefeated() != 0))
                    {
                        housecount.postfix_inc();
                        if (unsafe { HouseClass::Is_Ally_27(this, (hptr).cast_const()) }) {
                            allycount.postfix_inc();
                        }
                    }
                }
                (unsafe {
                    let _value: *mut HousesType = &mut house2;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
        if ((housecount) == ((allycount) + (1))) {
            return (false);
        }
        return (true);
    }
pub unsafe fn Computer_Paranoid() {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_32)) as i32)
            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            {
                let mut house: HousesType = HousesType_HOUSE_MULTI1;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                        if (((!((hptr).is_null())) && ((*hptr).get_IsActive() != 0))
                            && (!((*hptr).get_IsDefeated() != 0)))
                            && (!((*hptr).get_IsHuman() != 0))
                        {
                            (*hptr).set_IsParanoid( (true as u32));
                            {
                                let mut house2: HousesType = HousesType_HOUSE_MULTI1;
                                'loop__23: while ((house2 as i32) < (HousesType_HOUSE_COUNT as i32)) {
                                    'for_body_19: {
                                        let mut hptr2: *mut HouseClass =
                                            (unsafe { HouseClass::As_Pointer(house2) });
                                        if ((!((hptr2).is_null())) && ((*hptr2).get_IsActive() != 0))
                                            && (!((*hptr2).get_IsDefeated() != 0))
                                        {
                                            if ((*hptr2).get_IsHuman() != 0) {
                                                (unsafe {
                                                    HouseClass::Make_Enemy_24(
                                                        &raw mut (*hptr),
                                                        house2,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    HouseClass::Make_Ally_22(
                                                        &raw mut (*hptr),
                                                        house2,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut HousesType = &mut house2;
                                        operator_post_inc_2(_value, 0)
                                    });
                                }
                            }
                        }
                    }
                    (unsafe {
                        let _value: *mut HousesType = &mut house;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Adjust_Power(this: *mut Self, mut adjust: i32) {
        (*this).Power += adjust;
    }
pub unsafe fn Adjust_Drain(this: *mut Self, mut adjust: i32) {
        (*this).Drain += adjust;
    }
pub unsafe fn Find_Cell_In_Zone(
        this: *const Self,
        mut techno: *const TechnoClass,
        mut zone: ZoneType,
    ) -> i16 {
        if (techno).is_null() {
            return ((0) as i16);
        }
        let mut bestval: i32 = -1_i32;
        let mut bestcell: i32 = 0;
        let mut ttype: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(&raw const (*techno)) });
        let mut trycell: i16 = (unsafe { HouseClass::Random_Cell_In_Zone(this, zone) });
        let mut list: *const i16 = std::ptr::null();
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_BUILDING as i32))
        {
            list = (unsafe { TechnoClass::Occupy_List(&raw const (*(techno as *const TechnoClass)), true) });
        }
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < (((1) << (6)) * ((1) << (6)))) {
                'for_body: {
                    if (unsafe {
                        MapClass::In_Radar_9(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            cell,
                        )
                    }) && (((unsafe { HouseClass::Which_Zone_115(this, cell) }) as i32)
                        != (ZoneType_ZONE_NONE as i32))
                    {
                        let mut ok: bool = (unsafe {
                            TechnoTypeClass::Legal_Placement(&raw const (*ttype), cell)
                        });
                        if ((ok) && (!((list).is_null())))
                            && (!(unsafe {
                                MapClass::Passes_Proximity_Check(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_18,
                                    )),
                                    ttype,
                                    (*(*(*techno).House).Class).House,
                                    list,
                                    cell,
                                )
                            }))
                        {
                            ok = false;
                        }
                        if ok {
                            let mut dist: i32 = (unsafe {
                                let _from: u32 = (unsafe { Cell_Coord_83(cell) });
                                let _to: u32 = (unsafe { Cell_Coord_83(trycell) });
                                Distance_143(_from, _to)
                            });
                            if ((bestval) == (-1_i32)) || ((dist) < (bestval)) {
                                bestval = dist;
                                bestcell = (cell as i32);
                            }
                        }
                    }
                }
                cell.postfix_inc();
            }
        }
        return ((bestcell) as i16);
    }
pub unsafe fn Random_Cell_In_Zone(this: *const Self, mut zone: ZoneType) -> i16 {
        let mut coord: u32 = 0_u32;
        let mut maxdist: i32 = 0;
        'switch: {
            match { (zone as i32) } {
                __v if __v == (ZoneType_ZONE_CORE as i32) => {
                    coord = (unsafe {
                        let _coord: u32 = (*this).Center;
                        let _scatter: i32 = (unsafe { Random_Pick_90(0, (*this).Radius) });
                        Coord_Scatter_150(_coord, _scatter, true)
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_NORTH as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe { Coord_Y_78((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_86(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellY as i16),
                                )
                            }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe { Coord_Y_78((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_86(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellY as i16),
                                )
                            }))
                            - (256))
                    });
                    if ((maxdist) < (0)) {
                        break 'switch;
                    }
                    coord = (unsafe {
                        let _coord: u32 = (*this).Center;
                        let _y: i32 = (unsafe {
                            let _low: i32 = (if ((((*this).Radius) * (2)) < (maxdist)) {
                                (((*this).Radius) * (2))
                            } else {
                                (maxdist)
                            });
                            let _high: i32 = (if ((((*this).Radius) * (3)) < (maxdist)) {
                                (((*this).Radius) * (3))
                            } else {
                                (maxdist)
                            });
                            Random_Pick_90(_low, _high)
                        });
                        Coord_Move_85(
                            _coord,
                            (((((unsafe { Random_Pick_89(DirType_DIR_N, DirType_DIR_E) }) as i32)
                                - (((32) as DirType) as i32))
                                as DirType) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_EAST as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe {
                            Cell_To_Lepton_86(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellX)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellWidth)) as i16),
                            )
                        }) - (unsafe { Coord_X_77((*this).Center) }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe {
                            Cell_To_Lepton_86(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellX)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellWidth)) as i16),
                            )
                        }) - (unsafe { Coord_X_77((*this).Center) }))
                            - (256))
                    });
                    if ((maxdist) < (0)) {
                        break 'switch;
                    }
                    coord = (unsafe {
                        let _coord: u32 = (*this).Center;
                        let _y: i32 = (unsafe {
                            let _low: i32 = (if ((((*this).Radius) * (2)) < (maxdist)) {
                                (((*this).Radius) * (2))
                            } else {
                                (maxdist)
                            });
                            let _high: i32 = (if ((((*this).Radius) * (3)) < (maxdist)) {
                                (((*this).Radius) * (3))
                            } else {
                                (maxdist)
                            });
                            Random_Pick_90(_low, _high)
                        });
                        Coord_Move_85(
                            _coord,
                            ((unsafe { Random_Pick_89(DirType_DIR_NE, DirType_DIR_SE) }) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_SOUTH as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe {
                            Cell_To_Lepton_86(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellY)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellHeight)) as i16),
                            )
                        }) - (unsafe { Coord_Y_78((*this).Center) }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe {
                            Cell_To_Lepton_86(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                    .MapCellY)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellHeight)) as i16),
                            )
                        }) - (unsafe { Coord_Y_78((*this).Center) }))
                            - (256))
                    });
                    if ((maxdist) < (0)) {
                        break 'switch;
                    }
                    coord = (unsafe {
                        let _coord: u32 = (*this).Center;
                        let _y: i32 = (unsafe {
                            let _low: i32 = (if ((((*this).Radius) * (2)) < (maxdist)) {
                                (((*this).Radius) * (2))
                            } else {
                                (maxdist)
                            });
                            let _high: i32 = (if ((((*this).Radius) * (3)) < (maxdist)) {
                                (((*this).Radius) * (3))
                            } else {
                                (maxdist)
                            });
                            Random_Pick_90(_low, _high)
                        });
                        Coord_Move_85(
                            _coord,
                            ((unsafe { Random_Pick_89(DirType_DIR_SE, DirType_DIR_SW) }) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_WEST as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe { Coord_X_77((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_86(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellX as i16),
                                )
                            }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe { Coord_X_77((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_86(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                        .MapCellX as i16),
                                )
                            }))
                            - (256))
                    });
                    if ((maxdist) < (0)) {
                        break 'switch;
                    }
                    coord = (unsafe {
                        let _coord: u32 = (*this).Center;
                        let _y: i32 = (unsafe {
                            let _low: i32 = (if ((((*this).Radius) * (2)) < (maxdist)) {
                                (((*this).Radius) * (2))
                            } else {
                                (maxdist)
                            });
                            let _high: i32 = (if ((((*this).Radius) * (3)) < (maxdist)) {
                                (((*this).Radius) * (3))
                            } else {
                                (maxdist)
                            });
                            Random_Pick_90(_low, _high)
                        });
                        Coord_Move_85(
                            _coord,
                            ((unsafe { Random_Pick_89(DirType_DIR_SW, DirType_DIR_NW) }) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
        let mut cell: i16 = 0_i16;
        if ((coord) == (0_u32))
            || (!(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    (unsafe { Coord_Cell_84(coord) }),
                )
            }))
        {
            if ((zone as i32) == (ZoneType_ZONE_CORE as i32)) {
                cell = (unsafe { Coord_Cell_84((*this).Center) });
            } else {
                cell = (unsafe { HouseClass::Random_Cell_In_Zone(this, ZoneType_ZONE_CORE) });
            }
        } else {
            cell = (unsafe { Coord_Cell_84(coord) });
        }
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                cell,
            )
        }) {
            let mut x: i32 = (unsafe { Cell_X_79(cell) });
            let mut y: i32 = (unsafe { Cell_Y_80(cell) });
            if ((x) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellX)) {
                x = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellX;
            }
            if ((y) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellY)) {
                y = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellY;
            }
            if ((x)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellWidth)))
            {
                x = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellWidth))
                    - (1));
            }
            if ((y)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellHeight)))
            {
                y = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).MapCellHeight))
                    - (1));
            }
            cell = (unsafe { XY_Cell_81(x, y) });
        }
        return (cell);
    }
pub unsafe fn Get_Ally_Flags(this: *mut Self) -> u32 {
        return (*this).Allies;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _val_120_SyncCell<T>(T);
impl<T> std::ops::Deref for _val_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _val_120_SyncCell<T> {}
unsafe impl<T> Send for _val_120_SyncCell<T> {}

unsafe fn __static_init__val_120() -> _val_120_SyncCell<[i32; 9]> {
    _val_120_SyncCell(unsafe {
    [
        ((-(((((1) << (6)) + ((4) - (1))) / (4)) + (2))) - (1)),
        -(((((1) << (6)) + ((4) - (1))) / (4)) + (2)),
        ((-(((((1) << (6)) + ((4) - (1))) / (4)) + (2))) + (1)),
        -1_i32,
        0,
        1,
        ((((((1) << (6)) + ((4) - (1))) / (4)) + (2)) - (1)),
        (((((1) << (6)) + ((4) - (1))) / (4)) + (2)),
        ((((((1) << (6)) + ((4) - (1))) / (4)) + (2)) + (1)),
    ]

    })
}

/// The static, initialised exactly once.
pub static _val_120: std::sync::OnceLock<_val_120_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _val_120_get() -> &'static [i32; 9] {
    &_val_120.get_or_init(|| unsafe { __static_init__val_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _val_120_get_mut() -> &'static mut [i32; 9] {
    let cell = _val_120.get_or_init(|| unsafe { __static_init__val_120() });
    &mut (*(cell as *const _val_120_SyncCell<[i32; 9]> as *mut _val_120_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _thr_121_SyncCell<T>(T);
impl<T> std::ops::Deref for _thr_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _thr_121_SyncCell<T> {}
unsafe impl<T> Send for _thr_121_SyncCell<T> {}

unsafe fn __static_init__thr_121() -> _thr_121_SyncCell<[i32; 9]> {
    _thr_121_SyncCell(unsafe {  [2, 1, 2, 1, 0, 1, 2, 1, 2]
    })
}

/// The static, initialised exactly once.
pub static _thr_121: std::sync::OnceLock<_thr_121_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _thr_121_get() -> &'static [i32; 9] {
    &_thr_121.get_or_init(|| unsafe { __static_init__thr_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _thr_121_get_mut() -> &'static mut [i32; 9] {
    let cell = _thr_121.get_or_init(|| unsafe { __static_init__thr_121() });
    &mut (*(cell as *const _thr_121_SyncCell<[i32; 9]> as *mut _thr_121_SyncCell<[i32; 9]>)).0
}

pub unsafe fn Percent_Chance_138(mut percent: i32) -> bool {
    return ((unsafe { Random_Pick_90(0, 99) }) < (percent));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildChoice_91_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildChoice_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildChoice_91_SyncCell<T> {}
unsafe impl<T> Send for BuildChoice_91_SyncCell<T> {}

unsafe fn __static_init_BuildChoice_91() -> BuildChoice_91_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_> {
    BuildChoice_91_SyncCell(unsafe {
        {
            let mut __v: TFixedIHeapClass_HouseClass_BuildChoiceClass_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static BuildChoice_91: std::sync::OnceLock<BuildChoice_91_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildChoice_91_get() -> &'static TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    &BuildChoice_91.get_or_init(|| unsafe { __static_init_BuildChoice_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildChoice_91_get_mut() -> &'static mut TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    let cell = BuildChoice_91.get_or_init(|| unsafe { __static_init_BuildChoice_91() });
    &mut (*(cell as *const BuildChoice_91_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_> as *mut BuildChoice_91_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_>)).0
}
pub unsafe fn Round_Up_139(mut val: u16) -> u16 {
    if (((val as i32) & (255)) == (0)) {
        return val;
    }
    val = ((val as i32) & 65280) as u16;
    val = ((val as i32) + 256) as u16;
    val = ((val as i32) >> 8) as u16;
    return val;
}
pub unsafe fn fixed_140(mut val: i32) -> u16 {
    return (val as u16);
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_141 {
    pub AntiAir: i32,
    pub AntiArmor: i32,
    pub AntiInfantry: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _zones_142_SyncCell<T>(T);
impl<T> std::ops::Deref for _zones_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _zones_142_SyncCell<T> {}
unsafe impl<T> Send for _zones_142_SyncCell<T> {}

unsafe fn __static_init__zones_142() -> _zones_142_SyncCell<[ZoneType; 5]> {
    _zones_142_SyncCell(unsafe {
    [
        ZoneType_ZONE_CORE,
        ZoneType_ZONE_NORTH,
        ZoneType_ZONE_SOUTH,
        ZoneType_ZONE_EAST,
        ZoneType_ZONE_WEST,
    ]

    })
}

/// The static, initialised exactly once.
pub static _zones_142: std::sync::OnceLock<_zones_142_SyncCell<[ZoneType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _zones_142_get() -> &'static [ZoneType; 5] {
    &_zones_142.get_or_init(|| unsafe { __static_init__zones_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _zones_142_get_mut() -> &'static mut [ZoneType; 5] {
    let cell = _zones_142.get_or_init(|| unsafe { __static_init__zones_142() });
    &mut (*(cell as *const _zones_142_SyncCell<[ZoneType; 5]> as *mut _zones_142_SyncCell<[ZoneType; 5]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_144 {
    pub Structure: StructType,
    pub Urgency: UrgencyType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _types_145_SyncCell<T>(T);
impl<T> std::ops::Deref for _types_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _types_145_SyncCell<T> {}
unsafe impl<T> Send for _types_145_SyncCell<T> {}

unsafe fn __static_init__types_145() -> _types_145_SyncCell<[anon_144; 8]> {
    _types_145_SyncCell(unsafe {
    [
        anon_144 {
            Structure: StructType_STRUCT_BIO_LAB,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_144 {
            Structure: StructType_STRUCT_EYE,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_144 {
            Structure: StructType_STRUCT_RADAR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_144 {
            Structure: StructType_STRUCT_REPAIR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_144 {
            Structure: StructType_STRUCT_OBELISK,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_144 {
            Structure: StructType_STRUCT_TURRET,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_144 {
            Structure: StructType_STRUCT_ATOWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_144 {
            Structure: StructType_STRUCT_GTOWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _types_145: std::sync::OnceLock<_types_145_SyncCell<[anon_144; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _types_145_get() -> &'static [anon_144; 8] {
    &_types_145.get_or_init(|| unsafe { __static_init__types_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _types_145_get_mut() -> &'static mut [anon_144; 8] {
    let cell = _types_145.get_or_init(|| unsafe { __static_init__types_145() });
    &mut (*(cell as *const _types_145_SyncCell<[anon_144; 8]> as *mut _types_145_SyncCell<[anon_144; 8]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_146 {
    pub Structure: StructType,
    pub Urgency: UrgencyType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _types_147_SyncCell<T>(T);
impl<T> std::ops::Deref for _types_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _types_147_SyncCell<T> {}
unsafe impl<T> Send for _types_147_SyncCell<T> {}

unsafe fn __static_init__types_147() -> _types_147_SyncCell<[anon_146; 13]> {
    _types_147_SyncCell(unsafe {
    [
        anon_146 {
            Structure: StructType_STRUCT_BIO_LAB,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_146 {
            Structure: StructType_STRUCT_EYE,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_146 {
            Structure: StructType_STRUCT_RADAR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_146 {
            Structure: StructType_STRUCT_STORAGE,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_146 {
            Structure: StructType_STRUCT_REPAIR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_146 {
            Structure: StructType_STRUCT_OBELISK,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_TURRET,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_ATOWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_GTOWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_HELIPAD,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_146 {
            Structure: StructType_STRUCT_POWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_AIRSTRIP,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_146 {
            Structure: StructType_STRUCT_CONST,
            Urgency: UrgencyType_URGENCY_CRITICAL,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _types_147: std::sync::OnceLock<_types_147_SyncCell<[anon_146; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _types_147_get() -> &'static [anon_146; 13] {
    &_types_147.get_or_init(|| unsafe { __static_init__types_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _types_147_get_mut() -> &'static mut [anon_146; 13] {
    let cell = _types_147.get_or_init(|| unsafe { __static_init__types_147() });
    &mut (*(cell as *const _types_147_SyncCell<[anon_146; 13]> as *mut _types_147_SyncCell<[anon_146; 13]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_148 {
    pub Type: InfantryType,
    pub Value: i32,
}

pub unsafe fn __cpp2rust_init_globals() {
    *BuildChoice_91_get();
}
