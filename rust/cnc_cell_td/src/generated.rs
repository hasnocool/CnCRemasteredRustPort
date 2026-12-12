use std::ffi::{c_char, c_void};

pub static mut Frame_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_47: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_49: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut BuildLevel_50: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_52: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_62: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerHouses_72: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerCount_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Logic_85: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_88: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut StoppingCoordAbs_91: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_92: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_96: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Anims_105: std::cell::LazyCell<DynamicVectorClass_AnimClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_107: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_108: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_109: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_110: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_113: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_111: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TemplateTypes_114: std::cell::LazyCell<[TemplateTypeClass; 216]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SmudgeTypes_115: std::cell::LazyCell<[SmudgeTypeClass; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CellTriggers_116: std::cell::LazyCell<[*mut TriggerClass; 4096]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 4096]);
pub static mut AdjacentCell_117: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-64, -63, 1, 65, 64, 63, -1, -65]);
pub static mut CrateCount_118: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CrateMaker_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CrateTimer_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Debug_Icon_121: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Threat_122: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut FontXSpacing_123: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut IsTheaterShape_134: std::cell::LazyCell<bool> =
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
pub type LayerType = c_char;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ANIMATION_STAGES_27_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIMATION_STAGES_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIMATION_STAGES_27_SyncCell<T> {}
unsafe impl<T> Send for ANIMATION_STAGES_27_SyncCell<T> {}

unsafe fn __static_init_ANIMATION_STAGES_27() -> ANIMATION_STAGES_27_SyncCell<i32> {
    ANIMATION_STAGES_27_SyncCell(unsafe {  102
    })
}

