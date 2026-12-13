use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `HOUSE.CPP` names the map, the house/team/object collections, the type
// tables, the multiplayer score globals and the BuildChoice heap;
// `function.h`/`EXTERNS.H` supply them in the shipped tree. They are defined
// here so the shipped bodies keep their spelling; `lib.rs` drives them
// through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/house/housestub.cpp`.
// ---------------------------------------------------------------------------

pub static mut ChronalVortex_41: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Frame_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Keyboard_49: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut TimeQuake_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut NewUnitsEnabled_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ChronoTankDuration_53: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RunningAsDLL_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CurrentObject_55: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ColorRemaps_56: std::cell::LazyCell<[ColorRemapStub; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut QuarryName_57: std::cell::LazyCell<[*const c_char; 12]> =
    std::cell::LazyCell::new(|| [std::ptr::null(); 12]);
pub static mut Map_58: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Houses_59: std::cell::LazyCell<DynamicVectorClass_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_60: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_63: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_64: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_65: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_66: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Triggers_67: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_68: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_69: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_70: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_71: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Vessels_72: std::cell::LazyCell<DynamicVectorClass_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Cheat_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Flag_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerWins_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerLoses_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Factories_93: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTriggers_94: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Logic_95: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_97: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_98: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ipx_99: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HidPage_101: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_108: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_112: std::cell::LazyCell<TFixedIHeapClass_HouseTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TriggerTypes_113: std::cell::LazyCell<TFixedIHeapClass_TriggerTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_114: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_115: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_116: std::cell::LazyCell<[InfantryTypeClass; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_117: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut VesselTypes_118: std::cell::LazyCell<[VesselTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TeamTypes_119: std::cell::LazyCell<DynamicVectorClass_TeamTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_120: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RedrawOptionsMenu_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MPSuperWeaponDisable_140: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut _3_4_34: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| {
        let mut f: fixed = unsafe { std::mem::zeroed() };
        unsafe { fixed::construct_5(&mut f, 3, 4) };
        f
    });
pub static mut NowSavingGame_171: std::cell::LazyCell<bool> =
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
pub type WaypointType = u8;
pub const WaypointType_WAYPT_HOME: WaypointType = 98;
pub const WaypointType_WAYPT_REINF: WaypointType = 99;
pub const WaypointType_WAYPT_SPECIAL: WaypointType = 100;
pub const WaypointType_WAYPT_COUNT: WaypointType = 101;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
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
pub const UnitType_UNIT_PHASE: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub const UnitType_UNIT_RA_COUNT: UnitType = 17;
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
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_MISSILESUB: VesselType = 5;
pub const VesselType_VESSEL_CARRIER: VesselType = 6;
pub const VesselType_VESSEL_COUNT: VesselType = 7;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub const VesselType_VESSEL_RA_COUNT: VesselType = 5;
pub type QuarryType = u8;
pub const QuarryType_QUARRY_NONE: QuarryType = 0;
pub const QuarryType_QUARRY_ANYTHING: QuarryType = 1;
pub const QuarryType_QUARRY_BUILDINGS: QuarryType = 2;
pub const QuarryType_QUARRY_HARVESTERS: QuarryType = 3;
pub const QuarryType_QUARRY_INFANTRY: QuarryType = 4;
pub const QuarryType_QUARRY_VEHICLES: QuarryType = 5;
pub const QuarryType_QUARRY_VESSELS: QuarryType = 6;
pub const QuarryType_QUARRY_FACTORIES: QuarryType = 7;
pub const QuarryType_QUARRY_DEFENSE: QuarryType = 8;
pub const QuarryType_QUARRY_THREAT: QuarryType = 9;
pub const QuarryType_QUARRY_POWER: QuarryType = 10;
pub const QuarryType_QUARRY_FAKES: QuarryType = 11;
pub const QuarryType_QUARRY_COUNT: QuarryType = 12;
pub const QuarryType_QUARRY_FIRST: QuarryType = 0;
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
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
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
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
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none3: VoxType = 20;
pub const VoxType_VOX_none4: VoxType = 21;
pub const VoxType_VOX_UNIT_LOST: VoxType = 22;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 23;
pub const VoxType_VOX_PREPARE: VoxType = 24;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 25;
pub const VoxType_VOX_SUSPENDED: VoxType = 26;
pub const VoxType_VOX_REPAIRING: VoxType = 27;
pub const VoxType_VOX_none5: VoxType = 28;
pub const VoxType_VOX_none6: VoxType = 29;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 30;
pub const VoxType_VOX_none7: VoxType = 31;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 32;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 33;
pub const VoxType_VOX_none8: VoxType = 34;
pub const VoxType_VOX_none9: VoxType = 35;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 36;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 37;
pub const VoxType_VOX_CHRONO_READY: VoxType = 38;
pub const VoxType_VOX_CHRONO_TEST: VoxType = 39;
pub const VoxType_VOX_HQ_UNDER_ATTACK: VoxType = 40;
pub const VoxType_VOX_CENTER_DEACTIVATED: VoxType = 41;
pub const VoxType_VOX_CONVOY_APPROACHING: VoxType = 42;
pub const VoxType_VOX_CONVOY_UNIT_LOST: VoxType = 43;
pub const VoxType_VOX_EXPLOSIVE_PLACED: VoxType = 44;
pub const VoxType_VOX_MONEY_STOLEN: VoxType = 45;
pub const VoxType_VOX_SHIP_LOST: VoxType = 46;
pub const VoxType_VOX_SATALITE_LAUNCHED: VoxType = 47;
pub const VoxType_VOX_SONAR_AVAILABLE: VoxType = 48;
pub const VoxType_VOX_none10: VoxType = 49;
pub const VoxType_VOX_SOVIET_FORCES_APPROACHING: VoxType = 50;
pub const VoxType_VOX_SOVIET_REINFORCEMENTS: VoxType = 51;
pub const VoxType_VOX_TRAINING: VoxType = 52;
pub const VoxType_VOX_ABOMB_READY: VoxType = 53;
pub const VoxType_VOX_ABOMB_LAUNCH: VoxType = 54;
pub const VoxType_VOX_ALLIES_N: VoxType = 55;
pub const VoxType_VOX_ALLIES_S: VoxType = 56;
pub const VoxType_VOX_ALLIES_E: VoxType = 57;
pub const VoxType_VOX_ALLIES_W: VoxType = 58;
pub const VoxType_VOX_OBJECTIVE1: VoxType = 59;
pub const VoxType_VOX_OBJECTIVE2: VoxType = 60;
pub const VoxType_VOX_OBJECTIVE3: VoxType = 61;
pub const VoxType_VOX_IRON_CHARGING: VoxType = 62;
pub const VoxType_VOX_IRON_READY: VoxType = 63;
pub const VoxType_VOX_RESCUED: VoxType = 64;
pub const VoxType_VOX_OBJECTIVE_NOT: VoxType = 65;
pub const VoxType_VOX_SIGNAL_N: VoxType = 66;
pub const VoxType_VOX_SIGNAL_S: VoxType = 67;
pub const VoxType_VOX_SIGNAL_E: VoxType = 68;
pub const VoxType_VOX_SIGNAL_W: VoxType = 69;
pub const VoxType_VOX_SPY_PLANE: VoxType = 70;
pub const VoxType_VOX_FREED: VoxType = 71;
pub const VoxType_VOX_UPGRADE_ARMOR: VoxType = 72;
pub const VoxType_VOX_UPGRADE_FIREPOWER: VoxType = 73;
pub const VoxType_VOX_UPGRADE_SPEED: VoxType = 74;
pub const VoxType_VOX_MISSION_TIMER: VoxType = 75;
pub const VoxType_VOX_UNIT_FULL: VoxType = 76;
pub const VoxType_VOX_UNIT_REPAIRED: VoxType = 77;
pub const VoxType_VOX_TIME_40: VoxType = 78;
pub const VoxType_VOX_TIME_30: VoxType = 79;
pub const VoxType_VOX_TIME_20: VoxType = 80;
pub const VoxType_VOX_TIME_10: VoxType = 81;
pub const VoxType_VOX_TIME_5: VoxType = 82;
pub const VoxType_VOX_TIME_4: VoxType = 83;
pub const VoxType_VOX_TIME_3: VoxType = 84;
pub const VoxType_VOX_TIME_2: VoxType = 85;
pub const VoxType_VOX_TIME_1: VoxType = 86;
pub const VoxType_VOX_TIME_STOP: VoxType = 87;
pub const VoxType_VOX_UNIT_SOLD: VoxType = 88;
pub const VoxType_VOX_TIMER_STARTED: VoxType = 89;
pub const VoxType_VOX_TARGET_RESCUED: VoxType = 90;
pub const VoxType_VOX_TARGET_FREED: VoxType = 91;
pub const VoxType_VOX_TANYA_RESCUED: VoxType = 92;
pub const VoxType_VOX_STRUCTURE_SOLD: VoxType = 93;
pub const VoxType_VOX_SOVIET_FORCES_FALLEN: VoxType = 94;
pub const VoxType_VOX_SOVIET_SELECTED: VoxType = 95;
pub const VoxType_VOX_SOVIET_EMPIRE_FALLEN: VoxType = 96;
pub const VoxType_VOX_OPERATION_TERMINATED: VoxType = 97;
pub const VoxType_VOX_OBJECTIVE_REACHED: VoxType = 98;
pub const VoxType_VOX_OBJECTIVE_NOT_REACHED: VoxType = 99;
pub const VoxType_VOX_OBJECTIVE_MET: VoxType = 100;
pub const VoxType_VOX_MERCENARY_RESCUED: VoxType = 101;
pub const VoxType_VOX_MERCENARY_FREED: VoxType = 102;
pub const VoxType_VOX_KOSOYGEN_FREED: VoxType = 103;
pub const VoxType_VOX_FLARE_DETECTED: VoxType = 104;
pub const VoxType_VOX_COMMANDO_RESCUED: VoxType = 105;
pub const VoxType_VOX_COMMANDO_FREED: VoxType = 106;
pub const VoxType_VOX_BUILDING_IN_PROGRESS: VoxType = 107;
pub const VoxType_VOX_ATOM_PREPPING: VoxType = 108;
pub const VoxType_VOX_ALLIED_SELECTED: VoxType = 109;
pub const VoxType_VOX_ABOMB_PREPPING: VoxType = 110;
pub const VoxType_VOX_ATOM_LAUNCHED: VoxType = 111;
pub const VoxType_VOX_ALLIED_FORCES_FALLEN: VoxType = 112;
pub const VoxType_VOX_ABOMB_AVAILABLE: VoxType = 113;
pub const VoxType_VOX_ALLIED_REINFORCEMENTS: VoxType = 114;
pub const VoxType_VOX_SAVE1: VoxType = 115;
pub const VoxType_VOX_LOAD1: VoxType = 116;
pub const VoxType_VOX_COUNT: VoxType = 117;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_AIR: SourceType = 4;
pub const SourceType_SOURCE_COUNT: SourceType = 5;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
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
pub type LandType = c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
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
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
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
pub const WeaponType_WEAPON_CARRIER: WeaponType = 42;
pub const WeaponType_WEAPON_COUNT: WeaponType = 43;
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
pub type DirType = u32;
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
pub const DirType_DIR_MAX: DirType = 255;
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
pub type CrateType = u8;
pub const CrateType_CRATE_MONEY: CrateType = 0;
pub const CrateType_CRATE_UNIT: CrateType = 1;
pub const CrateType_CRATE_PARA_BOMB: CrateType = 2;
pub const CrateType_CRATE_HEAL_BASE: CrateType = 3;
pub const CrateType_CRATE_CLOAK: CrateType = 4;
pub const CrateType_CRATE_EXPLOSION: CrateType = 5;
pub const CrateType_CRATE_NAPALM: CrateType = 6;
pub const CrateType_CRATE_SQUAD: CrateType = 7;
pub const CrateType_CRATE_DARKNESS: CrateType = 8;
pub const CrateType_CRATE_REVEAL: CrateType = 9;
pub const CrateType_CRATE_SONAR: CrateType = 10;
pub const CrateType_CRATE_ARMOR: CrateType = 11;
pub const CrateType_CRATE_SPEED: CrateType = 12;
pub const CrateType_CRATE_FIREPOWER: CrateType = 13;
pub const CrateType_CRATE_ICBM: CrateType = 14;
pub const CrateType_CRATE_TIMEQUAKE: CrateType = 15;
pub const CrateType_CRATE_INVULN: CrateType = 16;
pub const CrateType_CRATE_VORTEX: CrateType = 17;
pub const CrateType_CRATE_COUNT: CrateType = 18;
pub const CrateType_CRATE_FIRST: CrateType = 0;
pub type TeamMissionType = c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACK: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATT_WAYPT: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_FORMATION: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_DEPLOY: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_HOUND_DOG: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_DO: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_SET_GLOBAL: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_INVULNERABLE: TeamMissionType = 13;
pub const TeamMissionType_TMISSION_LOAD: TeamMissionType = 14;
pub const TeamMissionType_TMISSION_SPY: TeamMissionType = 15;
pub const TeamMissionType_TMISSION_PATROL: TeamMissionType = 16;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 17;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
pub type BStateType = c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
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
pub const VocType_VOC_x9: VocType = 127;
pub const VocType_VOC_x10: VocType = 128;
pub const VocType_VOC_THIEF_MOVEOUT: VocType = 129;
pub const VocType_VOC_THIEF_OKAY: VocType = 130;
pub const VocType_VOC_x11: VocType = 131;
pub const VocType_VOC_THIEF_WHAT: VocType = 132;
pub const VocType_VOC_THIEF_AFFIRM: VocType = 133;
pub const VocType_VOC_STAVCMDR: VocType = 134;
pub const VocType_VOC_STAVCRSE: VocType = 135;
pub const VocType_VOC_STAVYES: VocType = 136;
pub const VocType_VOC_STAVMOV: VocType = 137;
pub const VocType_VOC_BUZZY1: VocType = 138;
pub const VocType_VOC_RAMBO1: VocType = 139;
pub const VocType_VOC_RAMBO2: VocType = 140;
pub const VocType_VOC_RAMBO3: VocType = 141;
pub const VocType_VOC_MECHYES1: VocType = 142;
pub const VocType_VOC_MECHHOWDY1: VocType = 143;
pub const VocType_VOC_MECHRISE1: VocType = 144;
pub const VocType_VOC_MECHHUH1: VocType = 145;
pub const VocType_VOC_MECHHEAR1: VocType = 146;
pub const VocType_VOC_MECHLAFF1: VocType = 147;
pub const VocType_VOC_MECHBOSS1: VocType = 148;
pub const VocType_VOC_MECHYEEHAW1: VocType = 149;
pub const VocType_VOC_MECHHOTDIG1: VocType = 150;
pub const VocType_VOC_MECHWRENCH1: VocType = 151;
pub const VocType_VOC_STBURN1: VocType = 152;
pub const VocType_VOC_STCHRGE1: VocType = 153;
pub const VocType_VOC_STCRISP1: VocType = 154;
pub const VocType_VOC_STDANCE1: VocType = 155;
pub const VocType_VOC_STJUICE1: VocType = 156;
pub const VocType_VOC_STJUMP1: VocType = 157;
pub const VocType_VOC_STLIGHT1: VocType = 158;
pub const VocType_VOC_STPOWER1: VocType = 159;
pub const VocType_VOC_STSHOCK1: VocType = 160;
pub const VocType_VOC_STYES1: VocType = 161;
pub const VocType_VOC_CHRONOTANK1: VocType = 162;
pub const VocType_VOC_MECH_FIXIT1: VocType = 163;
pub const VocType_VOC_MAD_CHARGE: VocType = 164;
pub const VocType_VOC_MAD_EXPLODE: VocType = 165;
pub const VocType_VOC_SHOCK_TROOP1: VocType = 166;
pub const VocType_VOC_BEACON: VocType = 167;
pub const VocType_VOC_COUNT: VocType = 168;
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
pub const TextPrintType_TPF_METAL12: TextPrintType = 8;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_TYPE: TextPrintType = 10;
pub const TextPrintType_TPF_SCORE: TextPrintType = 11;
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
pub unsafe fn operator_post_inc_14(mut value: *mut VesselType, mut _a1: i32) -> *mut VesselType {
    (*value) = ((((*value) as i32) + (1)) as VesselType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(
    mut value: *mut SpecialWeaponType,
    mut _a1: i32,
) -> *mut SpecialWeaponType {
    (*value) = ((((*value) as i32) + (1)) as SpecialWeaponType);
    return &mut (*value);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NoInitClass {}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_16_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_16_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_16_SyncCell<T> {}

unsafe fn __static_init_PRECISION_16() -> PRECISION_16_SyncCell<u32> {
    PRECISION_16_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_16: std::sync::OnceLock<PRECISION_16_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_16_get() -> &'static u32 {
    &PRECISION_16.get_or_init(|| unsafe { __static_init_PRECISION_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_16_get_mut() -> &'static mut u32 {
    let cell = PRECISION_16.get_or_init(|| unsafe { __static_init_PRECISION_16() });
    &mut (*(cell as *const PRECISION_16_SyncCell<u32> as *mut PRECISION_16_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_17(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_div_18(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_add_19(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_5: fixed = std::mem::zeroed();
        let mut __tmp_4: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_add(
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
        let mut __tmp_7: fixed = std::mem::zeroed();
        let mut __tmp_6: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_sub(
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
        let mut __tmp_8: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                })) < ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_gt_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_le_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_ge_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_eq_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_ne_26(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_37 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_36 {
    pub Raw: u32,
    pub Composite: anon_37,
}
impl Default for anon_36 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]

#[derive(Copy, Clone)]
pub struct fixed {
    pub Data: anon_36,
}
impl fixed {
    pub unsafe fn construct_5(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_36>::default());
        (*this).Data.Raw = if ((denominator) == (0)) {
            0_u32
        } else {
            (((((numerator as u32) as u64) << (16)).wrapping_div(((denominator as u32) as u64)))
                as u32)
        };
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_36>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_36>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_36>::default());
        value += ((1_f32)
            / (((*PRECISION_16_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_16_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_4(this: *mut Self, mut value: f64) {
        (&raw mut (*this).Data).write(<anon_36>::default());
        let mut v: f32 = (value as f32);
        v += ((1_f32)
            / (((*PRECISION_16_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((v) - (((v as u16) as i32) as f32))
            * ((*PRECISION_16_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (v as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_16_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_16_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_16_get_mut()) as u64)))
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
                != (*PRECISION_16_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*PRECISION_16_get_mut()) as u64),
            ))
            .wrapping_add(
                (((*PRECISION_16_get_mut()) >> (1)) as u64),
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
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_mul_assign_9(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
    }
    pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_mul_assign_10(&raw mut t, rvalue) });
        return ((unsafe { fixed::to_u32(&raw const t) }) as i32);
    }
    pub unsafe fn operator_div_17(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_div_assign_11(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
    }
    pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_div_assign_12(&raw mut t, rvalue) });
        return ((unsafe { fixed::to_u32(&raw const t) }) as i32);
    }
    pub unsafe fn operator_add(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_add_assign(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
    }
    pub unsafe fn operator_sub(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_sub_assign(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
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
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_shr_assign(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        let mut t: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_shl_assign(&raw mut t, rvalue) });
        std::ptr::write(__return, t);;
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_32(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_gt_33(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_le_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_ge_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_eq_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_ne_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*PRECISION_16_get_mut())
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*PRECISION_16_get_mut()) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        } else {
            (unsafe { fixed::Round_Down(this) });
        }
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_HouseTypeClass_ {
    pub Ptr: *mut HouseTypeClass,
}
impl CCPtr_HouseTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut HouseTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut ptr: *mut HouseTypeClass,
    ) -> *mut CCPtr_HouseTypeClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
    pub unsafe fn operator_arrow_6(this: *mut Self) -> *mut HouseTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow_7(this: *const Self) -> *const HouseTypeClass {
        return ((*this).Ptr).cast_const();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {}
    pub unsafe fn Get_Frame() -> u32 {
        return ((0) as u32);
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
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).DelayTime = set;
        return &mut (*this);
    }
    pub unsafe fn operator_eq_8(this: *const Self, mut value: i32) -> bool {
        return (((*this).DelayTime) == (value as u32));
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
pub unsafe fn Percent_Chance_38(mut percent: i32) -> bool {
    return ((unsafe { IRandom_39(0, 99) }) < (percent));
}
pub unsafe fn Round_Up_40(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ChronalVortexClass {
    pub Active: i32,
}
impl ChronalVortexClass {
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (((*this).Active) != (0));
    }
    pub unsafe fn Appear(this: *mut Self, mut coordinate: u32) {
        (*this).Active = 1;
    }
    pub unsafe fn Disappear(this: *mut Self) {
        (*this).Active = 0;
    }
    pub unsafe fn AI(this: *mut Self) {}
}
impl Default for ChronalVortexClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClass = std::mem::zeroed();

                __v
            }
        }
    }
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
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
pub type anon_43 = u32;
pub const anon_43_ANIMATION_STAGES: anon_43 = 54;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SuperClass {
    /// Packed bitfields: IsPowered bits 0..1, IsPresent bits 1..2, IsOneTime bits 2..3, IsReady bits 3..4, IsSuspended bits 4..5.
    pub Bits_IsPowered: u32,
    pub Control: CDTimerClass_FrameTimerClass_,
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
    pub fn get_IsPowered(&self) -> u32 {
        (((self.Bits_IsPowered >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPowered(&mut self, value: u32) {
        self.Bits_IsPowered = (self.Bits_IsPowered & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsPresent(&self) -> u32 {
        (((self.Bits_IsPowered >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPresent(&mut self, value: u32) {
        self.Bits_IsPowered = (self.Bits_IsPowered & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsOneTime(&self) -> u32 {
        (((self.Bits_IsPowered >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOneTime(&mut self, value: u32) {
        self.Bits_IsPowered = (self.Bits_IsPowered & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsReady(&self) -> u32 {
        (((self.Bits_IsPowered >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReady(&mut self, value: u32) {
        self.Bits_IsPowered = (self.Bits_IsPowered & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSuspended(&self) -> u32 {
        (((self.Bits_IsPowered >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuspended(&mut self, value: u32) {
        self.Bits_IsPowered = (self.Bits_IsPowered & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl SuperClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (*this).set_IsPowered(0_u32);
        (*this).set_IsPresent(0_u32);
        (*this).set_IsOneTime(0_u32);
        (*this).set_IsReady(0_u32);
        (*this).set_IsSuspended(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Control, x);
        (&raw mut (*this).OldStage).write(0_i32);
        (&raw mut (*this).SuspendTime).write(0_i32);
        (&raw mut (*this).VoxRecharge).write((0 as c_char));
        (&raw mut (*this).VoxCharging).write((0 as c_char));
        (&raw mut (*this).VoxImpatient).write((0 as c_char));
        (&raw mut (*this).VoxSuspend).write((0 as c_char));
        (&raw mut (*this).RechargeTime).write(0_i32);
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return (((*this).get_IsReady()) != 0);
    }
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return (((*this).get_IsPresent()) != 0);
    }
    pub unsafe fn Is_One_Time(this: *const Self) -> bool {
        return (((*this).get_IsOneTime() != 0) && ((*this).get_IsPresent() != 0));
    }
    pub unsafe fn Is_Powered(this: *const Self) -> bool {
        return (((*this).get_IsPowered()) != 0);
    }
    pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return ((*this).RechargeTime);
    }
}
impl Default for SuperClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperClass = std::mem::zeroed();

                __v
            }
        }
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
                let mut __tmp_15 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
                let mut __tmp_16 = { (size as usize) };
                if __tmp_16 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_15, buffer, __tmp_16)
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
                let mut __tmp_17 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut c_void) };
                let mut __tmp_18 = { (size as usize) };
                if __tmp_18 != 0 {
                    ::std::ptr::copy_nonoverlapping(buffer, __tmp_17, __tmp_18)
                }
                __tmp_17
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
pub type anon_44 = u32;
pub const anon_44_NORMAL: anon_44 = 0;
pub const anon_44_INVERSE: anon_44 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MonoClass {}
impl MonoClass {
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Hide(this: *mut Self) {}
    pub unsafe fn Show(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FacingClass {
    pub CurrentFacing: DirType,
    pub DesiredFacing: DirType,
}
impl FacingClass {
    pub unsafe fn construct_1(this: *mut Self, mut dir: DirType) {
        (&raw mut (*this).CurrentFacing).write(0_u32);
        (&raw mut (*this).DesiredFacing).write(0_u32);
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
pub type FormationType = u8;
pub const FormationType_FORMATION_NONE: FormationType = 0;
pub const FormationType_FORMATION_LINE: FormationType = 1;
pub const FormationType_FORMATION_COLUMN: FormationType = 2;
pub const FormationType_FORMATION_DIAMOND: FormationType = 3;
pub const FormationType_FORMATION_KEG: FormationType = 4;
pub const FormationType_FORMATION_COUNT: FormationType = 5;
pub const FormationType_FORMATION_FIRST: FormationType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_45 {
    pub Formation: FormationType,
    pub Quarry: QuarryType,
    pub Mission: MissionType,
    pub Value: i32,
}
impl Default for anon_45 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: anon_45,
}
impl Default for TeamMissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMemberClass {
    pub Quantity: i32,
    pub Class: *const TechnoTypeClass,
}
impl Default for TeamMemberClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMemberClass = std::mem::zeroed();

                __v
            }
        }
    }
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return (false);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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

impl FootClass {
    unsafe fn Is_Foot(this: *const Self) -> bool {
        return (true);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub MoebiusCell: i16,
    pub MoebiusCountDown: i32,
    pub Bits_IsMoebius: u32,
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

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsMoebius >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsMoebius = (self.Bits_IsMoebius & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub MoebiusCell: i16,
    pub MoebiusCountDown: i32,
    pub Bits_IsMoebius: u32,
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

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsMoebius >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsMoebius = (self.Bits_IsMoebius & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub MoebiusCell: i16,
    pub MoebiusCountDown: i32,
    pub Bits_IsMoebius: u32,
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

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsMoebius >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsMoebius = (self.Bits_IsMoebius & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub MoebiusCell: i16,
    pub MoebiusCountDown: i32,
    pub Bits_IsMoebius: u32,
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

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsMoebius >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsMoebius = (self.Bits_IsMoebius & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
pub struct VesselClass {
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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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
    pub MoebiusCell: i16,
    pub MoebiusCountDown: i32,
    pub Bits_IsMoebius: u32,
    pub Class_VesselClass: *const VesselTypeClass,
    pub Flagged: HousesType,
    pub PulseCountDown: i32,
}
impl VesselClass {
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

impl VesselClass {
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

impl VesselClass {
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

impl VesselClass {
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

impl VesselClass {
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

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsMoebius >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsMoebius = (self.Bits_IsMoebius & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = std::mem::zeroed();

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
    pub IronCurtainCountDown: i32,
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
    pub FlashCountPerPlayer: [u32; 20],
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

    #[inline]
    pub fn get_HasFired(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_HasFired(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsJammed(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammed(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

}

impl BuildingClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn Spied_By(this: *const Self) -> i32 {
        return (0);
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
    pub ID: i32,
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
    pub fn get_JustAltered(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_JustAltered(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsMoving(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoving(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsNextMission(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNextMission(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_Suspended(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Suspended(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub House: HousesType,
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
pub struct TriggerClass {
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
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
}
impl AbstractTypeClass {
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        return (c"").as_ptr();
    }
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
    pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        return (0);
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
    pub ID: i32,
    pub Prerequisite: StructType,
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
    pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        return (((*this).Ownable) as i32);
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
    pub ID: i32,
    pub Prerequisite: StructType,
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
    pub ID: i32,
    pub Prerequisite: StructType,
    pub Bits_IsCrateGoodie: u32,
    pub Type: UnitType,
    pub Speed: SpeedType,
    pub ROT: u8,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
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
#[derive(Copy, Clone, Default)]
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
    pub ID: i32,
    pub Prerequisite: StructType,
    pub Bits_IsFemale: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 21],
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
    pub ID: i32,
    pub Prerequisite: StructType,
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

impl AircraftTypeClass {
pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_117))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {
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
    pub ID: i32,
    pub Prerequisite: StructType,
    pub Bits_IsPieceOfEight: u32,
    pub Type: VesselType,
    pub TurretOffset: i8,
    pub Mission: MissionType,
}
impl VesselTypeClass {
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

impl VesselTypeClass {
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

impl VesselTypeClass {
    #[inline]
    pub fn get_IsPieceOfEight(&self) -> u32 {
        (((self.Bits_IsPieceOfEight >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPieceOfEight(&mut self, value: u32) {
        self.Bits_IsPieceOfEight = (self.Bits_IsPieceOfEight & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
#[derive(Default)]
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
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
}
impl HouseTypeClass {
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (if !((*this).IniName).is_null() {
            (*this).IniName
        } else {
            c"".as_ptr()
        });
    }
pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_HouseTypeClass_::Ptr_12(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_112)),
                (house as i32),
            )
        }));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsActive: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionClass; 20],
    pub Members: [TeamMemberClass; 5],
    pub Origin: i32,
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
pub struct DynamicVectorClass_SessionPlayerClass_ptr_ {
    Items: [*mut SessionPlayerClass; 1024],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_SessionPlayerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_SessionPlayerClass_ptr_ =
                    std::mem::zeroed();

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
    pub unsafe fn operator_index_15(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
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
    pub unsafe fn Delete_13(this: *mut Self, mut index: i32) {
        if ((index) >= (0)) && ((index) < ((*this).ActiveCount)) {
            {
                let mut i: i32 = index;
                'loop_: while (((i) + (1)) < ((*this).ActiveCount)) {
                    'for_body: {
                        (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                    }
                    i.postfix_inc();
                }
            }
            (*this).ActiveCount.postfix_dec();
        }
    }
    pub unsafe fn Delete_14(this: *mut Self, object: *const *mut TriggerClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (*object)) {
                        (unsafe { DynamicVectorClass_TriggerClass_ptr_::Delete_13(this, i) });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn operator_index_15(this: *mut Self, mut index: i32) -> *mut *mut TriggerClass {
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
pub struct DynamicVectorClass_VesselClass_ptr_ {
    Items: [*mut VesselClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_VesselClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut VesselClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_VesselClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_VesselClass_ptr_ {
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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseTypeClass_ {
    Storage: [u8; 4096],
    ActiveCount: i32,
}
impl TFixedIHeapClass_HouseTypeClass_ {
    pub unsafe fn Ptr_12(this: *mut Self, mut index: i32) -> *mut HouseTypeClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<HouseTypeClass>() as usize)))
                as isize,
        )) as *mut HouseTypeClass);
    }
}
impl Default for TFixedIHeapClass_HouseTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_HouseTypeClass_ {
                Storage: [0_u8; 4096],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TriggerTypeClass_ {
    Storage: [u8; 4096],
    ActiveCount: i32,
}
impl TFixedIHeapClass_TriggerTypeClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_12(this: *mut Self, mut index: i32) -> *mut TriggerTypeClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<TriggerTypeClass>() as usize)))
                as isize,
        )) as *mut TriggerTypeClass);
    }
}
impl Default for TFixedIHeapClass_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TriggerTypeClass_ {
                Storage: [0_u8; 4096],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C, align(8))]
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
pub unsafe fn Ptr_12(this: *mut Self, mut index: i32) -> *mut HouseClass_BuildChoiceClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize)
                .wrapping_mul((::std::mem::size_of::<HouseClass_BuildChoiceClass>() as usize)))
                as isize,
        )) as *mut HouseClass_BuildChoiceClass);
    }
pub unsafe fn Save(this: *const Self, _a0: *mut Pipe) -> i32 {
        return ((true) as i32);
    }
pub unsafe fn Load(this: *mut Self, _a0: *mut Straw) -> i32 {
        return (0);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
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
pub struct anon_47 {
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
pub union anon_46 {
    pub Occupy: anon_47,
    pub Composite: u8,
}
impl Default for anon_46 {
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
    pub Flag: anon_46,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub SaveLoadPadding: [u8; 28],
    pub Zones: [MoveType; 4],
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
    pub IsTargettingMode: SpecialWeaponType,
    pub Bits_IsSellMode: u32,
    pub FadingLight: [u8; 256],
    pub Cells: [CellClass; 4096],
    pub SaveLoadPadding: [u8; 1024],
    pub TacPixelX: i32,
    pub TacPixelY: i32,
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
    pub fn get_IsSellMode(&self) -> u32 {
        (((self.Bits_IsSellMode >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSellMode(&mut self, value: u32) {
        self.Bits_IsSellMode = (self.Bits_IsSellMode & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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

pub struct DifficultyClass {
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
    pub RepairDelay: fixed,
    pub BuildDelay: fixed,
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

pub struct RulesClass {
    pub BaseSizeAdd: i32,
    pub PowerSurplus: i32,
    pub AttackInterval: fixed,
    pub PowerEmergencyFraction: fixed,
    pub RefineryLimit: i32,
    pub RefineryRatio: fixed,
    pub BarracksLimit: i32,
    pub BarracksRatio: fixed,
    pub WarLimit: i32,
    pub WarRatio: fixed,
    pub DefenseLimit: i32,
    pub DefenseRatio: fixed,
    pub AALimit: i32,
    pub AARatio: fixed,
    pub TeslaLimit: i32,
    pub TeslaRatio: fixed,
    pub HelipadLimit: i32,
    pub HelipadRatio: fixed,
    pub AirstripLimit: i32,
    pub AirstripRatio: fixed,
    pub MaxIQ: i32,
    pub IQProduction: i32,
    pub IQAircraft: i32,
    pub IQHarvester: i32,
    pub InfantryReserve: i32,
    pub InfantryBaseMult: i32,
    pub IsComputerParanoid: bool,
    pub AllowSuperWeapons: bool,
    pub AttackDelay: fixed,
    pub TurboBoost: fixed,
    pub BadgerBombCount: i32,
    pub BuildingMax: i32,
    pub InfantryMax: i32,
    pub UnitMax: i32,
    pub VesselMax: i32,
    pub ChronoDuration: fixed,
    pub ChronoTechLevel: i32,
    pub ChronoTime: fixed,
    pub GPSTechLevel: i32,
    pub GPSTime: fixed,
    pub IronCurtainDuration: fixed,
    pub IronCurtainTime: fixed,
    pub NukeTime: fixed,
    pub ParaBombTime: fixed,
    pub ParaBombTechLevel: i32,
    pub ParaInfantryTime: fixed,
    pub ParaInfantryTechLevel: i32,
    pub SonarTime: fixed,
    pub SpyTime: fixed,
    pub SpyPlaneTechLevel: i32,
    pub GameSpeedBias: fixed,
    pub VortexChance: fixed,
    pub QuakeChance: fixed,
    pub SavourDelay: fixed,
    pub AutocreateTime: fixed,
    pub MessageDelay: i32,
    pub DamageDelay: i32,
    pub SpeakDelay: i32,
    pub TeamDelay: i32,
    pub ConditionYellow: i32,
    pub RefundPercent: i32,
    pub IsAllyReveal: bool,
    pub IQSuperWeapons: i32,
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
#[derive(Copy, Clone, Default)]
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessagesClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_48 {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionPlayerClass {
    pub ID: HousesType,
    pub Name: [c_char; 12],
    pub Player: anon_48,
}
impl Default for SessionPlayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionPlayerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub ColorIdx: PlayerColorType,
    pub ObiWan: i32,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub NumScores: i32,
    pub Winner: i32,
    pub CurGame: i32,
    pub Score: [MPlayerScoreType; 8],
    pub Players: DynamicVectorClass_SessionPlayerClass_ptr_,
    pub Messages: MessagesClass,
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
    pub CDifficulty: DiffType,
    /// Packed bitfields: IsNoSpyPlane bits 0..1.
    pub Bits_IsNoSpyPlane: u32,
    pub GlobalFlags: [bool; 30],
    pub AutoSonarTimer: CDTimerClass_FrameTimerClass_,
    pub Waypoint: [i16; 101],
}
impl ScenarioClass {
    #[inline]
    pub fn get_IsNoSpyPlane(&self) -> u32 {
        (((self.Bits_IsNoSpyPlane >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNoSpyPlane(&mut self, value: u32) {
        self.Bits_IsNoSpyPlane = (self.Bits_IsNoSpyPlane & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ColorRemapStub {
    pub RemapTable: *const u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameOptionsClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    /// Packed bitfields: IsJurassic bits 0..1, IsCaptureTheFlag bits 1..2, IsVisceroids bits 2..3, IsEarlyWin bits 3..4.
    pub Bits_IsJurassic: u32,
    pub ModernBalance: bool,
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
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub House: HousesType,
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn Coord_X_121(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_122(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_123(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_124(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_125(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_126(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_127(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_123(cell) });
        let _y: i32 = (unsafe { Cell_Y_124(cell) });
        XY_Coord_126(_x, _y)
    });
}
pub unsafe fn Coord_Cell_128(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_129(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_121(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_122(coord) }) + (y));
        XY_Coord_126(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_130(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_131(mut low: WarheadType, mut high: WarheadType) -> WarheadType {
    return (low);
}
pub unsafe fn Random_Pick_132(mut low: ZoneType, mut high: ZoneType) -> ZoneType {
    return (low);
}
pub unsafe fn Random_Pick_133(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Random_Pick_134(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_114))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_115))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_116))
            [(type_ as i32) as usize]);
    }
}

impl VesselTypeClass {
    pub unsafe fn As_Reference(mut type_: VesselType) -> *const VesselTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut VesselTypes_118))
            [(type_) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_120))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseStaticClass {
    pub IQ: i32,
    pub TechLevel: i32,
    pub Allies: i32,
    pub MaxUnit: u32,
    pub MaxBuilding: u32,
    pub MaxInfantry: u32,
    pub MaxVessel: u32,
    pub MaxAircraft: u32,
    pub InitialCredits: i32,
    pub Edge: SourceType,
}
impl HouseStaticClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).IQ).write(0_i32);
        (&raw mut (*this).TechLevel).write(0_i32);
        (&raw mut (*this).Allies).write(0_i32);
        (&raw mut (*this).MaxUnit).write(0_u32);
        (&raw mut (*this).MaxBuilding).write(0_u32);
        (&raw mut (*this).MaxInfantry).write(0_u32);
        (&raw mut (*this).MaxVessel).write(0_u32);
        (&raw mut (*this).MaxAircraft).write(0_u32);
        (&raw mut (*this).InitialCredits).write(0_i32);
        (&raw mut (*this).Edge).write((0 as c_char));
    }
}
impl Default for HouseStaticClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseStaticClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_136 {
    pub AirDefense: i32,
    pub ArmorDefense: i32,
    pub InfantryDefense: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct HouseClass_BuildChoiceClass {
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
    pub unsafe fn construct_2(this: *mut Self, mut u: UrgencyType, mut s: StructType) {
        (&raw mut (*this).Urgency).write(u);
        (&raw mut (*this).Structure).write(s);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Urgency).write(0_u8);
        (&raw mut (*this).Structure).write((0 as c_char));
    }
    pub unsafe fn Save(this: *const Self, _a0: *mut Pipe) -> i32 {
        return ((true) as i32);
    }
    pub unsafe fn Load(this: *mut Self, _a0: *mut Straw) -> i32 {
        return ((true) as i32);
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {}
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
#[repr(C)]

pub struct HouseClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Class: CCPtr_HouseTypeClass_,
    pub Difficulty: DiffType,
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
    pub RepairDelay: fixed,
    pub BuildDelay: fixed,
    pub Control: HouseStaticClass,
    pub ActLike: HousesType,
    /// Packed bitfields: IsActive bits 0..1, IsHuman bits 1..2, WasHuman bits 2..3, IsPlayerControl bits 3..4, IsStarted bits 4..5, IsAlerted bits 5..6, IsBaseBuilding bits 6..7, IsDiscovered bits 7..8, IsMaxedOut bits 8..9, IsDefeated bits 9..10, IsToDie bits 10..11, IsToWin bits 11..12, IsToLose bits 12..13, IsCivEvacuated bits 13..14, IsRecalcNeeded bits 14..15, IsVisionary bits 15..16, IsTiberiumShort bits 16..17, IsSpied bits 17..18, IsThieved bits 18..19, DidRepair bits 19..20, IsGPSActive bits 20..21, IsBuiltSomething bits 21..22, IsResigner bits 22..23, IsGiverUpper bits 23..24, IsParanoid bits 24..25, IsToLook bits 25..26, IsQueuedMovementToggle bits 26..27.
    pub Bits: u32,
    pub IQ: i32,
    pub State: StateType,
    pub SuperWeapon: [SuperClass; 8],
    pub JustBuiltStructure: StructType,
    pub JustBuiltInfantry: InfantryType,
    pub JustBuiltUnit: UnitType,
    pub JustBuiltAircraft: AircraftType,
    pub JustBuiltVessel: VesselType,
    pub Blockage: i32,
    pub RepairTimer: CDTimerClass_FrameTimerClass_,
    pub AlertTime: CDTimerClass_FrameTimerClass_,
    pub BorrowedTime: CDTimerClass_FrameTimerClass_,
    pub BScan: u32,
    pub ActiveBScan: u32,
    pub OldBScan: u32,
    pub UScan: u32,
    pub ActiveUScan: u32,
    pub OldUScan: u32,
    pub IScan: u32,
    pub ActiveIScan: u32,
    pub OldIScan: u32,
    pub AScan: u32,
    pub ActiveAScan: u32,
    pub OldAScan: u32,
    pub VScan: u32,
    pub ActiveVScan: u32,
    pub OldVScan: u32,
    pub CreditsSpent: u32,
    pub HarvestedCredits: u32,
    pub StolenBuildingsCredits: i32,
    pub CurUnits: u32,
    pub CurBuildings: u32,
    pub CurInfantry: u32,
    pub CurVessels: u32,
    pub CurAircraft: u32,
    pub Tiberium: i32,
    pub Credits: i32,
    pub Capacity: i32,
    pub AircraftTotals: *mut UnitTrackerClass,
    pub InfantryTotals: *mut UnitTrackerClass,
    pub UnitTotals: *mut UnitTrackerClass,
    pub BuildingTotals: *mut UnitTrackerClass,
    pub VesselTotals: *mut UnitTrackerClass,
    pub DestroyedAircraft: *mut UnitTrackerClass,
    pub DestroyedInfantry: *mut UnitTrackerClass,
    pub DestroyedUnits: *mut UnitTrackerClass,
    pub DestroyedBuildings: *mut UnitTrackerClass,
    pub DestroyedVessels: *mut UnitTrackerClass,
    pub CapturedBuildings: *mut UnitTrackerClass,
    pub TotalCrates: *mut UnitTrackerClass,
    pub AircraftFactories: i32,
    pub InfantryFactories: i32,
    pub UnitFactories: i32,
    pub VesselFactories: i32,
    pub BuildingFactories: i32,
    pub Power: i32,
    pub Drain: i32,
    pub AircraftFactory: i32,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub VesselFactory: i32,
    pub BuildingFactory: i32,
    pub Radar: RadarEnum,
    pub FlagLocation: u16,
    pub FlagHome: i16,
    pub UnitsKilled: [u32; 20],
    pub UnitsLost: u32,
    pub BuildingsKilled: [u32; 20],
    pub BuildingsLost: u32,
    pub WhoLastHurtMe: HousesType,
    pub StartLocationOverride: i32,
    pub Center: u32,
    pub Radius: i32,
    pub ZoneInfo: [anon_136; 5],
    pub LATime: i32,
    pub LAType: RTTIType,
    pub LAZone: ZoneType,
    pub LAEnemy: HousesType,
    pub ToCapture: u16,
    pub RadarSpied: i32,
    pub PointTotal: i32,
    pub PreferredTarget: QuarryType,
    pub ScreenShakeTime: CDTimerClass_FrameTimerClass_,
    pub BQuantity: [i32; 84],
    pub UQuantity: [i32; 14],
    pub IQuantity: [i32; 24],
    pub AQuantity: [i32; 7],
    pub VQuantity: [i32; 5],
    Attack: CDTimerClass_FrameTimerClass_,
    pub Enemy: HousesType,
    pub AITimer: CDTimerClass_FrameTimerClass_,
    pub UnitToTeleport: u16,
    pub BuildStructure: StructType,
    pub BuildUnit: UnitType,
    pub BuildInfantry: InfantryType,
    pub BuildAircraft: AircraftType,
    pub BuildVessel: VesselType,
    pub Regions: [RegionClass; 324],
    pub NukeDest: i16,
    pub VisibleCredits: CreditClass,
    pub DebugUnlockBuildables: bool,
    pub Allies: u32,
    DamageTime: CDTimerClass_FrameTimerClass_,
    TeamTime: CDTimerClass_FrameTimerClass_,
    TriggerTime: CDTimerClass_FrameTimerClass_,
    SpeakAttackDelay: CDTimerClass_FrameTimerClass_,
    SpeakPowerDelay: CDTimerClass_FrameTimerClass_,
    SpeakMoneyDelay: CDTimerClass_FrameTimerClass_,
    SpeakMaxedDelay: CDTimerClass_FrameTimerClass_,
    pub RemapColor: PlayerColorType,
    pub IniName: [c_char; 12],
    pub SaveLoadPadding: [u8; 256],
}
impl HouseClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsHuman(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHuman(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_WasHuman(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_WasHuman(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlayerControl(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlayerControl(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsStarted(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStarted(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsAlerted(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAlerted(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsBaseBuilding(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBaseBuilding(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDiscovered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscovered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsMaxedOut(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMaxedOut(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDefeated(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDefeated(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsToDie(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDie(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsToWin(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToWin(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsToLose(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToLose(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsCivEvacuated(&self) -> u32 {
        (((self.Bits >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCivEvacuated(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsRecalcNeeded(&self) -> u32 {
        (((self.Bits >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecalcNeeded(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsVisionary(&self) -> u32 {
        (((self.Bits >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisionary(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

    #[inline]
    pub fn get_IsTiberiumShort(&self) -> u32 {
        (((self.Bits >> 16) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTiberiumShort(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 16)) | ((((value & 0x1u32) as u32)) << 16);
    }

    #[inline]
    pub fn get_IsSpied(&self) -> u32 {
        (((self.Bits >> 17) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSpied(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 17)) | ((((value & 0x1u32) as u32)) << 17);
    }

    #[inline]
    pub fn get_IsThieved(&self) -> u32 {
        (((self.Bits >> 18) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsThieved(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 18)) | ((((value & 0x1u32) as u32)) << 18);
    }

    #[inline]
    pub fn get_DidRepair(&self) -> u32 {
        (((self.Bits >> 19) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_DidRepair(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 19)) | ((((value & 0x1u32) as u32)) << 19);
    }

    #[inline]
    pub fn get_IsGPSActive(&self) -> u32 {
        (((self.Bits >> 20) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGPSActive(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 20)) | ((((value & 0x1u32) as u32)) << 20);
    }

    #[inline]
    pub fn get_IsBuiltSomething(&self) -> u32 {
        (((self.Bits >> 21) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuiltSomething(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 21)) | ((((value & 0x1u32) as u32)) << 21);
    }

    #[inline]
    pub fn get_IsResigner(&self) -> u32 {
        (((self.Bits >> 22) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsResigner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 22)) | ((((value & 0x1u32) as u32)) << 22);
    }

    #[inline]
    pub fn get_IsGiverUpper(&self) -> u32 {
        (((self.Bits >> 23) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGiverUpper(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 23)) | ((((value & 0x1u32) as u32)) << 23);
    }

    #[inline]
    pub fn get_IsParanoid(&self) -> u32 {
        (((self.Bits >> 24) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParanoid(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 24)) | ((((value & 0x1u32) as u32)) << 24);
    }

    #[inline]
    pub fn get_IsToLook(&self) -> u32 {
        (((self.Bits >> 25) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToLook(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 25)) | ((((value & 0x1u32) as u32)) << 25);
    }

    #[inline]
    pub fn get_IsQueuedMovementToggle(&self) -> u32 {
        (((self.Bits >> 26) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsQueuedMovementToggle(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 26)) | ((((value & 0x1u32) as u32)) << 26);
    }

}

impl HouseClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_HOUSE);
        (&raw mut (*this).ID).write(
            (unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }),
        );
        CCPtr_HouseTypeClass_::construct_2(
            &raw mut (*this).Class,
            (unsafe {
                TFixedIHeapClass_HouseTypeClass_::Ptr_12(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_112)),
                    (house as i32),
                )
            }),
        );
        (&raw mut (*this).Difficulty)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).CDifficulty);
        fixed::construct_1(&raw mut (*this).FirepowerBias, 1);
        fixed::construct_1(&raw mut (*this).GroundspeedBias, 1);
        fixed::construct_1(&raw mut (*this).AirspeedBias, 1);
        fixed::construct_1(&raw mut (*this).ArmorBias, 1);
        fixed::construct_1(&raw mut (*this).ROFBias, 1);
        fixed::construct_1(&raw mut (*this).CostBias, 1);
        fixed::construct_1(&raw mut (*this).BuildSpeedBias, 1);
        fixed::construct_1(&raw mut (*this).RepairDelay, 0);
        fixed::construct_1(&raw mut (*this).BuildDelay, 0);

        (&raw mut (*this).ActLike).write(
            (*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) })).House,
        );
        (*this).set_IsActive(0_u32);
        (*this).set_IsHuman((false as u32));
        (*this).set_WasHuman((false as u32));
        (*this).set_IsPlayerControl((false as u32));
        (*this).set_IsStarted((false as u32));
        (*this).set_IsAlerted((false as u32));
        (*this).set_IsBaseBuilding((false as u32));
        (*this).set_IsDiscovered((false as u32));
        (*this).set_IsMaxedOut((false as u32));
        (*this).set_IsDefeated((false as u32));
        (*this).set_IsToDie((false as u32));
        (*this).set_IsToWin((false as u32));
        (*this).set_IsToLose((false as u32));
        (*this).set_IsCivEvacuated((false as u32));
        (*this).set_IsRecalcNeeded((true as u32));
        (*this).set_IsVisionary((false as u32));
        (*this).set_IsTiberiumShort((false as u32));
        (*this).set_IsSpied((false as u32));
        (*this).set_IsThieved((false as u32));
        (*this).set_DidRepair((false as u32));
        (*this).set_IsGPSActive((false as u32));
        (*this).set_IsBuiltSomething((false as u32));
        (*this).set_IsResigner((false as u32));
        (*this).set_IsGiverUpper((false as u32));
        (*this).set_IsParanoid((false as u32));
        (*this).set_IsToLook((true as u32));
        (*this).set_IsQueuedMovementToggle((false as u32));
        (&raw mut (*this).IQ).write((*this).Control.IQ);
        (&raw mut (*this).State).write(StateType_STATE_BUILDUP);
        (&raw mut (*this).SuperWeapon).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: SuperClass = std::mem::zeroed();

            __v
        }));
        (&raw mut (*this).JustBuiltStructure).write(StructType_STRUCT_NONE);
        (&raw mut (*this).JustBuiltInfantry).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).JustBuiltUnit).write(UnitType_UNIT_NONE);
        (&raw mut (*this).JustBuiltAircraft).write(AircraftType_AIRCRAFT_NONE);
        (&raw mut (*this).JustBuiltVessel).write(VesselType_VESSEL_NONE);
        (&raw mut (*this).Blockage).write(0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).RepairTimer, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).AlertTime, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).BorrowedTime, 0_u32);
        (&raw mut (*this).BScan).write(0_u32);
        (&raw mut (*this).ActiveBScan).write(0_u32);
        (&raw mut (*this).OldBScan).write(0_u32);
        (&raw mut (*this).UScan).write(0_u32);
        (&raw mut (*this).ActiveUScan).write(0_u32);
        (&raw mut (*this).OldUScan).write(0_u32);
        (&raw mut (*this).IScan).write(0_u32);
        (&raw mut (*this).ActiveIScan).write(0_u32);
        (&raw mut (*this).OldIScan).write(0_u32);
        (&raw mut (*this).AScan).write(0_u32);
        (&raw mut (*this).ActiveAScan).write(0_u32);
        (&raw mut (*this).OldAScan).write(0_u32);
        (&raw mut (*this).VScan).write(0_u32);
        (&raw mut (*this).ActiveVScan).write(0_u32);
        (&raw mut (*this).OldVScan).write(0_u32);
        (&raw mut (*this).CreditsSpent).write(0_u32);
        (&raw mut (*this).HarvestedCredits).write(0_u32);
        (&raw mut (*this).StolenBuildingsCredits).write(0);
        (&raw mut (*this).CurUnits).write(0_u32);
        (&raw mut (*this).CurBuildings).write(0_u32);
        (&raw mut (*this).CurInfantry).write(0_u32);
        (&raw mut (*this).CurVessels).write(0_u32);
        (&raw mut (*this).CurAircraft).write(0_u32);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Capacity).write(0);
        (&raw mut (*this).AircraftTotals).write(std::ptr::null_mut());
        (&raw mut (*this).InfantryTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).BuildingTotals).write(std::ptr::null_mut());
        (&raw mut (*this).VesselTotals).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedAircraft).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedInfantry).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedUnits).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedVessels).write(std::ptr::null_mut());
        (&raw mut (*this).CapturedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).TotalCrates).write(std::ptr::null_mut());
        (&raw mut (*this).AircraftFactories).write(0);
        (&raw mut (*this).InfantryFactories).write(0);
        (&raw mut (*this).UnitFactories).write(0);
        (&raw mut (*this).VesselFactories).write(0);
        (&raw mut (*this).BuildingFactories).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).AircraftFactory).write(-1_i32);
        (&raw mut (*this).InfantryFactory).write(-1_i32);
        (&raw mut (*this).UnitFactory).write(-1_i32);
        (&raw mut (*this).VesselFactory).write(-1_i32);
        (&raw mut (*this).BuildingFactory).write(-1_i32);
        (&raw mut (*this).Radar).write(RadarEnum_RADAR_NONE);
        (&raw mut (*this).FlagLocation).write((0_u16));
        (&raw mut (*this).FlagHome).write(0_i16);
        (&raw mut (*this).UnitsKilled).write([0_u32; 20]);
        (&raw mut (*this).UnitsLost).write(0_u32);
        (&raw mut (*this).BuildingsKilled).write([0_u32; 20]);
        (&raw mut (*this).BuildingsLost).write(0_u32);
        (&raw mut (*this).WhoLastHurtMe).write(house);
        (&raw mut (*this).StartLocationOverride).write(-1_i32);
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).Radius).write(0);
        (&raw mut (*this).ZoneInfo).write([<anon_136>::default(); 5]);
        (&raw mut (*this).LATime).write(0);
        (&raw mut (*this).LAType).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).LAZone).write(ZoneType_ZONE_NONE);
        (&raw mut (*this).LAEnemy).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).ToCapture).write((0_u16));
        (&raw mut (*this).RadarSpied).write(0);
        (&raw mut (*this).PointTotal).write(0);
        (&raw mut (*this).PreferredTarget).write(QuarryType_QUARRY_ANYTHING);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).ScreenShakeTime, 0_u32);
        (&raw mut (*this).BQuantity).write([0_i32; 84]);
        (&raw mut (*this).UQuantity).write([0_i32; 14]);
        (&raw mut (*this).IQuantity).write([0_i32; 24]);
        (&raw mut (*this).AQuantity).write([0_i32; 7]);
        (&raw mut (*this).VQuantity).write([0_i32; 5]);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Attack, 0_u32);
        (&raw mut (*this).Enemy).write(HousesType_HOUSE_NONE);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).AITimer, 0_u32);
        (&raw mut (*this).UnitToTeleport).write(0_u16);
        (&raw mut (*this).BuildStructure).write(StructType_STRUCT_NONE);
        (&raw mut (*this).BuildUnit).write(UnitType_UNIT_NONE);
        (&raw mut (*this).BuildInfantry).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).BuildAircraft).write(AircraftType_AIRCRAFT_NONE);
        (&raw mut (*this).BuildVessel).write(VesselType_VESSEL_NONE);
        (&raw mut (*this).Regions).write(std::array::from_fn::<_, 324, _>(|_| {
            let mut __v: RegionClass = std::mem::zeroed();

            __v
        }));
        (&raw mut (*this).NukeDest).write(0_i16);

        (&raw mut (*this).DebugUnlockBuildables).write(false);
        (&raw mut (*this).Allies).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(
            &raw mut (*this).DamageTime,
            ((((15) * (60))
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).DamageDelay))
                as u32),
        );
        CDTimerClass_FrameTimerClass_::construct_1(
            &raw mut (*this).TeamTime,
            ((((15) * (60)) * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).TeamDelay))
                as u32),
        );
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).TriggerTime, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SpeakAttackDelay, 1_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SpeakPowerDelay, 1_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SpeakMoneyDelay, 1_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SpeakMaxedDelay, 1_u32);
        (&raw mut (*this).RemapColor).write(
            (*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                .RemapColor,
        );
        (&raw mut (*this).IniName).write([(0 as c_char); 12]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 256]);
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).NukeTime,
                    )
                }),
                true,
                VoxType_VOX_ABOMB_PREPPING,
                VoxType_VOX_ABOMB_READY,
                VoxType_VOX_NONE,
                VoxType_VOX_INSUFFICIENT_POWER,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).SonarTime,
                    )
                }),
                false,
                VoxType_VOX_NONE,
                VoxType_VOX_SONAR_AVAILABLE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).ChronoTime,
                    )
                }),
                true,
                VoxType_VOX_CHRONO_CHARGING,
                VoxType_VOX_CHRONO_READY,
                VoxType_VOX_NONE,
                VoxType_VOX_INSUFFICIENT_POWER,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).ParaBombTime,
                    )
                }),
                false,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).ParaInfantryTime,
                    )
                }),
                false,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).SpyTime,
                    )
                }),
                false,
                VoxType_VOX_NONE,
                VoxType_VOX_SPY_PLANE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IronCurtainTime,
                    )
                }),
                true,
                VoxType_VOX_IRON_CHARGING,
                VoxType_VOX_IRON_READY,
                VoxType_VOX_NONE,
                VoxType_VOX_INSUFFICIENT_POWER,
            );
        };
        {
            SuperClass::construct_2(
                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                (unsafe {
                    operator_mul_17(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).GPSTime,
                    )
                }),
                true,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_INSUFFICIENT_POWER,
            );
        };
        {
            let mut __tmp_19 = { ((*this).UnitsKilled.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_19 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u32; 20]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_19
        };
        {
            let mut __tmp_20 = { ((*this).BuildingsKilled.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_20 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u32; 20]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_20
        };
        {
            let mut __tmp_21 = { ((*this).BQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_21 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 84]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_21
        };
        {
            let mut __tmp_22 = { ((*this).UQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_22 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 14]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_22
        };
        {
            let mut __tmp_23 = { ((*this).IQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_23 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 24]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_23
        };
        {
            let mut __tmp_24 = { ((*this).AQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_24 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 7]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_24
        };
        {
            let mut __tmp_25 = { ((*this).VQuantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_25 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 5]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_25
        };
        (unsafe {
            cnc_strcpy(
                (*this).IniName.as_mut_ptr(),
                (unsafe { Text_String_138(1023) }),
            )
        });
        (unsafe {
            DynamicVectorClass_TriggerClass_ptr_::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_94))
                    [(house) as usize],
            )
        });
        {
            let mut __tmp_26 = {
                ((&mut (*this).Regions[(0) as usize] as *mut RegionClass) as *mut c_void)
            };
            let mut byte_0 = __tmp_26 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RegionClass; 324]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_26
        };
        (unsafe { HouseClass::Make_Ally_48(this, house) });
        (unsafe {
            HouseClass::Assign_Handicap(
                this,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).CDifficulty,
            )
        });
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_4(
                &raw mut (*this).Attack,
                ((unsafe {
                    fixed::operator_mul_16(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .AttackDelay,
                        (unsafe { Random_Pick_134((((15) * (60)) / (2)), (((15) * (60)) * (2))) }),
                    )
                }) as u32),
            )
        });
        (unsafe { HouseClass::Init_Unit_Trackers(this) });
    }
pub unsafe fn construct_2(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        CCPtr_HouseTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).Difficulty).write(0_u8);









        HouseStaticClass::construct_1(&raw mut (*this).Control, x);
        (&raw mut (*this).ActLike).write((0 as c_char));
        (*this).set_IsActive(0_u32);
        (*this).set_IsHuman(0_u32);
        (*this).set_WasHuman(0_u32);
        (*this).set_IsPlayerControl(0_u32);
        (*this).set_IsStarted(0_u32);
        (*this).set_IsAlerted(0_u32);
        (*this).set_IsBaseBuilding(0_u32);
        (*this).set_IsDiscovered(0_u32);
        (*this).set_IsMaxedOut(0_u32);
        (*this).set_IsDefeated(0_u32);
        (*this).set_IsToDie(0_u32);
        (*this).set_IsToWin(0_u32);
        (*this).set_IsToLose(0_u32);
        (*this).set_IsCivEvacuated(0_u32);
        (*this).set_IsRecalcNeeded(0_u32);
        (*this).set_IsVisionary(0_u32);
        (*this).set_IsTiberiumShort(0_u32);
        (*this).set_IsSpied(0_u32);
        (*this).set_IsThieved(0_u32);
        (*this).set_DidRepair(0_u32);
        (*this).set_IsGPSActive(0_u32);
        (*this).set_IsBuiltSomething(0_u32);
        (*this).set_IsResigner(0_u32);
        (*this).set_IsGiverUpper(0_u32);
        (*this).set_IsParanoid(0_u32);
        (*this).set_IsToLook(0_u32);
        (*this).set_IsQueuedMovementToggle(0_u32);
        (&raw mut (*this).IQ).write(0_i32);
        (&raw mut (*this).State).write(0_u8);
        (&raw mut (*this).SuperWeapon).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: SuperClass = std::mem::zeroed();

            __v
        }));
        (&raw mut (*this).JustBuiltStructure).write((0 as c_char));
        (&raw mut (*this).JustBuiltInfantry).write((0 as c_char));
        (&raw mut (*this).JustBuiltUnit).write((0 as c_char));
        (&raw mut (*this).JustBuiltAircraft).write((0 as c_char));
        (&raw mut (*this).JustBuiltVessel).write((0 as c_char));
        (&raw mut (*this).Blockage).write(0_i32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).RepairTimer, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).AlertTime, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).BorrowedTime, x);
        (&raw mut (*this).BScan).write(0_u32);
        (&raw mut (*this).ActiveBScan).write(0_u32);
        (&raw mut (*this).OldBScan).write(0_u32);
        (&raw mut (*this).UScan).write(0_u32);
        (&raw mut (*this).ActiveUScan).write(0_u32);
        (&raw mut (*this).OldUScan).write(0_u32);
        (&raw mut (*this).IScan).write(0_u32);
        (&raw mut (*this).ActiveIScan).write(0_u32);
        (&raw mut (*this).OldIScan).write(0_u32);
        (&raw mut (*this).AScan).write(0_u32);
        (&raw mut (*this).ActiveAScan).write(0_u32);
        (&raw mut (*this).OldAScan).write(0_u32);
        (&raw mut (*this).VScan).write(0_u32);
        (&raw mut (*this).ActiveVScan).write(0_u32);
        (&raw mut (*this).OldVScan).write(0_u32);
        (&raw mut (*this).CreditsSpent).write(0_u32);
        (&raw mut (*this).HarvestedCredits).write(0_u32);
        (&raw mut (*this).StolenBuildingsCredits).write(0_i32);
        (&raw mut (*this).CurUnits).write(0_u32);
        (&raw mut (*this).CurBuildings).write(0_u32);
        (&raw mut (*this).CurInfantry).write(0_u32);
        (&raw mut (*this).CurVessels).write(0_u32);
        (&raw mut (*this).CurAircraft).write(0_u32);
        (&raw mut (*this).Tiberium).write(0_i32);
        (&raw mut (*this).Credits).write(0_i32);
        (&raw mut (*this).Capacity).write(0_i32);
        (&raw mut (*this).AircraftTotals).write(std::ptr::null_mut());
        (&raw mut (*this).InfantryTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).BuildingTotals).write(std::ptr::null_mut());
        (&raw mut (*this).VesselTotals).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedAircraft).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedInfantry).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedUnits).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedVessels).write(std::ptr::null_mut());
        (&raw mut (*this).CapturedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).TotalCrates).write(std::ptr::null_mut());
        (&raw mut (*this).AircraftFactories).write(0_i32);
        (&raw mut (*this).InfantryFactories).write(0_i32);
        (&raw mut (*this).UnitFactories).write(0_i32);
        (&raw mut (*this).VesselFactories).write(0_i32);
        (&raw mut (*this).BuildingFactories).write(0_i32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).AircraftFactory).write(0_i32);
        (&raw mut (*this).InfantryFactory).write(0_i32);
        (&raw mut (*this).UnitFactory).write(0_i32);
        (&raw mut (*this).VesselFactory).write(0_i32);
        (&raw mut (*this).BuildingFactory).write(0_i32);
        (&raw mut (*this).Radar).write(0_u8);
        (&raw mut (*this).FlagLocation).write(0_u16);
        (&raw mut (*this).FlagHome).write(0_i16);
        (&raw mut (*this).UnitsKilled).write([0_u32; 20]);
        (&raw mut (*this).UnitsLost).write(0_u32);
        (&raw mut (*this).BuildingsKilled).write([0_u32; 20]);
        (&raw mut (*this).BuildingsLost).write(0_u32);
        (&raw mut (*this).WhoLastHurtMe).write((0 as c_char));
        (&raw mut (*this).StartLocationOverride).write(0_i32);
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).Radius).write(0_i32);
        (&raw mut (*this).ZoneInfo).write([<anon_136>::default(); 5]);
        (&raw mut (*this).LATime).write(0_i32);
        (&raw mut (*this).LAType).write(0_u8);
        (&raw mut (*this).LAZone).write((0 as c_char));
        (&raw mut (*this).LAEnemy).write((0 as c_char));
        (&raw mut (*this).ToCapture).write(0_u16);
        (&raw mut (*this).RadarSpied).write(0_i32);
        (&raw mut (*this).PointTotal).write(0_i32);
        (&raw mut (*this).PreferredTarget).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).ScreenShakeTime, 0_u32);
        (&raw mut (*this).BQuantity).write([0_i32; 84]);
        (&raw mut (*this).UQuantity).write([0_i32; 14]);
        (&raw mut (*this).IQuantity).write([0_i32; 24]);
        (&raw mut (*this).AQuantity).write([0_i32; 7]);
        (&raw mut (*this).VQuantity).write([0_i32; 5]);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Attack, x);
        (&raw mut (*this).Enemy).write((0 as c_char));
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).AITimer, x);
        (&raw mut (*this).UnitToTeleport).write(0_u16);
        (&raw mut (*this).BuildStructure).write((0 as c_char));
        (&raw mut (*this).BuildUnit).write((0 as c_char));
        (&raw mut (*this).BuildInfantry).write((0 as c_char));
        (&raw mut (*this).BuildAircraft).write((0 as c_char));
        (&raw mut (*this).BuildVessel).write((0 as c_char));
        (&raw mut (*this).Regions).write(std::array::from_fn::<_, 324, _>(|_| {
            let mut __v: RegionClass = std::mem::zeroed();

            __v
        }));
        (&raw mut (*this).NukeDest).write(0_i16);

        (&raw mut (*this).DebugUnlockBuildables).write(false);
        (&raw mut (*this).Allies).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).DamageTime, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).TeamTime, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).TriggerTime, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SpeakAttackDelay, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SpeakPowerDelay, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SpeakMoneyDelay, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SpeakMaxedDelay, x);
        (&raw mut (*this).RemapColor).write((0 as c_char));
        (&raw mut (*this).IniName).write([(0 as c_char); 12]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 256]);
    }
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (unsafe {
            HouseTypeClass::Name(
                &raw const (*(unsafe {
                    CCPtr_HouseTypeClass_::operator_arrow_7(&raw const (*this).Class)
                })),
            )
        });
    }