/// The static, initialised exactly once.
pub static ANIMATION_STAGES_27: std::sync::OnceLock<ANIMATION_STAGES_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIMATION_STAGES_27_get() -> &'static i32 {
    &ANIMATION_STAGES_27.get_or_init(|| unsafe { __static_init_ANIMATION_STAGES_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIMATION_STAGES_27_get_mut() -> &'static mut i32 {
    let cell = ANIMATION_STAGES_27.get_or_init(|| unsafe { __static_init_ANIMATION_STAGES_27() });
    &mut (*(cell as *const ANIMATION_STAGES_27_SyncCell<i32> as *mut ANIMATION_STAGES_27_SyncCell<i32>)).0
}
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
pub unsafe fn operator_add_28(mut a: DirType, mut b: FacingClass) -> DirType {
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage_RadioClass: RadioMessageType,
    pub Radio_RadioClass: *mut RadioClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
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
#[derive(Copy, Clone)]
pub struct FlyClass {
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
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
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0);
        (&raw mut (*this).TryTryAgain).write(0);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BACKUP_INTO_REFINERY_30_SyncCell<T>(T);
impl<T> std::ops::Deref for BACKUP_INTO_REFINERY_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BACKUP_INTO_REFINERY_30_SyncCell<T> {}
unsafe impl<T> Send for BACKUP_INTO_REFINERY_30_SyncCell<T> {}

unsafe fn __static_init_BACKUP_INTO_REFINERY_30() -> BACKUP_INTO_REFINERY_30_SyncCell<i32> {
    BACKUP_INTO_REFINERY_30_SyncCell(unsafe {  64
    })
}

/// The static, initialised exactly once.
pub static BACKUP_INTO_REFINERY_30: std::sync::OnceLock<BACKUP_INTO_REFINERY_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BACKUP_INTO_REFINERY_30_get() -> &'static i32 {
    &BACKUP_INTO_REFINERY_30.get_or_init(|| unsafe { __static_init_BACKUP_INTO_REFINERY_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BACKUP_INTO_REFINERY_30_get_mut() -> &'static mut i32 {
    let cell = BACKUP_INTO_REFINERY_30.get_or_init(|| unsafe { __static_init_BACKUP_INTO_REFINERY_30() });
    &mut (*(cell as *const BACKUP_INTO_REFINERY_30_SyncCell<i32> as *mut BACKUP_INTO_REFINERY_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OUT_OF_REFINERY_31_SyncCell<T>(T);
impl<T> std::ops::Deref for OUT_OF_REFINERY_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OUT_OF_REFINERY_31_SyncCell<T> {}
unsafe impl<T> Send for OUT_OF_REFINERY_31_SyncCell<T> {}

unsafe fn __static_init_OUT_OF_REFINERY_31() -> OUT_OF_REFINERY_31_SyncCell<i32> {
    OUT_OF_REFINERY_31_SyncCell(unsafe {  65
    })
}

/// The static, initialised exactly once.
pub static OUT_OF_REFINERY_31: std::sync::OnceLock<OUT_OF_REFINERY_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_REFINERY_31_get() -> &'static i32 {
    &OUT_OF_REFINERY_31.get_or_init(|| unsafe { __static_init_OUT_OF_REFINERY_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_REFINERY_31_get_mut() -> &'static mut i32 {
    let cell = OUT_OF_REFINERY_31.get_or_init(|| unsafe { __static_init_OUT_OF_REFINERY_31() });
    &mut (*(cell as *const OUT_OF_REFINERY_31_SyncCell<i32> as *mut OUT_OF_REFINERY_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OUT_OF_WEAPON_FACTORY_32_SyncCell<T>(T);
impl<T> std::ops::Deref for OUT_OF_WEAPON_FACTORY_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OUT_OF_WEAPON_FACTORY_32_SyncCell<T> {}
unsafe impl<T> Send for OUT_OF_WEAPON_FACTORY_32_SyncCell<T> {}

unsafe fn __static_init_OUT_OF_WEAPON_FACTORY_32() -> OUT_OF_WEAPON_FACTORY_32_SyncCell<i32> {
    OUT_OF_WEAPON_FACTORY_32_SyncCell(unsafe {  66
    })
}

/// The static, initialised exactly once.
pub static OUT_OF_WEAPON_FACTORY_32: std::sync::OnceLock<OUT_OF_WEAPON_FACTORY_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_WEAPON_FACTORY_32_get() -> &'static i32 {
    &OUT_OF_WEAPON_FACTORY_32.get_or_init(|| unsafe { __static_init_OUT_OF_WEAPON_FACTORY_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_WEAPON_FACTORY_32_get_mut() -> &'static mut i32 {
    let cell = OUT_OF_WEAPON_FACTORY_32.get_or_init(|| unsafe { __static_init_OUT_OF_WEAPON_FACTORY_32() });
    &mut (*(cell as *const OUT_OF_WEAPON_FACTORY_32_SyncCell<i32> as *mut OUT_OF_WEAPON_FACTORY_32_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DriveClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
#[derive(Copy, Clone)]
pub struct TarComClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
pub struct UnitClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
    pub SaveLoadPadding: [u8; 28],
}
#[repr(C)]
#[derive(Clone)]
pub struct InfantryClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding_TechnoClass: [u8; 16],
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
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding: [u8; 32],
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
    pub IsFlammable: u32,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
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
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Class: *const TerrainTypeClass,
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
    pub IsWallDestroyer: u32,
    pub IsWoodDestroyer: u32,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding: [u8; 24],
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding: [u8; 32],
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding_AbstractClass: [u8; 8],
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
    pub SaveLoadPadding: [u8; 32],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ACTION_WINLOSE_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ACTION_WINLOSE_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ACTION_WINLOSE_34_SyncCell<T> {}
unsafe impl<T> Send for ACTION_WINLOSE_34_SyncCell<T> {}

unsafe fn __static_init_ACTION_WINLOSE_34() -> ACTION_WINLOSE_34_SyncCell<i32> {
    ACTION_WINLOSE_34_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ACTION_WINLOSE_34: std::sync::OnceLock<ACTION_WINLOSE_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ACTION_WINLOSE_34_get() -> &'static i32 {
    &ACTION_WINLOSE_34.get_or_init(|| unsafe { __static_init_ACTION_WINLOSE_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ACTION_WINLOSE_34_get_mut() -> &'static mut i32 {
    let cell = ACTION_WINLOSE_34.get_or_init(|| unsafe { __static_init_ACTION_WINLOSE_34() });
    &mut (*(cell as *const ACTION_WINLOSE_34_SyncCell<i32> as *mut ACTION_WINLOSE_34_SyncCell<i32>)).0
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
    pub BuildupData: *const c_void,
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
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_108))
            [(type_ as i32) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STEP_COUNT_36_SyncCell<T>(T);
impl<T> std::ops::Deref for STEP_COUNT_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STEP_COUNT_36_SyncCell<T> {}
unsafe impl<T> Send for STEP_COUNT_36_SyncCell<T> {}

unsafe fn __static_init_STEP_COUNT_36() -> STEP_COUNT_36_SyncCell<i32> {
    STEP_COUNT_36_SyncCell(unsafe {  28
    })
}

/// The static, initialised exactly once.
pub static STEP_COUNT_36: std::sync::OnceLock<STEP_COUNT_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STEP_COUNT_36_get() -> &'static i32 {
    &STEP_COUNT_36.get_or_init(|| unsafe { __static_init_STEP_COUNT_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STEP_COUNT_36_get_mut() -> &'static mut i32 {
    let cell = STEP_COUNT_36.get_or_init(|| unsafe { __static_init_STEP_COUNT_36() });
    &mut (*(cell as *const STEP_COUNT_36_SyncCell<i32> as *mut STEP_COUNT_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FULL_LOAD_CREDITS_37_SyncCell<T>(T);
impl<T> std::ops::Deref for FULL_LOAD_CREDITS_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FULL_LOAD_CREDITS_37_SyncCell<T> {}
unsafe impl<T> Send for FULL_LOAD_CREDITS_37_SyncCell<T> {}

unsafe fn __static_init_FULL_LOAD_CREDITS_37() -> FULL_LOAD_CREDITS_37_SyncCell<i32> {
    FULL_LOAD_CREDITS_37_SyncCell(unsafe {  700
    })
}

/// The static, initialised exactly once.
pub static FULL_LOAD_CREDITS_37: std::sync::OnceLock<FULL_LOAD_CREDITS_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FULL_LOAD_CREDITS_37_get() -> &'static i32 {
    &FULL_LOAD_CREDITS_37.get_or_init(|| unsafe { __static_init_FULL_LOAD_CREDITS_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FULL_LOAD_CREDITS_37_get_mut() -> &'static mut i32 {
    let cell = FULL_LOAD_CREDITS_37.get_or_init(|| unsafe { __static_init_FULL_LOAD_CREDITS_37() });
    &mut (*(cell as *const FULL_LOAD_CREDITS_37_SyncCell<i32> as *mut FULL_LOAD_CREDITS_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TIBERIUM_STEP_38_SyncCell<T>(T);
impl<T> std::ops::Deref for TIBERIUM_STEP_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TIBERIUM_STEP_38_SyncCell<T> {}
unsafe impl<T> Send for TIBERIUM_STEP_38_SyncCell<T> {}

unsafe fn __static_init_TIBERIUM_STEP_38() -> TIBERIUM_STEP_38_SyncCell<i32> {
    TIBERIUM_STEP_38_SyncCell(unsafe {  25
    })
}

/// The static, initialised exactly once.
pub static TIBERIUM_STEP_38: std::sync::OnceLock<TIBERIUM_STEP_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TIBERIUM_STEP_38_get() -> &'static i32 {
    &TIBERIUM_STEP_38.get_or_init(|| unsafe { __static_init_TIBERIUM_STEP_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TIBERIUM_STEP_38_get_mut() -> &'static mut i32 {
    let cell = TIBERIUM_STEP_38.get_or_init(|| unsafe { __static_init_TIBERIUM_STEP_38() });
    &mut (*(cell as *const TIBERIUM_STEP_38_SyncCell<i32> as *mut TIBERIUM_STEP_38_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
impl AircraftTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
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
    pub Type: AnimType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    pub Type: BulletType,
    pub Warhead: WarheadType,
    pub IsAntiAircraft: u32,
    pub IsDropping: u32,
    pub MaxSpeed: MPHType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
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
    pub Type: TemplateType,
    pub Land: LandType,
    pub AltLand: LandType,
    pub AltIcons: *const c_char,
    pub Width: i32,
}
impl TemplateTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_114))
            [(type_ as i32) as usize]);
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
    pub IsBib: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    pub IsTheater: u32,
    pub IsWall: u32,
    pub Type: OverlayType,
    pub IsCrate: u32,
    pub IsWooden: u32,
    pub FullName: i32,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
}
impl OverlayTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_113))
            [(type_ as i32) as usize]);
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
pub struct DynamicVectorClass_AnimClass_ptr_ {
    Items: [*mut AnimClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_AnimClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut AnimClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_AnimClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_AnimClass_ptr_ {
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
pub struct DisplayClass {}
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
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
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
    pub IsTargettingMode: u32,
    pub IsSellMode: u32,
    pub FadingLight: [u8; 256],
    pub FadingShade: *mut u8,
    pub Layer: [MapClass_LayerRecorder; 3],
    pub UnitShadow: *const c_void,
    pub Cells: *mut CellClass,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TransIconset: *const c_void,
    pub ProximityCheck: bool,
    pub SaveLoadPadding: [u8; 1024],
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
#[derive(Clone)]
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
    pub CostBias: f32,
    pub Edge: SourceType,
    pub IsCivEvacuated: u32,
    pub IQ: i32,
    pub FlagHome: i16,
    pub IsBaseBuilding: u32,
    pub IsVisionary: u32,
    pub AirStrike: SuperClass,
    pub NukeStrike: SuperClass,
    pub IonCannon: SuperClass,
    pub TotalCrates: *mut UnitTrackerClass,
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRIMARY_43_SyncCell<T>(T);
impl<T> std::ops::Deref for PRIMARY_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRIMARY_43_SyncCell<T> {}
unsafe impl<T> Send for PRIMARY_43_SyncCell<T> {}

unsafe fn __static_init_PRIMARY_43() -> PRIMARY_43_SyncCell<i32> {
    PRIMARY_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PRIMARY_43: std::sync::OnceLock<PRIMARY_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_43_get() -> &'static i32 {
    &PRIMARY_43.get_or_init(|| unsafe { __static_init_PRIMARY_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_43_get_mut() -> &'static mut i32 {
    let cell = PRIMARY_43.get_or_init(|| unsafe { __static_init_PRIMARY_43() });
    &mut (*(cell as *const PRIMARY_43_SyncCell<i32> as *mut PRIMARY_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARCHIVE_44_SyncCell<T>(T);
impl<T> std::ops::Deref for ARCHIVE_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARCHIVE_44_SyncCell<T> {}
unsafe impl<T> Send for ARCHIVE_44_SyncCell<T> {}

unsafe fn __static_init_ARCHIVE_44() -> ARCHIVE_44_SyncCell<i32> {
    ARCHIVE_44_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static ARCHIVE_44: std::sync::OnceLock<ARCHIVE_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_44_get() -> &'static i32 {
    &ARCHIVE_44.get_or_init(|| unsafe { __static_init_ARCHIVE_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_44_get_mut() -> &'static mut i32 {
    let cell = ARCHIVE_44.get_or_init(|| unsafe { __static_init_ARCHIVE_44() });
    &mut (*(cell as *const ARCHIVE_44_SyncCell<i32> as *mut ARCHIVE_44_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SELL_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SELL_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SELL_45_SyncCell<T> {}
unsafe impl<T> Send for SELL_45_SyncCell<T> {}

unsafe fn __static_init_SELL_45() -> SELL_45_SyncCell<i32> {
    SELL_45_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static SELL_45: std::sync::OnceLock<SELL_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SELL_45_get() -> &'static i32 {
    &SELL_45.get_or_init(|| unsafe { __static_init_SELL_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SELL_45_get_mut() -> &'static mut i32 {
    let cell = SELL_45.get_or_init(|| unsafe { __static_init_SELL_45() });
    &mut (*(cell as *const SELL_45_SyncCell<i32> as *mut SELL_45_SyncCell<i32>)).0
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
pub type WaypointEnum = u8;
pub const WaypointEnum_WAYPT_HOME: WaypointEnum = 26;
pub const WaypointEnum_WAYPT_REINF: WaypointEnum = 27;
pub const WaypointEnum_WAYPT_COUNT: WaypointEnum = 28;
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
    pub Color: i32,
    pub Cost: [u8; 16],
    pub Build: bool,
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
pub unsafe fn Coord_X_124(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_125(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_126(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_127(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_128(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_129(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_130(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_126(cell) });
        let _y: i32 = (unsafe { Cell_Y_127(cell) });
        XY_Coord_129(_x, _y)
    });
}
pub unsafe fn Coord_Cell_131(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_132(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_124(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_125(coord) }) + (y));
        XY_Coord_129(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_133(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn XYP_COORD_141(mut x: i32, mut y: i32) -> u32 {
    return ((((x) as u32) << (16)) | (((y) as u32) & (65535_u32)));
}
pub unsafe fn Is_Target_Building_144(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_BUILDING as i32));
}
pub unsafe fn Coord_Sub_145(mut coord1: u32, mut coord2: u32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_124(coord1) }) - (unsafe { Coord_X_124(coord2) }));
        let _y: i32 = ((unsafe { Coord_Y_125(coord1) }) - (unsafe { Coord_Y_125(coord2) }));
        XY_Coord_129(_x, _y)
    });
}
pub unsafe fn XYPixel_Coord_146(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        XY_Coord_129(
            ((((x as i32) * (256 as i32)) / (24 as i32)) as i32),
            ((((y as i32) * (256 as i32)) / (24 as i32)) as i32),
        )
    });
}
pub unsafe fn Random_Pick_147(mut low: OverlayType, mut high: OverlayType) -> OverlayType {
    return (low);
}
pub unsafe fn Random_Pick_148(mut low: UnitType, mut high: UnitType) -> UnitType {
    return (low);
}
pub unsafe fn Random_Pick_149(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type ConcreteEnum = c_char;
pub const ConcreteEnum_C_NONE: ConcreteEnum = -1;
pub const ConcreteEnum_C_LEFT: ConcreteEnum = 0;
pub const ConcreteEnum_C_RIGHT: ConcreteEnum = 1;
pub const ConcreteEnum_C_RIGHT_UPDOWN: ConcreteEnum = 2;
pub const ConcreteEnum_C_LEFT_UPDOWN: ConcreteEnum = 3;
pub const ConcreteEnum_C_UP_RIGHT: ConcreteEnum = 4;
pub const ConcreteEnum_C_UP_LEFT: ConcreteEnum = 5;
pub const ConcreteEnum_C_DOWN_RIGHT: ConcreteEnum = 6;
pub const ConcreteEnum_C_DOWN_LEFT: ConcreteEnum = 7;
pub const ConcreteEnum_C_RIGHT_DOWN: ConcreteEnum = 8;
pub const ConcreteEnum_C_LEFT_DOWN: ConcreteEnum = 9;
pub const ConcreteEnum_C_RIGHT_UP: ConcreteEnum = 10;
pub const ConcreteEnum_C_LEFT_UP: ConcreteEnum = 11;
pub const ConcreteEnum_C_UPDOWN_RIGHT: ConcreteEnum = 12;
pub const ConcreteEnum_C_UPDOWN_LEFT: ConcreteEnum = 13;
pub unsafe fn operator_bitor_150(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub unsafe fn Pixel_To_Lepton_151(mut pixel: i32) -> i32 {
    return (((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24));
}
pub unsafe fn Coord_Mid_152(mut coord1: u32, mut coord2: u32) -> u32 {
    return (unsafe {
        let _x: i32 =
            (((unsafe { Coord_X_124(coord1) }) + (unsafe { Coord_X_124(coord2) })) >> (1));
        let _y: i32 =
            (((unsafe { Coord_Y_125(coord1) }) + (unsafe { Coord_Y_125(coord2) })) >> (1));
        XY_Coord_129(_x, _y)
    });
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

impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107))
            [(house as i32) as usize]);
    }
}

impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_115))
            [(type_ as i32) as usize]);
    }
}
impl AnimClass {
    pub unsafe fn to_AnimType_3(this: *const Self) -> AnimType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            AnimType_ANIM_NONE
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_154 {
    /// Packed bitfields: Center bits 0..1, NW bits 1..2, NE bits 2..3, SW bits 3..4, SE bits 4..5, Vehicle bits 5..6, Monolith bits 6..7, Building bits 7..8.
    pub Bits: u32,
}

impl anon_154 {
    #[inline]
    pub fn get_Center(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Center(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_NW(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_NW(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_NE(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_NE(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_SW(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_SW(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_SE(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_SE(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_Vehicle(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Vehicle(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_Monolith(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Monolith(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_Building(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Building(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_153 {
    pub Occupy: anon_154,
    pub Composite: u8,
}
impl Default for anon_153 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]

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
    pub Flag: anon_153,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub SaveLoadPadding: [u8; 28],
}
impl CellClass {
pub unsafe fn operator_eq(this: *const Self, cell: *const CellClass) -> i32 {
        return (((cell) == (this)) as i32);
    }
pub unsafe fn Is_Spot_Free(this: *const Self, mut spot_index: i32) -> bool {
        return (!((((*this).Flag.Composite as i32) & ((1) << (spot_index))) != 0));
    }
pub unsafe fn Free_Spot(this: *const Self) -> u32 {
        return (unsafe {
            let _coord: u32 = (unsafe { CellClass::Cell_Coord(this) });
            CellClass::Closest_Free_Spot(this, _coord, false)
        });
    }
pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe { As_Target_155((unsafe { CellClass::Cell_Number(this) })) });
    }
pub unsafe fn Adjacent_Cell_13(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        return ((unsafe {
            CellClass::Adjacent_Cell_12(&raw const (*(this as *const CellClass)), face)
        }) as *mut CellClass);
    }
pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return (if (((*this).OverrideLand as i32) != (LandType_LAND_COUNT as i32)) {
            (*this).OverrideLand
        } else {
            (*this).Land
        });
    }
pub unsafe fn operator_ne(this: *const Self, _a0: *const CellClass) -> i32 {
        return 0;
    }
pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = ((unsafe { CellClass::Cell_Number(this) }) as i32);
        if ((num) < (0)) || ((num) > (4095)) {
            (unsafe { Validate_Error_156(c"CELL".as_ptr()) });
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Cell_Color(this: *const Self, mut override_: bool) -> i32 {
        (unsafe { CellClass::Validate(this) });
        let mut object: *mut BuildingClass = (unsafe { CellClass::Cell_Building(this) });
        if !(object).is_null() {
            return (((*(*(*object).House).Class).Color) as i32);
        }
        if override_ {
            return ((ColorType_TBLACK) as i32);
        }
        return ((*(unsafe {
            GroundTypeRecorder::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_92)),
                ((unsafe { CellClass::Land_Type(this) }) as i32),
            )
        }))
        .Color);
    }
pub unsafe fn Cell_Techno(this: *const Self, mut x: i32, mut y: i32) -> *mut TechnoClass {
        (unsafe { CellClass::Validate(this) });
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut click: u32 = 0_u32;
        let mut close: *mut TechnoClass = std::ptr::null_mut();
        let mut distance: i32 = 0;
        click = (unsafe {
            let _x: i32 = (unsafe { Pixel_To_Lepton_151(x) });
            let _y: i32 = (unsafe { Pixel_To_Lepton_151(y) });
            XY_Coord_129(_x, _y)
        });
        if !(unsafe { CellClass::Cell_Occupier(this) }).is_null() {
            object = (unsafe { CellClass::Cell_Occupier(this) });
            'loop_: while (!(object).is_null()) && ((*object).IsActive != 0) {
                if (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }) {
                    let mut coord: u32 = 0_u32;
                    let mut dist: i32 = 0_i32;
                    coord = ((((unsafe {
                        ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                    }) as i64)
                        & (16711935_i64)) as u32);
                    dist = (unsafe { Distance_157(coord, click) });
                    if (!(!(close).is_null())) || ((dist) < (distance)) {
                        close = (object as *mut TechnoClass);
                        distance = dist;
                    }
                }
                object = (*object).Next;
            }
        }
        return (close);
    }
pub unsafe fn Cell_Find_Object(this: *const Self, mut rtti: RTTIType) -> *mut ObjectClass {
        (unsafe { CellClass::Validate(this) });
        let mut object: *mut ObjectClass = (unsafe { CellClass::Cell_Occupier(this) });
        'loop_: while (!(object).is_null()) && ((*object).IsActive != 0) {
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (rtti as i32))
            {
                return (object);
            }
            object = (*object).Next;
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (unsafe { CellClass::Validate(this) });
        return ((unsafe { CellClass::Cell_Find_Object(this, RTTIType_RTTI_BUILDING) })
            as *mut BuildingClass);
    }
pub unsafe fn Cell_Terrain(this: *const Self) -> *mut TerrainClass {
        (unsafe { CellClass::Validate(this) });
        return ((unsafe { CellClass::Cell_Find_Object(this, RTTIType_RTTI_TERRAIN) })
            as *mut TerrainClass);
    }
pub unsafe fn Cell_Object(this: *const Self, mut x: i32, mut y: i32) -> *mut ObjectClass {
        (unsafe { CellClass::Validate(this) });
        let mut ptr: *mut ObjectClass = std::ptr::null_mut();
        ptr = (unsafe { CellClass::Cell_Find_Object(this, RTTIType_RTTI_AIRCRAFT) });
        if !(ptr).is_null() {
            return (ptr);
        }
        ptr = ((unsafe { CellClass::Cell_Techno(this, x, y) }) as *mut ObjectClass);
        if !(ptr).is_null() {
            return (ptr);
        }
        ptr = ((unsafe { CellClass::Cell_Terrain(this) }) as *mut ObjectClass);
        if !(ptr).is_null() {
            return (ptr);
        }
        return (ptr);
    }
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut cell: i16 = (unsafe { CellClass::Cell_Number((this).cast_const()) });
        if (unsafe {
            MapClass::In_View(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                cell,
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                    cell,
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                    cell,
                )
            });
            if !(unsafe { CellClass::Cell_Occupier((this).cast_const()) }).is_null() {
                let mut optr: *mut ObjectClass =
                    (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
                'loop_: while !(optr).is_null() {
                    if ((*optr).IsActive != 0) {
                        (unsafe { ObjectClass::Mark(&raw mut (*optr), MarkType_MARK_CHANGE) });
                    }
                    optr = (*optr).Next;
                }
            }
            {
                let mut index: i32 = 0;
                'loop_: while ((index as usize)
                    < ((::std::mem::size_of::<[*mut ObjectClass; 3]>() as usize)
                        .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
                {
                    'for_body: {
                        if !((*this).Overlapper[(index) as usize]).is_null() {
                            if !((*(*this).Overlapper[(index) as usize]).IsActive != 0) {
                                (*this).Overlapper[(index) as usize] = std::ptr::null_mut();
                            } else {
                                (unsafe {
                                    ObjectClass::Mark(
                                        &raw mut (*(*this).Overlapper[(index) as usize]),
                                        MarkType_MARK_CHANGE,
                                    )
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Is_Generally_Clear(this: *const Self, mut ignore_cloaked: bool) -> bool {
        (unsafe { CellClass::Validate(this) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_51)) != 0) {
            return (true);
        }
        if (((*this).Flag.Composite != 0) || ((*this).IsFlagged != 0))
            || (!(unsafe { CellClass::Cell_Occupier(this) }).is_null())
        {
            if (!(ignore_cloaked))
                || (((!(unsafe { CellClass::Cell_Occupier(this) }).is_null())
                    && (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(unsafe { CellClass::Cell_Occupier(this) }).cast_const()),
                        )
                    }))
                    && (((*((unsafe { CellClass::Cell_Occupier(this) }) as *mut TechnoClass)).Cloak
                        as i32)
                        != (CloakType_CLOAKED as i32)))
            {
                return (false);
            }
        }
        if ((((*this).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32))
            && ((*(unsafe { SmudgeTypeClass::As_Reference((*this).Smudge) })).IsBib != 0))
            && (((*this).Owner as i32) != (HousesType_HOUSE_NONE as i32))
        {
            return (false);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
            && ((((*this).Overlay as i32) == (OverlayType_OVERLAY_FLAG_SPOT as i32))
                || ((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).IsWall != 0))
        {
            return (false);
        }
        return ((*(unsafe {
            GroundTypeRecorder::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_92)),
                ((unsafe { CellClass::Land_Type(this) }) as i32),
            )
        }))
        .Build);
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            (*this).Land = (*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).Land;
            if (((*this).Land as i32) != (LandType_LAND_CLEAR as i32)) {
                return;
            }
        }
        if (((*this).TType as i32) != (TemplateType_TEMPLATE_NONE as i32)) {
            let mut ttype: *const TemplateTypeClass =
                (unsafe { TemplateTypeClass::As_Reference((*this).TType) });
            let mut ptr: *const c_char = (*ttype).AltIcons;
            if !(ptr).is_null() {
                let mut icon: i32 = ((*this).TIcon as i32);
                'loop_: while (((*ptr) as i32) != (-1_i32)) {
                    if ((icon) == ((*ptr.postfix_inc()) as i32)) {
                        (*this).Land = (*ttype).AltLand;
                        return;
                    }
                }
            }
            (*this).Land = (*ttype).Land;
            return;
        }
        (*this).Land =
            (*(unsafe { TemplateTypeClass::As_Reference(TemplateType_TEMPLATE_CLEAR1) })).Land;
    }
pub unsafe fn Occupy_Down(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut optr: *mut ObjectClass = std::ptr::null_mut();
        if !(unsafe { CellClass::Cell_Occupier((this).cast_const()) }).is_null() {
            optr = (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
            'loop_: while !(optr).is_null() {
                if ((optr) == (object)) {
                    return;
                }
                if !(!((*optr).Next).is_null()) {
                    break;
                }
                optr = (*optr).Next;
            }
        }
        optr = (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
        (*object).Next = optr;
        (*this).OccupierPtr = object;
        (unsafe {
            MapClass::Radar_Pixel(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((*this).IsVisible != 0)
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                    != (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    ObjectClass::Revealed(
                        &raw mut (*object),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_49)),
                    )
                });
            }
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_76)))
                {
                    'for_body: {
                        let mut house_type: HousesType =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_72))
                                [(i) as usize];
                        if (unsafe { CellClass::Is_Visible_62((this).cast_const(), house_type) }) {
                            let mut house: *mut HouseClass =
                                (unsafe { HouseClass::As_Pointer(house_type) });
                            (unsafe { ObjectClass::Revealed(&raw mut (*object), house) });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*this).Flag.Occupy.set_Building( (true as u32));
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    (*this).Flag.Occupy.set_Vehicle( (true as u32));
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    (*this).Flag.Occupy.set_Monolith( (true as u32));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Occupy_Up(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut optr: *mut ObjectClass = std::ptr::null_mut();
        if !(unsafe { CellClass::Cell_Occupier((this).cast_const()) }).is_null() {
            optr = (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
        }
        if ((optr) == (object)) {
            (*this).OccupierPtr = (*object).Next;
            (*object).Next = std::ptr::null_mut();
        } else {
            'loop_: while !(optr).is_null() {
                if (((*optr).Next) == (object)) {
                    (*optr).Next = (*object).Next;
                    (*object).Next = std::ptr::null_mut();
                    break;
                }
                if !(!((*optr).Next).is_null()) {
                    break;
                }
                optr = (*optr).Next;
            }
        }
        (unsafe {
            MapClass::Radar_Pixel(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        });
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*this).Flag.Occupy.set_Building( (false as u32));
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    (*this).Flag.Occupy.set_Vehicle( (false as u32));
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    (*this).Flag.Occupy.set_Monolith( (false as u32));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Overlap_Down(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut ptr: *mut *mut ObjectClass = std::ptr::null_mut();
        if !(!(object).is_null()) {
            return;
        }
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index as usize)
            < ((::std::mem::size_of::<[*mut ObjectClass; 3]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
        {
            'for_body: {
                if (((*this).Overlapper[(index) as usize]) == (object)) {
                    return;
                }
                if !(!((*this).Overlapper[(index) as usize]).is_null()) {
                    ptr = (&mut (*this).Overlapper[(index) as usize] as *mut *mut ObjectClass);
                }
            }
            index.postfix_inc();
        }
        if (!(!(ptr).is_null()))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            index = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[*mut ObjectClass; 3]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
            {
                'for_body: {
                    'switch: {
                        match {
                            ((unsafe {
                                AbstractClass::What_Am_I(&raw const (*((*this).Overlapper[(index) as usize] as *const AbstractClass)),
                                )
                            }) as i32)
                        } {
                            __v if __v == (RTTIType_RTTI_BUILDING as i32)
                                || __v == (RTTIType_RTTI_TERRAIN as i32) =>
                            {
                                break 'switch;
                            }
                            _ => {
                                (*this).Overlapper[(index) as usize] = object;
                                index = (((::std::mem::size_of::<[*mut ObjectClass; 3]>() as usize)
                                    .wrapping_div(
                                        (::std::mem::size_of::<*mut ObjectClass>() as usize),
                                    )) as i32);
                                break 'switch;
                            }
                        }
                    };
                }
                index.postfix_inc();
            }
        }
        if !(ptr).is_null() {
            (*ptr) = object;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((*this).IsVisible != 0) {
                (unsafe {
                    ObjectClass::Revealed(
                        &raw mut (*object),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_49)),
                    )
                });
            }
        } else {
            if (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }) {
                let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
                (unsafe { ObjectClass::Revealed(&raw mut (*object), (*tech).House) });
            } else {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_76)))
                    {
                        'for_body: {
                            let mut house_type: HousesType =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_72))
                                    [(i) as usize];
                            let mut house: *mut HouseClass =
                                (unsafe { HouseClass::As_Pointer(house_type) });
                            (unsafe { ObjectClass::Revealed(&raw mut (*object), house) });
                        }
                        i.postfix_inc();
                    }
                }
            }
        }
    }
pub unsafe fn Overlap_Up(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[*mut ObjectClass; 3]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
            {
                'for_body: {
                    if (((*this).Overlapper[(index) as usize]) == (object)) {
                        (*this).Overlapper[(index) as usize] = std::ptr::null_mut();
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Cell_Unit(this: *const Self) -> *mut UnitClass {
        (unsafe { CellClass::Validate(this) });
        return ((unsafe { CellClass::Cell_Find_Object(this, RTTIType_RTTI_UNIT) })
            as *mut UnitClass);
    }
pub unsafe fn Cell_Infantry(this: *const Self) -> *mut InfantryClass {
        (unsafe { CellClass::Validate(this) });
        return ((unsafe { CellClass::Cell_Find_Object(this, RTTIType_RTTI_INFANTRY) })
            as *mut InfantryClass);
    }
pub unsafe fn Get_Template_Info(
        this: *mut Self,
        mut template_name: *mut c_char,
        mut icon: *mut i32,
        image_data: *mut *mut c_void,
    ) -> bool {
        let mut ttype: *const TemplateTypeClass = std::ptr::null();
        if (((*this).TType as i32) != (TemplateType_TEMPLATE_NONE as i32)) {
            ttype = (unsafe { TemplateTypeClass::As_Reference((*this).TType) });
            (*icon) = ((*this).TIcon as i32);
        } else {
            ttype = (unsafe { TemplateTypeClass::As_Reference(TemplateType_TEMPLATE_CLEAR1) });
            (*icon) = (unsafe { CellClass::Clear_Icon((this).cast_const()) });
        }
        if !(ttype).is_null() {
            (unsafe { cnc_strcpy(template_name, (*ttype).IniName.as_ptr()) });
            (*image_data) = ((*ttype).ImageData as *mut c_void);
            return true;
        }
        return false;
    }
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut draw_type: i32) {
        (unsafe { CellClass::Validate(this) });
        let mut ttype: *const TemplateTypeClass = std::ptr::null();
        let mut icon: i32 = 0_i32;
        let mut cell: i16 = (unsafe { CellClass::Cell_Number(this) });
        let mut remap: *mut c_void = std::ptr::null_mut();
        if (((*this).TType as i32) != (TemplateType_TEMPLATE_NONE as i32)) {
            ttype = (unsafe { TemplateTypeClass::As_Reference((*this).TType) });
            icon = ((*this).TIcon as i32);
        } else {
            ttype = (unsafe { TemplateTypeClass::As_Reference(TemplateType_TEMPLATE_CLEAR1) });
            icon = (unsafe { CellClass::Clear_Icon(this) });
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Icon_121)) {
            (unsafe {
                let _x1: i32 =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)).TacPixelX) + (x));
                let _y1: i32 =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)).TacPixelY) + (y));
                let _x2: i32 = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                    .TacPixelX)
                    + (x))
                    + (24))
                    - (1));
                let _y2: i32 = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                    .TacPixelY)
                    + (y))
                    + (24))
                    - (1));
                GraphicBufferClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_96))),
                    _x1,
                    _y1,
                    _x2,
                    _y2,
                    (unsafe { Sim_Random_Pick_159(1, 254) }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_123)) -= 2;
            (unsafe {
                let _x: u32 =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)).TacPixelX) + (x))
                        + ((24) >> (1))) as u32);
                let _y: u32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                    .TacPixelY)
                    + (y)) as u32);
                Fancy_Text_Print_160(
                    c"%d\r%2X%c\r%02X.%02X".as_ptr(),
                    _x,
                    _y,
                    (ColorType_WHITE as u32),
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_150(TextPrintType_TPF_6POINT, TextPrintType_TPF_NOSHADOW)
                        });
                        operator_bitor_150(_a, TextPrintType_TPF_CENTER)
                    }),
                    Box::new([
                        (cell as i32).into(),
                        ((*this).Flag.Composite as i32).into(),
                        ((if !(unsafe { CellClass::Cell_Occupier(this) }).is_null() {
                            ('*' as c_char)
                        } else {
                            (' ' as c_char)
                        }) as i32)
                            .into(),
                        ((*this).Overlay as i32).into(),
                        ((*this).OverlayData as i32).into(),
                    ]),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_123)) += 2;
        } else {
            if (!(draw_type != 0)) || ((draw_type) == (1)) {
                if !(unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*ttype)) }).is_null() {
                    (unsafe {
                        GraphicBufferClass::Draw_Stamp(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_96,
                            ))),
                            (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*ttype)) }),
                            icon,
                            x,
                            y,
                            std::ptr::null(),
                            WindowNumberType_WINDOW_TACTICAL,
                        )
                    });
                    if !(remap).is_null() {
                        (unsafe {
                            let _x1: i32 = ((x)
                                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                                    .TacPixelX));
                            let _y1: i32 = ((y)
                                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                                    .TacPixelY));
                            GraphicBufferClass::Remap(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_96,
                                ))),
                                _x1,
                                _y1,
                                24,
                                24,
                                (remap).cast_const(),
                            )
                        });
                    }
                }
            }
            if (((*this).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                (unsafe {
                    let _frame: i32 = ((*this).SmudgeData as i32);
                    SmudgeTypeClass::Draw_It(
                        &raw const (*(unsafe { SmudgeTypeClass::As_Reference((*this).Smudge) })),
                        x,
                        y,
                        _frame,
                    )
                });
            }
            if (!(draw_type != 0)) || ((draw_type) == (2)) {
                if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let otype: *const OverlayTypeClass =
                        (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_134)) =
                        ((*otype).IsTheater != 0);
                    (unsafe {
                        CC_Draw_Shape_161(
                            (unsafe { OverlayTypeClass::Get_Image_Data(&raw const (*otype)) }),
                            ((*this).OverlayData as i32),
                            ((x) + ((24) >> (1))),
                            ((y) + ((24) >> (1))),
                            WindowNumberType_WINDOW_TACTICAL,
                            ((unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    operator_bitor_2(
                                        ShapeFlags_Type_SHAPE_CENTER,
                                        ShapeFlags_Type_SHAPE_WIN_REL,
                                    )
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_GHOST)
                            }) as i32),
                            std::ptr::null(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)).UnitShadow,
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_134)) = false;
                }
                if ((*this).IsCursorHere != 0) {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)).ProximityCheck)
                        && (unsafe { CellClass::Is_Generally_Clear(this, false) })
                    {
                        (unsafe {
                            GraphicBufferClass::Draw_Stamp(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_96,
                                ))),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                                    .TransIconset,
                                0,
                                x,
                                y,
                                std::ptr::null(),
                                WindowNumberType_WINDOW_TACTICAL,
                            )
                        });
                    } else {
                        (unsafe {
                            GraphicBufferClass::Draw_Stamp(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_96,
                                ))),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47))
                                    .TransIconset,
                                2,
                                x,
                                y,
                                std::ptr::null(),
                                WindowNumberType_WINDOW_TACTICAL,
                            )
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Concrete_Calc(this: *mut Self) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut ptr: *mut FacingType = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        let mut icon: i32 = 0_i32;
        let mut isodd: bool = false;
        isodd = ((((unsafe { CellClass::Cell_Number((this).cast_const()) }) as i32) & (1)) != (0));
        ptr = (*if (isodd) {
            (&raw mut (*_odd_163_get_mut())
                as *mut [FacingType; 5])
        } else {
            (&raw mut (*_even_162_get_mut())
                as *mut [FacingType; 5])
        })
        .as_mut_ptr();
        index = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[FacingType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<FacingType>() as usize))))
            {
                'for_body: {
                    let mut cellptr: *mut CellClass =
                        (unsafe { CellClass::Adjacent_Cell_13(this, (*ptr.postfix_inc())) });
                    if (!(cellptr).is_null())
                        && (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_CONCRETE as i32))
                    {
                        index |= ((1) << (i));
                    }
                }
                i.postfix_inc();
            }
        }
        if (((*this).Overlay as i32) == (OverlayType_OVERLAY_CONCRETE as i32)) {
            if isodd {
                'switch: {
                    match { index } {
                        __v if __v == 2
                            || __v == ((1) | (2))
                            || __v == ((4) | (1))
                            || __v == ((4) | (2))
                            || __v == (((1) | (2)) | (4))
                            || __v == (((16) | (1)) | (2)) =>
                        {
                            icon = (ConcreteEnum_C_RIGHT_UP as i32);
                            break 'switch;
                        }
                        __v if __v == 8
                            || __v == ((4) | (8))
                            || __v == ((16) | (8))
                            || __v == ((16) | (4))
                            || __v == (((16) | (8)) | (4))
                            || __v == (((16) | (8)) | (1)) =>
                        {
                            icon = (ConcreteEnum_C_RIGHT_DOWN as i32);
                            break 'switch;
                        }
                        __v if __v == ((8) | (2))
                            || __v == (((8) | (2)) | (1))
                            || __v == (((8) | (2)) | (16))
                            || __v == ((((8) | (2)) | (16)) | (1))
                            || __v == (((8) | (4)) | (1))
                            || __v == ((((8) | (4)) | (2)) | (1))
                            || __v == (((16) | (4)) | (1))
                            || __v == (((16) | (4)) | (2))
                            || __v == ((((16) | (4)) | (2)) | (1))
                            || __v == ((((16) | (8)) | (4)) | (1))
                            || __v == (((((16) | (8)) | (4)) | (2)) | (1))
                            || __v == ((((16) | (8)) | (4)) | (2)) =>
                        {
                            icon = (ConcreteEnum_C_RIGHT_UPDOWN as i32);
                            break 'switch;
                        }
                        _ => {
                            icon = (ConcreteEnum_C_RIGHT as i32);
                            break 'switch;
                        }
                    }
                };
            } else {
                'switch: {
                    match { index } {
                        __v if __v == 16
                            || __v == ((16) | (1))
                            || __v == ((8) | (1))
                            || __v == (((16) | (8)) | (1))
                            || __v == ((16) | (8))
                            || __v == (((16) | (2)) | (1)) =>
                        {
                            icon = (ConcreteEnum_C_LEFT_UP as i32);
                            break 'switch;
                        }
                        __v if __v == 4
                            || __v == ((4) | (2))
                            || __v == ((8) | (2))
                            || __v == (((8) | (4)) | (2))
                            || __v == ((8) | (4))
                            || __v == (((4) | (2)) | (1)) =>
                        {
                            icon = (ConcreteEnum_C_LEFT_DOWN as i32);
                            break 'switch;
                        }
                        __v if __v == ((16) | (4))
                            || __v == (((16) | (4)) | (1))
                            || __v == (((16) | (4)) | (2))
                            || __v == ((((16) | (4)) | (2)) | (1))
                            || __v == (((8) | (2)) | (1))
                            || __v == (((8) | (4)) | (1))
                            || __v == ((((8) | (4)) | (2)) | (1))
                            || __v == (((16) | (8)) | (2))
                            || __v == ((((16) | (8)) | (2)) | (1))
                            || __v == (((((16) | (8)) | (4)) | (2)) | (1))
                            || __v == ((((16) | (8)) | (4)) | (1))
                            || __v == ((((16) | (8)) | (4)) | (2)) =>
                        {
                            icon = (ConcreteEnum_C_LEFT_UPDOWN as i32);
                            break 'switch;
                        }
                        _ => {
                            icon = (ConcreteEnum_C_LEFT as i32);
                            break 'switch;
                        }
                    }
                };
            }
        } else {
            icon = (ConcreteEnum_C_NONE as i32);
            if isodd {
                index &= !((2) | (8));
                'switch: {
                    match { index } {
                        __v if __v == ((1) | (4)) => {
                            icon = (ConcreteEnum_C_UP_RIGHT as i32);
                            break 'switch;
                        }
                        __v if __v == ((4) | (16)) => {
                            icon = (ConcreteEnum_C_DOWN_RIGHT as i32);
                            break 'switch;
                        }
                        __v if __v == (((1) | (4)) | (16)) => {
                            icon = (ConcreteEnum_C_UPDOWN_RIGHT as i32);
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            } else {
                index &= !((16) | (4));
                'switch: {
                    match { index } {
                        __v if __v == ((1) | (8)) => {
                            icon = (ConcreteEnum_C_UP_LEFT as i32);
                            break 'switch;
                        }
                        __v if __v == ((8) | (2)) => {
                            icon = (ConcreteEnum_C_DOWN_LEFT as i32);
                            break 'switch;
                        }
                        __v if __v == (((1) | (8)) | (2)) => {
                            icon = (ConcreteEnum_C_UPDOWN_LEFT as i32);
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            }
            if ((icon) != (ConcreteEnum_C_NONE as i32)) {
                (unsafe {
                    OverlayTypeClass::Create_And_Place(
                        &raw const (*(unsafe {
                            OverlayTypeClass::As_Reference(OverlayType_OVERLAY_CONCRETE)
                        })),
                        (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                    )
                });
                icon = (ConcreteEnum_C_NONE as i32);
            }
        }
        if ((icon) != (ConcreteEnum_C_NONE as i32)) && (((*this).OverlayData as i32) != (icon)) {
            (*this).OverlayData = (icon as u8);
            (unsafe { CellClass::Redraw_Objects(this, false) });
        }
    }
pub unsafe fn Wall_Update(this: *mut Self) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (((*this).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32)) {
            return;
        }
        let wall: *const OverlayTypeClass =
            (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
        if !((*wall).IsWall != 0) {
            return;
        }
        {
            let mut index: u32 = 0_u32;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[FacingType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<FacingType>() as usize))))
            {
                'for_body: {
                    let mut newcell: *mut CellClass = (unsafe {
                        CellClass::Adjacent_Cell_13(
                            this,
                            (*_offsets_164_get_mut())
                                [(index) as usize],
                        )
                    });
                    if ((!(newcell).is_null())
                        && (((*newcell).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
                        && ((*(unsafe { OverlayTypeClass::As_Reference((*newcell).Overlay) }))
                            .IsWall
                            != 0)
                    {
                        let mut icon: i32 = 0;
                        {
                            let mut i: u32 = 0_u32;
                            'loop__2: while ((i) < (4_u32)) {
                                'for_body_2: {
                                    let mut adjcell: *mut CellClass = (unsafe {
                                        CellClass::Adjacent_Cell_13(
                                            &raw mut (*newcell),
                                            (*_offsets_164_get_mut())[(i) as usize],
                                        )
                                    });
                                    if (!(adjcell).is_null())
                                        && (((*adjcell).Overlay as i32)
                                            == ((*newcell).Overlay as i32))
                                    {
                                        icon |= ((1) << (i));
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        (*newcell).OverlayData =
                            (((((*newcell).OverlayData as i32) & (65520)) | (icon)) as u8);
                        if (((*newcell).Overlay as i32) == (OverlayType_OVERLAY_BRICK_WALL as i32))
                            && (((*newcell).OverlayData as i32) == (48))
                        {
                            (*newcell).Overlay = OverlayType_OVERLAY_NONE;
                            (*newcell).OverlayData = 0_u8;
                            (unsafe {
                                ObjectClass::Detach_This_From_All(
                                    (unsafe {
                                        As_Target_155(
                                            (unsafe {
                                                CellClass::Cell_Number(
                                                    &raw const (*(newcell).cast_const()),
                                                )
                                            }),
                                        )
                                    }),
                                    true,
                                )
                            });
                        }
                        if (((*newcell).Overlay as i32)
                            == (OverlayType_OVERLAY_SANDBAG_WALL as i32))
                            && (((*newcell).OverlayData as i32) == (16))
                        {
                            (*newcell).Overlay = OverlayType_OVERLAY_NONE;
                            (*newcell).OverlayData = 0_u8;
                            (unsafe {
                                ObjectClass::Detach_This_From_All(
                                    (unsafe {
                                        As_Target_155(
                                            (unsafe {
                                                CellClass::Cell_Number(
                                                    &raw const (*(newcell).cast_const()),
                                                )
                                            }),
                                        )
                                    }),
                                    true,
                                )
                            });
                        }
                        if (((*newcell).Overlay as i32)
                            == (OverlayType_OVERLAY_CYCLONE_WALL as i32))
                            && (((*newcell).OverlayData as i32) == (32))
                        {
                            (*newcell).Overlay = OverlayType_OVERLAY_NONE;
                            (*newcell).OverlayData = 0_u8;
                            (unsafe {
                                ObjectClass::Detach_This_From_All(
                                    (unsafe {
                                        As_Target_155(
                                            (unsafe {
                                                CellClass::Cell_Number(
                                                    &raw const (*(newcell).cast_const()),
                                                )
                                            }),
                                        )
                                    }),
                                    true,
                                )
                            });
                        }
                        if (((*newcell).Overlay as i32)
                            == (OverlayType_OVERLAY_BARBWIRE_WALL as i32))
                            && (((*newcell).OverlayData as i32) == (16))
                        {
                            (*newcell).Overlay = OverlayType_OVERLAY_NONE;
                            (*newcell).OverlayData = 0_u8;
                            (unsafe {
                                ObjectClass::Detach_This_From_All(
                                    (unsafe {
                                        As_Target_155(
                                            (unsafe {
                                                CellClass::Cell_Number(
                                                    &raw const (*(newcell).cast_const()),
                                                )
                                            }),
                                        )
                                    }),
                                    true,
                                )
                            });
                        }
                        (unsafe { CellClass::Recalc_Attributes(&raw mut (*newcell)) });
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*newcell), false) });
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Cell_Coord(this: *const Self) -> u32 {
        (unsafe { CellClass::Validate(this) });
        return (unsafe { Cell_Coord_130((unsafe { CellClass::Cell_Number(this) })) });
    }
pub unsafe fn Reduce_Tiberium(this: *mut Self, mut levels: i32) -> i32 {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut reducer: i32 = 0;
        if (levels != 0) && (((*this).Land as i32) == (LandType_LAND_TIBERIUM as i32)) {
            if (((*this).OverlayData as i32) > (levels)) {
                (*this).OverlayData = (((*this).OverlayData as i32) - levels) as u8;
                reducer = levels;
            } else {
                (*this).Overlay = OverlayType_OVERLAY_NONE;
                reducer = ((*this).OverlayData as i32);
                (*this).OverlayData = 0_u8;
                (unsafe { CellClass::Recalc_Attributes(this) });
            }
        }
        return (reducer);
    }
pub unsafe fn Reduce_Wall(this: *mut Self, mut damage: i32) -> i32 {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let mut destroyed: bool = false;
            let wall: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
            if ((*wall).IsWall != 0) {
                if ((damage) >= ((*wall).DamagePoints)) {
                    destroyed = true;
                } else {
                    destroyed = ((unsafe { Random_Pick_149(0, (*wall).DamagePoints) }) < (damage));
                }
                if destroyed {
                    (*this).OverlayData = (((*this).OverlayData as i32) + 16) as u8;
                    if ((((*this).OverlayData as i32) >> (4)) >= ((*wall).DamageLevels)) {
                        (unsafe {
                            ObjectClass::Detach_This_From_All(
                                (unsafe { CellClass::As_Target((this).cast_const()) }),
                                true,
                            )
                        });
                        (*this).Owner = HousesType_HOUSE_NONE;
                        (*this).Overlay = OverlayType_OVERLAY_NONE;
                        (*this).OverlayData = 0_u8;
                        (unsafe { CellClass::Recalc_Attributes(this) });
                        (unsafe { CellClass::Redraw_Objects(this, false) });
                        let mut ncell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell_13(this, FacingType_FACING_N) });
                        if !(ncell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ncell)) });
                        }
                        let mut wcell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell_13(this, FacingType_FACING_W) });
                        if !(wcell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*wcell)) });
                        }
                        let mut scell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell_13(this, FacingType_FACING_S) });
                        if !(scell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*scell)) });
                        }
                        let mut ecell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell_13(this, FacingType_FACING_E) });
                        if !(ecell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ecell)) });
                        }
                        return ((true) as i32);
                    }
                }
            }
        }
        return ((false) as i32);
    }
pub unsafe fn Get_Trigger(this: *const Self) -> *mut TriggerClass {
        (unsafe { CellClass::Validate(this) });
        if ((*this).IsTrigger != 0) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_116))
                [(unsafe { CellClass::Cell_Number(this) }) as usize]);
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Spot_Index(mut coord: u32) -> i32 {
        let mut rel: u32 = (((coord as i64) & (16711935_i64)) as u32);
        if ((unsafe { Distance_157(rel, 8388736_u32) }) < (60)) {
            return (0);
        }
        let mut index: i32 = 0;
        if ((unsafe { Coord_X_124(rel) }) > (128)) {
            index |= 1;
        }
        if ((unsafe { Coord_Y_125(rel) }) > (128)) {
            index |= 2;
        }
        return ((index) + (1));
    }
pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        (unsafe { CellClass::Validate(this) });
        let mut spot_index: i32 = (unsafe { CellClass::Spot_Index(coord) });
        coord = ((coord as i64) & 4278255360_i64) as u32;
        if (!(any)) && (((*this).Flag.Occupy.get_Vehicle() != 0) || ((*this).Flag.Occupy.get_Monolith() != 0)) {
            return (0 as u32);
        }
        if (any) || (unsafe { CellClass::Is_Spot_Free(this, spot_index) }) {
            return (unsafe {
                Coord_Add_167(
                    coord,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StoppingCoordAbs_91))
                        [(spot_index) as usize] as i32),
                )
            });
        }
        let mut sequence: *mut u8 = std::ptr::null_mut();
        if ((spot_index) == (0)) {
            sequence = (&mut (*_alternate_166_get_mut())
                [(unsafe { Random_Pick_149(0, 3) }) as usize][(0) as usize]
                as *mut u8);
        } else {
            sequence = (&mut (*_sequence_165_get_mut())
                [(spot_index) as usize][(0) as usize] as *mut u8);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (4)) {
                'for_body: {
                    let mut pos: i32 = ((*sequence.postfix_inc()) as i32);
                    if (unsafe { CellClass::Is_Spot_Free(this, pos) }) {
                        return (unsafe {
                            Coord_Add_167(
                                coord,
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut StoppingCoordAbs_91,
                                ))[(pos) as usize] as i32),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
        return ((0_i64) as u32);
    }
pub unsafe fn Clear_Icon(this: *const Self) -> i32 {
        (unsafe { CellClass::Validate(this) });
        let mut cell: i16 = (unsafe { CellClass::Cell_Number(this) });
        return (((cell as i32) & (3)) | (((cell as i32) >> (4)) & (12)));
    }
pub unsafe fn Incoming(
        this: *mut Self,
        mut threat: u32,
        mut forced: bool,
        mut nokidding: bool,
    ) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        object = (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
        'loop_: while !(object).is_null() {
            if ((nokidding)
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_88)).IsScatter))
                || ((unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    && (!((*(*(object as *mut TechnoClass)).House).IsHuman != 0)))
            {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe {
                        ObjectClass::Scatter(&raw mut (*object), threat, forced, nokidding)
                    });
                } else {
                    (unsafe {
                        ObjectClass::Scatter(&raw mut (*object), threat, forced, nokidding)
                    });
                }
            }
            object = (*object).Next;
        }
    }