pub unsafe fn Make_Ally_49(this: *mut Self, mut object: *mut ObjectClass) {
        if !(object).is_null() {
            (unsafe { HouseClass::Make_Ally_48(this, (unsafe { (*object).Owner() })) });
        }
    }
pub unsafe fn Make_Enemy_51(this: *mut Self, mut object: *mut ObjectClass) {
        if !(object).is_null() {
            (unsafe { HouseClass::Make_Enemy_50(this, (unsafe { (*object).Owner() })) });
        }
    }
pub unsafe fn Get_Allies(this: *const Self) -> u32 {
        return (*this).Allies;
    }
pub unsafe fn Begin_Production_81(this: *mut Self) {
        (*this).set_IsStarted( (true as u32));
    }
pub unsafe fn Can_Make_Money(this: *const Self) -> bool {
        return (((unsafe { HouseClass::Available_Money(this) }) > (300))
            || ((((*this).BScan as i64) & ((1_i64) << (StructType_STRUCT_REFINERY as i32))) != 0));
    }
pub unsafe fn QuantityB(this: *mut Self, mut index: i32) -> i32 {
        return ((*this).BQuantity[(index) as usize]);
    }
pub unsafe fn QuantityU(this: *mut Self, mut index: i32) -> i32 {
        if ((index) >= (UnitType_UNIT_RA_COUNT as i32)) {
            index -= (UnitType_UNIT_RA_COUNT as i32);
        }
        return ((*this).UQuantity[(index) as usize]);
    }