pub unsafe fn Adjacent_Cell_12(this: *const Self, mut face: FacingType) -> *const CellClass {
        (unsafe { CellClass::Validate(this) });
        if ((face as i32) == (FacingType_FACING_NONE as i32)) {
            return (this);
        }
        if ((face as u32) >= (FacingType_FACING_COUNT as u32)) {
            return std::ptr::null();
        }
        let mut newcell: i16 =
            (unsafe { Adjacent_Cell_168((unsafe { CellClass::Cell_Number(this) }), face) });
        if ((newcell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return std::ptr::null();
        }
        return (((unsafe { MapClass::operator_index_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                newcell,
            ) }) as *mut CellClass).cast_const());
    }
pub unsafe fn Adjust_Threat(this: *mut Self, mut house: HousesType, mut threat_value: i32) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut region: i32 = (unsafe {
            MapClass::Cell_Region(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        });
        {
            let mut lp: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((lp as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    if ((lp as i32) == (house as i32)) {
                        break 'for_body;
                    }
                    let mut house_ptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(lp) });
                    if (!(house_ptr).is_null())
                        && ((!((*house_ptr).IsHuman != 0))
                            || (!(unsafe {
                                HouseClass::Is_Ally_12(
                                    &raw const (*(house_ptr).cast_const()),
                                    house,
                                )
                            })))
                    {
                        (unsafe {
                            HouseClass::Adjust_Threat(&raw mut (*house_ptr), region, threat_value)
                        });
                    }
                }
                (unsafe {
                    let _value: *mut HousesType = &mut lp;
                    operator_post_inc_11(_value, 0)
                });
            }
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Threat_122)) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_47)),
                    true,
                )
            });
        }
    }
pub unsafe fn Tiberium_Adjust(this: *mut Self, mut pregame: bool) -> i32 {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            if (((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).Land as i32)
                == (LandType_LAND_TIBERIUM as i32))
            {
                let mut count: i32 = 0;
                if pregame {
                    (*this).Overlay = (unsafe {
                        Random_Pick_147(
                            OverlayType_OVERLAY_TIBERIUM1,
                            OverlayType_OVERLAY_TIBERIUM12,
                        )
                    });
                }
                {
                    let mut face: FacingType = FacingType_FACING_FIRST;
                    'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            let mut cell: i16 =
                                ((((unsafe { CellClass::Cell_Number((this).cast_const()) }) as i32)
                                    + ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut AdjacentCell_117,
                                    ))[(face) as usize]
                                        as i32)) as i16);
                            if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
                                break 'for_body;
                            }
                            let mut adj: *mut CellClass =
                                (unsafe { CellClass::Adjacent_Cell_13(this, face) });
                            if ((!(adj).is_null())
                                && (((*adj).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
                                && (((*(unsafe { OverlayTypeClass::As_Reference((*adj).Overlay) }))
                                    .Land as i32)
                                    == (LandType_LAND_TIBERIUM as i32))
                            {
                                count.postfix_inc();
                            }
                        }
                        (unsafe {
                            let _value: *mut FacingType = &mut face;
                            operator_post_inc_18(_value, 0)
                        });
                    }
                }
                (*this).OverlayData = ((*_adj_169_get_mut())
                    [(count) as usize] as u8);
                return ((((*this).OverlayData as i32) + (1))
                    * (*TIBERIUM_STEP_38_get_mut()));
            }
        }
        return (0);
    }