pub unsafe fn QuantityI(this: *mut Self, mut index: i32) -> i32 {
        if ((index) >= (InfantryType_INFANTRY_RA_COUNT as i32)) {
            index -= (InfantryType_INFANTRY_RA_COUNT as i32);
        }
        return ((*this).IQuantity[(index) as usize]);
    }
pub unsafe fn QuantityA(this: *mut Self, mut index: i32) -> i32 {
        return ((*this).AQuantity[(index) as usize]);
    }
pub unsafe fn QuantityV(this: *mut Self, mut index: i32) -> i32 {
        if ((index) >= (VesselType_VESSEL_RA_COUNT as i32)) {
            index -= (VesselType_VESSEL_RA_COUNT as i32);
        }
        return ((*this).VQuantity[(index) as usize]);
    }
pub unsafe fn to_HousesType_7(this: *const Self) -> HousesType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return ((*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_7(&raw const (*this).Class) }))
            .House);
    }
pub unsafe fn Tiberium_Fraction(this: *const Self, __return: *mut fixed) {
        if (((*this).Tiberium) == (0)) {
            __return.write({
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, (0));
                __v
            });
            return;
        }
        __return.write(
            ({
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_5(&raw mut __v, (*this).Tiberium, (*this).Capacity);
                __v
            }),
        );
        return;
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) != (HousesType_HOUSE_NONE as i32)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_HouseClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(
                                &raw mut (*(*(unsafe {
                                    DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Houses_59,
                                        )),
                                        index,
                                    )
                                })))
                                .Class,
                            )
                        }))
                        .House as i32)
                            == (house as i32))
                        {
                            return (*(unsafe {
                                DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_59,
                                    )),
                                    index,
                                )
                            }));
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn One_Time() {
        (unsafe {
            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Set_Heap(
                &raw mut (*BuildChoice_135_get_mut()),
                (StructType_STRUCT_COUNT as i32),
            )
        });
    }
pub unsafe fn Assign_Handicap(this: *mut Self, mut handicap: DiffType) -> DiffType {
        let mut old: DiffType = (*this).Difficulty;
        (*this).Difficulty = handicap;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            let mut hptr: *const HouseTypeClass =
                (unsafe { HouseTypeClass::As_Reference((*this).ActLike) });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*hptr).FirepowerBias,
                        &raw mut _arg0,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .FirepowerBias,
                    )
                });
                (*this).FirepowerBias = _arg0;
            });
            {
                let mut __tmp_27: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _arg0: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: *const fixed =
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .GameSpeedBias;
                        fixed::operator_mul_15(
                            &(*{
                                (unsafe {
                                    fixed::operator_mul_15(
                                        &raw const (*hptr).GroundspeedBias,
                                        &raw mut __tmp_27,
                                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                            .Diff[(handicap) as usize]
                                            .GroundspeedBias,
                                    )
                                });
                                &mut __tmp_27
                            }),
                            &raw mut _arg0,
                            _rvalue,
                        )
                    });
                    (*this).GroundspeedBias = _arg0;
                })
            };
            {
                let mut __tmp_28: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _arg0: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: *const fixed =
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .GameSpeedBias;
                        fixed::operator_mul_15(
                            &(*{
                                (unsafe {
                                    fixed::operator_mul_15(
                                        &raw const (*hptr).AirspeedBias,
                                        &raw mut __tmp_28,
                                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                            .Diff[(handicap) as usize]
                                            .AirspeedBias,
                                    )
                                });
                                &mut __tmp_28
                            }),
                            &raw mut _arg0,
                            _rvalue,
                        )
                    });
                    (*this).AirspeedBias = _arg0;
                })
            };
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*hptr).ArmorBias,
                        &raw mut _arg0,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .ArmorBias,
                    )
                });
                (*this).ArmorBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*hptr).ROFBias,
                        &raw mut _arg0,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .ROFBias,
                    )
                });
                (*this).ROFBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*hptr).CostBias,
                        &raw mut _arg0,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .CostBias,
                    )
                });
                (*this).CostBias = _arg0;
            });

                (*this).RepairDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                    .Diff[(handicap) as usize]
                    .RepairDelay
            ;

                (*this).BuildDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                    [(handicap) as usize]
                    .BuildDelay
            ;
            {
                let mut __tmp_29: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _arg0: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: *const fixed =
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .GameSpeedBias;
                        fixed::operator_mul_15(
                            &(*{
                                (unsafe {
                                    fixed::operator_mul_15(
                                        &raw const (*hptr).BuildSpeedBias,
                                        &raw mut __tmp_29,
                                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                            .Diff[(handicap) as usize]
                                            .BuildSpeedBias,
                                    )
                                });
                                &mut __tmp_29
                            }),
                            &raw mut _arg0,
                            _rvalue,
                        )
                    });
                    (*this).BuildSpeedBias = _arg0;
                })
            };
        } else {

                (*this).FirepowerBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                    .Diff[(handicap) as usize]
                    .FirepowerBias
            ;
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _rvalue: *const fixed =
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).GameSpeedBias;
                    fixed::operator_mul_15(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .GroundspeedBias,
                        &raw mut _arg0,
                        _rvalue,
                    )
                });
                (*this).GroundspeedBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _rvalue: *const fixed =
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).GameSpeedBias;
                    fixed::operator_mul_15(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .AirspeedBias,
                        &raw mut _arg0,
                        _rvalue,
                    )
                });
                (*this).AirspeedBias = _arg0;
            });

                (*this).ArmorBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                    [(handicap) as usize]
                    .ArmorBias
            ;

                (*this).ROFBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                    [(handicap) as usize]
                    .ROFBias
            ;

                (*this).CostBias = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                    [(handicap) as usize]
                    .CostBias
            ;

                (*this).RepairDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                    .Diff[(handicap) as usize]
                    .RepairDelay
            ;

                (*this).BuildDelay = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                    [(handicap) as usize]
                    .BuildDelay
            ;
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _rvalue: *const fixed =
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).GameSpeedBias;
                    fixed::operator_mul_15(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).Diff
                            [(handicap) as usize]
                            .BuildSpeedBias,
                        &raw mut _arg0,
                        _rvalue,
                    )
                });
                (*this).BuildSpeedBias = _arg0;
            });
        }
        return (old);
    }
pub unsafe fn Print_Zone_Stats(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut zone: ZoneType,
        mut mono: *mut MonoClass,
    ) {
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), x, y) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"A:%-5d I:%-5d V:%-5d".as_ptr(),
                Box::new([
                    ((*this).ZoneInfo[(zone) as usize].AirDefense).into(),
                    ((*this).ZoneInfo[(zone) as usize].InfantryDefense).into(),
                    ((*this).ZoneInfo[(zone) as usize].ArmorDefense).into(),
                ]),
            )
        });
    }
pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_138(1039) }),
                Box::new([]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"[%d]%14.14s".as_ptr(),
                Box::new([
                    ((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_7(&raw const (*this).Class)
                    }))
                    .House as i32)
                        .into(),
                    CrtArg::Str((unsafe { HouseClass::Name(this) })),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 20, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"[%d]%13.13s".as_ptr(),
                Box::new([
                    ((*this).ActLike as i32).into(),
                    CrtArg::Str(unsafe { HouseTypeClass::Name(&raw const (*(unsafe { HouseTypeClass::As_Reference((*this).ActLike) }))) }),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 39, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).Control.TechLevel).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 45, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).Difficulty as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 52, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).State as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 58, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).Blockage).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 65, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).IQ).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 72, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).RepairTimer)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).AScan).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8.8s".as_ptr(),
                Box::new([CrtArg::Str((if (((*this).BuildAircraft as i32)
                    == (AircraftType_AIRCRAFT_NONE as i32))
                {
                    c" ".as_ptr()
                } else {
                    (unsafe {
                        AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { AircraftTypeClass::As_Reference((*this).BuildAircraft) } as *const AbstractTypeClass)))
                    })
                }))]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 21, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).CurAircraft).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 27, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8d".as_ptr(),
                Box::new([((*this).Credits).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 37, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((*this).Power).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 45, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([((*this).RadarSpied).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 52, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((*this).PointTotal).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 62, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).TeamTime)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).AlertTime)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).BScan).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8.8s".as_ptr(),
                Box::new([
                    CrtArg::Str((if (((*this).BuildStructure as i32) == (StructType_STRUCT_NONE as i32)) {
                        c" ".as_ptr()
                    } else {
                        (unsafe {
                            AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { BuildingTypeClass::As_Reference((*this).BuildStructure) } as *const AbstractTypeClass)))
                        })
                    })),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 21, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).CurBuildings).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 27, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8d".as_ptr(),
                Box::new([((*this).Tiberium).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 37, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((*this).Drain).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 44, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%16.16s".as_ptr(),
                Box::new([
                    CrtArg::Str((*std::cell::LazyCell::force_mut(&mut *&raw mut QuarryName_57))[( (*this).PreferredTarget) as usize]),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 62, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).TriggerTime)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 5) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).BorrowedTime)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).UScan).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8.8s".as_ptr(),
                Box::new([
                    CrtArg::Str((if (((*this).BuildUnit as i32) == (UnitType_UNIT_NONE as i32)) {
                        c" ".as_ptr()
                    } else {
                        (unsafe {
                            AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { UnitTypeClass::As_Reference((*this).BuildUnit) } as *const AbstractTypeClass)))
                        })
                    })),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 21, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).CurUnits).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 27, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8d".as_ptr(),
                Box::new([((*this).Control.InitialCredits).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 38, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((*this).UnitsLost).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 44, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).Allies).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Attack)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).IScan).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8.8s".as_ptr(),
                Box::new([CrtArg::Str((if (((*this).BuildInfantry as i32)
                    == (InfantryType_INFANTRY_NONE as i32))
                {
                    c" ".as_ptr()
                } else {
                    (unsafe {
                        AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { InfantryTypeClass::As_Reference((*this).BuildInfantry) } as *const AbstractTypeClass)))
                    })
                }))]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 21, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).CurInfantry).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 27, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8d".as_ptr(),
                Box::new([((*this).Capacity).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 38, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((*this).BuildingsLost).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 45, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%4d".as_ptr(),
                Box::new([(((*this).Radius) / (256)).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 9) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).AITimer)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08X".as_ptr(),
                Box::new([((*this).VScan).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%8.8s".as_ptr(),
                Box::new([
                    CrtArg::Str((if (((*this).BuildVessel as i32) == (VesselType_VESSEL_NONE as i32)) {
                        c" ".as_ptr()
                    } else {
                        (unsafe {
                            AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { VesselTypeClass::As_Reference((*this).BuildVessel) } as *const AbstractTypeClass)))
                        })
                    })),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 21, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).CurVessels).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 54, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([((unsafe { Coord_Cell_128((*this).Center) }) as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%5d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).DamageTime)
                }) as i32)
                    .into()]),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[bool; 30]>() as usize)
                    .wrapping_div((::std::mem::size_of::<bool>() as usize))))
            {
                'for_body: {
                    (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), ((1) + (index)), 15) });
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).GlobalFlags
                        [(index) as usize] as i32)
                        != (0))
                    {
                        (unsafe {
                            MonoClass::Print(&raw mut (*mono), c"1".as_ptr(), Box::new([]))
                        });
                    } else {
                        (unsafe {
                            MonoClass::Print(&raw mut (*mono), c"0".as_ptr(), Box::new([]))
                        });
                    }
                    if ((index) >= (24)) {
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
            let mut name: *const c_char = c"".as_ptr();
            name = (unsafe {
                HouseClass::Name(
                    &raw const (*(unsafe { HouseClass::As_Pointer((*this).Enemy) }).cast_const()),
                )
            });
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 53, 15) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"[%d]%21.21s".as_ptr(),
                    Box::new([
                        ((*this).Enemy as i32).into(),
                        CrtArg::Str(unsafe { HouseTypeClass::Name(&raw const (*(unsafe { HouseTypeClass::As_Reference((*this).Enemy) }))) }),
                    ]),
                )
            });
        }
        (unsafe { HouseClass::Print_Zone_Stats(this, 27, 11, ZoneType_ZONE_NORTH, mono) });
        (unsafe { HouseClass::Print_Zone_Stats(this, 27, 13, ZoneType_ZONE_CORE, mono) });
        (unsafe { HouseClass::Print_Zone_Stats(this, 27, 15, ZoneType_ZONE_SOUTH, mono) });
        (unsafe { HouseClass::Print_Zone_Stats(this, 1, 13, ZoneType_ZONE_WEST, mono) });
        (unsafe { HouseClass::Print_Zone_Stats(this, 53, 13, ZoneType_ZONE_EAST, mono) });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                17,
                12,
                1,
                (if ((*this).get_IsActive() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                18,
                12,
                1,
                (if ((*this).get_IsHuman() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                19,
                12,
                1,
                (if ((*this).get_IsPlayerControl() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                20,
                12,
                1,
                (if ((*this).get_IsAlerted() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                21,
                12,
                1,
                (if ((*this).get_IsDiscovered() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                1,
                22,
                12,
                1,
                (if ((*this).get_IsMaxedOut() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                17,
                12,
                1,
                (if ((*this).get_IsDefeated() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                18,
                12,
                1,
                (if ((*this).get_IsToDie() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                19,
                12,
                1,
                (if ((*this).get_IsToWin() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                20,
                12,
                1,
                (if ((*this).get_IsToLose() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                21,
                12,
                1,
                (if ((*this).get_IsCivEvacuated() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                22,
                12,
                1,
                (if ((*this).get_IsRecalcNeeded() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                17,
                12,
                1,
                (if ((*this).get_IsVisionary() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                18,
                12,
                1,
                (if ((*this).get_IsTiberiumShort() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                19,
                12,
                1,
                (if ((*this).get_IsSpied() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                20,
                12,
                1,
                (if ((*this).get_IsThieved() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                21,
                12,
                1,
                (if ((*this).get_IsGPSActive() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                22,
                12,
                1,
                (if ((*this).get_IsStarted() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                17,
                12,
                1,
                (if ((*this).get_IsResigner() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                18,
                12,
                1,
                (if ((*this).get_IsGiverUpper() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                19,
                12,
                1,
                (if ((*this).get_IsBuiltSomething() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                20,
                12,
                1,
                (if ((*this).get_IsBaseBuilding() != 0) {
                    anon_44_INVERSE
                } else {
                    anon_44_NORMAL
                } as i32),
            )
        });
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            DynamicVectorClass_HouseClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                (ptr as *mut HouseClass),
            )
        });
    }
pub unsafe fn Can_Build_61(
        this: *const Self,
        mut type_: *const ObjectTypeClass,
        mut house: HousesType,
    ) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(!((type_).is_null()));
        if (((*(type_ as *const TechnoTypeClass)).Level as i32) == (-1_i32)) {
            return (false);
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_51)) {
            'switch: {
                match { ((unsafe { AbstractTypeClass::What_Am_I(&raw const (*(type_ as *const AbstractTypeClass))) }) as i32) } {
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        if (((*(type_ as *mut InfantryTypeClass)).ID)
                            >= (InfantryType_INFANTRY_RA_COUNT as i32))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        if (((*(type_ as *mut UnitTypeClass)).ID)
                            >= (UnitType_UNIT_RA_COUNT as i32))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_VESSELTYPE as i32) => {
                        if (((*(type_ as *mut VesselTypeClass)).ID)
                            >= (VesselType_VESSEL_RA_COUNT as i32))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        if (!((*this).get_IsHuman() != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
        {
            return (true);
        }
        let mut own: i32 = (unsafe { ObjectTypeClass::Get_Ownable(&raw const (*type_)) });
        if ((((1_i64) << (house as i32)) & (own as i64)) == (0_i64)) {
            return (false);
        }
        let mut flags: i32 = ((*this).ActiveBScan as i32);
        if !((*this).get_IsHuman() != 0) {
            flags = ((*this).OldBScan as i32);
        }
        let mut pre: i32 = ((*(type_ as *const TechnoTypeClass)).Prerequisite as i32);
        if (((flags as i64) & ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32))) != 0) {
            flags = ((flags as i64) | ((1_i64) << (StructType_STRUCT_POWER as i32))) as i32;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            if (((flags as i64)
                & (((1_i64) << (StructType_STRUCT_SOVIET_TECH as i32))
                    | ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32))))
                != (0_i64))
            {
                flags = ((flags as i64)
                    | (((1_i64) << (StructType_STRUCT_SOVIET_TECH as i32))
                        | ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32))))
                    as i32;
            }
        }
        let mut level: i32 = (*this).Control.TechLevel;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Cheat_74)) {
            level = 98;
            pre = 0;
        }
        if (*this).DebugUnlockBuildables {
            level = 98;
            pre = 0;
        }
        return ((((pre) & (flags)) == (pre))
            && (((*(type_ as *const TechnoTypeClass)).Level as u32) <= (level as u32)));
    }
pub unsafe fn Init() {
        (unsafe {
            DynamicVectorClass_HouseClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
            )
        });
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_94,
                            ))[(index) as usize],
                        )
                    });
                }
                (unsafe {
                    let mut _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn AI(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        (unsafe { Logic_Switch_Player_Context_141(this) });
        if (!((*this).get_IsHuman() != 0))
            && (((*this).get_IsBaseBuilding() != 0)
                || (((*this).IQ)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IQProduction)))
        {
            (*this).set_IsBaseBuilding( (true as u32));
            (*this).set_IsStarted( (true as u32));
            (*this).set_IsAlerted( (true as u32));
        }
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*this).get_IsToWin() != 0))
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).BorrowedTime, 0)
            }))
            && (((*this).Blockage) <= (0))
        {
            (*this).set_IsToWin( (false as u32));
            if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_77)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_78)) = true;
            }
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((*this).get_IsToLose() != 0))
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).BorrowedTime, 0)
            })
        {
            (*this).set_IsToLose( (false as u32));
            if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_78)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_77)) = true;
            }
        }
        if ((*this).get_IsToDie() != 0)
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).BorrowedTime, 0)
            })
        {
            (*this).set_IsToDie( (false as u32));
            (unsafe { HouseClass::Blowup_All(this) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                (unsafe { HouseClass::MPlayer_Defeated(this) });
            }
        }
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
        if ((*this).get_IsAlerted() != 0)
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).AlertTime, 0)
            })
        {
            let mut maxteams: i32 = (unsafe {
                Random_Pick_134(2, (((((*this).Control.TechLevel) - (1)) / (3)) + (1)))
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (maxteams)) {
                    'for_body: {
                        let mut ttype: *const TeamTypeClass =
                            (unsafe { HouseClass::Suggested_New_Team(this, true) });
                        if !((ttype).is_null()) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62))
                                .postfix_inc();
                            (unsafe { TeamTypeClass::Create_One_Of(&raw const (*ttype)) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62))
                                .postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).AlertTime,
                    ((unsafe {
                        fixed::operator_mul_16(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .AutocreateTime,
                            (unsafe {
                                Random_Pick_134((((15) * (60)) / (2)), (((15) * (60)) * (2)))
                            }),
                        )
                    }) as u32),
                )
            });
        }
        if (((*this).FlagHome as i32) != (0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)) % (15)) == (0))
        {
            let mut techno: *mut TechnoClass = (unsafe {
                CellClass::Cell_Techno_8(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            (*this).FlagHome,
                        )
                    })),
                )
            });
            if !((techno).is_null()) {
                let mut moving: bool = false;
                if (unsafe { TechnoClass::Is_Foot(&raw const (*(techno).cast_const())) }) {
                    if (unsafe { Target_Legal_142((*(techno as *mut FootClass)).NavCom) }) {
                        moving = true;
                    }
                }
                if !(moving) {
                    (unsafe { TechnoClass::Scatter(&raw mut (*techno), 0_u32, true, true) });
                }
            }
        }
        if (!((*this).get_IsAlerted() != 0))
            && (!((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).TeamTime) })
                != 0))
        {
            let mut ttype: *const TeamTypeClass =
                (unsafe { HouseClass::Suggested_New_Team(this, false) });
            if !(ttype).is_null() {
                (unsafe { TeamTypeClass::Create_One_Of(&raw const (*ttype)) });
            }
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).TeamTime,
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).TeamDelay)
                        * ((15) * (60))) as u32),
                )
            });
        }
        if (unsafe {
            CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).DamageTime, 0)
        }) {
            if {
                let mut __tmp_30: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_lt_32(
                        &(*{
                            (unsafe {
                                HouseClass::Power_Fraction((this).cast_const(), &raw mut __tmp_30)
                            });
                            &mut __tmp_30
                        }),
                        1,
                    )
                })
            } {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut b: *mut BuildingClass = &mut (*(*(unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_68,
                                    )),
                                    index,
                                )
                            })));
                            if (((*b).House) == (this))
                                && ((unsafe { BuildingClass::Health_Ratio(&raw const (*b)) })
                                    > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                        .ConditionYellow))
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
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).DamageTime,
                    ((((15) * (60))
                        * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).DamageDelay))
                        as u32),
                )
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this))
            && (!((*this).ActiveBScan != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).get_IsSellMode() != 0)
        {
            (unsafe {
                MapClass::Sell_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    0,
                )
            });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).SpeakMaxedDelay, 0)
            }) && ((unsafe { HouseClass::Available_Money((this).cast_const()) }) < (100)))
                && (((((*this).UnitFactories) + ((*this).BuildingFactories))
                    + ((*this).InfantryFactories))
                    > (0))
            {
                (unsafe { Speak_143(VoxType_VOX_NEED_MO_MONEY) });
                (unsafe {
                    MapClass::Flash_Money(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    )
                });
                (unsafe {
                    CDTimerClass_FrameTimerClass_::operator_assign_4(
                        &raw mut (*this).SpeakMaxedDelay,
                        ((unsafe {
                            GameOptionsClass::Normalize_Delay(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_97,
                                )),
                                (((15) * (60))
                                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                        .SpeakDelay)),
                            )
                        }) as u32),
                    )
                });
                let mut text_id: i32 = 756;
                let mut text: *const c_char = (unsafe { Text_String_138(756) });
                if !((text).is_null()) {
                    (unsafe {
                        MessagesClass::Add_Message_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                .Messages,
                            std::ptr::null(),
                            text_id,
                            text,
                            (PlayerColorType_PCOLOR_GREEN as i32),
                            (((TextPrintType_TPF_6PT_GRAD as i32)
                                | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                                | (TextPrintType_TPF_FULLSHADOW as i32)),
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .MessageDelay)
                                * ((15) * (60))),
                        )
                    });
                }
            }
            if (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).SpeakMaxedDelay, 0)
            }) && ((*this).get_IsMaxedOut() != 0)
            {
                (*this).set_IsMaxedOut( (false as u32));
                if (((((*this).Capacity) - ((*this).Tiberium)) < (300))
                    && (((*this).Capacity) > (500)))
                    && ((((*this).ActiveBScan as i64)
                        & (((1_i64) << (StructType_STRUCT_REFINERY as i32))
                            | ((1_i64) << (StructType_STRUCT_CONST as i32))))
                        != 0)
                {
                    (unsafe { Speak_143(VoxType_VOX_NEED_MO_CAPACITY) });
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*this).SpeakMaxedDelay,
                            ((unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_97,
                                    )),
                                    (((15) * (60))
                                        * ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_63,
                                        ))
                                        .SpeakDelay)),
                                )
                            }) as u32),
                        )
                    });
                }
            }
            if (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).SpeakPowerDelay, 0)
            }) && ({
                let mut __tmp_31: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_lt_32(
                        &(*{
                            (unsafe {
                                HouseClass::Power_Fraction((this).cast_const(), &raw mut __tmp_31)
                            });
                            &mut __tmp_31
                        }),
                        1,
                    )
                })
            }) {
                if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_CONST as i32)))
                    != 0)
                {
                    (unsafe { Speak_143(VoxType_VOX_LOW_POWER) });
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*this).SpeakPowerDelay,
                            ((unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_97,
                                    )),
                                    (((15) * (60))
                                        * ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_63,
                                        ))
                                        .SpeakDelay)),
                                )
                            }) as u32),
                        )
                    });
                    (unsafe {
                        MapClass::Flash_Power(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        )
                    });
                    let mut text_id: i32 = -1_i32;
                    let mut text: *const c_char = std::ptr::null();
                    if (((*this).BQuantity[(StructType_STRUCT_AAGUN) as usize]) > (0)) {
                        text = (unsafe { Text_String_138(752) });
                        text_id = 752;
                    }
                    if (((*this).BQuantity[(StructType_STRUCT_TESLA) as usize]) > (0)) {
                        text = (unsafe { Text_String_138(751) });
                        text_id = 751;
                    }
                    if (text).is_null() {
                        text = (unsafe { Text_String_138(755) });
                        text_id = 755;
                    }
                    if !((text).is_null()) {
                        (unsafe {
                            MessagesClass::Add_Message_2(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_64,
                                ))
                                .Messages,
                                std::ptr::null(),
                                text_id,
                                text,
                                (PlayerColorType_PCOLOR_GREEN as i32),
                                (((TextPrintType_TPF_6PT_GRAD as i32)
                                    | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                                    | (TextPrintType_TPF_FULLSHADOW as i32)),
                                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                    .MessageDelay)
                                    * ((15) * (60))),
                            )
                        });
                    }
                }
            }
        }
        if (unsafe { Target_Legal_142((*this).FlagLocation) }) {
            let mut unit: *mut UnitClass = (unsafe { As_Unit_144((*this).FlagLocation) });
            if !(unit).is_null() {
                (unsafe { UnitClass::Mark(&raw mut (*unit), MarkType_MARK_CHANGE) });
            } else {
                let mut cell: i16 = (unsafe { As_Cell_145((*this).FlagLocation) });
                (unsafe {
                    CellClass::Flag_Update(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        })),
                    )
                });
            }
        }
        let mut is_time: bool = false;
        if (unsafe {
            CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).TriggerTime, 0)
        }) || ((*this).get_IsBuiltSomething() != 0)
        {
            is_time = true;
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).TriggerTime,
                    ((((15) * (60)) / (10)) as u32),
                )
            });
            (*this).set_IsBuiltSomething( (false as u32));
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            || (!(*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_140)))
        {
            (unsafe { HouseClass::Super_Weapon_Handler(this) });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe { HouseClass::Check_Pertinent_Structures(this) });
        }
        if (((((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
            && (!((*this).get_IsDefeated() != 0)))
            && (!((*this).ActiveBScan != 0)))
            && (!((*this).ActiveAScan != 0)))
            && (!((*this).UScan != 0)))
            && (!((*this).ActiveIScan != 0)))
            && (!((*this).ActiveVScan != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)) > (0))
        {
            (unsafe { HouseClass::MPlayer_Defeated(this) });
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_94,
                        ))[((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                        }))
                        .House) as usize],
                    )
                }))
            {
                'for_body: {
                    if (unsafe {
                        TriggerClass::Spring(
                            &raw mut (*(*(unsafe {
                                DynamicVectorClass_TriggerClass_ptr_::operator_index_15(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HouseTriggers_94,
                                    ))[((*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow_6(
                                            &raw mut (*this).Class,
                                        )
                                    }))
                                    .House) as usize],
                                    index,
                                )
                            }))),
                            TEventType_TEVENT_ANY,
                            std::ptr::null_mut(),
                            0_i16,
                            false,
                        )
                    }) && ((index) > (0))
                    {
                        index.postfix_dec();
                        break 'for_body;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
            let mut jammed: bool = true;
            if ((*this).get_IsGPSActive() != 0) {
                jammed = false;
            } else {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut building: *mut BuildingClass = (*(unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_68,
                                    )),
                                    index,
                                )
                            }));
                            if (!(building).is_null())
                                && (((*building).House)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_60,
                                    )))
                            {
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*building),
                                        StructType_STRUCT_RADAR,
                                    )
                                }) {
                                    if !((*building).get_IsJammed() != 0) {
                                        jammed = false;
                                        break 'loop_;
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            (unsafe {
                MapClass::Set_Jammed(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    this,
                    jammed,
                )
            });
            if (unsafe {
                MapClass::Is_Radar_Active(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                )
            }) {
                if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_RADAR as i32)))
                    != 0)
                {
                    if ({
                        let mut __tmp_32: fixed = std::mem::zeroed();
                        (unsafe {
                            fixed::operator_lt_32(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_32,
                                        )
                                    });
                                    &mut __tmp_32
                                }),
                                1,
                            )
                        })
                    }) && (!((*this).get_IsGPSActive() != 0))
                    {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                0,
                            )
                        });
                    }
                } else {
                    if !((*this).get_IsGPSActive() != 0) {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                0,
                            )
                        });
                    }
                }
            } else {
                if ((*this).get_IsGPSActive() != 0)
                    || ((((*this).ActiveBScan as i64)
                        & ((1_i64) << (StructType_STRUCT_RADAR as i32)))
                        != 0)
                {
                    if ({
                        let mut __tmp_33: fixed = std::mem::zeroed();
                        (unsafe {
                            fixed::operator_ge_35(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_33,
                                        )
                                    });
                                    &mut __tmp_33
                                }),
                                1,
                            )
                        })
                    }) || ((*this).get_IsGPSActive() != 0)
                    {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                1,
                            )
                        });
                    }
                } else {
                    if (unsafe {
                        MapClass::Is_Radar_Existing(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Radar_Activate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                4,
                            )
                        });
                    }
                }
            }
            if (!((*this).get_IsGPSActive() != 0))
                && (!((((*this).ActiveBScan as i64)
                    & ((1_i64) << (StructType_STRUCT_RADAR as i32)))
                    != 0))
            {
                (*this).Radar = RadarEnum_RADAR_NONE;
            } else {
                (*this).Radar = if ((unsafe {
                    MapClass::Is_Radar_Active(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    )
                }) || (unsafe {
                    MapClass::Is_Radar_Activating(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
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
        if ((*this).get_IsBaseBuilding() != 0)
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).AITimer, 0)
            })
        {
            (unsafe {
                let _set: u32 = ((unsafe { HouseClass::Expert_AI(this) }) as u32);
                CDTimerClass_FrameTimerClass_::operator_assign_4(&raw mut (*this).AITimer, _set)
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this))
            && ((*this).get_IsRecalcNeeded() != 0)
        {
            (*this).set_IsRecalcNeeded( (false as u32));
            (unsafe {
                MapClass::Recalc(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)))
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                                index,
                            )
                        }));
                        if ((((!(building).is_null()) && (((*building).Strength as i32) > (0)))
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House as i32)))
                            && (((*building).Mission as i32)
                                != (MissionType_MISSION_DECONSTRUCTION as i32)))
                            && (((*building).MissionQueue as i32)
                                != (MissionType_MISSION_DECONSTRUCTION as i32))
                        {
                            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))
                                == ((*building).House))
                            {
                                (unsafe { BuildingClass::Update_Buildables(&raw mut (*building)) });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
            (unsafe { Recalculate_Placement_Distances_146() });
            (unsafe { HouseClass::Check_Pertinent_Structures(this) });
        }
        if ((*this).get_DidRepair() != 0)
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).RepairTimer, 0)
            })
        {
            (*this).set_DidRepair( (false as u32));
        }
        if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
            && ((*this).get_IsToLook() != 0)
        {
            (*this).set_IsToLook( (false as u32));
            (unsafe {
                MapClass::All_To_Look(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)),
                )
            });
        }
    }