pub unsafe fn Goodie_Check(
        this: *mut Self,
        mut object: *mut FootClass,
        mut check_steel: bool,
    ) -> bool {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if ((!(object).is_null())
            && (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
            && ((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).IsCrate != 0)
        {
            let mut steel: bool =
                (((*this).Overlay as i32) == (OverlayType_OVERLAY_STEEL_CRATE as i32));
            let mut coord: u32 = 0_u32;
            if (check_steel) && (steel) {
                (unsafe { CellClass::Redraw_Objects(this, false) });
                (*this).Overlay = OverlayType_OVERLAY_NONE;
                (*this).OverlayData = 0_u8;
                if (((unsafe { (*object).Owner() }) as i32) == (HousesType_HOUSE_BAD as i32)) {
                    (unsafe { HouseClass::Add_Nuke_Piece(&raw mut (*(*object).House)) });
                    {
                        let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                        AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_CRATE_EMPULSE,
                            (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                            0_u8,
                            (1 as c_char),
                            false,
                        );
                        __p
                    };
                }
            } else if (!(check_steel)) && (!(steel)) {
                (unsafe { CellClass::Redraw_Objects(this, false) });
                (*this).Overlay = OverlayType_OVERLAY_NONE;
                (*this).OverlayData = 0_u8;
                let mut index: i32 = 0_i32;
                let mut unit: *mut UnitClass = std::ptr::null_mut();
                let mut damage: u32 = 0_u32;
                let mut what: i32 = (anon_170_MONEY as i32);
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                    != (GameEnum_GAME_NORMAL as i32))
                    && (((unsafe { Random_Pick_149(1, 2) }) == (1))
                        || (!((*(*object).House).BScan != 0)))
                {
                    what = -1_i32;
                    if ((((*(*object).House).BScan as i64)
                        & (((1_i64) << (StructType_STRUCT_CONST as i32))
                            | ((1_i64) << (StructType_STRUCT_REFINERY as i32))))
                        == ((1_i64) << (StructType_STRUCT_CONST as i32)))
                        && ((unsafe {
                            HouseClass::Available_Money(
                                &raw const (*((*object).House).cast_const()),
                            )
                        }) < ((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_REFINERY)
                        }))
                        .Cost))
                    {
                        what = (anon_170_MONEY as i32);
                    }
                    if (((((unsafe { Random_Pick_149(0, 1) }) == (0))
                        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_77))
                            != 0))
                        && (!((((*(*object).House).UScan as i64)
                            & ((1_i64) << (UnitType_UNIT_MCV as i32)))
                            != 0)))
                        && (((*(*object).House).BScan) == (0_u32)))
                        && (((unsafe {
                            HouseClass::Available_Money(
                                &raw const (*((*object).House).cast_const()),
                            )
                        }) as f32)
                            > (((((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_REFINERY)
                            }))
                            .Cost)
                                + ((*(unsafe {
                                    BuildingTypeClass::As_Reference(StructType_STRUCT_POWER)
                                }))
                                .Cost)) as f32)
                                * ((*(*object).House).CostBias)))
                    {
                        what = (anon_170_UNIT as i32);
                    }
                    let mut allow_super: bool = true;
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_52))
                            .AllowSuperWeapons))
                    {
                        allow_super = false;
                    }
                    'loop_: while ((what) == (-1_i32)) {
                        what = (*_what_171_get_mut())[(unsafe {
                            Random_Pick_149(
                                (0_u32 as i32),
                                ((((::std::mem::size_of::<[i32; 34]>() as usize)
                                    .wrapping_div((::std::mem::size_of::<i32>() as usize))
                                    as usize)
                                    .wrapping_sub(1_usize))
                                    as i32),
                            )
                        })
                            as usize];
                        if ((what) == (anon_170_REVEAL as i32))
                            && ((*(*object).House).IsVisionary != 0)
                        {
                            what = -1_i32;
                        }
                        if ((what) == (anon_170_AIR_STRIKE as i32))
                            && ((!(allow_super))
                                || (unsafe {
                                    SuperClass::Is_Present(&raw const (*(*object).House).AirStrike)
                                }))
                        {
                            what = -1_i32;
                        }
                        if ((what) == (anon_170_NUKE_MISSILE as i32))
                            && ((!(allow_super))
                                || (unsafe {
                                    SuperClass::Is_Present(&raw const (*(*object).House).NukeStrike)
                                }))
                        {
                            what = -1_i32;
                        }
                        if ((what) == (anon_170_ION_BLAST as i32))
                            && ((!(allow_super))
                                || (unsafe {
                                    SuperClass::Is_Present(&raw const (*(*object).House).IonCannon)
                                }))
                        {
                            what = -1_i32;
                        }
                        if ((what) == (anon_170_CLOAK as i32)) && ((*object).IsCloakable != 0) {
                            what = -1_i32;
                        }
                    }
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                    == (GameEnum_GAME_INTERNET as i32))
                {
                    (unsafe {
                        UnitTrackerClass::Increment_Unit_Total_4(
                            &raw mut (*(*(*object).House).TotalCrates),
                            what,
                        )
                    });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateCount_118)).postfix_dec();
                if ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut CrateMaker_119)))
                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CrateCount_118)) <= (0)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateMaker_119)) = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateTimer_120)) = 1;
                }
                'switch: {
                    match { what } {
                        __v if __v == (anon_170_DARKNESS as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_EMPULSE,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            let mut shroud: bool = false;
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                as i32)
                                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                            {
                                if (((*object).House)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_49,
                                    )))
                                {
                                    shroud = true;
                                }
                            } else {
                                if ((*(*object).House).IsHuman != 0) {
                                    shroud = true;
                                }
                            }
                            if shroud {
                                {
                                    let mut cell: i16 = 0_i16;
                                    'loop_: while ((cell as i32) < (((1) << (6)) * ((1) << (6)))) {
                                        'for_body: {
                                            let mut cellptr: *mut CellClass = ((unsafe { MapClass::operator_index_3(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_47,
                                                    )),
                                                    cell,
                                                ) }) as *mut CellClass);
                                            if (unsafe {
                                                CellClass::Is_Mapped_59(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*object).House,
                                                )
                                            }) || (unsafe {
                                                CellClass::Is_Visible_63(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*object).House,
                                                )
                                            }) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*cellptr),
                                                        false,
                                                    )
                                                });
                                                (unsafe {
                                                    CellClass::Set_Mapped_57(
                                                        &raw mut (*cellptr),
                                                        (*object).House,
                                                        false,
                                                    )
                                                });
                                                (unsafe {
                                                    CellClass::Set_Visible_61(
                                                        &raw mut (*cellptr),
                                                        (*object).House,
                                                        false,
                                                    )
                                                });
                                            }
                                        }
                                        cell.postfix_inc();
                                    }
                                }
                                let mut find_house: *mut HouseClass = (*object).House;
                                {
                                    let mut index: i32 = 0;
                                    'loop_: while ((index)
                                        < (unsafe {
                                            MapClass_LayerRecorder::Count(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                ))
                                                .Layer
                                                    [(LayerType_LAYER_GROUND) as usize],
                                            )
                                        }))
                                    {
                                        'for_body: {
                                            let mut object: *mut ObjectClass = (unsafe {
                                                MapClass_LayerRecorder::operator_index(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_47,
                                                    ))
                                                    .Layer
                                                        [(LayerType_LAYER_GROUND) as usize],
                                                    index,
                                                )
                                            });
                                            if ((!(object).is_null())
                                                && (unsafe {
                                                    ObjectClass::Is_Techno(
                                                        &raw const (*(object).cast_const()),
                                                    )
                                                }))
                                                && (((*(object as *mut TechnoClass)).House)
                                                    == (find_house))
                                            {
                                                (unsafe {
                                                    ObjectClass::Look(&raw mut (*object), false)
                                                });
                                            }
                                        }
                                        index.postfix_inc();
                                    }
                                }
                                (unsafe {
                                    MapClass::Flag_To_Redraw(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_47,
                                        )),
                                        true,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_REVEAL as i32) => {
                            let mut reveal: bool = false;
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                as i32)
                                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                            {
                                if (((*object).House)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_49,
                                    )))
                                {
                                    reveal = true;
                                }
                            } else {
                                if ((*(*object).House).IsHuman != 0) {
                                    reveal = true;
                                }
                            }
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_EMPULSE,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            (*(*object).House).IsVisionary = (true as u32);
                            if reveal {
                                {
                                    let mut cell: i16 = 0_i16;
                                    'loop_: while ((cell as i32) < (((1) << (6)) * ((1) << (6)))) {
                                        'for_body: {
                                            (unsafe {
                                                MapClass::Map_Cell(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_47,
                                                    )),
                                                    cell,
                                                    (*object).House,
                                                    true,
                                                )
                                            });
                                        }
                                        cell.postfix_inc();
                                    }
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_UNIT as i32) => {
                            {
                                let mut utp: *const UnitTypeClass = std::ptr::null();
                                if ((((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerBases_77,
                                )) != 0)
                                    && (!((((*(*object).House).UScan as i64)
                                        & ((1_i64) << (UnitType_UNIT_MCV as i32)))
                                        != 0)))
                                    && (((*(*object).House).BScan) == (0_u32)))
                                    && ((unsafe {
                                        HouseClass::Available_Money(
                                            &raw const (*((*object).House).cast_const()),
                                        )
                                    }) > (((*(unsafe {
                                        BuildingTypeClass::As_Reference(StructType_STRUCT_REFINERY)
                                    }))
                                    .Cost)
                                        + ((*(unsafe {
                                            BuildingTypeClass::As_Reference(StructType_STRUCT_POWER)
                                        }))
                                        .Cost)))
                                {
                                    utp =
                                        (unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_MCV) });
                                }
                                if ((!(!(utp).is_null()))
                                    && ((((*(*object).House).BScan as i64)
                                        & ((1_i64) << (StructType_STRUCT_REFINERY as i32)))
                                        != 0))
                                    && (!((((*(*object).House).UScan as i64)
                                        & ((1_i64) << (UnitType_UNIT_HARVESTER as i32)))
                                        != 0))
                                {
                                    utp = (unsafe {
                                        UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER)
                                    });
                                }
                                'loop_: while !(!(utp).is_null()) {
                                    let mut utype: UnitType = (unsafe {
                                        Random_Pick_148(
                                            UnitType_UNIT_FIRST,
                                            (((UnitType_UNIT_COUNT as i32) - (1)) as UnitType),
                                        )
                                    });
                                    if ((utype as i32) != (UnitType_UNIT_MCV as i32))
                                        || ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerBases_77,
                                        )) != 0)
                                    {
                                        utp = (unsafe { UnitTypeClass::As_Reference(utype) });
                                        if (((*utp).IsCrateGoodie != 0)
                                            && ((((*utp).Ownable as i32)
                                                & ((1)
                                                    << ((unsafe { (*object).Owner() }) as i32)))
                                                != 0))
                                            && (((*utp).Level as u32)
                                                <= ((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut BuildLevel_50,
                                                ))
                                                .wrapping_add(2_u32)))
                                        {
                                            break;
                                        }
                                        utp = std::ptr::null();
                                    }
                                }
                                let mut unit: *mut UnitClass = ((unsafe {
                                    UnitTypeClass::Create_One_Of(&raw const (*utp), (*object).House)
                                })
                                    as *mut UnitClass);
                                if !(unit).is_null() {
                                    if (unsafe {
                                        ObjectClass::Unlimbo_8(&raw mut (*( unit as *mut ObjectClass)),
                                            (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                        )
                                    }) {
                                        return (false);
                                    }
                                    {
                                        let mut __p = unit;
                                        if !__p.is_null() {

                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_SQUAD as i32) => {
                            index = 0;
                            'loop_: while ((index) < (5)) {
                                'for_body: {
                                    (unsafe {
                                        InfantryTypeClass::Create_And_Place(
                                            &raw const (*(unsafe {
                                                InfantryTypeClass::As_Reference(
                                                    (*_inf_172_get_mut())
                                                        [(unsafe {
                                                            Random_Pick_149(
                                                                (0_u32 as i32),
                                                                ((((::std::mem::size_of::<
                                                                    [InfantryType; 12],
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(
                                                                        (::std::mem::size_of::<
                                                                            InfantryType,
                                                                        >(
                                                                        )
                                                                            as usize),
                                                                    )
                                                                    as usize)
                                                                    .wrapping_sub(1_usize))
                                                                    as i32),
                                                            )
                                                        })
                                                            as usize],
                                                )
                                            })),
                                            (unsafe {
                                                CellClass::Cell_Number((this).cast_const())
                                            }),
                                            (unsafe { (*object).Owner() }),
                                        )
                                    });
                                }
                                index.postfix_inc();
                            }
                            return (false);
                        }
                        __v if __v == (anon_170_NUKE as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_ATOM_BLAST,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            break 'switch;
                        }
                        __v if __v == (anon_170_ION as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_ION_CANNON,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            break 'switch;
                        }
                        __v if __v == (anon_170_NUKE_MISSILE as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_MISSILE,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            if (unsafe {
                                SuperClass::Enable(
                                    &raw mut (*(*object).House).NukeStrike,
                                    true,
                                    false,
                                    false,
                                )
                            }) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                    as i32)
                                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                {
                                    if ((*(*object).House).IsHuman != 0) {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_173(
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                                                (*object).House,
                                            )
                                        });
                                    }
                                } else {
                                    if ((*object).IsOwnedByPlayer != 0) {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                )),
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32),
                                            )
                                        });
                                        (unsafe {
                                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                ))
                                                .Column
                                                    [(1) as usize],
                                            )
                                        });
                                    }
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_ION_BLAST as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_EARTH,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            if (unsafe {
                                SuperClass::Enable(
                                    &raw mut (*(*object).House).IonCannon,
                                    true,
                                    false,
                                    false,
                                )
                            }) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                    as i32)
                                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                {
                                    if ((*(*object).House).IsHuman != 0) {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_173(
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_ION_CANNON as i32),
                                                (*object).House,
                                            )
                                        });
                                    }
                                } else {
                                    if ((*object).IsOwnedByPlayer != 0) {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                )),
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_ION_CANNON as i32),
                                            )
                                        });
                                        (unsafe {
                                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                ))
                                                .Column
                                                    [(1) as usize],
                                            )
                                        });
                                    }
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_AIR_STRIKE as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_DEVIATOR,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            if (unsafe {
                                SuperClass::Enable(
                                    &raw mut (*(*object).House).AirStrike,
                                    true,
                                    false,
                                    false,
                                )
                            }) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                    as i32)
                                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                {
                                    if ((*(*object).House).IsHuman != 0) {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_173(
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_AIR_STRIKE as i32),
                                                (*object).House,
                                            )
                                        });
                                    }
                                } else {
                                    if ((*object).IsOwnedByPlayer != 0) {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                )),
                                                RTTIType_RTTI_SPECIAL,
                                                (SpecialWeaponType_SPC_AIR_STRIKE as i32),
                                            )
                                        });
                                        (unsafe {
                                            SidebarClass_SidebarColumn::Flag_To_Redraw(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_47,
                                                ))
                                                .Column
                                                    [(1) as usize],
                                            )
                                        });
                                    }
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_EXPLOSION as i32) => {
                            damage = 400_u32;
                            (unsafe {
                                TechnoClass::Take_Damage(&raw mut (*(object as *mut TechnoClass)),
                                    (&mut damage as *mut u32 as *mut i32),
                                    0,
                                    WarheadType_WARHEAD_HE,
                                    std::ptr::null_mut(),
                                    false,
                                )
                            });
                            index = 0;
                            'loop_: while ((index) < (5)) {
                                'for_body: {
                                    let mut coord: u32 = (unsafe {
                                        Coord_Scatter_174(
                                            (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                            (unsafe { Random_Pick_149(0, 512) }),
                                        )
                                    });
                                    {
                                        let mut __p: *mut AnimClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        AnimClass::construct_1(
                                            __p,
                                            AnimType_ANIM_FBALL1,
                                            coord,
                                            0_u8,
                                            (1 as c_char),
                                            false,
                                        );
                                        __p
                                    };
                                    damage = 400_u32;
                                    (unsafe {
                                        Explosion_Damage_175(
                                            coord,
                                            (damage as i32),
                                            std::ptr::null_mut(),
                                            WarheadType_WARHEAD_HE,
                                        )
                                    });
                                }
                                index.postfix_inc();
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_NAPALM as i32) => {
                            coord = (unsafe {
                                Coord_Mid_152(
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass))) }),
                                )
                            });
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_NAPALM3,
                                    coord,
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            damage = 600_u32;
                            (unsafe {
                                Explosion_Damage_175(
                                    coord,
                                    (damage as i32),
                                    std::ptr::null_mut(),
                                    WarheadType_WARHEAD_FIRE,
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == (anon_170_VISCEROID as i32) => {
                            unit = {
                                let mut __p: *mut UnitClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                UnitClass::construct_1(
                                    __p,
                                    UnitType_UNIT_VICE,
                                    HousesType_HOUSE_JP,
                                );
                                __p
                            };
                            if !(unit).is_null() {
                                if (unsafe {
                                    ObjectClass::Unlimbo_8(&raw mut (*( unit as *mut ObjectClass)),
                                        (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    )
                                }) {
                                    return (false);
                                }
                                {
                                    let mut __p = unit;
                                    if !__p.is_null() {

                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_CLOAK as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_STEALTH,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            index = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    MapClass_LayerRecorder::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_47,
                                        ))
                                        .Layer
                                            [(LayerType_LAYER_GROUND) as usize],
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut obj: *mut ObjectClass = (unsafe {
                                        MapClass_LayerRecorder::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_47,
                                            ))
                                            .Layer
                                                [(LayerType_LAYER_GROUND) as usize],
                                            index,
                                        )
                                    });
                                    if ((!(obj).is_null())
                                        && (unsafe {
                                            ObjectClass::Is_Techno(&raw const (*(obj).cast_const()))
                                        }))
                                        && ((unsafe {
                                            Distance_157(
                                                (unsafe {
                                                    CellClass::Cell_Coord((this).cast_const())
                                                }),
                                                (unsafe {
                                                    ObjectClass::Center_Coord(
                                                        &raw const (*(obj).cast_const()),
                                                    )
                                                }),
                                            )
                                        }) < (768))
                                    {
                                        (*(obj as *mut TechnoClass)).IsCloakable = (true as u32);
                                    }
                                }
                                index.postfix_inc();
                            }
                            break 'switch;
                        }
                        __v if __v == (anon_170_HEAL_BASE as i32) => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_INVUN,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            index = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_ObjectClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Logic_85,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut obj: *mut ObjectClass = (*(unsafe {
                                        DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Logic_85,
                                            )),
                                            index,
                                        )
                                    }));
                                    if ((!(obj).is_null())
                                        && (unsafe {
                                            TechnoClass::Is_Techno(&raw const (*(object as *const TechnoClass)))
                                        }))
                                        && (((*(*(*object).House).Class).House as i32)
                                            == ((unsafe { (*obj).Owner() }) as i32))
                                    {
                                        (*obj).Strength = ((*(unsafe {
                                            ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                                        }))
                                        .MaxStrength
                                            as i16);
                                    }
                                }
                                index.postfix_inc();
                            }
                            break 'switch;
                        }
                        _ => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_CRATE_DOLLAR,
                                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                                    0_u8,
                                    (1 as c_char),
                                    false,
                                );
                                __p
                            };
                            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62))
                                as i32)
                                == (GameEnum_GAME_NORMAL as i32))
                            {
                                (unsafe {
                                    HouseClass::Refund_Money(
                                        &raw mut (*(unsafe {
                                            HouseClass::As_Pointer((unsafe { (*object).Owner() }))
                                        })),
                                        2000_u32,
                                    )
                                });
                            } else {
                                (unsafe {
                                    HouseClass::Refund_Money(
                                        &raw mut (*(unsafe {
                                            HouseClass::As_Pointer((unsafe { (*object).Owner() }))
                                        })),
                                        (((100) + ((unsafe { Random_Pick_149(0, 19) }) * (100)))
                                            as u32),
                                    )
                                });
                            }
                            break 'switch;
                        }
                    }
                };
            }
        }
        return (true);
    }