pub unsafe fn Super_Weapon_Handler(this: *mut Self) {
        {
            let mut special: SpecialWeaponType = SpecialWeaponType_SPC_FIRST;
            'loop_: while ((special as i32) < (SpecialWeaponType_SPC_COUNT as i32)) {
                'for_body: {
                    let mut super_: *mut SuperClass =
                        (&mut (*this).SuperWeapon[(special) as usize] as *mut SuperClass);
                    if (unsafe { SuperClass::Is_Present(&raw const (*(super_).cast_const())) }) {
                        if (unsafe {
                            SuperClass::AI(
                                &raw mut (*super_),
                                ((this)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_60,
                                    ))),
                            )
                        }) {
                            if ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                            {
                                (unsafe {
                                    SidebarClass_SidebarColumn::Flag_To_Redraw(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_58,
                                        ))
                                        .Column[(1) as usize],
                                    )
                                });
                            }
                        }
                        if ((!(unsafe {
                            SuperClass::Is_Ready(&raw const (*(super_).cast_const()))
                        })) && (unsafe {
                            SuperClass::Is_Powered(&raw const (*(super_).cast_const()))
                        })) && (!(unsafe {
                            SuperClass::Is_One_Time(&raw const (*(super_).cast_const()))
                        })) {
                            {
                                let mut __tmp_34: fixed = std::mem::zeroed();
                                (unsafe {
                                    SuperClass::Suspend(
                                        &raw mut (*super_),
                                        (unsafe {
                                            fixed::operator_lt_32(
                                                &(*{
                                                    (unsafe {
                                                        HouseClass::Power_Fraction(
                                                            (this).cast_const(),
                                                            &raw mut __tmp_34,
                                                        )
                                                    });
                                                    &mut __tmp_34
                                                }),
                                                1,
                                            )
                                        }),
                                    )
                                })
                            };
                        }
                    }
                }
                (unsafe {
                    let mut _value: *mut SpecialWeaponType = &mut special;
                    operator_post_inc_15(_value, 0)
                });
            }
        }
        if ((*this).get_IsGPSActive() != 0)
            && (!((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32)))
                != 0))
        {
            (*this).set_IsGPSActive( (false as u32));
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*this).get_IsPlayerControl() != 0) {
                    (unsafe {
                        MapClass::Shroud_The_Map(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)),
                        )
                    });
                }
            } else {
                if ((*this).get_IsHuman() != 0) {
                    (unsafe {
                        MapClass::Shroud_The_Map(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            this,
                        )
                    });
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
            )
        }) {
            if ((!((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32)))
                != 0))
                || ((*this).get_IsGPSActive() != 0))
                || ((*this).get_IsDefeated() != 0)
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                if (unsafe {
                    SuperClass::Is_Ready(
                        &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                    )
                }) {
                    (unsafe {
                        let _player: bool = ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                        SuperClass::Discharged(
                            &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                            _player,
                        )
                    });
                    if (unsafe {
                        SuperClass::Remove(
                            &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                            false,
                        )
                    }) {
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (unsafe {
                                SidebarClass_SidebarColumn::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    ))
                                    .Column[(1) as usize],
                                )
                            });
                        }
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_68,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut bldg: *mut BuildingClass = (*(unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_68,
                                        )),
                                        index,
                                    )
                                }));
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*bldg),
                                        StructType_STRUCT_ADVANCED_TECH,
                                    )
                                }) && (((*bldg).House) == (this))
                                {
                                    (*bldg).set_HasFired( (true as u32));
                                    (unsafe {
                                        MissionClass::Assign_Mission(&raw mut (*(bldg as *mut MissionClass)),
                                            MissionType_MISSION_MISSILE,
                                        )
                                    });
                                    break 'loop_;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
            }
        } else {
            if ((((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_ADVANCED_POWER as i32)))
                != (0_i64))
                && (!((*this).get_IsGPSActive() != 0)))
                && (((*this).Control.TechLevel)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).GPSTechLevel)))
                && (((*this).get_IsHuman() != 0)
                    || (((*this).IQ)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .IQSuperWeapons)))
            {
                let mut canfire: bool = false;
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut bldg: *mut BuildingClass = (*(unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_68,
                                    )),
                                    index,
                                )
                            }));
                            if ((unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*bldg),
                                    StructType_STRUCT_ADVANCED_TECH,
                                )
                            }) && (((*bldg).House) == (this)))
                                && (!((*bldg).get_IsInLimbo() != 0))
                            {
                                if !((*bldg).get_HasFired() != 0) {
                                    canfire = true;
                                    break 'loop_;
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                if canfire {
                    {
                        let mut __tmp_35: fixed = std::mem::zeroed();
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            let _quiet: bool = (unsafe {
                                fixed::operator_lt_32(
                                    &(*{
                                        (unsafe {
                                            HouseClass::Power_Fraction(
                                                (this).cast_const(),
                                                &raw mut __tmp_35,
                                            )
                                        });
                                        &mut __tmp_35
                                    }),
                                    1,
                                )
                            });
                            SuperClass::Enable(
                                &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_GPS) as usize],
                                false,
                                _player,
                                _quiet,
                            )
                        })
                    };
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                    {
                        if ((*this).get_IsHuman() != 0) {
                            (unsafe {
                                Sidebar_Glyphx_Add_147(
                                    RTTIType_RTTI_SPECIAL,
                                    (SpecialWeaponType_SPC_GPS as i32),
                                    this,
                                )
                            });
                        }
                    } else {
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (unsafe {
                                MapClass::Add_14(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    RTTIType_RTTI_SPECIAL,
                                    (SpecialWeaponType_SPC_GPS as i32),
                                )
                            });
                            (unsafe {
                                SidebarClass_SidebarColumn::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    ))
                                    .Column[(1) as usize],
                                )
                            });
                        }
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
            )
        }) {
            if ((!((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_CHRONOSPHERE as i32)))
                != 0))
                && (!(unsafe {
                    SuperClass::Is_One_Time(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                    )
                })))
                || ((*this).get_IsDefeated() != 0)
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                            .IsTargettingMode as i32)
                            == (SpecialWeaponType_SPC_CHRONOSPHERE as i32))
                            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode as i32)
                                == ((SpecialWeaponType_SPC_COUNT) as i32))
                        {
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode as i32)
                                == ((SpecialWeaponType_SPC_COUNT) as i32))
                            {
                                let mut tech: *mut TechnoClass =
                                    ((unsafe { As_Object_148((*this).UnitToTeleport) })
                                        as *mut TechnoClass);
                                if (((!(tech).is_null()) && ((*tech).get_IsActive() != 0))
                                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_UNIT as i32)))
                                    && (unsafe {
                                        UnitClass::operator_eq(
                                            &raw const (*(tech as *mut UnitClass)),
                                            UnitType_UNIT_CHRONOTANK,
                                        )
                                    })
                                {
                                } else {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                                }
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                            }
                        }
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            }
        } else {
            if (((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_CHRONOSPHERE as i32)))
                != 0)
                && (((*this).Control.TechLevel as u32)
                    >= ((*(unsafe {
                        BuildingTypeClass::As_Reference(StructType_STRUCT_CHRONOSPHERE)
                    }))
                    .Level as u32)))
                && (((*this).get_IsHuman() != 0)
                    || (((*this).IQ)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .IQSuperWeapons)))
            {
                {
                    let mut __tmp_36: fixed = std::mem::zeroed();
                    (unsafe {
                        let _player: bool = ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                        let _quiet: bool = (unsafe {
                            fixed::operator_lt_32(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_36,
                                        )
                                    });
                                    &mut __tmp_36
                                }),
                                1,
                            )
                        });
                        SuperClass::Enable(
                            &raw mut (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                            false,
                            _player,
                            _quiet,
                        )
                    })
                };
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_CHRONOSPHERE as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_CHRONOSPHERE as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
            )
        }) {
            if ((!((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_IRON_CURTAIN as i32)))
                != 0))
                && (!(unsafe {
                    SuperClass::Is_One_Time(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                    )
                })))
                || ((*this).get_IsDefeated() != 0)
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                            .IsTargettingMode as i32)
                            == (SpecialWeaponType_SPC_IRON_CURTAIN as i32))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                        }
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            }
        } else {
            if (((((*this).ActiveBScan as i64)
                & ((1_i64) << (StructType_STRUCT_IRON_CURTAIN as i32)))
                != 0)
                && (((((*this).ActLike as i32) == (HousesType_HOUSE_USSR as i32))
                    || (((*this).ActLike as i32) == (HousesType_HOUSE_UKRAINE as i32)))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))))
                && (((*this).get_IsHuman() != 0)
                    || (((*this).IQ)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .IQSuperWeapons)))
            {
                {
                    let mut __tmp_37: fixed = std::mem::zeroed();
                    (unsafe {
                        let _player: bool = ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                        let _quiet: bool = (unsafe {
                            fixed::operator_lt_32(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_37,
                                        )
                                    });
                                    &mut __tmp_37
                                }),
                                1,
                            )
                        });
                        SuperClass::Enable(
                            &raw mut (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                            false,
                            _player,
                            _quiet,
                        )
                    })
                };
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_IRON_CURTAIN as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_IRON_CURTAIN as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
            )
        }) {
            let mut usspy: i32 = ((1)
                << (((*(unsafe {
                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                }))
                .House) as i32));
            let mut present: bool = false;
            let mut powered: bool = false;
            {
                let mut q: i32 = 0;
                'loop_: while ((q)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                    && (!(powered))
                {
                    'for_body: {
                        let mut bldg: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                                q,
                            )
                        }));
                        if ((unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*bldg),
                                StructType_STRUCT_SUB_PEN,
                            )
                        }) && (((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*(*bldg).House).Class)
                        }))
                        .House as i32)
                            != ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House as i32)))
                            && (((unsafe {
                                BuildingClass::Spied_By(&raw const (*(bldg).cast_const()))
                            }) & (usspy))
                                != 0)
                        {
                            present = true;
                            powered = !({
                                let mut __tmp_38: fixed = std::mem::zeroed();
                                (unsafe {
                                    fixed::operator_lt_32(
                                        &(*{
                                            (unsafe {
                                                HouseClass::Power_Fraction(
                                                    &raw const (*((*bldg).House).cast_const()),
                                                    &raw mut __tmp_38,
                                                )
                                            });
                                            &mut __tmp_38
                                        }),
                                        1,
                                    )
                                })
                            });
                        }
                    }
                    q.postfix_inc();
                }
            }
            if ((!(present))
                && (!(unsafe {
                    SuperClass::Is_One_Time(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                    )
                })))
                || ((*this).get_IsDefeated() != 0)
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
            )
        }) {
            if ((!((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_MSLO as i32)))
                != 0))
                && (!(unsafe {
                    SuperClass::Is_One_Time(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                    )
                })))
                || ((*this).get_IsDefeated() != 0)
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                            .IsTargettingMode as i32)
                            == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                        }
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                if (unsafe {
                    SuperClass::Is_Ready(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                    )
                }) && (!((*this).get_IsHuman() != 0))
                {
                    (unsafe {
                        HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_NUCLEAR_BOMB)
                    });
                }
            }
        } else {
            if (((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_MSLO as i32)))
                != 0)
                && (((((*this).ActLike as i32) != (HousesType_HOUSE_USSR as i32))
                    && (((*this).ActLike as i32) != (HousesType_HOUSE_UKRAINE as i32)))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))))
                && (((*this).get_IsHuman() != 0)
                    || (((*this).IQ)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .IQSuperWeapons)))
            {
                {
                    let mut __tmp_39: fixed = std::mem::zeroed();
                    (unsafe {
                        let _player: bool = ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                        let _quiet: bool = (unsafe {
                            fixed::operator_lt_32(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_39,
                                        )
                                    });
                                    &mut __tmp_39
                                }),
                                1,
                            )
                        });
                        SuperClass::Enable(
                            &raw mut (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                            false,
                            _player,
                            _quiet,
                        )
                    })
                };
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_SPY_MISSION) as usize],
            )
        }) {
            if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                == (0_i64))
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                    && (!(unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                        )
                    }))
                {
                    (unsafe {
                        SidebarClass_SidebarColumn::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .Column[(1) as usize],
                        )
                    });
                }
                if (unsafe {
                    SuperClass::Is_Ready(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                    )
                }) && (!((*this).get_IsHuman() != 0))
                {
                    (unsafe {
                        HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_SPY_MISSION)
                    });
                }
            }
        } else {
            if (((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                != (0_i64))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).get_IsNoSpyPlane() != 0)))
                && (((*this).Control.TechLevel)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                        .SpyPlaneTechLevel))
            {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                    SuperClass::Enable(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                        false,
                        _player,
                        false,
                    )
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_SPY_MISSION as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_SPY_MISSION as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_BOMB) as usize],
            )
        }) {
            if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                == (0_i64))
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                if (unsafe {
                    SuperClass::Is_Ready(
                        &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                    )
                }) && (!((*this).get_IsHuman() != 0))
                {
                    (unsafe {
                        HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_PARA_BOMB)
                    });
                }
            }
        } else {
            if (((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                != (0_i64))
                && (((*this).Control.TechLevel)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                        .ParaBombTechLevel)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                    SuperClass::Enable(
                        &raw mut (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                        false,
                        _player,
                        false,
                    )
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_PARA_BOMB as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_PARA_BOMB as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
        if (unsafe {
            SuperClass::Is_Present(
                &raw const (*this).SuperWeapon[(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
            )
        }) {
            if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                == (0_i64))
            {
                if (unsafe {
                    SuperClass::Remove(
                        &raw mut (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                        false,
                    )
                }) {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                }
            } else {
                if (unsafe {
                    SuperClass::Is_Ready(
                        &raw const (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                    )
                }) && (!((*this).get_IsHuman() != 0))
                {
                    (unsafe {
                        HouseClass::Special_Weapon_AI(this, SpecialWeaponType_SPC_PARA_INFANTRY)
                    });
                }
            }
        } else {
            if ((((*this).ActiveBScan as i64) & ((1_i64) << (StructType_STRUCT_AIRSTRIP as i32)))
                != (0_i64))
                && (((*this).Control.TechLevel)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                        .ParaInfantryTechLevel))
            {
                (unsafe {
                    let _player: bool =
                        ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                    SuperClass::Enable(
                        &raw mut (*this).SuperWeapon
                            [(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                        false,
                        _player,
                        false,
                    )
                });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                {
                    if ((*this).get_IsHuman() != 0) {
                        (unsafe {
                            Sidebar_Glyphx_Add_147(
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_PARA_INFANTRY as i32),
                                this,
                            )
                        });
                    }
                } else {
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (unsafe {
                            MapClass::Add_14(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                RTTIType_RTTI_SPECIAL,
                                (SpecialWeaponType_SPC_PARA_INFANTRY as i32),
                            )
                        });
                        (unsafe {
                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Attacked(this: *mut Self, mut source: *mut BuildingClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (unsafe {
            CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).SpeakAttackDelay, 0)
        }) && (((*(unsafe {
            CCPtr_HouseTypeClass_::operator_arrow_6(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))).Class,
            )
        }))
        .House as i32)
            == ((*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                .House as i32))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    Speak_149(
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
                (unsafe { Speak_150(VoxType_VOX_BASE_UNDER_ATTACK, this) });
            }
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).SpeakAttackDelay,
                    ((unsafe {
                        GameOptionsClass::Normalize_Delay(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_97)),
                            ((((15) * (60)) / (2)) + ((15) * (5))),
                        )
                    }) as u32),
                )
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_94,
                            ))[((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House) as usize],
                        )
                    }))
                {
                    'for_body: {
                        (unsafe {
                            TriggerClass::Spring(
                                &raw mut (*(*(unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::operator_index_15(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HouseTriggers_94,
                                        ))[((*(unsafe {
                                            CCPtr_HouseTypeClass_::operator_arrow_6(
                                                &raw mut (*this).Class,
                                            )
                                        }))
                                        .House)
                                            as usize],
                                        index,
                                    )
                                }))),
                                TEventType_TEVENT_ATTACKED,
                                std::ptr::null_mut(),
                                0_i16,
                                false,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Harvested(this: *mut Self, mut tiberium: u32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
pub unsafe fn Stole(this: *mut Self, mut worth: u32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        (*this).StolenBuildingsCredits =
            (((*this).StolenBuildingsCredits as u32).wrapping_add(worth)) as i32;
    }
pub unsafe fn Available_Money(this: *const Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (((*this).Tiberium) + ((*this).Credits));
    }
pub unsafe fn Spend_Money(this: *mut Self, mut money: u32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut oldtib: i32 = (*this).Tiberium;
        if ((money) > ((*this).Tiberium as u32)) {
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        (*this).Credits = (((*this).Credits as u32).wrapping_add(money)) as i32;
    }
pub unsafe fn Adjust_Capacity(this: *mut Self, mut adjust: i32, mut inanger: bool) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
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
pub unsafe fn Is_Ally_52(this: *const Self, mut house: HousesType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((house as i32) != (HousesType_HOUSE_NONE as i32)) {
            return (((((1) << (house as i32)) as u32) & ((*this).Allies)) != (0_u32));
        }
        return (false);
    }
pub unsafe fn Is_Ally_53(this: *const Self, mut house: *const HouseClass) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if !(house).is_null() {
            return (unsafe {
                HouseClass::Is_Ally_52(
                    this,
                    (*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_7(&raw const (*house).Class)
                    }))
                    .House,
                )
            });
        }
        return (false);
    }
pub unsafe fn Is_Ally_54(this: *const Self, mut object: *const ObjectClass) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if !(object).is_null() {
            return (unsafe { HouseClass::Is_Ally_52(this, (unsafe { (*object).Owner() })) });
        }
        return (false);
    }
pub unsafe fn Make_Ally_48(this: *mut Self, mut house: HousesType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (unsafe { HouseClass::Is_Allowed_To_Ally((this).cast_const(), house) }) {
            (*this).Allies = (((*this).Allies as i64) | ((1_i64) << (house as i32))) as u32;
            if (((*this).Enemy as i32) == (house as i32)) {
                (*this).Enemy = HousesType_HOUSE_NONE;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0) {
                (*this).Control.Allies =
                    (((*this).Control.Allies as i64) | ((1_i64) << (house as i32))) as i32;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                != (GameEnum_GAME_NORMAL as i32))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0))
            {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if ((!((hptr).is_null())) && ((*this).get_IsHuman() != 0))
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                        .IsComputerParanoid)
                {
                    (unsafe { HouseClass::Computer_Paranoid() });
                }
                let mut buffer: [c_char; 80] = [(0 as c_char); 80];
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Logic_95,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut object: *mut ObjectClass = (*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_15(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Logic_95,
                                    )),
                                    index,
                                )
                            }));
                            if (((!((object).is_null()))
                                && (unsafe {
                                    ObjectClass::Is_Techno(&raw const (*(object).cast_const()))
                                }))
                                && (!((*object).get_IsInLimbo() != 0)))
                                && (((unsafe { (*object).Owner() }) as i32)
                                    == ((*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow_6(
                                            &raw mut (*this).Class,
                                        )
                                    }))
                                    .House as i32))
                            {
                                let mut target: u16 = (*(object as *mut TechnoClass)).TarCom;
                                if (unsafe { Target_Legal_142(target) })
                                    && (!((unsafe { As_Techno_151(target) }).is_null()))
                                {
                                    if (unsafe {
                                        HouseClass::Is_Ally_54((this).cast_const(), ((unsafe { As_Techno_151(target) }) as *const ObjectClass),
                                        )
                                    }) {
                                        (unsafe {
                                            TechnoClass::Assign_Target(
                                                &raw mut (*(object as *mut TechnoClass)),
                                                (0_u16),
                                            )
                                        });
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IsAllyReveal)
                    && ((house as i32)
                        == ((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_60,
                                )))
                                .Class,
                            )
                        }))
                        .House as i32))
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_68,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut b: *const BuildingClass = (*(unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_68,
                                        )),
                                        index,
                                    )
                                }))
                                .cast_const();
                                if ((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0)))
                                    && (((*b).House as *mut HouseClass) == (this))
                                {
                                    (unsafe {
                                        let _cell: i16 = (unsafe {
                                            Coord_Cell_128(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass)))
                                                }),
                                            )
                                        });
                                        let _range: i32 = (*(*b).Class).SightRange;
                                        MapClass::Sight_From(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_58,
                                            )),
                                            _cell,
                                            _range,
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_60,
                                            )),
                                            false,
                                        )
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                if ((*this).get_IsHuman() != 0) {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            (unsafe { Text_String_138(673) }),
                            Box::new([
                                CrtArg::Str(((*this).IniName.as_mut_ptr()).cast_const()),
                                CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).IniName.as_mut_ptr()).cast_const()),
                            ]),
                        )
                    });
                    (unsafe {
                        MessagesClass::Add_Message_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                .Messages,
                            std::ptr::null(),
                            0,
                            (buffer.as_mut_ptr()).cast_const(),
                            ((*this).RemapColor as i32),
                            (((TextPrintType_TPF_6PT_GRAD as i32)
                                | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                                | (TextPrintType_TPF_FULLSHADOW as i32)),
                            (((15) * (60))
                                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                    .MessageDelay)),
                        )
                    });
                }
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        false,
                    )
                });
            }
        }
    }
pub unsafe fn Make_Enemy_50(this: *mut Self, mut house: HousesType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((house as i32) != (HousesType_HOUSE_NONE as i32))
            && (unsafe { HouseClass::Is_Ally_52((this).cast_const(), house) })
        {
            let mut enemy: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
            (*this).Allies = (((*this).Allies as i64) & !((1_i64) << (house as i32))) as u32;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0) {
                (*this).Control.Allies &= (!(((1_i64) << (house as i32)) != 0) as i32);
            }
            if (!((enemy).is_null()))
                && (unsafe {
                    HouseClass::Is_Ally_53(&raw const (*(enemy).cast_const()), (this).cast_const())
                })
            {
                {
                    let mut __tmp_40 = !((1_i64)
                        << ((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                        }))
                        .House as i32));
                    (*enemy).Allies = (((*enemy).Allies as i64) & __tmp_40) as u32
                };
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0) {
                    {
                        let mut __tmp_41 = !((1_i64)
                            << ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House as i32));
                        (*this).Control.Allies = (((*this).Control.Allies as i64) & __tmp_41) as i32
                    };
                }
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_75))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    != (GameEnum_GAME_NORMAL as i32)))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0)))
                && ((*this).get_IsHuman() != 0)
            {
                let mut buffer: [c_char; 80] = [(0 as c_char); 80];
                (unsafe {
                    cnc_sprintf(
                        buffer.as_mut_ptr(),
                        (unsafe { Text_String_138(674) }),
                        Box::new([
                            CrtArg::Str(((*this).IniName.as_mut_ptr()).cast_const()),
                            CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).IniName.as_mut_ptr()).cast_const()),
                        ]),
                    )
                });
                (unsafe {
                    MessagesClass::Add_Message_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                            .Messages,
                        std::ptr::null(),
                        0,
                        (buffer.as_mut_ptr()).cast_const(),
                        ((*this).RemapColor as i32),
                        (((TextPrintType_TPF_6PT_GRAD as i32)
                            | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                            | (TextPrintType_TPF_FULLSHADOW as i32)),
                        (((15) * (60))
                            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .MessageDelay)),
                    )
                });
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        false,
                    )
                });
            }
        }
    }
pub unsafe fn Remap_Table(
        this: *const Self,
        mut blushing: bool,
        mut remap: RemapType,
    ) -> *const u8 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if blushing {
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).FadingLight
                [(0) as usize] as *mut u8)
                .cast_const();
        }
        if ((remap as i32) == (RemapType_REMAP_NONE as i32)) {
            return std::ptr::null();
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_56))
            [((*this).RemapColor) as usize]
            .RemapTable);
    }
pub unsafe fn Suggested_New_Team(
        this: *mut Self,
        mut alertcheck: bool,
    ) -> *const TeamTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (unsafe {
            let _house: *mut HouseClass = this;
            let _ascan: u32 = (*this).AScan;
            let _uscan: u32 = (*this).UScan;
            let _iscan: u32 = (*this).IScan;
            let _vscan: u32 = (*this).VScan;
            TeamTypeClass::Suggested_New_Team(_house, _ascan, _uscan, _iscan, _vscan, alertcheck)
        });
    }
pub unsafe fn Adjust_Threat(this: *mut Self, mut region: i32, mut threat: i32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut neg: i32 = 0_i32;
        let mut val: *mut i32 = (&mut (*_val_153_get_mut())
            [(0) as usize] as *mut i32);
        let mut thr: *mut i32 = (&mut (*_thr_154_get_mut())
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
pub unsafe fn Begin_Production_24(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
    ) -> ProdFailType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut result: i32 = (true as i32);
        let mut initial_start: bool = false;
        let mut fptr: *mut FactoryClass = std::ptr::null_mut();
        let mut tech: *const TechnoTypeClass = (unsafe { Fetch_Techno_Type_155(type_, id) });
        fptr = (unsafe { HouseClass::Fetch_Factory((this).cast_const(), type_) });
        if !((fptr).is_null()) {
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
            (unsafe { HouseClass::Set_Factory(this, type_, fptr) });
            result =
                ((unsafe { FactoryClass::Set_6(&raw mut (*fptr), &(*tech), &mut (*this)) }) as i32);
            initial_start = true;
            if !(result != 0) {
                (unsafe { HouseClass::Set_Factory(this, type_, std::ptr::null_mut()) });
                {
                    let mut __p = fptr;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                fptr = std::ptr::null_mut();
            }
        }
        if (result != 0) {
            (unsafe { FactoryClass::Start(&raw mut (*fptr)) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*this).get_IsHuman() != 0) {
                    (unsafe { Sidebar_Glyphx_Factory_Link_156((*fptr).ID, type_, id, this) });
                }
            } else {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
                    (unsafe {
                        MapClass::Factory_Link(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            (*fptr).ID,
                            type_,
                            id,
                        )
                    });
                }
            }
            return (ProdFailType_PROD_OK);
        }
        {
            let mut __p = fptr;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (ProdFailType_PROD_CANT);
    }
pub unsafe fn Suspend_Production(this: *mut Self, mut type_: RTTIType) -> ProdFailType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut fptr: *mut FactoryClass =
            (unsafe { HouseClass::Fetch_Factory((this).cast_const(), type_) });
        if (fptr).is_null() {
            return (ProdFailType_PROD_CANT);
        }
        (unsafe { FactoryClass::Suspend(&raw mut (*fptr)) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).set_IsToRedraw( (true as u32));
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_54)) {
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        false,
                    )
                });
            }
        }
        return (ProdFailType_PROD_OK);
    }
pub unsafe fn Abandon_Production(this: *mut Self, mut type_: RTTIType) -> ProdFailType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut fptr: *mut FactoryClass =
            (unsafe { HouseClass::Fetch_Factory((this).cast_const(), type_) });
        if (fptr).is_null() {
            return (ProdFailType_PROD_CANT);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((*this).get_IsHuman() != 0) {
                (unsafe { Sidebar_Glyphx_Abandon_Production_157(type_, (*fptr).ID, this) });
                if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
                    || (((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
                        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                            .PendingObjectPtr)
                            .is_null()))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObjectPtr =
                        std::ptr::null_mut();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObject =
                        std::ptr::null();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingHouse =
                        HousesType_HOUSE_NONE;
                    (unsafe {
                        MapClass::Set_Cursor_Shape_15(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            0,
                        )
                    });
                }
            }
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
                (unsafe {
                    MapClass::Abandon_Production(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        type_,
                        (*fptr).ID,
                    )
                });
                if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
                    || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObjectPtr =
                        std::ptr::null_mut();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObject =
                        std::ptr::null();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingHouse =
                        HousesType_HOUSE_NONE;
                    (unsafe {
                        MapClass::Set_Cursor_Shape_15(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            0,
                        )
                    });
                }
            }
        }
        (unsafe { FactoryClass::Abandon(&raw mut (*fptr)) });
        (unsafe { HouseClass::Set_Factory(this, type_, std::ptr::null_mut()) });
        {
            let mut __p = fptr;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (ProdFailType_PROD_OK);
    }
pub unsafe fn Special_Weapon_AI(this: *mut Self, mut id: SpecialWeaponType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut bestptr: *mut BuildingClass = std::ptr::null_mut();
        let mut best: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                            index,
                        )
                    }));
                    if (((!((b).is_null())) && (!((*b).get_IsInLimbo() != 0))) && ((*b).Strength != 0))
                        && (!(unsafe { HouseClass::Is_Ally_54((this).cast_const(), (b as *const ObjectClass)) }))
                    {
                        if (unsafe { Percent_Chance_38(90) })
                            && (((unsafe { BuildingClass::Value(&raw const (*(b).cast_const())) })
                                > (best))
                                || ((best) == (-1_i32)))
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
                Coord_Cell_128((unsafe { ObjectClass::Center_Coord(&raw const (*(bestptr as *const ObjectClass))) }))
            });
            (unsafe { HouseClass::Place_Special_Blast(this, id, cell) });
        }
    }
pub unsafe fn Place_Special_Blast(
        this: *mut Self,
        mut id: SpecialWeaponType,
        mut cell: i16,
    ) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut fired: bool = false;
        let mut what: *const c_char = std::ptr::null();
        let mut launchsite: *mut BuildingClass = std::ptr::null_mut();
        let mut anim: *mut AnimClass = std::ptr::null_mut();
        'switch: {
            match { (id as i32) } {
                __v if __v == (SpecialWeaponType_SPC_SONAR_PULSE as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                        )
                    }) {
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            SuperClass::Discharged(
                                &raw mut (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                                _player,
                            )
                        });
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (unsafe {
                                SidebarClass_SidebarColumn::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    ))
                                    .Column[(1) as usize],
                                )
                            });
                            (unsafe {
                                MapClass::Activate_Pulse(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                )
                            });
                        }
                        (unsafe { Sound_Effect_158((VocType_VOC_SONAR as i32)) });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"SONAR".as_ptr();
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_VesselClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Vessels_72,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut sub: *mut VesselClass = (*(unsafe {
                                        DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Vessels_72,
                                            )),
                                            index,
                                        )
                                    }));
                                    if (unsafe {
                                        VesselClass::operator_eq(
                                            &raw const (*sub),
                                            VesselType_VESSEL_SS,
                                        )
                                    }) || (unsafe {
                                        VesselClass::operator_eq(
                                            &raw const (*sub),
                                            VesselType_VESSEL_MISSILESUB,
                                        )
                                    }) {
                                        (*sub).PulseCountDown = ((15) * (15));
                                        (unsafe { VesselClass::Do_Uncloak(&raw mut (*sub)) });
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                        )
                    }) {
                        if (unsafe {
                            SuperClass::Is_One_Time(
                                &raw const (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                            )
                        }) {
                            let mut bullet: *mut BulletClass = {
                                let mut __p: *mut BulletClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BulletClass::construct_1(
                                    __p,
                                    BulletType_BULLET_NUKE_DOWN,
                                    (unsafe { As_Target_159(cell) }),
                                    std::ptr::null_mut(),
                                    200,
                                    WarheadType_WARHEAD_NUKE,
                                    (MPHType_MPH_VERY_FAST as i32),
                                );
                                __p
                            };
                            if !(bullet).is_null() {
                                let mut celly: i32 = (unsafe { Cell_Y_124(cell) });
                                celly -= 15;
                                if ((celly) < (1)) {
                                    celly = 1;
                                }
                                let mut start: u32 = (unsafe {
                                    Cell_Coord_127(
                                        (unsafe {
                                            XY_Cell_125((unsafe { Cell_X_123(cell) }), celly)
                                        }),
                                    )
                                });
                                if !(unsafe {
                                    ObjectClass::Unlimbo_6(&raw mut (*(bullet as *mut ObjectClass)), start, DirType_DIR_S)
                                }) {
                                    {
                                        let mut __p = bullet;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                                (unsafe {
                                    let _player: bool = ((this)
                                        == (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_60,
                                        )));
                                    SuperClass::Discharged(
                                        &raw mut (*this).SuperWeapon
                                            [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                                        _player,
                                    )
                                });
                                (*this).set_IsRecalcNeeded( (true as u32));
                                fired = true;
                                what = c"NUKE".as_ptr();
                                if ((this)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_60,
                                    )))
                                {
                                    (unsafe {
                                        SidebarClass_SidebarColumn::Flag_To_Redraw(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_58,
                                            ))
                                            .Column[(1) as usize],
                                        )
                                    });
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                                }
                            }
                        } else {
                            launchsite = (unsafe {
                                HouseClass::Find_Building(
                                    (this).cast_const(),
                                    StructType_STRUCT_MSLO,
                                    ZoneType_ZONE_NONE,
                                )
                            });
                            if !(launchsite).is_null() {
                                (unsafe {
                                    MissionClass::Assign_Mission(&raw mut (*(launchsite as *mut MissionClass)),
                                        MissionType_MISSION_MISSILE,
                                    )
                                });
                                (unsafe { BuildingClass::Commence(&raw mut (*launchsite)) });
                                (*this).NukeDest = cell;
                            }
                            if ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                            }
                            (unsafe {
                                let _player: bool = ((this)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_60,
                                    )));
                                SuperClass::Discharged(
                                    &raw mut (*this).SuperWeapon
                                        [(SpecialWeaponType_SPC_NUCLEAR_BOMB) as usize],
                                    _player,
                                )
                            });
                            (*this).set_IsRecalcNeeded( (true as u32));
                            fired = true;
                            what = c"NUKE".as_ptr();
                        }
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_PARA_INFANTRY as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                        )
                    }) {
                        let mut ttype: *mut TeamTypeClass =
                            (unsafe { TeamTypeClass::As_Pointer((c"@PINF".as_ptr()).cast_mut()) });
                        if (ttype).is_null() {
                            ttype = (Box::leak(Box::new(<TeamTypeClass>::default()))
                                as *mut TeamTypeClass);
                            if !((ttype).is_null()) {
                                (unsafe {
                                    cnc_strcpy((*ttype).IniName.as_mut_ptr(), c"@PINF".as_ptr())
                                });
                                (*ttype).set_IsTransient( (true as u32));
                                (*ttype).set_IsPrebuilt( (false as u32));
                                (*ttype).set_IsReinforcable( (false as u32));
                                (*ttype).Origin = (WaypointType_WAYPT_SPECIAL as i32);
                                (*ttype).MissionCount = 1;
                                (*ttype).MissionList[(0) as usize].Mission =
                                    TeamMissionType_TMISSION_ATT_WAYPT;
                                (*ttype).MissionList[(0) as usize].Data.Value =
                                    (WaypointType_WAYPT_SPECIAL as i32);
                                (*ttype).ClassCount = 2_u8;
                                (*ttype).Members[(0) as usize].Quantity = (unsafe {
                                    AircraftTypeClass::Max_Passengers(
                                        &raw const (*(unsafe {
                                            AircraftTypeClass::As_Reference(
                                                AircraftType_AIRCRAFT_BADGER,
                                            )
                                        })),
                                    )
                                });
                                (*ttype).Members[(0) as usize].Class = (unsafe {
                                    InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1)
                                } as *const TechnoTypeClass);
                                (*ttype).Members[(1) as usize].Quantity = 1;
                                (*ttype).Members[(1) as usize].Class = (unsafe {
                                    AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_BADGER)
                                } as *const TechnoTypeClass);
                            }
                        }
                        if !((ttype).is_null()) {
                            (*ttype).House = (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).Waypoint
                                [(WaypointType_WAYPT_SPECIAL) as usize] = ((unsafe {
                                MapClass::Nearby_Location_26(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    (cell as u32),
                                    (SpeedType_SPEED_FOOT != 0),
                                )
                            })
                                as i16);
                            (unsafe { Do_Reinforcements_160((ttype).cast_const()) });
                        }
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                        }
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            SuperClass::Discharged(
                                &raw mut (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_PARA_INFANTRY) as usize],
                                _player,
                            )
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"PARA".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_SPY_MISSION as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                        )
                    }) {
                        (unsafe {
                            let _target: u16 = (unsafe { As_Target_159(cell) });
                            let _dest: u16 = (unsafe { As_Target_159(cell) });
                            Create_Air_Reinforcement_161(
                                this,
                                AircraftType_AIRCRAFT_U2,
                                1,
                                MissionType_MISSION_HUNT,
                                _target,
                                _dest,
                            )
                        });
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                        }
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            SuperClass::Discharged(
                                &raw mut (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_SPY_MISSION) as usize],
                                _player,
                            )
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"SPY".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_PARA_BOMB as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                        )
                    }) {
                        (unsafe {
                            Create_Air_Reinforcement_161(
                                this,
                                AircraftType_AIRCRAFT_BADGER,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                    .BadgerBombCount,
                                MissionType_MISSION_HUNT,
                                (unsafe { As_Target_159(cell) }),
                                (0_u16),
                            )
                        });
                        if ((this)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                        }
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            SuperClass::Discharged(
                                &raw mut (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                                _player,
                            )
                        });
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"PARABOMB".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_IRON_CURTAIN as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                        )
                    }) {
                        let mut x: i32 =
                            (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49)))
                                .MouseQX)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .TacPixelX));
                        let mut y: i32 =
                            (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49)))
                                .MouseQY)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .TacPixelY));
                        let mut tech: *mut TechnoClass = (unsafe {
                            CellClass::Cell_Techno_14(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_58,
                                        )),
                                        cell,
                                    )
                                })),
                                x,
                                y,
                            )
                        });
                        if !(tech).is_null() {
                            'switch_2: {
                                match {
                                    ((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                        as i32)
                                } {
                                    __v if __v == (RTTIType_RTTI_UNIT as i32)
                                        || __v == (RTTIType_RTTI_BUILDING as i32)
                                        || __v == (RTTIType_RTTI_VESSEL as i32)
                                        || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                                    {
                                        (*tech).IronCurtainCountDown = (unsafe {
                                            fixed::operator_mul_16(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Rule_63,
                                                ))
                                                .IronCurtainDuration,
                                                ((15) * (60)),
                                            )
                                        });
                                        if (((unsafe {
                                            AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass)))
                                        }) as i32)
                                            == (RTTIType_RTTI_UNIT as i32))
                                            && (unsafe {
                                                UnitClass::operator_eq(
                                                    &raw const (*(tech as *mut UnitClass)),
                                                    UnitType_UNIT_DEMOTRUCK,
                                                )
                                            })
                                        {
                                            (*tech).IronCurtainCountDown = (unsafe {
                                                fixed::operator_mul_16(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Rule_63,
                                                    ))
                                                    .IronCurtainDuration,
                                                    15,
                                                )
                                            });
                                        }
                                        (unsafe {
                                            TechnoClass::Mark(
                                                &raw mut (*tech),
                                                MarkType_MARK_CHANGE,
                                            )
                                        });
                                        (unsafe {
                                            Sound_Effect_162(
                                                (VocType_VOC_IRON1 as i32),
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass)))
                                                }),
                                            )
                                        });
                                        if ((this)
                                            == (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_60,
                                            )))
                                        {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_58,
                                            ))
                                            .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                                        }
                                        (unsafe {
                                            let _player: bool = ((this)
                                                == (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_60,
                                                )));
                                            SuperClass::Discharged(
                                                &raw mut (*this).SuperWeapon
                                                    [(SpecialWeaponType_SPC_IRON_CURTAIN) as usize],
                                                _player,
                                            )
                                        });
                                        break 'switch_2;
                                    }
                                    _ => {
                                        break 'switch_2;
                                    }
                                }
                            };
                        }
                        (*this).set_IsRecalcNeeded( (true as u32));
                        fired = true;
                        what = c"IRON".as_ptr();
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_CHRONOSPHERE as i32) => {
                    if (unsafe {
                        SuperClass::Is_Ready(
                            &raw const (*this).SuperWeapon
                                [(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                        )
                    }) {
                        let mut x: i32 =
                            (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49)))
                                .MouseQX)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .TacPixelX));
                        let mut y: i32 =
                            (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49)))
                                .MouseQY)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .TacPixelY));
                        let mut tech: *mut TechnoClass = (unsafe {
                            CellClass::Cell_Techno_14(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_58,
                                        )),
                                        cell,
                                    )
                                })),
                                x,
                                y,
                            )
                        });
                        if (!(tech).is_null())
                            && (unsafe { HouseClass::Is_Ally_54((this).cast_const(), (tech as *const ObjectClass)) })
                        {
                            if ((((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                                || (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_INFANTRY as i32)))
                                || ((((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_VESSEL as i32))
                                    && ((unsafe {
                                        VesselClass::operator_ne(
                                            &raw const (*(tech as *mut VesselClass)),
                                            VesselType_VESSEL_TRANSPORT,
                                        )
                                    }) && (unsafe {
                                        VesselClass::operator_ne(
                                            &raw const (*(tech as *mut VesselClass)),
                                            VesselType_VESSEL_CARRIER,
                                        )
                                    })))
                            {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                    as i32)
                                    != (RTTIType_RTTI_UNIT as i32))
                                    || (!((*(tech as *mut UnitClass)).get_IsDeploying() != 0))
                                {
                                    let mut porthim: bool = true;
                                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_UNIT as i32))
                                        && (((*(*(tech as *mut UnitClass)).Class).Type as i32)
                                            == (UnitType_UNIT_CHRONOTANK as i32))
                                    {
                                        porthim = false;
                                    }
                                    if porthim {
                                        let mut old_player_ptr: *mut HouseClass =
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_60,
                                            ));
                                        (unsafe { Logic_Switch_Player_Context_141(this) });
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                            .IsTargettingMode = (SpecialWeaponType_SPC_COUNT);
                                        (unsafe {
                                            On_Special_Weapon_Targetting_163(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_60,
                                                ))
                                                .cast_const(),
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_58,
                                                ))
                                                .IsTargettingMode,
                                            )
                                        });
                                        (unsafe {
                                            Logic_Switch_Player_Context_141(old_player_ptr)
                                        });
                                        (*this).UnitToTeleport =
                                            (unsafe { ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass))) });
                                        fired = true;
                                        what = c"CHRONO".as_ptr();
                                    }
                                }
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == ((SpecialWeaponType_SPC_COUNT) as i32) => {
                    let mut tech: *mut TechnoClass =
                        ((unsafe { As_Object_148((*this).UnitToTeleport) }) as *mut TechnoClass);
                    let mut oldcell: i16 = cell;
                    if (((!((tech).is_null())) && ((*tech).get_IsActive() != 0))
                        && (unsafe { TechnoClass::Is_Foot(&raw const (*(tech).cast_const())) }))
                        && (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                    {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                        {
                            let mut inf: *mut InfantryClass = (tech as *mut InfantryClass);
                            (unsafe { InfantryClass::Mark(&raw mut (*inf), MarkType_MARK_UP) });
                            (*inf).Coord = (unsafe { Cell_Coord_127(cell) });
                            (unsafe { InfantryClass::Mark(&raw mut (*inf), MarkType_MARK_DOWN) });
                            let mut damage: i32 = ((*inf).Strength as i32);
                            (unsafe {
                                TechnoClass::Take_Damage(&raw mut (*(inf as *mut TechnoClass)),
                                    damage,
                                    0,
                                    WarheadType_WARHEAD_FIRE,
                                    std::ptr::null_mut(),
                                    true,
                                )
                            });
                        } else if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) })
                            as i32)
                            == (RTTIType_RTTI_UNIT as i32))
                            && (unsafe {
                                UnitClass::operator_eq(
                                    &raw const (*(tech as *mut UnitClass)),
                                    UnitType_UNIT_DEMOTRUCK,
                                )
                            })
                        {
                            (unsafe {
                                let _target: u16 =
                                    (unsafe { ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass))) });
                                TechnoClass::Assign_Target(&raw mut (*tech), _target)
                            });
                        } else {
                            let mut drive: *mut DriveClass = (tech as *mut DriveClass);
                            (*drive).MoebiusCell = (unsafe { Coord_Cell_128((*drive).Coord) });
                            oldcell = (*drive).MoebiusCell;
                            (unsafe { DriveClass::Teleport_To(&raw mut (*drive), cell) });
                            (*drive).set_IsMoebius( (true as u32));
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                                && (unsafe {
                                    UnitClass::operator_eq(
                                        &raw const (*(tech as *mut UnitClass)),
                                        UnitType_UNIT_CHRONOTANK,
                                    )
                                })
                            {
                                (*drive).set_IsMoebius( (false as u32));
                            }
                            (*drive).MoebiusCountDown = (unsafe {
                                fixed::operator_mul_16(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Rule_63,
                                    ))
                                    .ChronoDuration,
                                    ((15) * (60)),
                                )
                            });
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                                && (unsafe {
                                    UnitClass::operator_eq(
                                        &raw const (*(tech as *mut UnitClass)),
                                        UnitType_UNIT_CHRONOTANK,
                                    )
                                })
                            {
                                (*drive).MoebiusCountDown = (unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ChronoTankDuration_53,
                                        )),
                                        ((15) * (60)),
                                    )
                                });
                            }
                            (unsafe {
                                ScenarioClass::Do_BW_Fade(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Scen_65,
                                    )),
                                )
                            });
                            (unsafe {
                                Sound_Effect_162((VocType_VOC_CHRONO as i32), (*drive).Coord)
                            });
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_68,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut building: *mut BuildingClass = (*(unsafe {
                                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Buildings_68,
                                                )),
                                                index,
                                            )
                                        }));
                                        if (((!((building).is_null()))
                                            && ((*building).get_IsActive() != 0))
                                            && (((unsafe { (*building).Owner() }) as i32)
                                                == ((*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow_6(
                                                        &raw mut (*this).Class,
                                                    )
                                                }))
                                                .House
                                                    as i32)))
                                            && (unsafe {
                                                BuildingClass::operator_eq(
                                                    &raw const (*building),
                                                    StructType_STRUCT_CHRONOSPHERE,
                                                )
                                            })
                                        {
                                            (unsafe {
                                                BuildingClass::Begin_Mode(
                                                    &raw mut (*building),
                                                    BStateType_BSTATE_ACTIVE,
                                                )
                                            });
                                        }
                                    }
                                    index.prefix_inc();
                                }
                            }
                        }
                    }
                    (*this).UnitToTeleport = (0_u16);
                    if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).IsTargettingMode =
                            SpecialWeaponType_SPC_NONE;
                    }
                    if ((!(tech).is_null()) && ((*tech).get_IsActive() != 0))
                        && ((((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_UNIT as i32))
                            || (unsafe {
                                UnitClass::operator_ne(
                                    &raw const (*(tech as *mut UnitClass)),
                                    UnitType_UNIT_CHRONOTANK,
                                )
                            }))
                    {
                        (unsafe {
                            let _player: bool = ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)));
                            SuperClass::Discharged(
                                &raw mut (*this).SuperWeapon
                                    [(SpecialWeaponType_SPC_CHRONOSPHERE) as usize],
                                _player,
                            )
                        });
                    }
                    (*this).set_IsRecalcNeeded( (true as u32));
                    fired = true;
                    what = c"CHRONO2".as_ptr();
                    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_50)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_50)) = (unsafe {
                            Percent_Chance_38(
                                (unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_63,
                                        ))
                                        .QuakeChance,
                                        100,
                                    )
                                }),
                            )
                        });
                    }
                    if ((!(tech).is_null()) && ((*tech).get_IsActive() != 0))
                        && ((((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_UNIT as i32))
                            || (unsafe {
                                UnitClass::operator_ne(
                                    &raw const (*(tech as *mut UnitClass)),
                                    UnitType_UNIT_CHRONOTANK,
                                )
                            }))
                    {
                        if (!(unsafe {
                            ChronalVortexClass::Is_Active(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut ChronalVortex_41,
                                )),
                            )
                        })) && (unsafe {
                            Percent_Chance_38(
                                (unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_63,
                                        ))
                                        .VortexChance,
                                        100,
                                    )
                                }),
                            )
                        }) {
                            let mut x: i32 = (unsafe {
                                Random_Pick_134(
                                    0,
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellWidth)
                                        - (1)),
                                )
                            });
                            let mut y: i32 = (unsafe {
                                Random_Pick_134(
                                    0,
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellHeight)
                                        - (1)),
                                )
                            });
                            (unsafe {
                                ChronalVortexClass::Appear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ChronalVortex_41,
                                    )),
                                    (unsafe {
                                        Cell_Coord_127(
                                            (unsafe {
                                                let _x: i32 = (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_58,
                                                ))
                                                .MapCellX)
                                                    + (x));
                                                let _y: i32 = (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_58,
                                                ))
                                                .MapCellY)
                                                    + (y));
                                                XY_Cell_125(_x, _y)
                                            }),
                                        )
                                    }),
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        if (((*this).get_IsHuman() != 0) && (fired)) && (!(what).is_null()) {
            (unsafe { On_Achievement_Event_164(this, c"SUPERWEAPON_FIRED".as_ptr(), what) });
        }
        return (true);
    }
pub unsafe fn Place_Object(this: *mut Self, mut type_: RTTIType, mut cell: i16) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut tech: *mut TechnoClass = std::ptr::null_mut();
        let mut factory: *mut FactoryClass =
            (unsafe { HouseClass::Fetch_Factory((this).cast_const(), type_) });
        if (!(factory).is_null()) && (unsafe { FactoryClass::Has_Completed(&raw mut (*factory)) }) {
            tech = (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
            if ((cell as i32) == (-1_i32)) {
                let mut pending: *mut TechnoClass =
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                if !((pending).is_null()) {
                    let mut intheory: bool = false;
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(pending as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_AIRCRAFT as i32))
                    {
                        if !((*(*(pending as *mut AircraftClass)).Class).get_IsFixedWing() != 0) {
                            intheory = true;
                        }
                    }
                    let mut builder: *mut TechnoClass = (unsafe {
                        TechnoClass::Who_Can_Build_Me(&raw mut (*pending), intheory, false)
                    });
                    let mut object_type: *const TechnoTypeClass = (unsafe {
                        TechnoClass::Techno_Type_Class(&raw const (*(pending).cast_const()))
                    });
                    if (!((builder).is_null()))
                        && (unsafe { TechnoClass::Exit_Object(&raw mut (*builder), pending) })
                    {
                        (unsafe { FactoryClass::Set_Is_Blocked(&raw mut (*factory), false) });
                        (unsafe { FactoryClass::Completed(&raw mut (*factory)) });
                        (unsafe { HouseClass::Abandon_Production(this, type_) });
                        if ((*this).get_IsHuman() != 0) {
                            if !(object_type).is_null() {
                                (unsafe {
                                    On_Achievement_Event_164(
                                        this,
                                        c"UNIT_CONSTRUCTED".as_ptr(),
                                        (*object_type).IniName.as_ptr(),
                                    )
                                });
                            }
                            if ((*pending).get_IsActive() != 0) {
                                (unsafe {
                                    On_Ping_165(
                                        (this).cast_const(),
                                        (unsafe {
                                            ObjectClass::Center_Coord(&raw const (*(pending as *const ObjectClass)))
                                        }),
                                    )
                                });
                            }
                        }
                        'switch: {
                            match {
                                ((unsafe { AbstractClass::What_Am_I(&raw const (*(pending as *const AbstractClass))) })
                                    as i32)
                            } {
                                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                                    (*this).JustBuiltUnit =
                                        (*(*(pending as *mut UnitClass)).Class).Type;
                                    (*this).set_IsBuiltSomething( (true as u32));
                                    break 'switch;
                                }
                                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                                    (*this).JustBuiltVessel =
                                        (*(*(pending as *mut VesselClass)).Class).Type;
                                    (*this).set_IsBuiltSomething( (true as u32));
                                    break 'switch;
                                }
                                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                    (*this).JustBuiltInfantry =
                                        (*(*(pending as *mut InfantryClass)).Class).Type;
                                    (*this).set_IsBuiltSomething( (true as u32));
                                    break 'switch;
                                }
                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                    (*this).JustBuiltStructure =
                                        (*(*(pending as *mut BuildingClass)).Class).Type;
                                    (*this).set_IsBuiltSomething( (true as u32));
                                    break 'switch;
                                }
                                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                                    (*this).JustBuiltAircraft =
                                        (*(*(pending as *mut AircraftClass)).Class).Type;
                                    (*this).set_IsBuiltSomething( (true as u32));
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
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
                        (unsafe {
                            TechnoClass::Transmit_Message_15(
                                &raw mut (*builder),
                                RadioMessageType_RADIO_HELLO,
                                tech,
                            )
                        });
                        if (unsafe {
                            ObjectClass::Unlimbo_5(&raw mut (*(tech as *mut ObjectClass)),
                                (unsafe { Cell_Coord_127(cell) }),
                            )
                        }) {
                            (unsafe { FactoryClass::Completed(&raw mut (*factory)) });
                            (unsafe { HouseClass::Abandon_Production(this, type_) });
                            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))
                                == (this))
                            {
                                (unsafe {
                                    Sound_Effect_158((VocType_VOC_PLACE_BUILDING_DOWN as i32))
                                });
                                (unsafe {
                                    MapClass::Set_Cursor_Shape_15(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_58,
                                        )),
                                        0,
                                    )
                                });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .PendingObjectPtr = std::ptr::null_mut();
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .PendingObject = std::ptr::null();
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .PendingHouse = HousesType_HOUSE_NONE;
                            }
                            return (true);
                        } else {
                            if ((this)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                            {
                                (unsafe { Speak_143(VoxType_VOX_DEPLOY) });
                            }
                        }
                        (unsafe {
                            TechnoClass::Transmit_Message_16(
                                &raw mut (*builder),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
            && (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObject)
                .is_null())))
            && (!(builder).is_null()))
            && (!(object).is_null())
        {
            (unsafe { Unselect_All_166() });
            (unsafe {
                MapClass::Repair_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    0,
                )
            });
            (unsafe {
                MapClass::Sell_Mode_Control(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    0,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObject = ((*object).Class as *const TechnoTypeClass);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingObjectPtr = (object as *mut TechnoClass);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).PendingHouse =
                (*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                    .House;
            (unsafe {
                MapClass::Set_Cursor_Shape_16(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    (unsafe { TechnoClass::Occupy_List(&raw const (*(object as *const TechnoClass)), true) }),
                )
            });
            (unsafe {
                MapClass::Set_Cursor_Pos(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    ((unsafe { Coord_Cell_128((*builder).Coord) }) as u32),
                )
            });
            (unsafe { BuildingClass::Mark(&raw mut (*builder), MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Clobber_All(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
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
                                    &mut *&raw mut Aircraft_71,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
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
                DynamicVectorClass_VesselClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                        i,
                    )
                })))
                .House)
                    == (this))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_72,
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
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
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
                                    &mut *&raw mut Infantry_70,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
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
                                    &mut *&raw mut Buildings_68,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_119)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_119)),
                        i,
                    )
                })))
                .House as i32)
                    == ((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                    }))
                    .House as i32))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TeamTypes_119,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_67)),
                )
            }))
        {
            'for_body: {
                if (((*(*(*(unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_67)),
                        i,
                    )
                })))
                .Class)
                    .House as i32)
                    == ((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                    }))
                    .House as i32))
                {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_67,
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
                TFixedIHeapClass_TriggerTypeClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_113)),
                )
            }))
        {
            'for_body: {
                if (((*(unsafe {
                    TFixedIHeapClass_TriggerTypeClass_::Ptr_12(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_113)),
                        i,
                    )
                }))
                .House as i32)
                    == ((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                    }))
                    .House as i32))
                {
                    {
                        let mut __p = (unsafe {
                            TFixedIHeapClass_TriggerTypeClass_::Ptr_12(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TriggerTypes_113,
                                )),
                                i,
                            )
                        });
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
pub unsafe fn Detach(this: *mut Self, mut target: u16, mut _a1: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).ToCapture as i32) == (target as i32)) {
            (*this).ToCapture = (0_u16);
        }
        if (unsafe { Is_Target_Trigger_167(target) }) {
            (unsafe {
                let mut _object: *mut TriggerClass = (unsafe { As_Trigger_168(target) });
                DynamicVectorClass_TriggerClass_ptr_::Delete_14(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_94))
                        [((*this).ID) as usize],
                    &mut _object,
                )
            });
        }
    }
pub unsafe fn Does_Enemy_Building_Exist(this: *const Self, mut btype: StructType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut bflag: i32 = (((1_i64) << (btype as i32)) as i32);
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut house: *mut HouseClass = (unsafe { HouseClass::As_Pointer(index) });
                    if ((!(house).is_null())
                        && (!(unsafe { HouseClass::Is_Ally_53(this, (house).cast_const()) })))
                        && ((((*house).ActiveBScan) & (bflag as u32)) != (0_u32))
                    {
                        return (true);
                    }
                }
                (unsafe {
                    let mut _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
        return (false);
    }
pub unsafe fn Suggest_New_Object(
        this: *const Self,
        mut objecttype: RTTIType,
        mut kennel: bool,
    ) -> *const TechnoTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut techno: *const TechnoTypeClass = std::ptr::null();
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
                __v if __v == (RTTIType_RTTI_VESSEL as i32)
                    || __v == (RTTIType_RTTI_VESSELTYPE as i32) =>
                {
                    if (((*this).BuildVessel as i32) != (VesselType_VESSEL_NONE as i32)) {
                        return ((unsafe { VesselTypeClass::As_Reference((*this).BuildVessel) }) as *const TechnoTypeClass);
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
                        if (kennel)
                            && (((*this).BuildInfantry as i32)
                                != (InfantryType_INFANTRY_DOG as i32))
                        {
                            return std::ptr::null();
                        }
                        if (!(kennel))
                            && (((*this).BuildInfantry as i32)
                                == (InfantryType_INFANTRY_DOG as i32))
                        {
                            return std::ptr::null();
                        }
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
        return (techno);
    }
pub unsafe fn Flag_Remove(this: *mut Self, mut target: u16, mut set_home: bool) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut rc: bool = false;
        if (unsafe { Target_Legal_142(target) }) {
            let mut object: *mut UnitClass = (unsafe { As_Unit_144(target) });
            if !(object).is_null() {
                rc = (unsafe { UnitClass::Flag_Remove(&raw mut (*object)) });
                if (rc) && (((*this).FlagLocation as i32) == (target as i32)) {
                    (*this).FlagLocation = (0_u16);
                }
            } else {
                let mut cell: i16 = (unsafe { As_Cell_145(target) });
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        cell,
                    )
                }) {
                    rc = (unsafe {
                        CellClass::Flag_Remove(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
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
                if (((*this).FlagHome as i32) != (0)) {
                    (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            (*this).FlagHome,
                        )
                    }))
                    .Overlay = OverlayType_OVERLAY_NONE;
                    (unsafe {
                        MapClass::Flag_Cell(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            (*this).FlagHome,
                        )
                    });
                    (*this).FlagHome = 0_i16;
                }
            }
        }
        return (rc);
    }
pub unsafe fn Flag_Attach_31(this: *mut Self, mut cell: i16, mut set_home: bool) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut rc: bool = false;
        let mut clockwise: bool = false;
        clockwise = (unsafe { Percent_Chance_38(50) });
        if (unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            newcell,
                        )
                    })),
                    (*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                        .House,
                )
            });
            if !(rc) {
                newcell = ((unsafe {
                    MapClass::Nearby_Location_41(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        cell,
                        SpeedType_SPEED_TRACK,
                        -1_i32,
                        MZoneType_MZONE_NORMAL,
                        true,
                    )
                }) as i16);
                if ((newcell as i32) != (0)) {
                    rc = (unsafe {
                        CellClass::Flag_Place(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    newcell,
                                )
                            })),
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House,
                        )
                    });
                }
            }
            if rc {
                (*this).FlagLocation = (unsafe { As_Target_159(newcell) });
                if (set_home) || (((*this).FlagHome as i32) == (0)) {
                    (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            newcell,
                        )
                    }))
                    .Overlay = OverlayType_OVERLAY_FLAG_SPOT;
                    (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            newcell,
                        )
                    }))
                    .OverlayData = 0_u8;
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    newcell,
                                )
                            })),
                        )
                    });
                    (*this).FlagHome = newcell;
                }
            } else if (((*this).FlagHome as i32) != (0)) {
                rc = (unsafe {
                    let _house: HousesType = (*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                    }))
                    .House;
                    CellClass::Flag_Place(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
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
pub unsafe fn Flag_Attach_32(
        this: *mut Self,
        mut object: *mut UnitClass,
        mut set_home: bool,
    ) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (!(object).is_null()) && (!((*object).get_IsInLimbo() != 0)) {
            (unsafe {
                let _target: u16 = (*this).FlagLocation;
                HouseClass::Flag_Remove(this, _target, set_home)
            });
            (unsafe {
                UnitClass::Flag_Attach(
                    &raw mut (*object),
                    (*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                        .House,
                )
            });
            (*this).FlagLocation = (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) });
            return (true);
        }
        return (false);
    }
pub unsafe fn MPlayer_Defeated(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut txt: [c_char; 80] = [(0 as c_char); 80];
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut id: u8 = 0_u8;
        let mut hptr: *mut HouseClass = std::ptr::null_mut();
        let mut hptr2: *mut HouseClass = std::ptr::null_mut();
        let mut num_alive: i32 = 0_i32;
        let mut num_humans: i32 = 0_i32;
        let mut all_allies: i32 = 0_i32;
        (*this).set_IsDefeated( (true as u32));
        if ((((*this).IQ) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).MaxIQ))
            && (!((*this).get_IsHuman() != 0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IsComputerParanoid)
        {
            (unsafe { HouseClass::Computer_Paranoid() });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_98)).get_IsCaptureTheFlag() != 0) {
            if ((*this).FlagLocation != 0) {
                (unsafe {
                    let _target: u16 = (*this).FlagLocation;
                    HouseClass::Flag_Remove(this, _target, true)
                });
            } else {
                if (((*this).FlagHome as i32) != (0)) {
                    (unsafe {
                        let _target: u16 = ((*this).FlagHome as u16);
                        HouseClass::Flag_Remove(this, _target, true)
                    });
                }
            }
        }
        i = (SpecialWeaponType_SPC_FIRST as i32);
        'loop_: while ((i) < (SpecialWeaponType_SPC_COUNT as i32)) {
            'for_body: {
                (unsafe { SuperClass::Remove(&raw mut (*this).SuperWeapon[(i) as usize], true) });
            }
            i.postfix_inc();
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)) == (this)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).ObiWan = 1;
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_101)),
                )
            });
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    true,
                )
            });
            (unsafe {
                cnc_sprintf(
                    txt.as_mut_ptr(),
                    (unsafe { Text_String_138(298) }),
                    Box::new([CrtArg::Str(((*this).IniName.as_mut_ptr()).cast_const())]),
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    let _color: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                        .ColorIdx as i32);
                    MessagesClass::Add_Message_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                            .Messages,
                        std::ptr::null(),
                        0,
                        (txt.as_mut_ptr()).cast_const(),
                        _color,
                        (((TextPrintType_TPF_6PT_GRAD as i32)
                            | (TextPrintType_TPF_USE_GRAD_PAL as i32))
                            | (TextPrintType_TPF_FULLSHADOW as i32)),
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).MessageDelay)
                            * ((15) * (60))),
                    )
                });
            }
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    false,
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                let mut timeout: i32 =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).MessageDelay)
                        * ((15) * (60)));
                (unsafe {
                    On_Defeated_Message_169(
                        (txt.as_mut_ptr()).cast_const(),
                        (((timeout as f32) * (60_f32)) / (((15) * (60)) as f32)),
                    )
                });
                (unsafe { Sound_Effect_158((VocType_VOC_INCOMING_MESSAGE as i32)) });
            }
        } else {
            if ((*this).get_IsHuman() != 0) {
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        (unsafe { Text_String_138(298) }),
                        Box::new([CrtArg::Str(((*this).IniName.as_mut_ptr()).cast_const())]),
                    )
                });
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        false,
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RedrawOptionsMenu_139)) = true;
                let mut timeout: i32 =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).MessageDelay)
                        * ((15) * (60)));
                (unsafe {
                    On_Defeated_Message_169(
                        (txt.as_mut_ptr()).cast_const(),
                        (((timeout as f32) * (60_f32)) / (((15) * (60)) as f32)),
                    )
                });
                (unsafe { Sound_Effect_158((VocType_VOC_INCOMING_MESSAGE as i32)) });
            }
        }
        num_alive = 0;
        num_humans = 0;
        i = 0;
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).MaxPlayers))
        {
            'for_body: {
                hptr = (unsafe {
                    HouseClass::As_Pointer((((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType))
                });
                if (!(hptr).is_null()) && (!((*hptr).get_IsDefeated() != 0)) {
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
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).MaxPlayers))
        {
            'for_body: {
                hptr = (unsafe {
                    HouseClass::As_Pointer((((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType))
                });
                if (!(!(hptr).is_null())) || ((*hptr).get_IsDefeated() != 0) {
                    break 'for_body;
                }
                j = 0;
                'loop__2: while ((j)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).MaxPlayers))
                {
                    'for_body_2: {
                        hptr2 = (unsafe {
                            HouseClass::As_Pointer(
                                (((HousesType_HOUSE_MULTI1 as i32) + (j)) as HousesType),
                            )
                        });
                        if !(!(hptr2).is_null()) {
                            break 'for_body_2;
                        }
                        if (!((*hptr2).get_IsDefeated() != 0))
                            && (!(unsafe {
                                HouseClass::Is_Ally_53(
                                    &raw const (*(hptr).cast_const()),
                                    (hptr2).cast_const(),
                                )
                            }))
                        {
                            all_allies = 0;
                            break 'loop__2;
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
            if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))).get_IsDefeated() != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_78)) = true;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_77)) = true;
            }
            (unsafe { HouseClass::Tally_Score(this) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_IPX as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                    == (GameEnum_GAME_INTERNET as i32))
            {
                i = 0;
                'loop_: while ((unsafe {
                    IPXManagerClass::Num_Connections(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_99)),
                    )
                }) != 0)
                    && ((i.postfix_inc()) < (1000))
                {
                    id = ((unsafe {
                        IPXManagerClass::Connection_ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_99)),
                            0,
                        )
                    }) as u8);
                    (unsafe {
                        IPXManagerClass::Delete_Connection(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_99)),
                            (id as i32),
                        )
                    });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).NumPlayers = 0;
            }
        }
    }