pub unsafe fn Flag_Place(this: *mut Self, mut house: HousesType) -> bool {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (!((*this).IsFlagged != 0))
            && (unsafe { CellClass::Is_Generally_Clear((this).cast_const(), false) })
        {
            (*this).IsFlagged = (true as u32);
            (*this).Owner = house;
            (unsafe { CellClass::Flag_Update(this) });
            (unsafe { CellClass::Redraw_Objects(this, false) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Flag_Remove(this: *mut Self) -> bool {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if ((*this).IsFlagged != 0) {
            (*this).IsFlagged = (false as u32);
            (*this).Owner = HousesType_HOUSE_NONE;
            (unsafe { CellClass::Flag_Update(this) });
            (unsafe { CellClass::Redraw_Objects(this, false) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Flag_Update(this: *mut Self) {
        if ((*this).IsFlagged != 0) && (!(!((*this).CTFFlag).is_null())) {
            (unsafe { CellClass::Flag_Create(this) });
        } else if (!((*this).IsFlagged != 0)) && (!((*this).CTFFlag).is_null()) {
            (unsafe { CellClass::Flag_Destroy(this) });
        }
    }
pub unsafe fn Flag_Create(this: *mut Self) {
        if !(!((*this).CTFFlag).is_null()) {
            (*this).CTFFlag = {
                let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                AnimClass::construct_1(
                    __p,
                    AnimType_ANIM_FLAG,
                    (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                    0_u8,
                    (1 as c_char),
                    true,
                );
                __p
            };
            if ((*this).CTFFlag).is_null() {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorClass_AnimClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_105,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut anim: *mut AnimClass = (*(unsafe {
                                DynamicVectorClass_AnimClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_105,
                                    )),
                                    i,
                                )
                            }));
                            if (((unsafe { AnimClass::to_AnimType_3(&raw const (*anim)) }) as i32)
                                != (AnimType_ANIM_FLAG as i32))
                            {
                                (unsafe { AbstractClass::Delete_This(&raw mut (*(anim as *mut AbstractClass))) });
                                break 'loop_;
                            }
                        }
                        i.prefix_inc();
                    }
                }
                (*this).CTFFlag = {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        AnimType_ANIM_FLAG,
                        (unsafe { CellClass::Cell_Coord((this).cast_const()) }),
                        0_u8,
                        (1 as c_char),
                        true,
                    );
                    __p
                };
            }
            assert!(!(((*this).CTFFlag).is_null()));
            (unsafe {
                let _house: HousesType = (*this).Owner;
                AnimClass::Set_Owner(&raw mut (*(*this).CTFFlag), _house)
            });
        }
    }
pub unsafe fn Flag_Destroy(this: *mut Self) {
        {
            let mut __p = (*this).CTFFlag;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).CTFFlag = std::ptr::null_mut();
    }
pub unsafe fn Shimmer(this: *mut Self) {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut object: *mut ObjectClass =
            (unsafe { CellClass::Cell_Occupier((this).cast_const()) });
        'loop_: while !(object).is_null() {
            (unsafe { ObjectClass::Do_Shimmer(&raw mut (*object)) });
            object = (*object).Next;
        }
    }
pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        let mut ptr: *mut ObjectClass = (*this).OccupierPtr;
        'loop_: while (!(ptr).is_null()) && (!((*ptr).IsActive != 0)) {
            ptr = (*ptr).Next;
            (*(&raw const (*this).OccupierPtr).cast_mut()) = std::ptr::null_mut();
        }
        return (ptr);
    }
pub unsafe fn Set_Mapped_56(this: *mut Self, mut house: HousesType, mut set: bool) {
        let mut shift: i32 = (house as i32);
        if set {
            (*this).IsMappedByPlayerMask |= (((1) << (shift)) as u32);
        } else {
            (*this).IsMappedByPlayerMask &= (!((1) << (shift)) as u32);
        }
    }
pub unsafe fn Set_Mapped_57(this: *mut Self, mut player: *mut HouseClass, mut set: bool) {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            (unsafe { CellClass::Set_Mapped_56(this, (*(*player).Class).House, set) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                && ((*player).IsHuman != 0)
            {
                (*this).IsMapped = (set as u32);
            }
        }
    }
pub unsafe fn Is_Mapped_58(this: *const Self, mut house: HousesType) -> bool {
        let mut shift: i32 = (house as i32);
        return if ((((*this).IsMappedByPlayerMask) & (((1) << (shift)) as u32)) != 0) {
            true
        } else {
            false
        };
    }
pub unsafe fn Is_Mapped_59(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            return (unsafe { CellClass::Is_Mapped_58(this, (*(*player).Class).House) });
        }
        return false;
    }
pub unsafe fn Set_Visible_60(this: *mut Self, mut house: HousesType, mut set: bool) {
        let mut shift: i32 = (house as i32);
        if set {
            (*this).IsVisibleByPlayerMask |= (((1) << (shift)) as u32);
        } else {
            (*this).IsVisibleByPlayerMask &= (!((1) << (shift)) as u32);
        }
    }
pub unsafe fn Set_Visible_61(this: *mut Self, mut player: *mut HouseClass, mut set: bool) {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            (unsafe { CellClass::Set_Visible_60(this, (*(*player).Class).House, set) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                && ((*player).IsHuman != 0)
            {
                (*this).IsVisible = (set as u32);
            }
        }
    }
pub unsafe fn Is_Visible_62(this: *const Self, mut house: HousesType) -> bool {
        let mut shift: i32 = (house as i32);
        return if ((((*this).IsVisibleByPlayerMask) & (((1) << (shift)) as u32)) != 0) {
            true
        } else {
            false
        };
    }
pub unsafe fn Is_Visible_63(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            return (unsafe { CellClass::Is_Visible_62(this, (*(*player).Class).House) });
        }
        return false;
    }
pub unsafe fn Override_Land_Type(this: *mut Self, mut type_: LandType) {
        (*this).OverrideLand = type_;
    }
pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut ignoreinfantry: bool,
        mut ignorevehicles: bool,
    ) -> bool {
        let mut composite: i32 = ((*this).Flag.Composite as i32);
        if ignoreinfantry {
            composite &= 224;
        }
        if ignorevehicles {
            composite &= 95;
        }
        if ((composite) != (0)) {
            return (false);
        }
        let mut overlay: *const OverlayTypeClass = std::ptr::null();
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            overlay = (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
        }
        if (!((overlay).is_null())) && ((*overlay).IsWall != 0) {
            return (false);
        }
        return (true);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _even_162_SyncCell<T>(T);
impl<T> std::ops::Deref for _even_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _even_162_SyncCell<T> {}
unsafe impl<T> Send for _even_162_SyncCell<T> {}

unsafe fn __static_init__even_162() -> _even_162_SyncCell<[FacingType; 5]> {
    _even_162_SyncCell(unsafe {
    [
        FacingType_FACING_N,
        FacingType_FACING_S,
        FacingType_FACING_SW,
        FacingType_FACING_W,
        FacingType_FACING_NW,
    ]

    })
}

/// The static, initialised exactly once.
pub static _even_162: std::sync::OnceLock<_even_162_SyncCell<[FacingType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _even_162_get() -> &'static [FacingType; 5] {
    &_even_162.get_or_init(|| unsafe { __static_init__even_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _even_162_get_mut() -> &'static mut [FacingType; 5] {
    let cell = _even_162.get_or_init(|| unsafe { __static_init__even_162() });
    &mut (*(cell as *const _even_162_SyncCell<[FacingType; 5]> as *mut _even_162_SyncCell<[FacingType; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _odd_163_SyncCell<T>(T);
impl<T> std::ops::Deref for _odd_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _odd_163_SyncCell<T> {}
unsafe impl<T> Send for _odd_163_SyncCell<T> {}

unsafe fn __static_init__odd_163() -> _odd_163_SyncCell<[FacingType; 5]> {
    _odd_163_SyncCell(unsafe {
    [
        FacingType_FACING_N,
        FacingType_FACING_NE,
        FacingType_FACING_E,
        FacingType_FACING_SE,
        FacingType_FACING_S,
    ]

    })
}

/// The static, initialised exactly once.
pub static _odd_163: std::sync::OnceLock<_odd_163_SyncCell<[FacingType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _odd_163_get() -> &'static [FacingType; 5] {
    &_odd_163.get_or_init(|| unsafe { __static_init__odd_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _odd_163_get_mut() -> &'static mut [FacingType; 5] {
    let cell = _odd_163.get_or_init(|| unsafe { __static_init__odd_163() });
    &mut (*(cell as *const _odd_163_SyncCell<[FacingType; 5]> as *mut _odd_163_SyncCell<[FacingType; 5]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offsets_164_SyncCell<T>(T);
impl<T> std::ops::Deref for _offsets_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offsets_164_SyncCell<T> {}
unsafe impl<T> Send for _offsets_164_SyncCell<T> {}

unsafe fn __static_init__offsets_164() -> _offsets_164_SyncCell<[FacingType; 5]> {
    _offsets_164_SyncCell(unsafe {
        [
            FacingType_FACING_N,
            FacingType_FACING_E,
            FacingType_FACING_S,
            FacingType_FACING_W,
            FacingType_FACING_NONE,
        ]

    })
}

/// The static, initialised exactly once.
pub static _offsets_164: std::sync::OnceLock<_offsets_164_SyncCell<[FacingType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offsets_164_get() -> &'static [FacingType; 5] {
    &_offsets_164.get_or_init(|| unsafe { __static_init__offsets_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offsets_164_get_mut() -> &'static mut [FacingType; 5] {
    let cell = _offsets_164.get_or_init(|| unsafe { __static_init__offsets_164() });
    &mut (*(cell as *const _offsets_164_SyncCell<[FacingType; 5]> as *mut _offsets_164_SyncCell<[FacingType; 5]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sequence_165_SyncCell<T>(T);
impl<T> std::ops::Deref for _sequence_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sequence_165_SyncCell<T> {}
unsafe impl<T> Send for _sequence_165_SyncCell<T> {}

unsafe fn __static_init__sequence_165() -> _sequence_165_SyncCell<[[u8; 4]; 5]> {
    _sequence_165_SyncCell(unsafe {
    [
        [1_u8, 2_u8, 3_u8, 4_u8],
        [0_u8, 2_u8, 3_u8, 4_u8],
        [0_u8, 1_u8, 4_u8, 3_u8],
        [0_u8, 1_u8, 4_u8, 2_u8],
        [0_u8, 2_u8, 3_u8, 1_u8],
    ]

    })
}

/// The static, initialised exactly once.
pub static _sequence_165: std::sync::OnceLock<_sequence_165_SyncCell<[[u8; 4]; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sequence_165_get() -> &'static [[u8; 4]; 5] {
    &_sequence_165.get_or_init(|| unsafe { __static_init__sequence_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sequence_165_get_mut() -> &'static mut [[u8; 4]; 5] {
    let cell = _sequence_165.get_or_init(|| unsafe { __static_init__sequence_165() });
    &mut (*(cell as *const _sequence_165_SyncCell<[[u8; 4]; 5]> as *mut _sequence_165_SyncCell<[[u8; 4]; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _alternate_166_SyncCell<T>(T);
impl<T> std::ops::Deref for _alternate_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _alternate_166_SyncCell<T> {}
unsafe impl<T> Send for _alternate_166_SyncCell<T> {}

unsafe fn __static_init__alternate_166() -> _alternate_166_SyncCell<[[u8; 4]; 4]> {
    _alternate_166_SyncCell(unsafe {
        [
            [1_u8, 2_u8, 3_u8, 4_u8],
            [2_u8, 3_u8, 4_u8, 1_u8],
            [3_u8, 4_u8, 1_u8, 2_u8],
            [4_u8, 1_u8, 2_u8, 3_u8],
        ]

    })
}

/// The static, initialised exactly once.
pub static _alternate_166: std::sync::OnceLock<_alternate_166_SyncCell<[[u8; 4]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _alternate_166_get() -> &'static [[u8; 4]; 4] {
    &_alternate_166.get_or_init(|| unsafe { __static_init__alternate_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _alternate_166_get_mut() -> &'static mut [[u8; 4]; 4] {
    let cell = _alternate_166.get_or_init(|| unsafe { __static_init__alternate_166() });
    &mut (*(cell as *const _alternate_166_SyncCell<[[u8; 4]; 4]> as *mut _alternate_166_SyncCell<[[u8; 4]; 4]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adj_169_SyncCell<T>(T);
impl<T> std::ops::Deref for _adj_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adj_169_SyncCell<T> {}
unsafe impl<T> Send for _adj_169_SyncCell<T> {}

unsafe fn __static_init__adj_169() -> _adj_169_SyncCell<[i32; 9]> {
    _adj_169_SyncCell(unsafe {  [0, 1, 3, 4, 6, 7, 8, 10, 11]
    })
}

/// The static, initialised exactly once.
pub static _adj_169: std::sync::OnceLock<_adj_169_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adj_169_get() -> &'static [i32; 9] {
    &_adj_169.get_or_init(|| unsafe { __static_init__adj_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adj_169_get_mut() -> &'static mut [i32; 9] {
    let cell = _adj_169.get_or_init(|| unsafe { __static_init__adj_169() });
    &mut (*(cell as *const _adj_169_SyncCell<[i32; 9]> as *mut _adj_169_SyncCell<[i32; 9]>)).0
}
pub type anon_170 = u32;
pub const anon_170_MONEY: anon_170 = 0;
pub const anon_170_UNIT: anon_170 = 1;
pub const anon_170_NUKE: anon_170 = 2;
pub const anon_170_ION: anon_170 = 3;
pub const anon_170_NUKE_MISSILE: anon_170 = 4;
pub const anon_170_ION_BLAST: anon_170 = 5;
pub const anon_170_AIR_STRIKE: anon_170 = 6;
pub const anon_170_HEAL_BASE: anon_170 = 7;
pub const anon_170_CLOAK: anon_170 = 8;
pub const anon_170_EXPLOSION: anon_170 = 9;
pub const anon_170_NAPALM: anon_170 = 10;
pub const anon_170_SQUAD: anon_170 = 11;
pub const anon_170_VISCEROID: anon_170 = 12;
pub const anon_170_DARKNESS: anon_170 = 13;
pub const anon_170_REVEAL: anon_170 = 14;
pub const anon_170_TOTAL_CRATES: anon_170 = 15;

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _what_171_SyncCell<T>(T);
impl<T> std::ops::Deref for _what_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _what_171_SyncCell<T> {}
unsafe impl<T> Send for _what_171_SyncCell<T> {}

unsafe fn __static_init__what_171() -> _what_171_SyncCell<[i32; 34]> {
    _what_171_SyncCell(unsafe {
    [
        (anon_170_DARKNESS as i32),
        (anon_170_DARKNESS as i32),
        (anon_170_REVEAL as i32),
        (anon_170_REVEAL as i32),
        (anon_170_NUKE as i32),
        (anon_170_NUKE_MISSILE as i32),
        (anon_170_ION_BLAST as i32),
        (anon_170_ION_BLAST as i32),
        (anon_170_AIR_STRIKE as i32),
        (anon_170_AIR_STRIKE as i32),
        (anon_170_AIR_STRIKE as i32),
        (anon_170_AIR_STRIKE as i32),
        (anon_170_HEAL_BASE as i32),
        (anon_170_HEAL_BASE as i32),
        (anon_170_CLOAK as i32),
        (anon_170_CLOAK as i32),
        (anon_170_EXPLOSION as i32),
        (anon_170_EXPLOSION as i32),
        (anon_170_EXPLOSION as i32),
        (anon_170_EXPLOSION as i32),
        (anon_170_NAPALM as i32),
        (anon_170_NAPALM as i32),
        (anon_170_NAPALM as i32),
        (anon_170_SQUAD as i32),
        (anon_170_SQUAD as i32),
        (anon_170_SQUAD as i32),
        (anon_170_SQUAD as i32),
        (anon_170_SQUAD as i32),
        (anon_170_UNIT as i32),
        (anon_170_UNIT as i32),
        (anon_170_UNIT as i32),
        (anon_170_UNIT as i32),
        (anon_170_UNIT as i32),
        (anon_170_VISCEROID as i32),
    ]

    })
}

/// The static, initialised exactly once.
pub static _what_171: std::sync::OnceLock<_what_171_SyncCell<[i32; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _what_171_get() -> &'static [i32; 34] {
    &_what_171.get_or_init(|| unsafe { __static_init__what_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _what_171_get_mut() -> &'static mut [i32; 34] {
    let cell = _what_171.get_or_init(|| unsafe { __static_init__what_171() });
    &mut (*(cell as *const _what_171_SyncCell<[i32; 34]> as *mut _what_171_SyncCell<[i32; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _inf_172_SyncCell<T>(T);
impl<T> std::ops::Deref for _inf_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _inf_172_SyncCell<T> {}
unsafe impl<T> Send for _inf_172_SyncCell<T> {}

unsafe fn __static_init__inf_172() -> _inf_172_SyncCell<[InfantryType; 12]> {
    _inf_172_SyncCell(unsafe {
        [
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E1,
            InfantryType_INFANTRY_E2,
            InfantryType_INFANTRY_E3,
            InfantryType_INFANTRY_E4,
            InfantryType_INFANTRY_E5,
            InfantryType_INFANTRY_E7,
            InfantryType_INFANTRY_RAMBO,
        ]

    })
}

/// The static, initialised exactly once.
pub static _inf_172: std::sync::OnceLock<_inf_172_SyncCell<[InfantryType; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _inf_172_get() -> &'static [InfantryType; 12] {
    &_inf_172.get_or_init(|| unsafe { __static_init__inf_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _inf_172_get_mut() -> &'static mut [InfantryType; 12] {
    let cell = _inf_172.get_or_init(|| unsafe { __static_init__inf_172() });
    &mut (*(cell as *const _inf_172_SyncCell<[InfantryType; 12]> as *mut _inf_172_SyncCell<[InfantryType; 12]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *ANIMATION_STAGES_27_get();
    *BACKUP_INTO_REFINERY_30_get();
    *OUT_OF_REFINERY_31_get();
    *OUT_OF_WEAPON_FACTORY_32_get();
    *ACTION_WINLOSE_34_get();
    *STEP_COUNT_36_get();
    *FULL_LOAD_CREDITS_37_get();
    *TIBERIUM_STEP_38_get();
    *PRIMARY_43_get();
    *ARCHIVE_44_get();
    *SELL_45_get();
}