pub unsafe fn Tally_Score(this: *mut Self) {
        let mut house: HousesType = (0 as c_char);
        let mut house2: HousesType = (0 as c_char);
        let mut hptr: *mut HouseClass = std::ptr::null_mut();
        let mut score_index: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut k: i32 = 0_i32;
        let mut max_index: i32 = 0_i32;
        let mut max_count: i32 = 0_i32;
        let mut count: i32 = 0_i32;
        house = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                hptr = (unsafe { HouseClass::As_Pointer(house) });
                if (!(!(hptr).is_null())) || (!((*hptr).get_IsHuman() != 0)) {
                    break 'for_body;
                }
                score_index = -1_i32;
                i = 0;
                'loop__3: while ((i)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).NumScores))
                {
                    'for_body_3: {
                        if !((unsafe {
                            stricmp_170(
                                ((*hptr).IniName.as_mut_ptr()).cast_const(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                    .Score[(i) as usize]
                                    .Name
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        }) != 0)
                        {
                            score_index = i;
                            break 'loop__3;
                        }
                    }
                    i.postfix_inc();
                }
                if ((score_index) == (-1_i32)) {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).NumScores)
                        < (8))
                    {
                        score_index =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).NumScores;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                            .NumScores
                            .postfix_inc();
                    } else {
                        max_index = 0;
                        max_count = 0;
                        j = 0;
                        'loop__4: while ((j)
                            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                .NumScores))
                        {
                            'for_body_4: {
                                count = 0;
                                k = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_64,
                                ))
                                .NumScores)
                                    - (1));
                                'loop__5: while ((k) >= (0)) {
                                    'for_body_5: {
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_64,
                                        ))
                                        .Score[(j) as usize]
                                            .Kills[(k) as usize])
                                            == (-1_i32))
                                        {
                                            count.postfix_inc();
                                        } else {
                                            break 'loop__5;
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
                        score_index = max_index;
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                        [(score_index) as usize]
                        .Wins = 0;
                    (unsafe {
                        cnc_strcpy(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                                [(score_index) as usize]
                                .Name
                                .as_mut_ptr(),
                            ((*hptr).IniName.as_mut_ptr()).cast_const(),
                        )
                    });
                    j = 0;
                    'loop__6: while ((j) < (4)) {
                        'for_body_6: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                                [(score_index) as usize]
                                .Kills[(j) as usize] = -1_i32;
                        }
                        j.postfix_inc();
                    }
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                    [(score_index) as usize]
                    .Kills[((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut Session_64,
                ))
                .CurGame) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                    [(score_index) as usize]
                    .Color = ((*hptr).RemapColor as i32);
                if !((*hptr).get_IsDefeated() != 0) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                        [(score_index) as usize]
                        .Wins
                        .postfix_inc();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Winner =
                        score_index;
                }
                house2 = HousesType_HOUSE_FIRST;
                'loop__7: while ((house2 as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body_7: {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                            [(score_index) as usize]
                            .Kills[((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Session_64,
                        ))
                        .CurGame) as usize] =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                                [(score_index) as usize]
                                .Kills
                                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                    .CurGame) as usize] as u32)
                                .wrapping_add((*hptr).UnitsKilled[(house2) as usize]))
                                as i32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                            [(score_index) as usize]
                            .Kills[((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Session_64,
                        ))
                        .CurGame) as usize] =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Score
                                [(score_index) as usize]
                                .Kills
                                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64))
                                    .CurGame) as usize] as u32)
                                .wrapping_add((*hptr).BuildingsKilled[(house2) as usize]))
                                as i32;
                    }
                    (unsafe {
                        let mut _value: *mut HousesType = &mut house2;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
            (unsafe {
                let mut _value: *mut HousesType = &mut house;
                operator_post_inc_2(_value, 0)
            });
        }
    }
pub unsafe fn Blowup_All(this: *mut Self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    uptr = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                            i,
                        )
                    }));
                    count = 0;
                    'loop__8: while ((*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                            i,
                        )
                    })) == (uptr))
                        && ((*uptr).Strength != 0)
                    {
                        damage = 32767;
                        (unsafe {
                            TechnoClass::Take_Damage(&raw mut (*(uptr as *mut TechnoClass)),
                                damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                true,
                            )
                        });
                        count.postfix_inc();
                        if ((count) > (5)) && ((*uptr).get_IsActive() != 0) {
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    let mut aptr: *mut AircraftClass = (*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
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
                            true,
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
                DynamicVectorClass_VesselClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    let mut vptr: *mut VesselClass = (*(unsafe {
                        DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                            i,
                        )
                    }));
                    damage = 32767;
                    (unsafe {
                        TechnoClass::Take_Damage(&raw mut (*(vptr as *mut TechnoClass)),
                            damage,
                            0,
                            WarheadType_WARHEAD_HE,
                            std::ptr::null_mut(),
                            true,
                        )
                    });
                    if !((*vptr).get_IsActive() != 0) {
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    bptr = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                            i,
                        )
                    }));
                    count = 0;
                    'loop__9: while ((*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                            i,
                        )
                    })) == (bptr))
                        && ((*bptr).Strength != 0)
                    {
                        damage = 32767;
                        (unsafe {
                            TechnoClass::Take_Damage(&raw mut (*(bptr as *mut TechnoClass)),
                                damage,
                                0,
                                WarheadType_WARHEAD_HE,
                                std::ptr::null_mut(),
                                true,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                )
            }))
        {
            'for_body: {
                if (((*(*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                        i,
                    )
                })))
                .House)
                    == (this))
                    && (!((*(*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                            i,
                        )
                    }))).get_IsInLimbo()
                        != 0))
                {
                    iptr = (*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                            i,
                        )
                    }));
                    count = 0;
                    'loop__10: while ((*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                            i,
                        )
                    })) == (iptr))
                        && ((*iptr).Strength != 0)
                    {
                        damage = 32767;
                        warhead = (unsafe {
                            Random_Pick_131(WarheadType_WARHEAD_SA, WarheadType_WARHEAD_FIRE)
                        });
                        (unsafe {
                            TechnoClass::Take_Damage(&raw mut (*(iptr as *mut TechnoClass)),
                                damage,
                                0,
                                warhead,
                                std::ptr::null_mut(),
                                true,
                            )
                        });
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((!((*this).get_IsToWin() != 0)) && (!((*this).get_IsToDie() != 0))) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToDie( (true as u32));
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).BorrowedTime,
                    ((unsafe {
                        operator_mul_17(
                            ((15) * (60)),
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).SavourDelay,
                        )
                    }) as u32),
                )
            });
        }
        return (((*this).get_IsToDie()) != 0);
    }
pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((!((*this).get_IsToWin() != 0)) && (!((*this).get_IsToDie() != 0))) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToWin( (true as u32));
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).BorrowedTime,
                    ((unsafe {
                        operator_mul_17(
                            ((15) * (60)),
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).SavourDelay,
                        )
                    }) as u32),
                )
            });
        }
        return (((*this).get_IsToWin()) != 0);
    }
pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        (*this).set_IsToWin( (false as u32));
        if (!((*this).get_IsToDie() != 0)) && (!((*this).get_IsToLose() != 0)) {
            (*this).set_IsToLose( (true as u32));
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*this).BorrowedTime,
                    ((unsafe {
                        operator_mul_17(
                            ((15) * (60)),
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).SavourDelay,
                        )
                    }) as u32),
                )
            });
        }
        return (((*this).get_IsToLose()) != 0);
    }
pub unsafe fn Init_Data(
        this: *mut Self,
        mut color: PlayerColorType,
        mut house: HousesType,
        mut credits: i32,
    ) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        (*this).Credits = {
            (*this).Control.InitialCredits = credits;
            (*this).Control.InitialCredits
        };
        (*this).VisibleCredits.Current = (*this).Credits;
        (*this).RemapColor = color;
        (*this).ActLike = house;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut NowSavingGame_171)) as i32)
            == (true as i32))
        {
            (*this).VisibleCredits.Current = (*this).VisibleCredits.Credits;
        }
    }
pub unsafe fn Power_Fraction(this: *const Self, __return: *mut fixed) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).Power) >= ((*this).Drain)) || (((*this).Drain) == (0)) {
            __return.write({
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, (1));
                __v
            });
            return;
        }
        if ((*this).Power != 0) {
            __return.write(
                ({
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_5(&raw mut __v, (*this).Power, (*this).Drain);
                    __v
                }),
            );
            return;
        }
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, (0));
            __v
        });
        return;
    }
pub unsafe fn Sell_Wall(this: *mut Self, mut cell: i16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((cell as u32) > (0_u32)) {
            let mut overlay: OverlayType = (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    cell,
                )
            }))
            .Overlay;
            if ((overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
                && (((*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                        cell,
                    )
                }))
                .Owner as i32)
                    == ((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                    }))
                    .House as i32))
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
                            __v if __v == (OverlayType_OVERLAY_FENCE as i32) => {
                                btype = (unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_FENCE)
                                });
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    if (!((btype).is_null())) && (!((*btype).get_IsUnsellable() != 0)) {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60))
                            == (this))
                        {
                            (unsafe { Sound_Effect_158((VocType_VOC_CASHTURN as i32)) });
                        }
                        (unsafe {
                            HouseClass::Refund_Money(
                                this,
                                (((unsafe { BuildingTypeClass::Raw_Cost(&raw const (*btype)) })
                                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                        .RefundPercent)) as u32),
                            )
                        });
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        }))
                        .Overlay = OverlayType_OVERLAY_NONE;
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        }))
                        .OverlayData = 0_u8;
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        }))
                        .Owner = HousesType_HOUSE_NONE;
                        (unsafe {
                            CellClass::Wall_Update(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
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
                                            &mut *&raw mut Map_58,
                                        )),
                                        cell,
                                    )
                                })),
                            )
                        });
                        (unsafe {
                            MapClass::Radar_Pixel(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                                cell,
                            )
                        });
                        (unsafe {
                            Detach_This_From_All_172((unsafe { As_Target_159(cell) }), true)
                        });
                        if ((*optr).get_IsCrushable() != 0) {
                            (unsafe {
                                MapClass::Zone_Reset(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    ((1) << (MZoneType_MZONE_NORMAL as i32)),
                                )
                            });
                        } else {
                            (unsafe {
                                MapClass::Zone_Reset(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    (((1) << (MZoneType_MZONE_CRUSHER as i32))
                                        | ((1) << (MZoneType_MZONE_NORMAL as i32))),
                                )
                            });
                        }
                    }
                }
            }
        }
    }
pub unsafe fn Suggest_New_Building(this: *const Self) -> *const BuildingTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).BQuantity[(type_) as usize]) > (0)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
                                )),
                                index,
                            )
                        }));
                        if (((!(b).is_null()) && (!((*b).get_IsInLimbo() != 0)))
                            && ((((*b).House).cast_const()) == (this)))
                            && (unsafe { BuildingClass::operator_eq(&raw const (*b), type_) })
                        {
                            if ((zone as i32) == (ZoneType_ZONE_NONE as i32))
                                || (((unsafe { HouseClass::Which_Zone_21(this, (b as *const ObjectClass)) }) as i32)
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut zonerating: [i32; 5] = [0_i32; 5];
        let mut zoneinfo: anon_173 = anon_173 {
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
                let mut _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        zoneinfo.AntiAir /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        zoneinfo.AntiArmor /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        zoneinfo.AntiInfantry /= ((ZoneType_ZONE_COUNT as i32) - (ZoneType_ZONE_NORTH as i32));
        {
            let mut __tmp_42 =
                { ((&mut zonerating[(0) as usize] as *mut i32) as *mut c_void) };
            let mut byte_0 = __tmp_42 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 5]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_42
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
                let mut _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        let mut zone: ZoneType =
            (unsafe { Random_Pick_132(ZoneType_ZONE_FIRST, ZoneType_ZONE_WEST) });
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
                let mut _value: *mut ZoneType = &mut z;
                operator_post_inc_7(_value, 0)
            });
        }
        let mut zcell: i16 = (unsafe { HouseClass::Find_Cell_In_Zone(this, (building as *const TechnoClass), zone) });
        if (zcell != 0) {
            return (unsafe { Cell_Coord_127(zcell) });
        };
        let mut start: i32 = (unsafe {
            Random_Pick_134(
                0,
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
                        (*_zones_174_get_mut())[((((zz)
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
                    let mut _value: *mut ZoneType = &mut zone;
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *const BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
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
                            'loop__11: while ((i) < (weight)) {
                                'for_body_8: {
                                    x += (unsafe {
                                        Coord_X_121(
                                            (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                        )
                                    });
                                    y += (unsafe {
                                        Coord_Y_122(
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
                (*this).Center = (unsafe { XY_Coord_126(x, y) });
            }
            if ((count) > (1)) {
                let mut radius: i32 = 0;
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *const BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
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
                                Distance_175(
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
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *const BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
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
                                (unsafe { HouseClass::Which_Zone_21((this).cast_const(), (b as *const ObjectClass)) });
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        let mut stop: bool = false;
        let mut time: i32 = ((15) * (10));
        if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
            let mut h: *mut HouseClass = (unsafe { HouseClass::As_Pointer((*this).Enemy) });
            if (((((h).is_null()) || (!((*h).get_IsActive() != 0))) || ((*h).get_IsDefeated() != 0))
                || (unsafe { HouseClass::Is_Ally_53((this).cast_const(), (h).cast_const()) }))
                || (((*h).BScan) == (0_u32))
            {
                (*this).Enemy = HousesType_HOUSE_NONE;
            }
        }
        if (((*this).ActiveBScan != 0) && ((*this).Center != 0))
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).Attack, 0)
            })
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
                                HouseClass::Is_Ally_53((this).cast_const(), (h).cast_const())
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
                            maxvessel = ((maxvessel as u32).wrapping_add((*h).CurVessels)) as i32;
                            maxaircraft =
                                ((maxaircraft as u32).wrapping_add((*h).CurAircraft)) as i32;
                            enemycount.postfix_inc();
                            let mut value: i32 = ((((1) << (6)) * (2))
                                - (unsafe {
                                    let _from: u32 = (*this).Center;
                                    let _to: u32 = (*h).Center;
                                    Distance_175(_from, _to)
                                }));
                            value *= 2;
                            value = ((value as u32).wrapping_add(
                                ((*h).BuildingsKilled[((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House)
                                    as usize])
                                    .wrapping_mul(5_u32),
                            )) as i32;
                            value = ((value as u32).wrapping_add(
                                (*h).UnitsKilled[((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House) as usize],
                            )) as i32;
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
                        let mut _value: *mut HousesType = &mut house;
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
            if (((*this).Control.MaxBuilding) < ((maxbuilding as u32).wrapping_add(10_u32))) {
                (*this).Control.MaxBuilding = (((maxbuilding) + (10)) as u32);
            }
            if (((*this).Control.MaxUnit) < ((maxunit as u32).wrapping_add(10_u32))) {
                (*this).Control.MaxUnit = (((maxunit) + (10)) as u32);
            }
            if (((*this).Control.MaxInfantry) < ((maxinfantry as u32).wrapping_add(10_u32))) {
                (*this).Control.MaxInfantry = (((maxinfantry) + (10)) as u32);
            }
            if (((*this).Control.MaxVessel) < ((maxvessel as u32).wrapping_add(10_u32))) {
                (*this).Control.MaxVessel = (((maxvessel) + (10)) as u32);
            }
            if (((*this).Control.MaxAircraft) < ((maxaircraft as u32).wrapping_add(10_u32))) {
                (*this).Control.MaxAircraft = (((maxaircraft) + (10)) as u32);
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
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)))
            {
                (*this).State = StateType_STATE_BUILDUP;
            }
            if (((*this).State as i32) != (StateType_STATE_ATTACKED as i32))
                && ((((*this).LATime) + ((15) * (60)))
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)))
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
                let mut _value: *mut StrategyType = &mut strat;
                operator_post_inc_12(_value, 0)
            });
        }
        {
            let mut u: UrgencyType = UrgencyType_URGENCY_CRITICAL;
            'loop_: while ((u as i32) >= (UrgencyType_URGENCY_LOW as i32)) {
                'for_body: {
                    let mut acted: bool = false;
                    strat = StrategyType_STRATEGY_FIRST;
                    'loop__12: while ((strat as i32) < (StrategyType_STRATEGY_COUNT as i32)) {
                        'for_body_9: {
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
                            let mut _value: *mut StrategyType = &mut strat;
                            operator_post_inc_12(_value, 0)
                        });
                    }
                }
                (unsafe {
                    let mut _value: *mut UrgencyType = &mut u;
                    operator_post_dec_11(_value, 0)
                });
            }
        }
        return (((15) * (5)) + (unsafe { Random_Pick_134(1, ((15) / (2))) }));
    }
pub unsafe fn Check_Build_Power(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut frac: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            (unsafe { HouseClass::Power_Fraction(this, &raw mut __v) });
            __v
        };
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if (unsafe { fixed::operator_lt_32(&raw const frac, 1) })
            && (unsafe { HouseClass::Can_Make_Money(this) })
        {
            urgency = UrgencyType_URGENCY_LOW;
            if (unsafe {
                ((frac)) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut _3_4_34)))
            }) {
                urgency = UrgencyType_URGENCY_MEDIUM;
            }
            if (((*this).State as i32) == (StateType_STATE_THREATENED as i32))
                || (((*this).State as i32) == (StateType_STATE_ATTACKED as i32))
            {
                if ((((*this).BScan as i64) | ((1_i64) << (StructType_STRUCT_CHRONOSPHERE as i32)))
                    != 0)
                {
                    urgency = UrgencyType_URGENCY_HIGH;
                }
            }
        }
        return (urgency);
    }
pub unsafe fn Check_Build_Defense(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Build_Offense(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Attack(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42)) > ((15) * (60)))
            && (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq_8(&raw const (*this).Attack, 0)
            })
        {
            if (((*this).State as i32) == (StateType_STATE_ATTACKED as i32)) {
                return (UrgencyType_URGENCY_LOW);
            }
            return (UrgencyType_URGENCY_CRITICAL);
        }
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Build_Income(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Fire_Sale(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((((*this).State as i32) != (StateType_STATE_ATTACKED as i32))
            && ((*this).CurBuildings != 0))
            && (!((((*this).ActiveBScan as i64)
                & (((((((1_i64) << (StructType_STRUCT_TENT as i32))
                    | ((1_i64) << (StructType_STRUCT_BARRACKS as i32)))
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Raise_Money(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if ((unsafe { HouseClass::Available_Money(this) }) < (100)) {
            urgency = UrgencyType_URGENCY_LOW;
        }
        if ((unsafe { HouseClass::Available_Money(this) }) < (2000))
            && (!(unsafe { HouseClass::Can_Make_Money(this) }))
        {
            (unsafe {
                let mut _value: *mut UrgencyType = &mut urgency;
                operator_post_inc_8(_value, 0)
            });
        }
        return (urgency);
    }
pub unsafe fn Check_Lower_Power(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).Power) > (((*this).Drain) + (300))) {
            return (UrgencyType_URGENCY_LOW);
        }
        return (UrgencyType_URGENCY_NONE);
    }
pub unsafe fn Check_Raise_Power(this: *const Self) -> UrgencyType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut urgency: UrgencyType = UrgencyType_URGENCY_NONE;
        if ({
            let mut __tmp_43: fixed = std::mem::zeroed();
            (unsafe {
                ((*{
                        (unsafe { HouseClass::Power_Fraction(this, &raw mut __tmp_43) });
                        &mut __tmp_43
                    })) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                        .PowerEmergencyFraction)
            })
        }) && (((*this).Power) < (((*this).Drain) - (400)))
        {
            urgency = UrgencyType_URGENCY_MEDIUM;
            if (((*this).State as i32) == (StateType_STATE_ATTACKED as i32)) {
                (unsafe {
                    let mut _value: *mut UrgencyType = &mut urgency;
                    operator_post_inc_8(_value, 0)
                });
            }
        }
        return (urgency);
    }
pub unsafe fn AI_Attack(this: *mut Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut shuffle: bool = !((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_42))
            > ((15) * (60)))
            && (!((*this).CurBuildings != 0)))
            || (unsafe { Percent_Chance_38(33) }));
        let mut forced: bool = (((*this).CurBuildings) == (0_u32));
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                )
            }))
        {
            'for_body: {
                let mut a: *mut AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                        index,
                    )
                }));
                if (((!((a).is_null())) && (!((*a).get_IsInLimbo() != 0))) && (((*a).House) == (this)))
                    && (((*a).Strength as i32) > (0))
                {
                    if ((!(shuffle))
                        && (unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(a as *const TechnoClass))) }))
                        && ((forced) || (unsafe { Percent_Chance_38(75) }))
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                )
            }))
        {
            'for_body: {
                let mut u: *mut UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        index,
                    )
                }));
                if (((!((u).is_null())) && (!((*u).get_IsInLimbo() != 0))) && (((*u).House) == (this)))
                    && (((*u).Strength as i32) > (0))
                {
                    if ((!(shuffle))
                        && (unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(u as *const TechnoClass))) }))
                        && ((forced) || (unsafe { Percent_Chance_38(75) }))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(u as *mut MissionClass)), MissionType_MISSION_HUNT)
                        });
                    } else {
                        if ((unsafe { Percent_Chance_38(20) })
                            && (((*u).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                            && (((unsafe { HouseClass::Which_Zone_21((this).cast_const(), (u as *const ObjectClass)) })
                                as i32)
                                != (ZoneType_ZONE_NONE as i32))
                        {
                            (*u).ArchiveTarget = (unsafe {
                                As_Target_159(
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                )
            }))
        {
            'for_body: {
                let mut i: *mut InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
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
                                    InfantryType_INFANTRY_RENOVATOR,
                                )
                            })))
                        && ((forced) || (unsafe { Percent_Chance_38(75) }))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(i as *mut MissionClass)), MissionType_MISSION_HUNT)
                        });
                    } else {
                        if ((unsafe { Percent_Chance_38(20) })
                            && (((*i).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                            && (((unsafe { HouseClass::Which_Zone_21((this).cast_const(), (i as *const ObjectClass)) })
                                as i32)
                                != (ZoneType_ZONE_NONE as i32))
                        {
                            (*i).ArchiveTarget = (unsafe {
                                As_Target_159(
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
            CDTimerClass_FrameTimerClass_::operator_assign_4(
                &raw mut (*this).Attack,
                ((unsafe {
                    fixed::operator_mul_16(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .AttackInterval,
                        (unsafe { Random_Pick_134((((15) * (60)) / (2)), (((15) * (60)) * (2))) }),
                    )
                }) as u32),
            )
        });
        return (true);
    }
pub unsafe fn AI_Build_Power(this: *const Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (false);
    }
pub unsafe fn AI_Build_Defense(this: *const Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (false);
    }
pub unsafe fn AI_Build_Offense(this: *const Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (false);
    }
pub unsafe fn AI_Build_Income(this: *const Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (false);
    }
pub unsafe fn AI_Fire_Sale(this: *mut Self, mut urgency: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (false);
    }
pub unsafe fn AI_Lower_Power(this: *const Self, mut _a0: UrgencyType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[anon_176; 10]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_176>() as usize))))
            {
                'for_body: {
                    if ((urgency as i32)
                        >= ((*_types_177_get_mut())
                            [(i) as usize]
                            .Urgency as i32))
                    {
                        let mut b: *mut BuildingClass = (unsafe {
                            HouseClass::Find_Building(
                                this,
                                (*_types_177_get_mut())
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[anon_178; 13]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_178>() as usize))))
            {
                'for_body: {
                    if ((urgency as i32)
                        >= ((*_types_179_get_mut())
                            [(i) as usize]
                            .Urgency as i32))
                    {
                        b = (unsafe {
                            HouseClass::Find_Building(
                                this,
                                (*_types_179_get_mut())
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
unsafe fn AI_Building(this: *mut Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).BuildStructure as i32) != (StructType_STRUCT_NONE as i32)) {
            return (15);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_108)).House as i32)
                == ((*(unsafe { CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class) }))
                    .House as i32))
        {
            let mut node: *mut BaseNodeClass = (unsafe {
                BaseClass::Next_Buildable(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_108)),
                )
            });
            if !(node).is_null() {
                (*this).BuildStructure = (*node).Type;
            }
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
                        let mut _value: *mut HousesType = &mut h;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
            quant = (quant).wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).BaseSizeAdd as u32),
            );
            (unsafe {
                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Free_All(
                    &raw mut (*BuildChoice_135_get_mut()),
                )
            });
            let mut choiceptr: *mut HouseClass_BuildChoiceClass = std::ptr::null_mut();
            let mut stype: StructType = StructType_STRUCT_NONE;
            let mut money: i32 = (unsafe { HouseClass::Available_Money((this).cast_const()) });
            let mut level: i32 = (*this).Control.TechLevel;
            let mut hasincome: bool =
                (((((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize]) > (0))
                    && (!((*this).get_IsTiberiumShort() != 0)))
                    && (((*this).UQuantity[(UnitType_UNIT_HARVESTER) as usize]) > (0)));
            let mut b: *const BuildingTypeClass = std::ptr::null();
            let mut enemy: *const HouseClass = std::ptr::null();
            if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
                enemy = (unsafe { HouseClass::As_Pointer((*this).Enemy) }).cast_const();
            }
            level = (*this).Control.TechLevel;
            b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_ADVANCED_POWER) });
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
            }) && (((*this).Power)
                <= (((*this).Drain)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).PowerSurplus))))
                && ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
            {
                choiceptr = (unsafe {
                    TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                        &raw mut (*BuildChoice_135_get_mut()),
                    )
                });
                if !((choiceptr).is_null()) {
                    (*choiceptr) = {
                        let mut __v: HouseClass_BuildChoiceClass =
                            std::mem::zeroed();
                        HouseClass_BuildChoiceClass::construct_2(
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
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((*this).Power)
                    <= (((*this).Drain)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                            .PowerSurplus))))
                    && ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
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
                && (unsafe {
                    let _lvalue: u32 = current;
                    let mut _rvalue: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _value: fixed = std::mem::zeroed();
                        (unsafe {
                            let mut _rvalue: fixed = std::mem::zeroed();
                            fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                            fixed::operator_mul_15(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Rule_63,
                                ))
                                .RefineryRatio,
                                &raw mut _value,
                                &mut _rvalue,
                            )
                        });
                        Round_Up_40(&raw mut _rvalue, &mut _value)
                    });
                    operator_lt_21(_lvalue, &mut _rvalue)
                }))
                && ((current)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).RefineryLimit
                        as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_REFINERY) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((money) > (unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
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
                + ((*this).BQuantity[(StructType_STRUCT_TENT) as usize]))
                as u32);
            if ((unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .BarracksRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).BarracksLimit as u32)))
                && (((money) > (300)) || (hasincome))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_BARRACKS) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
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
                    b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_TENT) });
                    if (unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome))
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_135_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct_2(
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
            current = ((*this).BQuantity[(StructType_STRUCT_KENNEL) as usize] as u32);
            if ((current) < (1_u32)) && (((money) > (300)) || (hasincome)) {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_KENNEL) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_GAP) as usize] as u32);
            if (((current) < (1_u32))
                && ({
                    let mut __tmp_44: fixed = std::mem::zeroed();
                    (unsafe {
                        fixed::operator_ge_35(
                            &(*{
                                (unsafe {
                                    HouseClass::Power_Fraction(
                                        (this).cast_const(),
                                        &raw mut __tmp_44,
                                    )
                                });
                                &mut __tmp_44
                            }),
                            1,
                        )
                    })
                }))
                && (hasincome)
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_GAP) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_WEAP) as usize] as u32);
            if ((unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .WarRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).WarLimit as u32)))
                && (((money) > (2000)) || (hasincome))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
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
            current = ((((((*this).BQuantity[(StructType_STRUCT_PILLBOX) as usize])
                + ((*this).BQuantity[(StructType_STRUCT_CAMOPILLBOX) as usize]))
                + ((*this).BQuantity[(StructType_STRUCT_TURRET) as usize]))
                + ((*this).BQuantity[(StructType_STRUCT_FLAME_TURRET) as usize]))
                as u32);
            if (unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .DefenseRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).DefenseLimit as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_FLAME_TURRET) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                } else {
                    if (unsafe { Percent_Chance_38(50) }) {
                        b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_PILLBOX) });
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                        }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) })
                            < (money))
                            || (hasincome))
                        {
                            choiceptr = (unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                    &raw mut (*BuildChoice_135_get_mut()),
                                )
                            });
                            if !((choiceptr).is_null()) {
                                (*choiceptr) = {
                                    let mut __v: HouseClass_BuildChoiceClass =
                                        std::mem::zeroed();
                                    HouseClass_BuildChoiceClass::construct_2(
                                        &raw mut __v,
                                        UrgencyType_URGENCY_MEDIUM,
                                        (*b).Type,
                                    );
                                    __v
                                };
                            }
                        }
                    } else {
                        b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_TURRET) });
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                        }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) })
                            < (money))
                            || (hasincome))
                        {
                            choiceptr = (unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                    &raw mut (*BuildChoice_135_get_mut()),
                                )
                            });
                            if !((choiceptr).is_null()) {
                                (*choiceptr) = {
                                    let mut __v: HouseClass_BuildChoiceClass =
                                        std::mem::zeroed();
                                    HouseClass_BuildChoiceClass::construct_2(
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
            }
            current = ((((*this).BQuantity[(StructType_STRUCT_SAM) as usize])
                + ((*this).BQuantity[(StructType_STRUCT_AAGUN) as usize]))
                as u32);
            if (unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .AARatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).AALimit as u32))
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
                                        HouseClass::Is_Ally_52((this).cast_const(), house)
                                    })))
                                    && (((*h).AScan) != (0_u32))
                                {
                                    airthreat = true;
                                    break 'loop_;
                                }
                            }
                            (unsafe {
                                let mut _value: *mut HousesType = &mut house;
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
                            HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                        }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) })
                            < (money))
                            || (hasincome))
                        {
                            choiceptr = (unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                    &raw mut (*BuildChoice_135_get_mut()),
                                )
                            });
                            if !((choiceptr).is_null()) {
                                (*choiceptr) = {
                                    let mut __v: HouseClass_BuildChoiceClass =
                                        std::mem::zeroed();
                                    HouseClass_BuildChoiceClass::construct_2(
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
                        HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome))
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_135_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct_2(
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
                        b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_AAGUN) });
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                        }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) })
                            < (money))
                            || (hasincome))
                        {
                            choiceptr = (unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                    &raw mut (*BuildChoice_135_get_mut()),
                                )
                            });
                            if !((choiceptr).is_null()) {
                                (*choiceptr) = {
                                    let mut __v: HouseClass_BuildChoiceClass =
                                        std::mem::zeroed();
                                    HouseClass_BuildChoiceClass::construct_2(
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
                        }
                    }
                }
            }
            current = ((*this).BQuantity[(StructType_STRUCT_TESLA) as usize] as u32);
            if (unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .TeslaRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).TeslaLimit as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_TESLA) });
                if ((unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome)))
                    && ({
                        let mut __tmp_45: fixed = std::mem::zeroed();
                        (unsafe {
                            fixed::operator_ge_35(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_45,
                                        )
                                    });
                                    &mut __tmp_45
                                }),
                                1,
                            )
                        })
                    })
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                }
            }
            current = ((((*this).BQuantity[(StructType_STRUCT_ADVANCED_TECH) as usize])
                + ((*this).BQuantity[(StructType_STRUCT_SOVIET_TECH) as usize]))
                as u32);
            if ((current) < (1_u32)) {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_ADVANCED_TECH) });
                if ((unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome)))
                    && ({
                        let mut __tmp_46: fixed = std::mem::zeroed();
                        (unsafe {
                            fixed::operator_ge_35(
                                &(*{
                                    (unsafe {
                                        HouseClass::Power_Fraction(
                                            (this).cast_const(),
                                            &raw mut __tmp_46,
                                        )
                                    });
                                    &mut __tmp_46
                                }),
                                1,
                            )
                        })
                    })
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
                        )
                    });
                    if !((choiceptr).is_null()) {
                        (*choiceptr) = {
                            let mut __v: HouseClass_BuildChoiceClass =
                                std::mem::zeroed();
                            HouseClass_BuildChoiceClass::construct_2(
                                &raw mut __v,
                                UrgencyType_URGENCY_MEDIUM,
                                (*b).Type,
                            );
                            __v
                        };
                    }
                } else {
                    b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_SOVIET_TECH) });
                    if ((unsafe {
                        let _house: HousesType = (*this).ActLike;
                        HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                    }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                        || (hasincome)))
                        && ({
                            let mut __tmp_47: fixed = std::mem::zeroed();
                            (unsafe {
                                fixed::operator_ge_35(
                                    &(*{
                                        (unsafe {
                                            HouseClass::Power_Fraction(
                                                (this).cast_const(),
                                                &raw mut __tmp_47,
                                            )
                                        });
                                        &mut __tmp_47
                                    }),
                                    1,
                                )
                            })
                        })
                    {
                        choiceptr = (unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                                &raw mut (*BuildChoice_135_get_mut()),
                            )
                        });
                        if !((choiceptr).is_null()) {
                            (*choiceptr) = {
                                let mut __v: HouseClass_BuildChoiceClass =
                                    std::mem::zeroed();
                                HouseClass_BuildChoiceClass::construct_2(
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
            current = ((*this).BQuantity[(StructType_STRUCT_HELIPAD) as usize] as u32);
            if (unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .HelipadRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).HelipadLimit as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_HELIPAD) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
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
                            HouseClass_BuildChoiceClass::construct_2(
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
            if (unsafe {
                let _lvalue: u32 = current;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_2(&raw mut _rvalue, (*this).CurBuildings);
                        fixed::operator_mul_15(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                .AirstripRatio,
                            &raw mut _value,
                            &mut _rvalue,
                        )
                    });
                    Round_Up_40(&raw mut _rvalue, &mut _value)
                });
                operator_lt_21(_lvalue, &mut _rvalue)
            }) && ((current)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).AirstripLimit as u32))
            {
                b = (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_AIRSTRIP) });
                if (unsafe {
                    let _house: HousesType = (*this).ActLike;
                    HouseClass::Can_Build_61((this).cast_const(), (b as *const ObjectTypeClass), _house)
                }) && (((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(b as *const TechnoTypeClass))) }) < (money))
                    || (hasincome))
                {
                    choiceptr = (unsafe {
                        TFixedIHeapClass_HouseClass_BuildChoiceClass_::Alloc(
                            &raw mut (*BuildChoice_135_get_mut()),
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
                            HouseClass_BuildChoiceClass::construct_2(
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
                            &raw const (*BuildChoice_135_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_12(
                                &raw mut (*BuildChoice_135_get_mut()),
                                index,
                            )
                        }))
                        .Urgency as i32)
                            > (best as i32))
                        {
                            bestindex = index;
                            best = (*(unsafe {
                                TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_12(
                                    &raw mut (*BuildChoice_135_get_mut()),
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
                    TFixedIHeapClass_HouseClass_BuildChoiceClass_::Ptr_12(
                        &raw mut (*BuildChoice_135_get_mut()),
                        bestindex,
                    )
                }))
                .Structure;
            }
        }
        return (15);
    }
unsafe fn AI_Unit(this: *mut Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).BuildUnit as i32) != (UnitType_UNIT_NONE as i32)) {
            return (15);
        }
        if (((*this).CurUnits) >= ((*this).Control.MaxUnit)) {
            return (15);
        }
        if ((((((*this).IQ)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IQHarvester))
            && (!((*this).get_IsTiberiumShort() != 0)))
            && (!((*this).get_IsHuman() != 0)))
            && (((*this).BQuantity[(StructType_STRUCT_REFINERY) as usize])
                > ((*this).UQuantity[(UnitType_UNIT_HARVESTER) as usize])))
            && (((*this).Difficulty as i32) != (DiffType_DIFF_HARD as i32))
        {
            if (((*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) })).Level as u32)
                <= ((*this).Control.TechLevel as u32))
            {
                (*this).BuildUnit = UnitType_UNIT_HARVESTER;
                return (15);
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            let mut counter: [i32; 22] = [0_i32; 22];
            {
                let mut __tmp_48 = { (counter.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_48 as *mut u8;
                for offset in 0..::std::mem::size_of::<[i32; 22]>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_48
            };
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_TeamClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                    )
                }))
            {
                'for_body: {
                    let mut tptr: *mut TeamClass = (*(unsafe {
                        DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                            index,
                        )
                    }));
                    if !((tptr).is_null()) {
                        let mut team: *const TeamTypeClass = (*tptr).Class;
                        if ((((*team).get_IsReinforcable() != 0) && (!((*tptr).get_IsFullStrength() != 0)))
                            || (((!((*tptr).get_IsForcedActive() != 0)) && (!((*tptr).get_IsHasBeen() != 0)))
                                && (!((*tptr).get_JustAltered() != 0))))
                            && (((*team).House as i32)
                                == ((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House as i32))
                        {
                            {
                                let mut subindex: i32 = 0;
                                'loop__13: while ((subindex) < ((*team).ClassCount as i32)) {
                                    'for_body_10: {
                                        let mut memtype: *const TechnoTypeClass =
                                            (*team).Members[(subindex) as usize].Class;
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_119)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *const TeamTypeClass = (*(unsafe {
                        DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_119,
                            )),
                            index,
                        )
                    }))
                    .cast_const();
                    if (((!((team).is_null()))
                        && (((*team).House as i32)
                            == ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House as i32)))
                        && ((*team).get_IsPrebuilt() != 0))
                        && ((!((*team).get_IsAutocreate() != 0)) || ((*this).get_IsAlerted() != 0))
                    {
                        {
                            let mut subindex: i32 = 0;
                            'loop__14: while ((subindex) < ((*team).ClassCount as i32)) {
                                'for_body_11: {
                                    let mut memtype: *const TechnoTypeClass =
                                        (*team).Members[(subindex) as usize].Class;
                                    if (((unsafe {
                                        AbstractTypeClass::What_Am_I(&raw const (*(memtype as *const AbstractTypeClass)))
                                    }) as i32)
                                        == (RTTIType_RTTI_UNITTYPE as i32))
                                    {
                                        let mut subtype: i32 =
                                            ((*(memtype as *const UnitTypeClass)).Type as i32);
                                        counter[(subtype) as usize] = (if ((counter
                                            [(subtype) as usize])
                                            > ((*team).Members[(subindex) as usize].Quantity))
                                        {
                                            (counter[(subtype) as usize])
                                        } else {
                                            ((*team).Members[(subindex) as usize].Quantity)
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
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut unit: *mut UnitClass = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                                uindex,
                            )
                        }));
                        if ((!((unit).is_null()))
                            && (unsafe {
                                UnitClass::Is_Recruitable(
                                    &raw const (*(unit).cast_const()),
                                    (this).cast_const(),
                                )
                            }))
                            && ((counter[((*(*unit).Class).Type) as usize]) > (0))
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
                                let _house: HousesType = (*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House;
                                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { UnitTypeClass::As_Reference(utype) }) as *const ObjectTypeClass),
                                    _house,
                                )
                            }))
                            && ((unsafe {
                                TechnoTypeClass::Cost_Of(&raw const (*(unsafe { UnitTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                            }) <= (unsafe { HouseClass::Available_Money((this).cast_const()) }))
                        {
                            if ((bestval) == (-1_i32)) || ((bestval) < (counter[(utype) as usize]))
                            {
                                bestval = counter[(utype) as usize];
                                bestcount = 0;
                            }
                            bestlist[(bestcount.postfix_inc()) as usize] = utype;
                        }
                    }
                    (unsafe {
                        let mut _value: *mut UnitType = &mut utype;
                        operator_post_inc_4(_value, 0)
                    });
                }
            }
            if (bestcount != 0) {
                (*this).BuildUnit =
                    bestlist[(unsafe { Random_Pick_134(0, ((bestcount) - (1))) }) as usize];
            }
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
                        HouseClass::Can_Build_61((this).cast_const(), (utype as *const ObjectTypeClass), _house)
                    }) && (((*utype).Type as i32) != (UnitType_UNIT_HARVESTER as i32))
                    {
                        if !(((*utype).PrimaryWeapon).is_null()) {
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
                    let mut _value: *mut UnitType = &mut index;
                    operator_post_inc_4(_value, 0)
                });
            }
            if ((total) > (0)) {
                let mut choice: i32 = (unsafe { Random_Pick_134(0, ((total) - (1))) });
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
                        let mut _value: *mut UnitType = &mut index;
                        operator_post_inc_4(_value, 0)
                    });
                }
            }
        }
        return (15);
    }
unsafe fn AI_Vessel(this: *mut Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).BuildVessel as i32) != (VesselType_VESSEL_NONE as i32)) {
            return (15);
        }
        if (((*this).CurVessels) >= ((*this).Control.MaxVessel)) {
            return (15);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            let mut counter: [i32; 7] = [0_i32; 7];
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                {
                    let mut __tmp_49 = { (counter.as_mut_ptr() as *mut c_void) };
                    let mut byte_0 = __tmp_49 as *mut u8;
                    for offset in 0..::std::mem::size_of::<[i32; 7]>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_49
                };
            } else {
                {
                    let mut index: VesselType = VesselType_VESSEL_FIRST;
                    'loop_: while ((index as i32) < (VesselType_VESSEL_COUNT as i32)) {
                        'for_body: {
                            if (unsafe {
                                let _house: HousesType = (*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House;
                                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { VesselTypeClass::As_Reference(index) }) as *const ObjectTypeClass),
                                    _house,
                                )
                            }) && (((*(unsafe { VesselTypeClass::As_Reference(index) })).Level
                                as u32)
                                <= ((*this).Control.TechLevel as u32))
                            {
                                counter[(index) as usize] = 16;
                            } else {
                                counter[(index) as usize] = 0;
                            }
                        }
                        (unsafe {
                            let mut _value: *mut VesselType = &mut index;
                            operator_post_inc_14(_value, 0)
                        });
                    }
                }
            }
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_TeamClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                    )
                }))
            {
                'for_body: {
                    let mut tptr: *mut TeamClass = (*(unsafe {
                        DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                            index,
                        )
                    }));
                    if !(tptr).is_null() {
                        let mut team: *const TeamTypeClass = (*tptr).Class;
                        if ((((*team).get_IsReinforcable() != 0) && (!((*tptr).get_IsFullStrength() != 0)))
                            || (((!((*tptr).get_IsForcedActive() != 0)) && (!((*tptr).get_IsHasBeen() != 0)))
                                && (!((*tptr).get_JustAltered() != 0))))
                            && (((*team).House as i32)
                                == ((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House as i32))
                        {
                            {
                                let mut subindex: i32 = 0;
                                'loop__15: while ((subindex) < ((*team).ClassCount as i32)) {
                                    'for_body_12: {
                                        if (((unsafe {
                                            AbstractTypeClass::What_Am_I(&raw const (*((*team).Members[(subindex) as usize].Class as *const AbstractTypeClass)))
                                        }) as i32)
                                            == (RTTIType_RTTI_VESSELTYPE as i32))
                                        {
                                            counter
                                                [((*(((*team).Members[(subindex) as usize].Class)
                                                    as *const VesselTypeClass))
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_119)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *const TeamTypeClass = (*(unsafe {
                        DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_119,
                            )),
                            index,
                        )
                    }))
                    .cast_const();
                    if !(team).is_null() {
                        if ((((*team).House as i32)
                            == ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House as i32))
                            && ((*team).get_IsPrebuilt() != 0))
                            && ((!((*team).get_IsAutocreate() != 0)) || ((*this).get_IsAlerted() != 0))
                        {
                            {
                                let mut subindex: i32 = 0;
                                'loop__16: while ((subindex) < ((*team).ClassCount as i32)) {
                                    'for_body_13: {
                                        if (((unsafe {
                                            AbstractTypeClass::What_Am_I(&raw const (*((*team).Members[(subindex) as usize].Class as *const AbstractTypeClass)))
                                        }) as i32)
                                            == (RTTIType_RTTI_VESSELTYPE as i32))
                                        {
                                            let mut subtype: i32 =
                                                ((*(((*team).Members[(subindex) as usize].Class)
                                                    as *const VesselTypeClass))
                                                    .Type
                                                    as i32);
                                            counter[(subtype) as usize] = (if ((counter
                                                [(subtype) as usize])
                                                > ((*team).Members[(subindex) as usize].Quantity))
                                            {
                                                (counter[(subtype) as usize])
                                            } else {
                                                ((*team).Members[(subindex) as usize].Quantity)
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
                let mut vindex: i32 = 0;
                'loop_: while ((vindex)
                    < (unsafe {
                        DynamicVectorClass_VesselClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                        )
                    }))
                {
                    'for_body: {
                        let mut unit: *mut VesselClass = (*(unsafe {
                            DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_72,
                                )),
                                vindex,
                            )
                        }));
                        if ((!((unit).is_null()))
                            && (unsafe {
                                VesselClass::Is_Recruitable(
                                    &raw const (*(unit).cast_const()),
                                    (this).cast_const(),
                                )
                            }))
                            && ((counter[((*(*unit).Class).Type) as usize]) > (0))
                        {
                            counter[((*(*unit).Class).Type) as usize].postfix_dec();
                        }
                    }
                    vindex.postfix_inc();
                }
            }
            let mut bestval: i32 = -1_i32;
            let mut bestcount: i32 = 0;
            let mut bestlist: [VesselType; 7] = [(0 as c_char); 7];
            {
                let mut utype: VesselType = VesselType_VESSEL_FIRST;
                'loop_: while ((utype as i32) < (VesselType_VESSEL_COUNT as i32)) {
                    'for_body: {
                        if (((counter[(utype) as usize]) > (0))
                            && (unsafe {
                                let _house: HousesType = (*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House;
                                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { VesselTypeClass::As_Reference(utype) }) as *const ObjectTypeClass),
                                    _house,
                                )
                            }))
                            && ((unsafe {
                                TechnoTypeClass::Cost_Of(&raw const (*(unsafe { VesselTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                            }) <= (unsafe { HouseClass::Available_Money((this).cast_const()) }))
                        {
                            if ((bestval) == (-1_i32)) || ((bestval) < (counter[(utype) as usize]))
                            {
                                bestval = counter[(utype) as usize];
                                bestcount = 0;
                            }
                            bestlist[(bestcount.postfix_inc()) as usize] = utype;
                        }
                    }
                    (unsafe {
                        let mut _value: *mut VesselType = &mut utype;
                        operator_post_inc_14(_value, 0)
                    });
                }
            }
            if (bestcount != 0) {
                (*this).BuildVessel =
                    bestlist[(unsafe { Random_Pick_134(0, ((bestcount) - (1))) }) as usize];
            }
        }
        if ((*this).get_IsBaseBuilding() != 0) {
            (*this).BuildVessel = VesselType_VESSEL_NONE;
        }
        return (15);
    }
unsafe fn AI_Infantry(this: *mut Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (((*this).BuildInfantry as i32) != (InfantryType_INFANTRY_NONE as i32)) {
            return (15);
        }
        if (((*this).CurInfantry) >= ((*this).Control.MaxInfantry)) {
            return (15);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            let mut techno: *const TechnoTypeClass = std::ptr::null();
            let mut counter: [i32; 26] = [0_i32; 26];
            {
                let mut __tmp_50 = { (counter.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_50 as *mut u8;
                for offset in 0..::std::mem::size_of::<[i32; 26]>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_50
            };
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_TeamClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                    )
                }))
            {
                'for_body: {
                    let mut tptr: *mut TeamClass = (*(unsafe {
                        DynamicVectorClass_TeamClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_66)),
                            index,
                        )
                    }));
                    if !((tptr).is_null()) {
                        let mut team: *const TeamTypeClass = (*tptr).Class;
                        if ((((*team).get_IsReinforcable() != 0) && (!((*tptr).get_IsFullStrength() != 0)))
                            || (((!((*tptr).get_IsForcedActive() != 0)) && (!((*tptr).get_IsHasBeen() != 0)))
                                && (!((*tptr).get_JustAltered() != 0))))
                            && (((*team).House as i32)
                                == ((*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                                }))
                                .House as i32))
                        {
                            {
                                let mut subindex: i32 = 0;
                                'loop__17: while ((subindex) < ((*team).ClassCount as i32)) {
                                    'for_body_14: {
                                        if (((unsafe {
                                            AbstractTypeClass::What_Am_I(&raw const (*((*team).Members[(subindex) as usize].Class as *const AbstractTypeClass)))
                                        }) as i32)
                                            == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                        {
                                            counter
                                                [((*(((*team).Members[(subindex) as usize].Class)
                                                    as *const InfantryTypeClass))
                                                    .Type)
                                                    as usize] +=
                                                (((*team).Members[(subindex) as usize].Quantity)
                                                    + (if ((*team).get_IsReinforcable() != 0) {
                                                        1
                                                    } else {
                                                        0
                                                    }));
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_119)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *const TeamTypeClass = (*(unsafe {
                        DynamicVectorClass_TeamTypeClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_119,
                            )),
                            index,
                        )
                    }))
                    .cast_const();
                    if !((team).is_null()) {
                        if ((((*team).House as i32)
                            == ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*this).Class)
                            }))
                            .House as i32))
                            && ((*team).get_IsPrebuilt() != 0))
                            && ((!((*team).get_IsAutocreate() != 0)) || ((*this).get_IsAlerted() != 0))
                        {
                            {
                                let mut subindex: i32 = 0;
                                'loop__18: while ((subindex) < ((*team).ClassCount as i32)) {
                                    'for_body_15: {
                                        if (((unsafe {
                                            AbstractTypeClass::What_Am_I(&raw const (*((*team).Members[(subindex) as usize].Class as *const AbstractTypeClass)))
                                        }) as i32)
                                            == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                        {
                                            let mut subtype: i32 =
                                                ((*(((*team).Members[(subindex) as usize].Class)
                                                    as *const InfantryTypeClass))
                                                    .Type
                                                    as i32);
                                            counter[(subtype) as usize] = (if ((counter
                                                [(subtype) as usize])
                                                > ((*team).Members[(subindex) as usize].Quantity))
                                            {
                                                (counter[(subtype) as usize])
                                            } else {
                                                ((*team).Members[(subindex) as usize].Quantity)
                                            });
                                            counter[(subtype) as usize] =
                                                (if ((counter[(subtype) as usize]) < (5)) {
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
                                &mut *&raw mut Infantry_70,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut infantry: *mut InfantryClass = (*(unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_70,
                                )),
                                uindex,
                            )
                        }));
                        if ((!((infantry).is_null()))
                            && (unsafe {
                                InfantryClass::Is_Recruitable(
                                    &raw const (*(infantry).cast_const()),
                                    (this).cast_const(),
                                )
                            }))
                            && ((counter[((*(*infantry).Class).Type) as usize]) > (0))
                        {
                            counter[((*(*infantry).Class).Type) as usize].postfix_dec();
                        }
                    }
                    uindex.postfix_inc();
                }
            }
            let mut bestval: i32 = -1_i32;
            let mut bestcount: i32 = 0;
            let mut bestlist: [InfantryType; 26] = [(0 as c_char); 26];
            {
                let mut utype: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((utype as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if ((utype as i32) != (InfantryType_INFANTRY_DOG as i32))
                            || (!((((*this).IScan as i64)
                                & ((1_i64) << (InfantryType_INFANTRY_DOG as i32)))
                                != 0))
                        {
                            if (((counter[(utype) as usize]) > (0))
                                && (unsafe {
                                    let _house: HousesType = (*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow_6(
                                            &raw mut (*this).Class,
                                        )
                                    }))
                                    .House;
                                    HouseClass::Can_Build_61((this).cast_const(), ((unsafe { InfantryTypeClass::As_Reference(utype) }) as *const ObjectTypeClass),
                                        _house,
                                    )
                                }))
                                && ((unsafe {
                                    TechnoTypeClass::Cost_Of(&raw const (*(unsafe { InfantryTypeClass::As_Reference(utype) } as *const TechnoTypeClass)))
                                }) <= (unsafe {
                                    HouseClass::Available_Money((this).cast_const())
                                }))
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
                    }
                    (unsafe {
                        let mut _value: *mut InfantryType = &mut utype;
                        operator_post_inc_5(_value, 0)
                    });
                }
            }
            if (bestcount != 0) {
                let mut pick: i32 = (unsafe { Random_Pick_134(0, ((bestcount) - (1))) });
                (*this).BuildInfantry = bestlist[(pick) as usize];
            }
        }
        if ((*this).get_IsBaseBuilding() != 0) {
            let mut enemy: *const HouseClass = std::ptr::null();
            if (((*this).Enemy as i32) != (HousesType_HOUSE_NONE as i32)) {
                enemy = (unsafe { HouseClass::As_Pointer((*this).Enemy) }).cast_const();
            }
            let mut typetrack: [anon_180; 26] = [<anon_180>::default(); 26];
            let mut count: i32 = 0;
            let mut total: i32 = 0;
            {
                let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if (unsafe {
                            let _house: HousesType = (*this).ActLike;
                            HouseClass::Can_Build_61((this).cast_const(), ((unsafe { InfantryTypeClass::As_Reference(index) }) as *const ObjectTypeClass),
                                _house,
                            )
                        }) && (((*(unsafe { InfantryTypeClass::As_Reference(index) })).Level
                            as u32)
                            <= ((*this).Control.TechLevel as u32))
                        {
                            typetrack[(count) as usize].Value = 0;
                            let mut clipindex: i32 = (index as i32);
                            if ((clipindex) >= (InfantryType_INFANTRY_RA_COUNT as i32)) {
                                clipindex -= (InfantryType_INFANTRY_RA_COUNT as i32);
                            }
                            if (((!((enemy).is_null()))
                                && (((*enemy).IQuantity[(clipindex) as usize])
                                    > ((*this).IQuantity[(clipindex) as usize])))
                                || ((unsafe { HouseClass::Available_Money((this).cast_const()) })
                                    > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
                                        .InfantryReserve)))
                                || (((*this).CurInfantry)
                                    < (((*this).CurBuildings).wrapping_mul(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63))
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
                                        __v if __v == (InfantryType_INFANTRY_RENOVATOR as i32) => {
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
                                        __v if __v == (InfantryType_INFANTRY_TANYA as i32) => {
                                            typetrack[(count) as usize].Value = ((1)
                                                - (if (((*this).IQuantity[(index) as usize]) > (0))
                                                {
                                                    ((*this).IQuantity[(index) as usize])
                                                } else {
                                                    (0)
                                                }));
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
                        let mut _value: *mut InfantryType = &mut index;
                        operator_post_inc_5(_value, 0)
                    });
                }
            }
            if ((count) > (0)) {
                let mut pick: i32 = (unsafe { Random_Pick_134(0, ((total) - (1))) });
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
unsafe fn AI_Aircraft(this: *mut Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if (!((*this).get_IsHuman() != 0))
            && (((*this).IQ)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).IQAircraft))
        {
            if (((*this).BuildAircraft as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                return (15);
            }
            if (((*this).CurAircraft) >= ((*this).Control.MaxAircraft)) {
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_LONGBOW) }) as *const ObjectTypeClass),
                    _house,
                )
            }) && (((*(unsafe {
                AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_LONGBOW)
            }))
            .Level as u32)
                <= ((*this).Control.TechLevel as u32)))
                && (((*this).BQuantity[(StructType_STRUCT_HELIPAD) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_LONGBOW) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_HIND) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_LONGBOW;
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HIND) }) as *const ObjectTypeClass),
                    _house,
                )
            }) && (((*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HIND) }))
                .Level as u32)
                <= ((*this).Control.TechLevel as u32)))
                && (((*this).BQuantity[(StructType_STRUCT_HELIPAD) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_LONGBOW) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_HIND) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_HIND;
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_MIG) }) as *const ObjectTypeClass),
                    _house,
                )
            }) && (((*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_MIG) }))
                .Level as u32)
                <= ((*this).Control.TechLevel as u32)))
                && (((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_MIG) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_YAK) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_MIG;
                return (15);
            }
            if ((unsafe {
                let _house: HousesType = (*this).ActLike;
                HouseClass::Can_Build_61((this).cast_const(), ((unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_YAK) }) as *const ObjectTypeClass),
                    _house,
                )
            }) && (((*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_YAK) }))
                .Level as u32)
                <= ((*this).Control.TechLevel as u32)))
                && (((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize])
                    > (((*this).AQuantity[(AircraftType_AIRCRAFT_MIG) as usize])
                        + ((*this).AQuantity[(AircraftType_AIRCRAFT_YAK) as usize])))
            {
                (*this).BuildAircraft = AircraftType_AIRCRAFT_YAK;
                return (15);
            }
        }
        return (15);
    }
pub unsafe fn Production_Begun(this: *mut Self, mut product: *const TechnoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
                    __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                        if (unsafe {
                            VesselClass::operator_eq(
                                &raw const (*(product as *mut VesselClass)),
                                (*this).BuildVessel,
                            )
                        }) {
                            (*this).BuildVessel = VesselType_VESSEL_NONE;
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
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
                        type_ = ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type
                            as i32);
                        if ((type_) >= (InfantryType_INFANTRY_RA_COUNT as i32)) {
                            type_ -= (InfantryType_INFANTRY_RA_COUNT as i32);
                        }
                        (*this).IQuantity[(type_) as usize].postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*this).CurUnits.postfix_dec();
                    type_ =
                        ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type as i32);
                    if ((type_) >= (UnitType_UNIT_RA_COUNT as i32)) {
                        type_ -= (UnitType_UNIT_RA_COUNT as i32);
                    }
                    (*this).UQuantity[(type_) as usize].postfix_dec();
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    (*this).CurVessels.postfix_dec();
                    type_ =
                        ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const VesselTypeClass)).Type as i32);
                    if ((type_) >= (VesselType_VESSEL_RA_COUNT as i32)) {
                        type_ -= (VesselType_VESSEL_RA_COUNT as i32);
                    }
                    (*this).VQuantity[(type_) as usize].postfix_dec();
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Tracking_Add(this: *mut Self, mut techno: *const TechnoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut building: StructType = (0 as c_char);
        let mut aircraft: AircraftType = (0 as c_char);
        let mut infantry: InfantryType = (0 as c_char);
        let mut unit: UnitType = (0 as c_char);
        let mut vessel: VesselType = (0 as c_char);
        let mut quant: i32 = 0_i32;
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*this).CurBuildings.postfix_inc();
                    building = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const BuildingTypeClass)).Type;
                    (*this).BQuantity[(building) as usize].postfix_inc();
                    (*this).BScan =
                        (((*this).BScan as i64) | ((1_i64) << (building as i32))) as u32;
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                        == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total(
                                &raw mut (*(*this).BuildingTotals),
                                (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) })).ID,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*this).CurAircraft.postfix_inc();
                    aircraft = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const AircraftTypeClass)).Type;
                    (*this).AQuantity[(aircraft) as usize].postfix_inc();
                    (*this).AScan =
                        (((*this).AScan as i64) | ((1_i64) << (aircraft as i32))) as u32;
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                        == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total(
                                &raw mut (*(*this).AircraftTotals),
                                (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) })).ID,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*this).CurInfantry.postfix_inc();
                    infantry = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type;
                    if !((*(techno as *mut InfantryClass)).get_IsTechnician() != 0) {
                        quant = (infantry as i32);
                        if ((quant) >= (InfantryType_INFANTRY_RA_COUNT as i32)) {
                            quant -= (InfantryType_INFANTRY_RA_COUNT as i32);
                        }
                        (*this).IQuantity[(quant) as usize].postfix_inc();
                        if (!((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).get_IsCivilian()
                            != 0))
                            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                                as i32)
                                == (GameEnum_GAME_INTERNET as i32))
                        {
                            (unsafe {
                                UnitTrackerClass::Increment_Unit_Total(
                                    &raw mut (*(*this).InfantryTotals),
                                    (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) })).ID,
                                )
                            });
                        }
                        (*this).IScan =
                            (((*this).IScan as i64) | ((1_i64) << (infantry as i32))) as u32;
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*this).CurUnits.postfix_inc();
                    unit = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type;
                    quant = (unit as i32);
                    if ((quant) >= (UnitType_UNIT_RA_COUNT as i32)) {
                        quant -= (UnitType_UNIT_RA_COUNT as i32);
                    }
                    (*this).UQuantity[(quant) as usize].postfix_inc();
                    (*this).UScan = (((*this).UScan as i64) | ((1_i64) << (unit as i32))) as u32;
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                        == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total(
                                &raw mut (*(*this).UnitTotals),
                                (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) })).ID,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    (*this).CurVessels.postfix_inc();
                    vessel = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const VesselTypeClass)).Type;
                    quant = (vessel as i32);
                    if ((quant) >= (VesselType_VESSEL_RA_COUNT as i32)) {
                        quant -= (VesselType_VESSEL_RA_COUNT as i32);
                    }
                    (*this).VQuantity[(quant) as usize].postfix_inc();
                    (*this).VScan = (((*this).VScan as i64) | ((1_i64) << (vessel as i32))) as u32;
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                        == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total(
                                &raw mut (*(*this).VesselTotals),
                                (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) })).ID,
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
pub unsafe fn Factory_Counter(this: *mut Self, mut rtti: RTTIType) -> *mut i32 {
        'switch: {
            match { (rtti as i32) } {
                __v if __v == (RTTIType_RTTI_UNITTYPE as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    return (&mut (*this).UnitFactories as *mut i32);
                }
                __v if __v == (RTTIType_RTTI_VESSELTYPE as i32)
                    || __v == (RTTIType_RTTI_VESSEL as i32) =>
                {
                    return (&mut (*this).VesselFactories as *mut i32);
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
pub unsafe fn Which_Zone_20(this: *const Self, mut coord: u32) -> ZoneType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if ((coord) == (0_u32)) {
            return (ZoneType_ZONE_NONE);
        }
        let mut distance: i32 = (unsafe { Distance_175((*this).Center, coord) });
        if ((distance) <= ((*this).Radius)) {
            return (ZoneType_ZONE_CORE);
        }
        if ((distance) > (((*this).Radius) * (4))) {
            return (ZoneType_ZONE_NONE);
        }
        let mut facing: DirType = (unsafe { Direction_181((*this).Center, coord) });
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
pub unsafe fn Which_Zone_21(this: *const Self, mut object: *const ObjectClass) -> ZoneType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        if !(!(object).is_null()) {
            return (ZoneType_ZONE_NONE);
        }
        return (unsafe {
            HouseClass::Which_Zone_20(
                this,
                (unsafe { ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass))) }),
            )
        });
    }
pub unsafe fn Which_Zone_22(this: *const Self, mut cell: i16) -> ZoneType {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        return (unsafe { HouseClass::Which_Zone_20(this, (unsafe { Cell_Coord_127(cell) })) });
    }
pub unsafe fn Recalc_Attributes() {
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_HouseClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                )
            }))
        {
            'for_body: {
                let mut house: *mut HouseClass = (*(unsafe {
                    DynamicVectorClass_HouseClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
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
                    (*house).VScan = 0_u32;
                    (*house).ActiveVScan = 0_u32;
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                )
            }))
        {
            'for_body: {
                let mut unit: *const UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        index,
                    )
                }))
                .cast_const();
                (*(*unit).House).UScan = (((*(*unit).House).UScan as i64)
                    | ((1_i64) << ((*(*unit).Class).Type as i32)))
                    as u32;
                if ((*unit).get_IsLocked() != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*unit).House).get_IsHuman() != 0)))
                        || ((*unit).get_IsDiscoveredByPlayer() != 0))
                {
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                )
            }))
        {
            'for_body: {
                let mut infantry: *const InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                        index,
                    )
                }))
                .cast_const();
                (*(*infantry).House).IScan = (((*(*infantry).House).IScan as i64)
                    | ((1_i64) << ((*(*infantry).Class).Type as i32)))
                    as u32;
                if ((*infantry).get_IsLocked() != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*infantry).House).get_IsHuman() != 0)))
                        || ((*infantry).get_IsDiscoveredByPlayer() != 0))
                {
                    if !((*infantry).get_IsInLimbo() != 0) {
                        (*(*infantry).House).ActiveIScan = (((*(*infantry).House).ActiveIScan
                            as i64)
                            | ((1_i64) << ((*(*infantry).Class).Type as i32)))
                            as u32;
                        (*(*infantry).House).OldIScan = (((*(*infantry).House).OldIScan as i64)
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                )
            }))
        {
            'for_body: {
                let mut aircraft: *const AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                        index,
                    )
                }))
                .cast_const();
                (*(*aircraft).House).AScan = (((*(*aircraft).House).AScan as i64)
                    | ((1_i64) << ((*(*aircraft).Class).Type as i32)))
                    as u32;
                if ((*aircraft).get_IsLocked() != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*aircraft).House).get_IsHuman() != 0)))
                        || ((*aircraft).get_IsDiscoveredByPlayer() != 0))
                {
                    if !((*aircraft).get_IsInLimbo() != 0) {
                        (*(*aircraft).House).ActiveAScan = (((*(*aircraft).House).ActiveAScan
                            as i64)
                            | ((1_i64) << ((*(*aircraft).Class).Type as i32)))
                            as u32;
                        (*(*aircraft).House).OldAScan = (((*(*aircraft).House).OldAScan as i64)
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                )
            }))
        {
            'for_body: {
                let mut building: *const BuildingClass = (*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                        index,
                    )
                }))
                .cast_const();
                if (((*(*building).Class).Type as i32) < (32)) {
                    (*(*building).House).BScan = (((*(*building).House).BScan as i64)
                        | ((1_i64) << ((*(*building).Class).Type as i32)))
                        as u32;
                    if ((*building).get_IsLocked() != 0)
                        && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                            as i32)
                            != (GameEnum_GAME_NORMAL as i32))
                            || (!((*(*building).House).get_IsHuman() != 0)))
                            || ((*building).get_IsDiscoveredByPlayer() != 0))
                    {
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
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_VesselClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                )
            }))
        {
            'for_body: {
                let mut vessel: *const VesselClass = (*(unsafe {
                    DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                        index,
                    )
                }))
                .cast_const();
                (*(*vessel).House).VScan = (((*(*vessel).House).VScan as i64)
                    | ((1_i64) << ((*(*vessel).Class).Type as i32)))
                    as u32;
                if ((*vessel).get_IsLocked() != 0)
                    && (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (!((*(*vessel).House).get_IsHuman() != 0)))
                        || ((*vessel).get_IsDiscoveredByPlayer() != 0))
                {
                    if !((*vessel).get_IsInLimbo() != 0) {
                        (*(*vessel).House).ActiveVScan = (((*(*vessel).House).ActiveVScan as i64)
                            | ((1_i64) << ((*(*vessel).Class).Type as i32)))
                            as u32;
                        (*(*vessel).House).OldVScan = (((*(*vessel).House).OldVScan as i64)
                            | ((1_i64) << ((*(*vessel).Class).Type as i32)))
                            as u32;
                    }
                }
            }
            index.postfix_inc();
        }
    }
pub unsafe fn Zone_Cell(this: *const Self, mut zone: ZoneType) -> i16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        'switch: {
            match { (zone as i32) } {
                __v if __v == (ZoneType_ZONE_CORE as i32) => {
                    return (unsafe { Coord_Cell_128((*this).Center) });
                }
                __v if __v == (ZoneType_ZONE_NORTH as i32) => {
                    return (unsafe {
                        Coord_Cell_128(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_129(_coord, (DirType_DIR_N as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_EAST as i32) => {
                    return (unsafe {
                        Coord_Cell_128(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_129(_coord, (DirType_DIR_E as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_WEST as i32) => {
                    return (unsafe {
                        Coord_Cell_128(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_129(_coord, (DirType_DIR_W as i32), _y)
                            }),
                        )
                    });
                }
                __v if __v == (ZoneType_ZONE_SOUTH as i32) => {
                    return (unsafe {
                        Coord_Cell_128(
                            (unsafe {
                                let _coord: u32 = (*this).Center;
                                let _y: i32 = (((*this).Radius) * (3));
                                Coord_Move_129(_coord, (DirType_DIR_S as i32), _y)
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
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(!((object).is_null()));
        let mut zone: ZoneType = (0 as c_char);
        if ((((unsafe { TechnoClass::Anti_Air(&raw const (*(object as *const TechnoClass))) })
            + (unsafe { TechnoClass::Anti_Armor(&raw const (*(object as *const TechnoClass))) }))
            + (unsafe { TechnoClass::Anti_Infantry(&raw const (*(object as *const TechnoClass))) }))
            == (0))
        {
            zone = ZoneType_ZONE_CORE;
        } else {
            zone = (unsafe { Random_Pick_132(ZoneType_ZONE_NORTH, ZoneType_ZONE_WEST) });
        }
        let mut cell: i16 = (unsafe { HouseClass::Random_Cell_In_Zone(this, zone) });
        assert!(((cell as i32) != (0)));
        return ((unsafe {
            let _cell: i16 = cell;
            let _zones: MoveType = (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    cell,
                )
            }))
            .Zones[(MZoneType_MZONE_NORMAL) as usize];
            MapClass::Nearby_Location_40(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                _cell,
                SpeedType_SPEED_TRACK,
                _zones,
                MZoneType_MZONE_NORMAL,
            )
        }) as i16);
    }
pub unsafe fn Find_Juicy_Target(this: *const Self, mut coord: u32) -> u16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_HouseClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        let mut best: *mut UnitClass = std::ptr::null_mut();
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                            index,
                        )
                    }));
                    if (((!(unit).is_null()) && (!((*unit).get_IsInLimbo() != 0)))
                        && (!(unsafe { HouseClass::Is_Ally_54(this, (unit as *const ObjectClass)) })))
                        && (((unsafe {
                            let mut _object: *const ObjectClass = (unit as *const ObjectClass);
                            HouseClass::Which_Zone_21(
                                &raw const (*((*unit).House).cast_const()),
                                _object,
                            )
                        }) as i32)
                            == (ZoneType_ZONE_NONE as i32))
                    {
                        let mut val: i32 = (unsafe {
                            Distance_175(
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
pub unsafe fn Get_Quantity_62(this: *mut Self, mut aircraft: AircraftType) -> i32 {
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
                __v if __v == (RTTIType_RTTI_VESSEL as i32)
                    || __v == (RTTIType_RTTI_VESSELTYPE as i32) =>
                {
                    factory_index = (*this).VesselFactory;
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_93)),
                    factory_index,
                )
            });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Set_Factory(this: *mut Self, mut rtti: RTTIType, mut factory: *mut FactoryClass) {
        let mut factory_index: *mut i32 = std::ptr::null_mut();
        assert!(((rtti as i32) != (RTTIType_RTTI_NONE as i32)));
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
                __v if __v == (RTTIType_RTTI_VESSEL as i32)
                    || __v == (RTTIType_RTTI_VESSELTYPE as i32) =>
                {
                    factory_index = (&mut (*this).VesselFactory as *mut i32);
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
        assert!(!((factory_index).is_null()));
        if !((factory).is_null()) {
            (*factory_index) = (*factory).ID;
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
pub unsafe fn Get_Quantity_63(this: *mut Self, mut building: StructType) -> i32 {
        return ((*this).BQuantity[(building) as usize]);
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut p: *mut HouseClass = std::ptr::null_mut();
        let mut hname: *const c_char = std::ptr::null();
        {
            let mut index: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((index as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    hname = (*(unsafe { HouseTypeClass::As_Reference(index) })).IniName;
                    p = {
                        let mut __p: *mut HouseClass = HouseClass::operator_new_1(::std::mem::size_of::<HouseClass>()) as *mut HouseClass;
                        HouseClass::construct_1(__p, index);
                        __p
                    };
                    (*p).Control.TechLevel = (unsafe {
                        CCINIClass::Get_Int(
                            &raw mut (*ini),
                            hname,
                            c"TechLevel".as_ptr(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).Scenario,
                        )
                    });
                    (*p).Control.MaxBuilding = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw mut (*ini),
                            hname,
                            c"MaxBuilding".as_ptr(),
                            ((*p).Control.MaxBuilding as i32),
                        )
                    }) as u32);
                    (*p).Control.MaxUnit = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw mut (*ini),
                            hname,
                            c"MaxUnit".as_ptr(),
                            ((*p).Control.MaxUnit as i32),
                        )
                    }) as u32);
                    (*p).Control.MaxInfantry = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw mut (*ini),
                            hname,
                            c"MaxInfantry".as_ptr(),
                            ((*p).Control.MaxInfantry as i32),
                        )
                    }) as u32);
                    (*p).Control.MaxVessel = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw mut (*ini),
                            hname,
                            c"MaxVessel".as_ptr(),
                            ((*p).Control.MaxVessel as i32),
                        )
                    }) as u32);
                    if (((*p).Control.MaxVessel) == (0_u32)) {
                        (*p).Control.MaxVessel = (*p).Control.MaxUnit;
                    }
                    (*p).Control.InitialCredits = ((unsafe {
                        CCINIClass::Get_Int(&raw mut (*ini), hname, c"Credits".as_ptr(), 0)
                    }) * (100));
                    (*p).Credits = (*p).Control.InitialCredits;
                    let mut iq: i32 =
                        (unsafe { CCINIClass::Get_Int(&raw mut (*ini), hname, c"IQ".as_ptr(), 0) });
                    if ((iq) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63)).MaxIQ)) {
                        iq = 1;
                    }
                    (*p).IQ = {
                        (*p).Control.IQ = iq;
                        (*p).Control.IQ
                    };
                    (*p).Control.Edge = (unsafe {
                        CCINIClass::Get_SourceType(
                            &raw mut (*ini),
                            hname,
                            c"Edge".as_ptr(),
                            SourceType_SOURCE_NORTH,
                        )
                    });
                    (*p).set_IsPlayerControl( ((unsafe {
                        CCINIClass::Get_Bool(
                            &raw mut (*ini),
                            hname,
                            c"PlayerControl".as_ptr(),
                            false,
                        )
                    }) as u32));
                    let mut owners: i32 = (unsafe {
                        CCINIClass::Get_Owners(
                            &raw mut (*ini),
                            hname,
                            c"Allies".as_ptr(),
                            ((1) << (HousesType_HOUSE_NEUTRAL as i32)),
                        )
                    });
                    (unsafe { HouseClass::Make_Ally_48(&raw mut (*p), index) });
                    (unsafe { HouseClass::Make_Ally_48(&raw mut (*p), HousesType_HOUSE_NEUTRAL) });
                    {
                        let mut h: HousesType = HousesType_HOUSE_FIRST;
                        'loop__19: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
                            'for_body_16: {
                                if (((owners) & ((1) << (h as i32))) != (0)) {
                                    (unsafe { HouseClass::Make_Ally_48(&raw mut (*p), h) });
                                }
                            }
                            (unsafe {
                                let mut _value: *mut HousesType = &mut h;
                                operator_post_inc_2(_value, 0)
                            });
                        }
                    }
                }
                (unsafe {
                    let mut _value: *mut HousesType = &mut index;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        let mut control: HouseStaticClass = std::mem::zeroed();
        {
            let mut i: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((i as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut p: *mut HouseClass = (unsafe { HouseClass::As_Pointer(i) });
                    if !((p).is_null()) {
                        let mut name: *const c_char = (*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow_6(&raw mut (*p).Class)
                        }))
                        .IniName;
                        (unsafe { CCINIClass::Clear_2(&raw mut (*ini), name) });
                        if ((i as i32) >= (HousesType_HOUSE_MULTI1 as i32)) {
                            break 'for_body;
                        }
                        if (((*p).Control.InitialCredits) != (control.InitialCredits)) {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"Credits".as_ptr(),
                                    (((*p).Control.InitialCredits) / (100)),
                                )
                            });
                        }
                        if (((*p).Control.Edge as i32) != (control.Edge as i32)) {
                            (unsafe {
                                CCINIClass::Put_SourceType(
                                    &raw mut (*ini),
                                    name,
                                    c"Edge".as_ptr(),
                                    (*p).Control.Edge,
                                )
                            });
                        }
                        if (((*p).Control.MaxUnit) > (0_u32))
                            && (((*p).Control.MaxUnit) != (control.MaxUnit))
                        {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"MaxUnit".as_ptr(),
                                    ((*p).Control.MaxUnit as i32),
                                )
                            });
                        }
                        if (((*p).Control.MaxInfantry) > (0_u32))
                            && (((*p).Control.MaxInfantry) != (control.MaxInfantry))
                        {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"MaxInfantry".as_ptr(),
                                    ((*p).Control.MaxInfantry as i32),
                                )
                            });
                        }
                        if (((*p).Control.MaxBuilding) > (0_u32))
                            && (((*p).Control.MaxBuilding) != (control.MaxBuilding))
                        {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"MaxBuilding".as_ptr(),
                                    ((*p).Control.MaxBuilding as i32),
                                )
                            });
                        }
                        if (((*p).Control.MaxVessel) > (0_u32))
                            && (((*p).Control.MaxVessel) != (control.MaxVessel))
                        {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"MaxVessel".as_ptr(),
                                    ((*p).Control.MaxVessel as i32),
                                )
                            });
                        }
                        if (((*p).Control.TechLevel) != (control.TechLevel)) {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"TechLevel".as_ptr(),
                                    (*p).Control.TechLevel,
                                )
                            });
                        }
                        if (((*p).Control.IQ) != (control.IQ)) {
                            (unsafe {
                                CCINIClass::Put_Int(
                                    &raw mut (*ini),
                                    name,
                                    c"IQ".as_ptr(),
                                    (*p).Control.IQ,
                                )
                            });
                        }
                        if (((*p).get_IsPlayerControl() as i32) != (false as i32))
                            && ((p)
                                != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_60)))
                        {
                            (unsafe {
                                CCINIClass::Put_Bool(
                                    &raw mut (*ini),
                                    name,
                                    c"PlayerControl".as_ptr(),
                                    ((*p).get_IsPlayerControl() != 0),
                                )
                            });
                        }
                        (unsafe {
                            CCINIClass::Put_Owners(
                                &raw mut (*ini),
                                name,
                                c"Allies".as_ptr(),
                                (((*p).Control.Allies)
                                    & (!(((1)
                                        << ((*(unsafe {
                                            CCPtr_HouseTypeClass_::operator_arrow_6(
                                                &raw mut (*p).Class,
                                            )
                                        }))
                                        .House
                                            as i32))
                                        | ((1) << (HousesType_HOUSE_NEUTRAL as i32))))),
                            )
                        });
                    }
                }
                (unsafe {
                    let mut _value: *mut HousesType = &mut i;
                    operator_post_inc_2(_value, 0)
                });
            }
        }
    }
pub unsafe fn Is_No_YakMig(this: *const Self) -> bool {
        let mut quantity: i32 = (((*this).AQuantity[(AircraftType_AIRCRAFT_YAK) as usize])
            + ((*this).AQuantity[(AircraftType_AIRCRAFT_MIG) as usize]));
        let mut factory: *const FactoryClass =
            (unsafe { HouseClass::Fetch_Factory(this, RTTIType_RTTI_AIRCRAFT) }).cast_const();
        if (!((factory).is_null()))
            && (!((unsafe { FactoryClass::Get_Object(&raw const (*factory)) }).is_null()))
        {
            let mut air: *const AircraftClass =
                ((unsafe { FactoryClass::Get_Object(&raw const (*factory)) })
                    as *const AircraftClass);
            if (unsafe { AircraftClass::operator_eq(&raw const (*air), AircraftType_AIRCRAFT_MIG) })
                || (unsafe {
                    AircraftClass::operator_eq(&raw const (*air), AircraftType_AIRCRAFT_YAK)
                })
            {
                quantity -= 1;
            }
        }
        if ((quantity) >= ((*this).BQuantity[(StructType_STRUCT_AIRSTRIP) as usize])) {
            return (true);
        }
        return (false);
    }
pub unsafe fn Is_Hack_Prevented(this: *const Self, mut rtti: RTTIType, mut value: i32) -> bool {
        if ((rtti as i32) == (RTTIType_RTTI_AIRCRAFTTYPE as i32))
            && (((value) == (AircraftType_AIRCRAFT_MIG as i32))
                || ((value) == (AircraftType_AIRCRAFT_YAK as i32)))
        {
            return (unsafe { HouseClass::Is_No_YakMig(this) });
        }
        return (false);
    }
pub unsafe fn Fire_Sale(this: *mut Self) -> bool {
        if (((*this).CurBuildings) > (0_u32)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut b: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_68,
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                )
            }))
        {
            'for_body: {
                let mut unit: *mut UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
                )
            }))
        {
            'for_body: {
                let mut infantry: *mut InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_70)),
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
                DynamicVectorClass_VesselClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                )
            }))
        {
            'for_body: {
                let mut vessel: *mut VesselClass = (*(unsafe {
                    DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_72)),
                        index,
                    )
                }));
                if (((((*vessel).House).cast_const()) == (this)) && ((*vessel).get_IsDown() != 0))
                    && (!((*vessel).get_IsInLimbo() != 0))
                {
                    if !((*vessel).Team).is_null() {
                        (unsafe {
                            let _vessel: *mut VesselClass = vessel;
                            TeamClass::Remove_5(&raw mut (*(*vessel).Team), _vessel)
                        });
                    }
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(vessel as *mut MissionClass)), MissionType_MISSION_HUNT)
                    });
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_AircraftClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
                )
            }))
        {
            'for_body: {
                let mut aircraft: *mut AircraftClass = (*(unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_71)),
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
        if (unsafe { HouseClass::Is_Ally_52(this, house) }) {
            return (false);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_62)) != 0) {
            return (true);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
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
                        if (unsafe { HouseClass::Is_Ally_53(this, (hptr).cast_const()) }) {
                            allycount.postfix_inc();
                        }
                    }
                }
                (unsafe {
                    let mut _value: *mut HousesType = &mut house2;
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
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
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
                                'loop__20: while ((house2 as i32) < (HousesType_HOUSE_COUNT as i32)) {
                                    'for_body_17: {
                                        let mut hptr2: *mut HouseClass =
                                            (unsafe { HouseClass::As_Pointer(house2) });
                                        if ((!((hptr2).is_null())) && ((*hptr2).get_IsActive() != 0))
                                            && (!((*hptr2).get_IsDefeated() != 0))
                                        {
                                            if ((*hptr2).get_IsHuman() != 0) {
                                                (unsafe {
                                                    HouseClass::Make_Enemy_50(
                                                        &raw mut (*hptr),
                                                        house2,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    HouseClass::Make_Ally_48(
                                                        &raw mut (*hptr),
                                                        house2,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    (unsafe {
                                        let mut _value: *mut HousesType = &mut house2;
                                        operator_post_inc_2(_value, 0)
                                    });
                                }
                            }
                        }
                    }
                    (unsafe {
                        let mut _value: *mut HousesType = &mut house;
                        operator_post_inc_2(_value, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Adjust_Power(this: *mut Self, mut adjust: i32) {
        (*this).Power += adjust;
        (unsafe { HouseClass::Update_Spied_Power_Plants(this) });
    }
pub unsafe fn Adjust_Drain(this: *mut Self, mut adjust: i32) {
        (*this).Drain += adjust;
        (unsafe { HouseClass::Update_Spied_Power_Plants(this) });
    }
pub unsafe fn Update_Spied_Power_Plants(this: *mut Self) {
        let mut count: i32 = (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_55)),
            )
        });
        if (count != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        let mut tech: *const ObjectClass = (*(unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::operator_index_15(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_55,
                                )),
                                index,
                            )
                        }))
                        .cast_const();
                        if (!(tech).is_null())
                            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                        {
                            let mut bldg: *mut BuildingClass = (tech as *mut BuildingClass);
                            if ((!((*bldg).get_IsOwnedByPlayer() != 0))
                                && (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*bldg),
                                        StructType_STRUCT_POWER,
                                    )
                                }))
                                || (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*bldg),
                                        StructType_STRUCT_ADVANCED_POWER,
                                    )
                                })
                            {
                                if (((unsafe {
                                    BuildingClass::Spied_By(&raw const (*(bldg).cast_const()))
                                }) & ((1)
                                    << (((*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow_6(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_60,
                                            )))
                                            .Class,
                                        )
                                    }))
                                    .House) as i32)))
                                    != 0)
                                {
                                    (unsafe {
                                        BuildingClass::Mark(&raw mut (*bldg), MarkType_MARK_CHANGE)
                                    });
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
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
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                            cell,
                        )
                    }) && (((unsafe { HouseClass::Which_Zone_22(this, cell) }) as i32)
                        != (ZoneType_ZONE_NONE as i32))
                    {
                        let mut ok: bool = (unsafe {
                            TechnoTypeClass::Legal_Placement(&raw const (*ttype), cell)
                        });
                        if ((ok) && (!((list).is_null())))
                            && (!(unsafe {
                                MapClass::Passes_Proximity_Check(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_58,
                                    )),
                                    ttype,
                                    (*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow_6(
                                            &raw mut (*(*techno).House).Class,
                                        )
                                    }))
                                    .House,
                                    list,
                                    cell,
                                )
                            }))
                        {
                            ok = false;
                        }
                        if ok {
                            let mut dist: i32 = (unsafe {
                                let _from: u32 = (unsafe { Cell_Coord_127(cell) });
                                let _to: u32 = (unsafe { Cell_Coord_127(trycell) });
                                Distance_175(_from, _to)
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
                        let _scatter: i32 = (unsafe { Random_Pick_134(0, (*this).Radius) });
                        Coord_Scatter_182(_coord, _scatter, true)
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_NORTH as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe { Coord_Y_122((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_130(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellY as i16),
                                )
                            }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe { Coord_Y_122((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_130(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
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
                            Random_Pick_134(_low, _high)
                        });
                        Coord_Move_129(
                            _coord,
                            (((((unsafe { Random_Pick_133(DirType_DIR_N, DirType_DIR_E) }) as i32)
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
                            Cell_To_Lepton_130(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .MapCellX)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellWidth)) as i16),
                            )
                        }) - (unsafe { Coord_X_121((*this).Center) }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe {
                            Cell_To_Lepton_130(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .MapCellX)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellWidth)) as i16),
                            )
                        }) - (unsafe { Coord_X_121((*this).Center) }))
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
                            Random_Pick_134(_low, _high)
                        });
                        Coord_Move_129(
                            _coord,
                            ((unsafe { Random_Pick_133(DirType_DIR_NE, DirType_DIR_SE) }) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_SOUTH as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe {
                            Cell_To_Lepton_130(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .MapCellY)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellHeight)) as i16),
                            )
                        }) - (unsafe { Coord_Y_122((*this).Center) }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe {
                            Cell_To_Lepton_130(
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                    .MapCellY)
                                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellHeight)) as i16),
                            )
                        }) - (unsafe { Coord_Y_122((*this).Center) }))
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
                            Random_Pick_134(_low, _high)
                        });
                        Coord_Move_129(
                            _coord,
                            ((unsafe { Random_Pick_133(DirType_DIR_SE, DirType_DIR_SW) }) as i32),
                            _y,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ZoneType_ZONE_WEST as i32) => {
                    maxdist = (if ((((*this).Radius) * (3))
                        < (((unsafe { Coord_X_121((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_130(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
                                        .MapCellX as i16),
                                )
                            }))
                            - (256)))
                    {
                        (((*this).Radius) * (3))
                    } else {
                        (((unsafe { Coord_X_121((*this).Center) })
                            - (unsafe {
                                Cell_To_Lepton_130(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58))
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
                            Random_Pick_134(_low, _high)
                        });
                        Coord_Move_129(
                            _coord,
                            ((unsafe { Random_Pick_133(DirType_DIR_SW, DirType_DIR_NW) }) as i32),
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                    (unsafe { Coord_Cell_128(coord) }),
                )
            }))
        {
            if ((zone as i32) == (ZoneType_ZONE_CORE as i32)) {
                cell = (unsafe { Coord_Cell_128((*this).Center) });
            } else {
                cell = (unsafe { HouseClass::Random_Cell_In_Zone(this, ZoneType_ZONE_CORE) });
            }
        } else {
            cell = (unsafe { Coord_Cell_128(coord) });
        }
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)),
                cell,
            )
        }) {
            let mut x: i32 = (unsafe { Cell_X_123(cell) });
            let mut y: i32 = (unsafe { Cell_Y_124(cell) });
            if ((x) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellX)) {
                x = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellX;
            }
            if ((y) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellY)) {
                y = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellY;
            }
            if ((x)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellWidth)))
            {
                x = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellWidth))
                    - (1));
            }
            if ((y)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellHeight)))
            {
                y = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_58)).MapCellHeight))
                    - (1));
            }
            cell = (unsafe { XY_Cell_125(x, y) });
        }
        return (cell);
    }
pub unsafe fn Get_Ally_Flags(this: *mut Self) -> u32 {
        return (*this).Allies;
    }
pub unsafe fn Check_Pertinent_Structures(this: *mut Self) {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_98)).get_IsEarlyWin() != 0) {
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                    )
                }))
            {
                'for_body: {
                    let mut b: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                            index,
                        )
                    }));
                    if ((!(b).is_null()) && ((*b).get_IsActive() != 0)) && (((*b).House) == (this)) {
                        if ((!((*(*b).Class).get_IsWall() != 0))
                            && (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*b),
                                    StructType_STRUCT_APMINE,
                                )
                            }))
                            && (unsafe {
                                BuildingClass::operator_ne(
                                    &raw const (*b),
                                    StructType_STRUCT_AVMINE,
                                )
                            })
                        {
                            if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_98))
                                .ModernBalance))
                                || ((((unsafe {
                                    BuildingClass::operator_ne(
                                        &raw const (*b),
                                        StructType_STRUCT_SHIP_YARD,
                                    )
                                }) && (unsafe {
                                    BuildingClass::operator_ne(
                                        &raw const (*b),
                                        StructType_STRUCT_FAKE_YARD,
                                    )
                                })) && (unsafe {
                                    BuildingClass::operator_ne(
                                        &raw const (*b),
                                        StructType_STRUCT_SUB_PEN,
                                    )
                                })) && (unsafe {
                                    BuildingClass::operator_ne(
                                        &raw const (*b),
                                        StructType_STRUCT_FAKE_PEN,
                                    )
                                }))
                            {
                                if (!((*b).get_IsInLimbo() != 0)) && (((*b).Strength as i32) > (0)) {
                                    any_good_buildings = true;
                                    break 'loop_;
                                }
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
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut unit: *mut UnitClass = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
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
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
            == (GameEnum_GAME_INTERNET as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (*this).AircraftTotals = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (AircraftType_AIRCRAFT_COUNT as i32));
                __p
            };
            (*this).InfantryTotals = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (InfantryType_INFANTRY_COUNT as i32));
                __p
            };
            (*this).UnitTotals = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (UnitType_UNIT_COUNT as i32));
                __p
            };
            (*this).BuildingTotals = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
                __p
            };
            (*this).VesselTotals = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (VesselType_VESSEL_COUNT as i32));
                __p
            };
            (*this).DestroyedAircraft = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (AircraftType_AIRCRAFT_COUNT as i32));
                __p
            };
            (*this).DestroyedInfantry = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (InfantryType_INFANTRY_COUNT as i32));
                __p
            };
            (*this).DestroyedUnits = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (UnitType_UNIT_COUNT as i32));
                __p
            };
            (*this).DestroyedBuildings = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
                __p
            };
            (*this).DestroyedVessels = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (VesselType_VESSEL_COUNT as i32));
                __p
            };
            (*this).CapturedBuildings = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (StructType_STRUCT_COUNT as i32));
                __p
            };
            (*this).TotalCrates = {
                let mut __p: *mut UnitTrackerClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                UnitTrackerClass::construct_1(__p, (CrateType_CRATE_COUNT as i32));
                __p
            };
        } else {
            (*this).AircraftTotals = std::ptr::null_mut();
            (*this).InfantryTotals = std::ptr::null_mut();
            (*this).UnitTotals = std::ptr::null_mut();
            (*this).BuildingTotals = std::ptr::null_mut();
            (*this).VesselTotals = std::ptr::null_mut();
            (*this).DestroyedAircraft = std::ptr::null_mut();
            (*this).DestroyedInfantry = std::ptr::null_mut();
            (*this).DestroyedUnits = std::ptr::null_mut();
            (*this).DestroyedBuildings = std::ptr::null_mut();
            (*this).DestroyedVessels = std::ptr::null_mut();
            (*this).CapturedBuildings = std::ptr::null_mut();
            (*this).TotalCrates = std::ptr::null_mut();
        }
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
        if !((*this).VesselTotals).is_null() {
            {
                let mut __p = (*this).VesselTotals;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).VesselTotals = std::ptr::null_mut();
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
        if !((*this).DestroyedVessels).is_null() {
            {
                let mut __p = (*this).DestroyedVessels;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).DestroyedVessels = std::ptr::null_mut();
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
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildChoice_135_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildChoice_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildChoice_135_SyncCell<T> {}
unsafe impl<T> Send for BuildChoice_135_SyncCell<T> {}

unsafe fn __static_init_BuildChoice_135() -> BuildChoice_135_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_> {
    BuildChoice_135_SyncCell(unsafe {
        {
            let mut __v: TFixedIHeapClass_HouseClass_BuildChoiceClass_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static BuildChoice_135: std::sync::OnceLock<BuildChoice_135_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildChoice_135_get() -> &'static TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    &BuildChoice_135.get_or_init(|| unsafe { __static_init_BuildChoice_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildChoice_135_get_mut() -> &'static mut TFixedIHeapClass_HouseClass_BuildChoiceClass_ {
    let cell = BuildChoice_135.get_or_init(|| unsafe { __static_init_BuildChoice_135() });
    &mut (*(cell as *const BuildChoice_135_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_> as *mut BuildChoice_135_SyncCell<TFixedIHeapClass_HouseClass_BuildChoiceClass_>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _val_153_SyncCell<T>(T);
impl<T> std::ops::Deref for _val_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _val_153_SyncCell<T> {}
unsafe impl<T> Send for _val_153_SyncCell<T> {}

unsafe fn __static_init__val_153() -> _val_153_SyncCell<[i32; 9]> {
    _val_153_SyncCell(unsafe {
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
pub static _val_153: std::sync::OnceLock<_val_153_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _val_153_get() -> &'static [i32; 9] {
    &_val_153.get_or_init(|| unsafe { __static_init__val_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _val_153_get_mut() -> &'static mut [i32; 9] {
    let cell = _val_153.get_or_init(|| unsafe { __static_init__val_153() });
    &mut (*(cell as *const _val_153_SyncCell<[i32; 9]> as *mut _val_153_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _thr_154_SyncCell<T>(T);
impl<T> std::ops::Deref for _thr_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _thr_154_SyncCell<T> {}
unsafe impl<T> Send for _thr_154_SyncCell<T> {}

unsafe fn __static_init__thr_154() -> _thr_154_SyncCell<[i32; 9]> {
    _thr_154_SyncCell(unsafe {  [2, 1, 2, 1, 0, 1, 2, 1, 2]
    })
}

/// The static, initialised exactly once.
pub static _thr_154: std::sync::OnceLock<_thr_154_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _thr_154_get() -> &'static [i32; 9] {
    &_thr_154.get_or_init(|| unsafe { __static_init__thr_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _thr_154_get_mut() -> &'static mut [i32; 9] {
    let cell = _thr_154.get_or_init(|| unsafe { __static_init__thr_154() });
    &mut (*(cell as *const _thr_154_SyncCell<[i32; 9]> as *mut _thr_154_SyncCell<[i32; 9]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_173 {
    pub AntiAir: i32,
    pub AntiArmor: i32,
    pub AntiInfantry: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _zones_174_SyncCell<T>(T);
impl<T> std::ops::Deref for _zones_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _zones_174_SyncCell<T> {}
unsafe impl<T> Send for _zones_174_SyncCell<T> {}

unsafe fn __static_init__zones_174() -> _zones_174_SyncCell<[ZoneType; 5]> {
    _zones_174_SyncCell(unsafe {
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
pub static _zones_174: std::sync::OnceLock<_zones_174_SyncCell<[ZoneType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _zones_174_get() -> &'static [ZoneType; 5] {
    &_zones_174.get_or_init(|| unsafe { __static_init__zones_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _zones_174_get_mut() -> &'static mut [ZoneType; 5] {
    let cell = _zones_174.get_or_init(|| unsafe { __static_init__zones_174() });
    &mut (*(cell as *const _zones_174_SyncCell<[ZoneType; 5]> as *mut _zones_174_SyncCell<[ZoneType; 5]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_176 {
    pub Structure: StructType,
    pub Urgency: UrgencyType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _types_177_SyncCell<T>(T);
impl<T> std::ops::Deref for _types_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _types_177_SyncCell<T> {}
unsafe impl<T> Send for _types_177_SyncCell<T> {}

unsafe fn __static_init__types_177() -> _types_177_SyncCell<[anon_176; 10]> {
    _types_177_SyncCell(unsafe {
    [
        anon_176 {
            Structure: StructType_STRUCT_CHRONOSPHERE,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_SHIP_YARD,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_SUB_PEN,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_ADVANCED_TECH,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_FORWARD_COM,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_SOVIET_TECH,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_176 {
            Structure: StructType_STRUCT_IRON_CURTAIN,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_176 {
            Structure: StructType_STRUCT_RADAR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_176 {
            Structure: StructType_STRUCT_REPAIR,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_176 {
            Structure: StructType_STRUCT_TESLA,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _types_177: std::sync::OnceLock<_types_177_SyncCell<[anon_176; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _types_177_get() -> &'static [anon_176; 10] {
    &_types_177.get_or_init(|| unsafe { __static_init__types_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _types_177_get_mut() -> &'static mut [anon_176; 10] {
    let cell = _types_177.get_or_init(|| unsafe { __static_init__types_177() });
    &mut (*(cell as *const _types_177_SyncCell<[anon_176; 10]> as *mut _types_177_SyncCell<[anon_176; 10]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_178 {
    pub Structure: StructType,
    pub Urgency: UrgencyType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _types_179_SyncCell<T>(T);
impl<T> std::ops::Deref for _types_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _types_179_SyncCell<T> {}
unsafe impl<T> Send for _types_179_SyncCell<T> {}

unsafe fn __static_init__types_179() -> _types_179_SyncCell<[anon_178; 13]> {
    _types_179_SyncCell(unsafe {
    [
        anon_178 {
            Structure: StructType_STRUCT_CHRONOSPHERE,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_SHIP_YARD,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_SUB_PEN,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_ADVANCED_TECH,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_FORWARD_COM,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_SOVIET_TECH,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_STORAGE,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_REPAIR,
            Urgency: UrgencyType_URGENCY_LOW,
        },
        anon_178 {
            Structure: StructType_STRUCT_TESLA,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_178 {
            Structure: StructType_STRUCT_HELIPAD,
            Urgency: UrgencyType_URGENCY_MEDIUM,
        },
        anon_178 {
            Structure: StructType_STRUCT_POWER,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_178 {
            Structure: StructType_STRUCT_AIRSTRIP,
            Urgency: UrgencyType_URGENCY_HIGH,
        },
        anon_178 {
            Structure: StructType_STRUCT_CONST,
            Urgency: UrgencyType_URGENCY_CRITICAL,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _types_179: std::sync::OnceLock<_types_179_SyncCell<[anon_178; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _types_179_get() -> &'static [anon_178; 13] {
    &_types_179.get_or_init(|| unsafe { __static_init__types_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _types_179_get_mut() -> &'static mut [anon_178; 13] {
    let cell = _types_179.get_or_init(|| unsafe { __static_init__types_179() });
    &mut (*(cell as *const _types_179_SyncCell<[anon_178; 13]> as *mut _types_179_SyncCell<[anon_178; 13]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_180 {
    pub Type: InfantryType,
    pub Value: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Pipe;
#[derive(Clone, Copy, Default)]
pub struct WeaponTypeClass;
#[derive(Clone, Copy, Default)]
pub struct Straw;
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_16_get();
    *BuildChoice_135_get();
}
