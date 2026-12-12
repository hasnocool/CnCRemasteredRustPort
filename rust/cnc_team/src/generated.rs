use std::ffi::{c_char, c_void};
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
pub type MissionType = i8;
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
pub type FormationType = u8;
pub const FormationType_FORMATION_NONE: FormationType = 0;
pub const FormationType_FORMATION_TIGHT: FormationType = 1;
pub const FormationType_FORMATION_LOOSE: FormationType = 2;
pub const FormationType_FORMATION_WEDGE_N: FormationType = 3;
pub const FormationType_FORMATION_WEDGE_E: FormationType = 4;
pub const FormationType_FORMATION_WEDGE_S: FormationType = 5;
pub const FormationType_FORMATION_WEDGE_W: FormationType = 6;
pub const FormationType_FORMATION_LINE_NS: FormationType = 7;
pub const FormationType_FORMATION_LINE_EW: FormationType = 8;
pub const FormationType_FORMATION_COUNT: FormationType = 9;
pub const FormationType_FORMATION_FIRST: FormationType = 0;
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
pub unsafe fn operator_bitor_0(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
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
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type MarkType = u8;
pub const MarkType_MARK_NONE: MarkType = 0;
pub const MarkType_MARK_REDRAW: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_SILO: StructType = 7;
pub const StructType_STRUCT_TREETOP: StructType = 8;
pub const StructType_STRUCT_REFINERY: StructType = 9;
pub const StructType_STRUCT_BARRACKS: StructType = 10;
pub const StructType_STRUCT_TENT: StructType = 11;
pub const StructType_STRUCT_HELIPAD: StructType = 12;
pub const StructType_STRUCT_APAD: StructType = 13;
pub const StructType_STRUCT_AIRSTRIP: StructType = 14;
pub const StructType_STRUCT_V2FACT: StructType = 15;
pub const StructType_STRUCT_SPYCEN: StructType = 16;
pub const StructType_STRUCT_DEAD_TREES: StructType = 17;
pub const StructType_STRUCT_MISSILE_SILO: StructType = 18;
pub const StructType_STRUCT_CONSTRUCTION_YARD: StructType = 19;
pub const StructType_STRUCT_GUN_TURRET: StructType = 20;
pub const StructType_STRUCT_THENF: StructType = 21;
pub const StructType_STRUCT_SAM_SITE: StructType = 22;
pub const StructType_STRUCT_REPAIR: StructType = 23;
pub const StructType_STRUCT_FAKE: StructType = 24;
pub const StructType_STRUCT_KENNEL: StructType = 25;
pub const StructType_STRUCT_COUNT: StructType = 26;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_DOG: InfantryType = 3;
pub const InfantryType_INFANTRY_SPY: InfantryType = 4;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 5;
pub const InfantryType_INFANTRY_C1: InfantryType = 6;
pub const InfantryType_INFANTRY_C2: InfantryType = 7;
pub const InfantryType_INFANTRY_C3: InfantryType = 8;
pub const InfantryType_INFANTRY_C4: InfantryType = 9;
pub const InfantryType_INFANTRY_C5: InfantryType = 10;
pub const InfantryType_INFANTRY_C6: InfantryType = 11;
pub const InfantryType_INFANTRY_C7: InfantryType = 12;
pub const InfantryType_INFANTRY_C8: InfantryType = 13;
pub const InfantryType_INFANTRY_C9: InfantryType = 14;
pub const InfantryType_INFANTRY_C10: InfantryType = 15;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 16;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 17;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 18;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 19;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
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
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_GUNBOAT: VesselType = 0;
pub const VesselType_VESSEL_DESTROYER: VesselType = 1;
pub const VesselType_VESSEL_SUBMARINE: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_CRUISER: VesselType = 4;
pub const VesselType_VESSEL_CARRIER: VesselType = 5;
pub const VesselType_VESSEL_COUNT: VesselType = 6;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 133;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 235;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 236;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 238;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 239;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 241;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 242;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 378;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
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
pub unsafe fn Build_Target_1(mut kind: RTTIType, mut value: i32) -> i32 {
    return (((((kind as u8) as i32) << (24)) | ((value as i32) & (16777215))) as i32);
}
pub unsafe fn Target_Value_2(mut t: i32) -> i32 {
    return ((t) & (16777215));
}
pub unsafe fn Target_Kind_3(mut t: i32) -> RTTIType {
    return ((((t) >> (24)) as u8) as RTTIType);
}
pub unsafe fn Is_Target_Cell_4(mut t: i32) -> bool {
    return (((unsafe { Target_Kind_3(t) }) as i32) == (RTTIType_RTTI_CELL as i32));
}
pub unsafe fn Is_Target_Object_5(mut t: i32) -> bool {
    return ((t) != (0 as i32))
        && (((unsafe { Target_Kind_3(t) }) as i32) != (RTTIType_RTTI_CELL as i32));
}
pub unsafe fn Coord_X_6(mut c: u32) -> i32 {
    return (((c) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_7(mut c: u32) -> i32 {
    return ((((c) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn XY_Coord_8(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) | ((((y) & (65535)) as u32) << (16))) as u32);
}
pub unsafe fn Cell_X_9(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_10(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_11(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_12(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (((unsafe { Cell_X_9(cell) }) * (256)) + ((256) / (2)));
        let _y: i32 = (((unsafe { Cell_Y_10(cell) }) * (256)) + ((256) / (2)));
        XY_Coord_8(_x, _y)
    });
}
pub unsafe fn Coord_Cell_13(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = (((unsafe { Coord_X_6(coord) }) >> (8)) & (255));
        let _y: i32 = (((unsafe { Coord_Y_7(coord) }) >> (8)) & (255));
        XY_Cell_11(_x, _y)
    });
}
pub unsafe fn Distance_14(mut a: u32, mut b: u32) -> i32 {
    let mut dx: i32 = ((unsafe { Coord_X_6(a) }) - (unsafe { Coord_X_6(b) }));
    let mut dy: i32 = ((unsafe { Coord_Y_7(a) }) - (unsafe { Coord_Y_7(b) }));
    return (((unsafe { sqrt_15(((((dx) * (dx)) + ((dy) * (dy))) as f64)) }) / (256_f64)) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNCRec {
    pub Kind: i32,
    pub Obj: *mut c_void,
    pub A: i32,
    pub B: i32,
}
pub unsafe fn CNC_Record_21(mut kind: i32, mut obj: *mut c_void, mut a: i32, mut b: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)) < (512)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_19))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)) as usize]
            .Kind = kind;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_19))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)) as usize]
            .Obj = obj;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_19))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)) as usize]
            .A = a;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_19))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)) as usize]
            .B = b;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_20)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32);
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
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub DelayTime: u32,
    pub Started: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started)
            .write(((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32));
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
            let mut value: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16))
                as u32)
                .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return 0_u32;
        }
        return remain;
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn operator_assign_6(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).DelayTime = set;
        (*this).Started = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32);
        (*this).WasStarted = true;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
        return (*this).Ptr;
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut HouseClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut p: *mut HouseClass,
    ) -> *mut CCPtr_HouseClass_ {
        (*this).Ptr = p;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamClass_ {
    pub Ptr: *mut TeamClass,
}
impl CCPtr_TeamClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut TeamClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutTeamClass(this: *const Self) -> *mut TeamClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamClass {
        return (*this).Ptr;
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut p: *mut TeamClass,
    ) -> *mut CCPtr_TeamClass_ {
        (*this).Ptr = p;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerClass_ {
    pub Ptr: *mut TriggerClass,
}
impl CCPtr_TriggerClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TriggerClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutTriggerClass(this: *const Self) -> *mut TriggerClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TriggerClass {
        return (*this).Ptr;
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut p: *mut TriggerClass,
    ) -> *mut CCPtr_TriggerClass_ {
        (*this).Ptr = p;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr: *mut TeamTypeClass,
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TeamTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamTypeClass {
        return (*this).Ptr;
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
}
pub unsafe fn operator_ne_23(mut l: *mut TeamClass, r: *const CCPtr_TeamClass_) -> bool {
    return ((l)
        != ((unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*r)) }) as *mut TeamClass));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmartPtr_FootClass_ {
    pub Ptr: *mut FootClass,
}
impl SmartPtr_FootClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut FootClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutFootClass(this: *const Self) -> *mut FootClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut FootClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_eq(this: *const Self, mut r: *mut FootClass) -> bool {
        return (((*this).Ptr) == (r));
    }
    pub unsafe fn operator_ne(this: *const Self, mut r: *mut FootClass) -> bool {
        return (((*this).Ptr) != (r));
    }
    pub unsafe fn operator_assign_9(
        this: *mut Self,
        mut p: *mut FootClass,
    ) -> *mut SmartPtr_FootClass_ {
        (*this).Ptr = p;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponTypeClass {}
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
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (*this).MaxPassengersVal;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
    pub IsDog: bool,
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
pub struct UnitTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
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
pub struct AircraftTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
    pub IsFixedWing: bool,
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
#[derive(Copy, Clone)]
pub struct VesselTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {}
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
pub union anon_24 {
    pub Formation: FormationType,
    pub Quarry: QuarryType,
    pub Mission: MissionType,
    pub Value: i32,
}
impl Default for anon_24 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: anon_24,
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
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub Trigger: CCPtr_TriggerTypeClass_,
    pub Origin: i32,
    pub Number: i32,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionClass; 20],
    pub ClassCount: i32,
    pub Members: [TeamMemberClass; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub IsHuman: u32,
    pub IsPlayerControl: u32,
    pub AllyFlag: bool,
}
impl HouseClass {
    pub unsafe fn Is_Ally(this: *const Self, mut other: *const HouseClass) -> bool {
        return (*this).AllyFlag;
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub AttachCount: i32,
    pub TargetVal: i32,
    pub SpringResult: bool,
}
impl TriggerClass {
    pub unsafe fn construct_1(this: *mut Self, t: *const CCPtr_TriggerTypeClass_) {
        (&raw mut (*this).AttachCount).write(0);
        (&raw mut (*this).TargetVal).write((0 as i32));
        (&raw mut (*this).SpringResult).write(false);
        (unsafe { CNC_Record_21(20, (this as *mut c_void), 0, 0) });
    }
    pub unsafe fn Spring(this: *mut Self, mut ev: TEventType) -> bool {
        return (*this).SpringResult;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).TargetVal;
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
#[derive(Copy, Clone, Default)]
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
}
impl AbstractClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
                (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
                (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = 1_u32;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (unsafe {
            let _kind: RTTIType = (*this).RTTI;
            let _value: i32 = (*this).ID;
            Build_Target_1(_kind, _value)
        });
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        AbstractClass::construct_1(this as *mut AbstractClass, x);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (unsafe { CNC_Record_21(9, (this as *mut c_void), (mark as i32), 0) });
        return true;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut m: MissionType) {
        (*this).Mission = m;
        (unsafe { CNC_Record_21(1, (this as *mut c_void), (m as i32), 0) });
    }
    pub unsafe fn Commence(this: *mut Self) {
        (unsafe { CNC_Record_21(6, (this as *mut c_void), 0, 0) });
    }
    pub unsafe fn Is_Recruitable_Mission(mut m: MissionType) -> bool {
        if ((m as i32) == (MissionType_MISSION_NONE as i32)) {
            return true;
        }
        if ((m as i32) < (0)) || ((m as i32) >= (64)) {
            return true;
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MissionRecruitable_22))
            [(m as i32) as usize];
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        MissionClass::construct_2(this as *mut MissionClass, rtti, id);
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0 as i32));
        (&raw mut (*this).SuspendedTarCom).write((0 as i32));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        MissionClass::construct_1(this as *mut MissionClass, x);
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0 as i32));
        (&raw mut (*this).SuspendedTarCom).write((0 as i32));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).TypePtr);
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).TypePtr;
    }
    pub unsafe fn Assign_Target(this: *mut Self, mut t: i32) {
        (*this).TarCom = t;
        (unsafe { CNC_Record_21(2, (this as *mut c_void), (t as i32), 0) });
    }
    pub unsafe fn In_Range(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        return false;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: i32,
    pub SuspendedNavCom: i32,
    pub ArchiveTarget: i32,
    pub Team: CCPtr_TeamClass_,
    pub Member: *mut FootClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub IsInitiated: u32,
    pub IsFormationMove: u32,
    pub IsScanLimited: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub IronCurtainCountDown: i32,
    pub MoebiusCountDown: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub WeaponEquipped: bool,
    pub GreatestThreatVal: i32,
    pub CanEnterResult: MoveType,
    pub SafetyCell: i16,
    pub AdjustDestCell: i16,
    pub HasAdjustDest: bool,
    pub Attached: *mut FootClass,
}
impl FootClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id);
        (&raw mut (*this).NavCom).write((0 as i32));
        (&raw mut (*this).SuspendedNavCom).write((0 as i32));
        (&raw mut (*this).ArchiveTarget).write((0 as i32));
        CCPtr_TeamClass_::construct_1(&raw mut (*this).Team, std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_2(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsFormationMove).write(0_u32);
        (&raw mut (*this).IsScanLimited).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).IronCurtainCountDown).write(0);
        (&raw mut (*this).MoebiusCountDown).write(0);
        (&raw mut (*this).Group).write(0);
        (&raw mut (*this).XFormOffset).write(0);
        (&raw mut (*this).YFormOffset).write(0);
        (&raw mut (*this).FormationSpeed).write(SpeedType_SPEED_NONE);
        (&raw mut (*this).FormationMaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).WeaponEquipped).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0 as i32));
        (&raw mut (*this).CanEnterResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).AdjustDestCell).write((-1_i32 as i16));
        (&raw mut (*this).HasAdjustDest).write(false);
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).NavCom).write((0 as i32));
        (&raw mut (*this).SuspendedNavCom).write((0 as i32));
        (&raw mut (*this).ArchiveTarget).write((0 as i32));
        CCPtr_TeamClass_::construct_1(&raw mut (*this).Team, std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_2(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsFormationMove).write(0_u32);
        (&raw mut (*this).IsScanLimited).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).IronCurtainCountDown).write(0);
        (&raw mut (*this).MoebiusCountDown).write(0);
        (&raw mut (*this).Group).write(0);
        (&raw mut (*this).XFormOffset).write(0);
        (&raw mut (*this).YFormOffset).write(0);
        (&raw mut (*this).FormationSpeed).write(SpeedType_SPEED_NONE);
        (&raw mut (*this).FormationMaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).WeaponEquipped).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0 as i32));
        (&raw mut (*this).CanEnterResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).AdjustDestCell).write((-1_i32 as i16));
        (&raw mut (*this).HasAdjustDest).write(false);
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn Assign_Destination(this: *mut Self, mut t: i32) {
        (*this).NavCom = t;
        (unsafe { CNC_Record_21(3, (this as *mut c_void), (t as i32), 0) });
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self) {
        (*this).Mission = MissionType_MISSION_GUARD;
        (unsafe { CNC_Record_21(4, (this as *mut c_void), 0, 0) });
    }
    pub unsafe fn Attach_Trigger(this: *mut Self, mut t: CCPtr_TriggerClass_) {
        (*this).Trigger = t;
        (unsafe {
            CNC_Record_21(
                5,
                (this as *mut c_void),
                ((t.Ptr as *mut c_void) as i32),
                0,
            )
        });
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return !(((*this).Attached).is_null());
    }
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        return (*this).Attached;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (*this).InRadio;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return (*this).RiskVal;
    }
    pub unsafe fn Greatest_Threat(this: *const Self, mut threat: ThreatType) -> i32 {
        return (*this).GreatestThreatVal;
    }
    pub unsafe fn Is_Weapon_Equipped(this: *const Self) -> bool {
        return (*this).WeaponEquipped;
    }
    pub unsafe fn Can_Enter_Cell(this: *const Self, mut cell: i16) -> MoveType {
        return (*this).CanEnterResult;
    }
    pub unsafe fn Safety_Point(
        this: *const Self,
        mut from: i16,
        mut near_cell: i16,
        mut a: i32,
        mut b: i32,
    ) -> i16 {
        return (*this).SafetyCell;
    }
    pub unsafe fn Adjust_Dest(this: *const Self, mut cell: i16) -> i16 {
        return if (*this).HasAdjustDest {
            (*this).AdjustDestCell
        } else {
            cell
        };
    }
    pub unsafe fn Transmit_Message(this: *mut Self, mut msg: RadioMessageType) {
        (unsafe { CNC_Record_21(8, (this as *mut c_void), (msg as i32), 0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: i32,
    pub SuspendedNavCom: i32,
    pub ArchiveTarget: i32,
    pub Team: CCPtr_TeamClass_,
    pub Member: *mut FootClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub IsInitiated: u32,
    pub IsFormationMove: u32,
    pub IsScanLimited: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub IronCurtainCountDown: i32,
    pub MoebiusCountDown: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub WeaponEquipped: bool,
    pub GreatestThreatVal: i32,
    pub CanEnterResult: MoveType,
    pub SafetyCell: i16,
    pub AdjustDestCell: i16,
    pub HasAdjustDest: bool,
    pub Attached: *mut FootClass,
    pub Type: InfantryType,
    pub Class: *const InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_INFANTRY, id);
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
    pub unsafe fn Do_Action(this: *mut Self, mut action: DoType) {
        (unsafe { CNC_Record_21(7, (this as *mut c_void), (action as i32), 0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: i32,
    pub SuspendedNavCom: i32,
    pub ArchiveTarget: i32,
    pub Team: CCPtr_TeamClass_,
    pub Member: *mut FootClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub IsInitiated: u32,
    pub IsFormationMove: u32,
    pub IsScanLimited: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub IronCurtainCountDown: i32,
    pub MoebiusCountDown: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub WeaponEquipped: bool,
    pub GreatestThreatVal: i32,
    pub CanEnterResult: MoveType,
    pub SafetyCell: i16,
    pub AdjustDestCell: i16,
    pub HasAdjustDest: bool,
    pub Attached: *mut FootClass,
    pub Type: UnitType,
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_UNIT, id);
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
    pub unsafe fn Teleport_To(this: *mut Self, mut cell: i16) {
        (*this).Coord = (unsafe { Cell_Coord_12(cell) });
        (unsafe { CNC_Record_21(11, (this as *mut c_void), (cell as i32), 0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: i32,
    pub SuspendedNavCom: i32,
    pub ArchiveTarget: i32,
    pub Team: CCPtr_TeamClass_,
    pub Member: *mut FootClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub IsInitiated: u32,
    pub IsFormationMove: u32,
    pub IsScanLimited: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub IronCurtainCountDown: i32,
    pub MoebiusCountDown: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub WeaponEquipped: bool,
    pub GreatestThreatVal: i32,
    pub CanEnterResult: MoveType,
    pub SafetyCell: i16,
    pub AdjustDestCell: i16,
    pub HasAdjustDest: bool,
    pub Attached: *mut FootClass,
    pub Class: *const AircraftTypeClass,
    pub Height: i32,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_AIRCRAFT, id);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Height).write(0);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: i32,
    pub SuspendedNavCom: i32,
    pub ArchiveTarget: i32,
    pub Team: CCPtr_TeamClass_,
    pub Member: *mut FootClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub IsInitiated: u32,
    pub IsFormationMove: u32,
    pub IsScanLimited: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub IronCurtainCountDown: i32,
    pub MoebiusCountDown: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub WeaponEquipped: bool,
    pub GreatestThreatVal: i32,
    pub CanEnterResult: MoveType,
    pub SafetyCell: i16,
    pub AdjustDestCell: i16,
    pub HasAdjustDest: bool,
    pub Attached: *mut FootClass,
    pub Type: VesselType,
    pub Class: *const VesselTypeClass,
}
impl VesselClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_VESSEL, id);
        (&raw mut (*this).Type).write(VesselType_VESSEL_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: VesselType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: VesselType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub Type: StructType,
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        TechnoClass::construct_2(this as *mut TechnoClass, RTTIType_RTTI_BUILDING, id);
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub TType: TemplateType,
    pub Obj: *mut ObjectClass,
    pub Bldg: *mut BuildingClass,
    pub ThreatVal: i32,
    pub InRadarVal: bool,
}
impl CellClass {
    pub unsafe fn Cell_Object(this: *const Self) -> *mut ObjectClass {
        return (*this).Obj;
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        return (*this).Bldg;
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
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*this).Cells[(((cell as u16) as i32) & (16383)) as usize];
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*this).Cells[(((cell as u16) as i32) & (16383)) as usize];
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut (*this).Cells
            [((((unsafe { Coord_Cell_13(coord) }) as u16) as i32) & (16383)) as usize];
    }
    pub unsafe fn operator_index_5(this: *const Self, mut coord: u32) -> *const CellClass {
        return &(*this).Cells
            [((((unsafe { Coord_Cell_13(coord) }) as u16) as i32) & (16383)) as usize];
    }
    pub unsafe fn Cell_Threat(this: *const Self, mut cell: i16, mut house: HousesType) -> i32 {
        return (*this).Cells[(((cell as u16) as i32) & (16383)) as usize].ThreatVal;
    }
    pub unsafe fn Nearby_Location(this: *const Self, mut cell: i16, mut speed: SpeedType) -> i16 {
        return cell;
    }
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        return (*this).Cells[(((cell as u16) as i32) & (16383)) as usize].InRadarVal;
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
pub struct ScenarioClass {
    pub Waypoint: [i16; 256],
}
impl ScenarioClass {
    pub unsafe fn Set_Global_To(this: *mut Self, mut v: i32, mut on: bool) {
        (unsafe {
            CNC_Record_21(
                10,
                (this as *mut c_void),
                (v as i32),
                if on { 1 } else { 0 },
            )
        });
    }
    pub unsafe fn Do_BW_Fade(this: *mut Self) -> bool {
        (unsafe { CNC_Record_21(12, (this as *mut c_void), 0, 0) });
        return true;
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
pub struct RulesClass {
    pub StrayDistance: i32,
    pub SuspendDelay: i32,
    pub PatrolTime: i32,
    pub IronCurtainDuration: i32,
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
pub struct TeamHeap {
    pub Active: [bool; 64],
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_BuildingClass_ {
    pub P: [*mut BuildingClass; 64],
    pub N: i32,
}
impl CNCList_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_BuildingClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_InfantryClass_ {
    pub P: [*mut InfantryClass; 64],
    pub N: i32,
}
impl CNCList_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_InfantryClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_UnitClass_ {
    pub P: [*mut UnitClass; 64],
    pub N: i32,
}
impl CNCList_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_UnitClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_UnitClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_AircraftClass_ {
    pub P: [*mut AircraftClass; 64],
    pub N: i32,
}
impl CNCList_AircraftClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_AircraftClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_VesselClass_ {
    pub P: [*mut VesselClass; 64],
    pub N: i32,
}
impl CNCList_VesselClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut VesselClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_VesselClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_VesselClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_TriggerClass_ {
    pub P: [*mut TriggerClass; 64],
    pub N: i32,
}
impl CNCList_TriggerClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_TriggerClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamFormDataStruct {
    pub TeamMaxSpeed: [MPHType; 64],
    pub TeamSpeed: [SpeedType; 64],
}
impl Default for TeamFormDataStruct {
    fn default() -> Self {
        unsafe {
            TeamFormDataStruct {
                TeamMaxSpeed: [0_u8; 64],
                TeamSpeed: [(0 as c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Class: CCPtr_TeamTypeClass_,
    pub House: CCPtr_HouseClass_,
    pub Bits: u32,
    pub Zone: i32,
    pub ClosestMember: i32,
    pub MissionTarget: i32,
    pub Target: i32,
    pub Total: i32,
    pub Risk: i32,
    pub Formation: FormationType,
    pub SuspendTimer: CDTimerClass_FrameTimerClass_,
    pub Trigger: CCPtr_TriggerClass_,
    pub CurrentMission: i32,
    pub TimeOut: CDTimerClass_FrameTimerClass_,
    pub Member: SmartPtr_FootClass_,
    pub Quantity: [u8; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl TeamClass {
    #[inline]
    pub fn get_IsForcedActive(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForcedActive(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsHasBeen(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHasBeen(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsFullStrength(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFullStrength(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsUnderStrength(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnderStrength(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsReforming(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReforming(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLagging(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLagging(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsAltered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAltered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_JustAltered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_JustAltered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsMoving(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoving(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsNextMission(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNextMission(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsLeaveMap(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeaveMap(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_Suspended(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Suspended(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

}

impl TeamClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: *const TeamTypeClass,
        mut owner: *mut HouseClass,
    ) {
        AbstractClass::construct_2(this as *mut AbstractClass, RTTIType_RTTI_TEAM, TeamHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)), this as *const TeamClass));
        CCPtr_TeamTypeClass_::construct_2(&raw mut (*this).Class, (type_ as *mut TeamTypeClass));
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, owner);
        (*this).set_IsForcedActive((false as u32));
        (*this).set_IsHasBeen((false as u32));
        (*this).set_IsFullStrength((false as u32));
        (*this).set_IsUnderStrength((true as u32));
        (*this).set_IsReforming((false as u32));
        (*this).set_IsLagging((false as u32));
        (*this).set_IsAltered((true as u32));
        (*this).set_JustAltered((false as u32));
        (*this).set_IsMoving((false as u32));
        (*this).set_IsNextMission((true as u32));
        (*this).set_IsLeaveMap((false as u32));
        (*this).set_Suspended((false as u32));
        (&raw mut (*this).Zone).write((0 as i32));
        (&raw mut (*this).ClosestMember).write((0 as i32));
        (&raw mut (*this).MissionTarget).write((0 as i32));
        (&raw mut (*this).Target).write((0 as i32));
        (&raw mut (*this).Total).write(0);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Formation).write(FormationType_FORMATION_NONE);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SuspendTimer, 0_u32);
        CCPtr_TriggerClass_::construct_2(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).CurrentMission).write(-1_i32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).TimeOut, 0_u32);
        SmartPtr_FootClass_::construct_2(&raw mut (*this).Member, std::ptr::null_mut());
        (&raw mut (*this).Quantity).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        ();
        ();
        ();
        if (owner).is_null() {
            (unsafe {
                let _p: *mut HouseClass = (unsafe {
                    HouseClass::As_Pointer(
                        (*(unsafe {
                            CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .House,
                    )
                });
                CCPtr_HouseClass_::operator_assign_12(&raw mut (*this).House, _p)
            });
        }
        {
            let mut __tmp_0 = { ((*this).Quantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 5]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        if (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) })).Origin)
            != (-1_i32))
        {
            (*this).Zone = (unsafe {
                As_Target_38(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28)).Waypoint[((*(unsafe {
                        CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Origin)
                        as usize],
                )
            });
        }
        (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Number
            .postfix_inc();
        if (unsafe {
            CCPtr_TriggerTypeClass_::Is_Valid(
                &raw const (*(unsafe {
                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Trigger,
            )
        }) {
            (unsafe {
                let _p: *mut TriggerClass = {
                    let mut __p: *mut TriggerClass = Box::leak(Box::new(std::mem::zeroed()));
                    TriggerClass::construct_1(
                        __p,
                        &(*(unsafe {
                            CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .Trigger,
                    );
                    __p
                };
                CCPtr_TriggerClass_::operator_assign_12(&raw mut (*this).Trigger, _p)
            });
        }
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        AbstractClass::construct_1(this as *mut AbstractClass, x);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Class, x);
        CCPtr_HouseClass_::construct_1(&raw mut (*this).House, x);
        (*this).set_IsForcedActive(0_u32);
        (*this).set_IsHasBeen(0_u32);
        (*this).set_IsFullStrength(0_u32);
        (*this).set_IsUnderStrength(0_u32);
        (*this).set_IsReforming(0_u32);
        (*this).set_IsLagging(0_u32);
        (*this).set_IsAltered(0_u32);
        (*this).set_JustAltered(0_u32);
        (*this).set_IsMoving(0_u32);
        (*this).set_IsNextMission(0_u32);
        (*this).set_IsLeaveMap(0_u32);
        (*this).set_Suspended(0_u32);
        (&raw mut (*this).Zone).write(0_i32);
        (&raw mut (*this).ClosestMember).write(0_i32);
        (&raw mut (*this).MissionTarget).write(0_i32);
        (&raw mut (*this).Target).write(0_i32);
        (&raw mut (*this).Total).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Formation).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SuspendTimer, x);
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, x);
        (&raw mut (*this).CurrentMission).write(0_i32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).TimeOut, x);
        SmartPtr_FootClass_::construct_1(&raw mut (*this).Member, x);
        (&raw mut (*this).Quantity).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
pub unsafe fn operator_new_6(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Is_Empty(this: *const Self) -> bool {
        return (((unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) })
            as *mut c_void)
            .is_null());
    }
pub unsafe fn Force_Active(this: *mut Self) {
        (*this).set_IsForcedActive( (true as u32));
        (*this).set_IsUnderStrength( (false as u32));
    }
pub unsafe fn Init() {
        (unsafe {
            TeamHeap::Free_All(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)))
        });
    }
pub unsafe fn operator_new_5(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TeamHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)))
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut TeamClass)).IsActive = (false as u32);
        }
        (unsafe {
            TeamHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)),
                (ptr as *mut TeamClass),
            )
        });
    }
pub unsafe fn Assign_Mission_Target(this: *mut Self, mut new_target: i32) {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        if (((*this).MissionTarget) != (0 as i32)) {
            'loop_: while !((unit).is_null()) {
                let mut tar: bool = (((*unit).TarCom) == ((*this).MissionTarget));
                let mut nav: bool = (((*unit).NavCom) == ((*this).MissionTarget));
                if (tar) || (nav) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_GUARD)
                    });
                    if nav {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                    }
                    if tar {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                    }
                }
                unit = (*unit).Member;
            }
        }
        if (((*this).Target) == ((*this).MissionTarget))
            || (!(unsafe { Target_Legal_41((*this).Target) }))
        {
            (*this).MissionTarget = {
                (*this).Target = new_target;
                (*this).Target
            };
        } else {
            (*this).MissionTarget = new_target;
        }
    }
pub unsafe fn AI(this: *mut Self) {
        ();
        ();
        let mut desired: i32 = 0;
        let mut old_under: i32 = ((*this).get_IsUnderStrength() as i32);
        let mut old_full: i32 = ((*this).get_IsFullStrength() as i32);
        if ((*this).get_Suspended() != 0) {
            if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).SuspendTimer) })
                != (0_u32))
            {
                return;
            }
            (*this).set_Suspended( (false as u32));
        }
        if ((*this).get_IsAltered() != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < ((*(unsafe {
                        CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .ClassCount))
                {
                    'for_body: {
                        desired += (*(unsafe {
                            CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .Members[(index) as usize]
                            .Quantity;
                    }
                    index.postfix_inc();
                }
            }
            ();
            if ((*this).Total != 0) {
                (*this).set_IsFullStrength( ((((*this).Total) == (desired)) as u32));
                if ((*this).get_IsFullStrength() != 0) {
                    (*this).set_IsHasBeen( (true as u32));
                }
                if ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .IsReinforcable
                    != 0)
                {
                    if ((desired) > (2)) {
                        (*this).set_IsUnderStrength( ((((*this).Total) <= ((desired) / (3))) as u32));
                    } else {
                        (*this).set_IsUnderStrength( ((((*this).Total) < (desired)) as u32));
                    }
                } else {
                    (*this).set_IsUnderStrength( (!((*this).get_IsHasBeen() != 0) as u32));
                }
                (*this).set_JustAltered((false as u32));
                (*this).set_IsAltered((*this).get_JustAltered());
            } else {
                (*this).set_IsUnderStrength( (true as u32));
                (*this).set_IsFullStrength( (false as u32));
                (*this).Zone = (0 as i32);
                if ((*this).get_IsHasBeen() != 0)
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).Type as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                {
                    if ((*this).get_IsLeaveMap() != 0) {
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    CNCList_TriggerClass_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicTriggers_37,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut trig: *mut TriggerClass = (unsafe {
                                        CNCList_TriggerClass_::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LogicTriggers_37,
                                            )),
                                            index,
                                        )
                                    });
                                    if (unsafe {
                                        TriggerClass::Spring(
                                            &raw mut (*trig),
                                            TEventType_TEVENT_LEAVES_MAP,
                                        )
                                    }) {
                                        index.postfix_dec();
                                        if ((unsafe {
                                            CNCList_TriggerClass_::Count(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut LogicTriggers_37,
                                                )),
                                            )
                                        }) == (0))
                                        {
                                            break 'loop_;
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    TeamClass::destruct(this); TeamClass::operator_delete(this as *mut c_void);
                    return;
                }
            }
            if ((old_under) != ((*this).get_IsUnderStrength() as i32)) {
                (*this).set_IsReforming( (true as u32));
            }
        }
        if ((*this).get_IsMoving() != 0) && ((*this).get_IsUnderStrength() != 0) {
            (*this).set_IsMoving( (false as u32));
            (*this).CurrentMission = -1_i32;
            if ((*this).Total != 0) {
                (unsafe {
                    let _center: *mut i32 = &mut (*this).Zone;
                    let _obj_center: *mut i32 = &mut (*this).ClosestMember;
                    TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
                });
                let mut dest: i16 = (unsafe { As_Cell_42((*this).Zone) });
                let mut max: i32 = 2147483647;
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_BuildingClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_32,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut b: *mut BuildingClass = (unsafe {
                                CNCList_BuildingClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_32,
                                    )),
                                    index,
                                )
                            });
                            if (((!((b).is_null())) && (!((*b).IsInLimbo != 0)))
                                && (unsafe {
                                    ((*b).House.Ptr) == ((*this).House.Ptr)
                                }))
                                && (((*(*b).Class).PrimaryWeapon).is_null())
                            {
                                let mut cell: i16 = (unsafe {
                                    Coord_Cell_13(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                    )
                                });
                                let mut dist: i32 = ((unsafe {
                                    Distance_14(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                        (unsafe { As_Coord_43((*this).Zone) }),
                                    )
                                }) * ((unsafe {
                                    MapClass::Cell_Threat(
                                        &raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                        cell,
                                        (*(*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*this).House,
                                            )
                                        }))
                                        .Class)
                                            .House,
                                    )
                                }) + (1)));
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*b),
                                        StructType_STRUCT_REPAIR,
                                    )
                                }) {
                                    dist /= 2;
                                }
                                if ((dist) < (max)) {
                                    cell = (unsafe {
                                        let _from: i16 = (unsafe { As_Cell_42((*this).Zone) });
                                        FootClass::Safety_Point(
                                            &raw const (*(unsafe {
                                                TeamClass::Fetch_A_Leader((this).cast_const())
                                            })
                                            .cast_const()),
                                            _from,
                                            cell,
                                            2,
                                            4,
                                        )
                                    });
                                    if ((cell as i32) != (-1_i32)) {
                                        max = dist;
                                        dest = cell;
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                (*this).Target = (unsafe { As_Target_38(dest) });
                (unsafe { TeamClass::Coordinate_Move(this) });
                return;
            } else {
                (*this).Zone = (0 as i32);
            }
        }
        if (!((*this).get_IsMoving() != 0))
            && (((*this).get_IsFullStrength() != 0) || ((*this).get_IsForcedActive() != 0))
        {
            (*this).set_IsMoving( (true as u32));
            (*this).set_IsHasBeen( (true as u32));
            (*this).set_IsUnderStrength( (false as u32));
            let mut techno: *mut FootClass =
                (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
            let mut doaction: DoType = if (unsafe { Percent_Chance_44(50) }) {
                DoType_DO_GESTURE1
            } else {
                DoType_DO_GESTURE2
            };
            'loop_: while !(techno).is_null() {
                if (unsafe { _Is_It_Breathing_39((techno).cast_const()) })
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe {
                        InfantryClass::Do_Action(
                            &raw mut (*(techno as *mut InfantryClass)),
                            doaction,
                        )
                    });
                }
                if ((*this).get_IsReforming() != 0) || ((*this).get_IsForcedActive() != 0) {
                    (*techno).IsInitiated = (true as u32);
                }
                techno = (*techno).Member;
            }
            (*this).CurrentMission = -1_i32;
            (*this).set_IsNextMission( (true as u32));
        }
        if ((((*this).get_IsReforming() != 0) || ((*this).get_IsMoving() != 0))
            || (((*this).Zone) == (0 as i32)))
            || (((*this).ClosestMember) == (0 as i32))
        {
            (unsafe {
                let _center: *mut i32 = &mut (*this).Zone;
                let _obj_center: *mut i32 = &mut (*this).ClosestMember;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        if ((!((*this).get_IsMoving() != 0))
            || ((!((*this).get_IsFullStrength() != 0))
                && ((*(unsafe {
                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .IsReinforcable
                    != 0)))
            && (((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .IsHuman
                != 0))
                || (!((*this).get_IsHasBeen() != 0)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32)))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < ((*(unsafe {
                        CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .ClassCount))
                {
                    'for_body: {
                        if (((*this).Quantity[(index) as usize] as i32)
                            < ((*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Members[(index) as usize]
                                .Quantity))
                        {
                            (unsafe { TeamClass::Recruit(this, index) });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if (unsafe {
            SmartPtr_FootClass_::operator_eq(&raw const (*this).Member, std::ptr::null_mut())
        }) && ((*this).get_IsHasBeen() != 0)
        {
            if ((*this).get_IsLeaveMap() != 0) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_TriggerClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicTriggers_37,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut trig: *mut TriggerClass = (unsafe {
                                CNCList_TriggerClass_::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicTriggers_37,
                                    )),
                                    index,
                                )
                            });
                            if (unsafe {
                                TriggerClass::Spring(&raw mut (*trig), TEventType_TEVENT_LEAVES_MAP)
                            }) {
                                index.postfix_dec();
                                if ((unsafe {
                                    CNCList_TriggerClass_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicTriggers_37,
                                        )),
                                    )
                                }) == (0))
                                {
                                    break 'loop_;
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            TeamClass::destruct(this); TeamClass::operator_delete(this as *mut c_void);
            return;
        }
        if (((*this).get_IsMoving() != 0) && (!((*this).get_IsReforming() != 0)))
            && ((*this).get_IsNextMission() != 0)
        {
            (*this).set_IsNextMission( (false as u32));
            (*this).CurrentMission.postfix_inc();
            if (((*this).CurrentMission)
                < ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .MissionCount))
            {
                let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .MissionList[((*this).CurrentMission) as usize]
                    as *mut TeamMissionClass)
                    .cast_const();
                (unsafe {
                    CDTimerClass_FrameTimerClass_::operator_assign_6(
                        &raw mut (*this).TimeOut,
                        ((((*mission).Data.Value) * (((15) * (60)) / (10))) as u32),
                    )
                });
                (*this).Target = (0 as i32);
                'switch: {
                    match { ((*mission).Mission as i32) } {
                        __v if __v == (TeamMissionType_TMISSION_MOVECELL as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(
                                    this,
                                    (unsafe { As_Target_38((((*mission).Data.Value) as i16)) }),
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_MOVE as i32) => {
                            if (((*mission).Data.Value as u32) < (101_u32))
                                && (unsafe {
                                    SmartPtr_FootClass_::operator_ne(
                                        &raw const (*this).Member,
                                        std::ptr::null_mut(),
                                    )
                                })
                            {
                                let mut leader: *mut FootClass =
                                    (unsafe { TeamClass::Fetch_A_Leader((this).cast_const()) });
                                let mut movecell: i16 =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28))
                                        .Waypoint
                                        [((*mission).Data.Value) as usize];
                                if !(unsafe { TeamClass::Is_Leaving_Map((this).cast_const()) }) {
                                    if (((unsafe {
                                        FootClass::Can_Enter_Cell(
                                            &raw const (*(leader).cast_const()),
                                            movecell,
                                        )
                                    }) as i32)
                                        != (MoveType_MOVE_OK as i32))
                                    {
                                        movecell = (unsafe {
                                            MapClass::Nearby_Location(
                                                &raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                                movecell,
                                                (*(unsafe {
                                                    TechnoClass::Techno_Type_Class(&raw const (*(leader as *const TechnoClass)),
                                                    )
                                                }))
                                                .Speed,
                                            )
                                        });
                                    }
                                }
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        (unsafe { As_Target_38(movecell) }),
                                    )
                                });
                                (*this).Target = (unsafe { As_Target_38(movecell) });
                            }
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_ATT_WAYPT as i32)
                            || __v == (TeamMissionType_TMISSION_PATROL as i32)
                            || __v == (TeamMissionType_TMISSION_SPY as i32) =>
                        {
                            if (((*mission).Data.Value as u32) < (101_u32)) {
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        (unsafe {
                                            As_Target_38(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Scen_28,
                                                ))
                                                .Waypoint
                                                    [((*mission).Data.Value) as usize],
                                            )
                                        }),
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(this, (*mission).Data.Value)
                            });
                            break 'switch;
                        }
                        _ => {
                            (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
                            break 'switch;
                        }
                    }
                };
            } else {
                TeamClass::destruct(this); TeamClass::operator_delete(this as *mut c_void);
                return;
            }
        }
        if (((unsafe {
            SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
        }) && ((*this).get_IsMoving() != 0))
            && (!((*this).get_IsReforming() != 0)))
            && (!((*this).get_IsUnderStrength() != 0))
        {
            if !(unsafe { Target_Legal_41((*this).Target) }) {
                (*this).Target = (*this).MissionTarget;
            }
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_PATROL as i32) => {
                        (unsafe { TeamClass::TMission_Patrol(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_FORMATION as i32) => {
                        (unsafe { TeamClass::TMission_Formation(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32)
                        || __v == (TeamMissionType_TMISSION_ATTACK as i32) =>
                    {
                        (unsafe { TeamClass::TMission_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_LOAD as i32) => {
                        (unsafe { TeamClass::TMission_Load(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_DEPLOY as i32) => {
                        (unsafe { TeamClass::TMission_Deploy(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_UNLOAD as i32) => {
                        (unsafe { TeamClass::TMission_Unload(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_MOVE as i32)
                        || __v == (TeamMissionType_TMISSION_MOVECELL as i32) =>
                    {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_INVULNERABLE as i32) => {
                        (unsafe { TeamClass::TMission_Invulnerable(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_GUARD as i32) => {
                        (unsafe { TeamClass::Coordinate_Regroup(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_DO as i32) => {
                        (unsafe { TeamClass::Coordinate_Do(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_SET_GLOBAL as i32) => {
                        (unsafe { TeamClass::TMission_Set_Global(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATT_WAYPT as i32) => {
                        if !(unsafe { Target_Legal_41((*this).MissionTarget) }) {
                            (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
                            (*this).set_IsNextMission( (true as u32));
                        } else {
                            (unsafe { TeamClass::Coordinate_Attack(this) });
                        }
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_SPY as i32) => {
                        (unsafe { TeamClass::TMission_Spy(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_HOUND_DOG as i32) => {
                        (unsafe { TeamClass::TMission_Follow(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_LOOP as i32) => {
                        (unsafe { TeamClass::TMission_Loop(this) });
                        break 'switch;
                    }
                    _ => {}
                }
            };
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_GUARD as i32) => {
                        if ((unsafe {
                            CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).TimeOut)
                        }) == (0_u32))
                        {
                            (*this).set_IsNextMission( (true as u32));
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if ((*this).get_IsMoving() != 0) {
                (*this).set_IsReforming( (!(unsafe { TeamClass::Coordinate_Regroup(this) }) as u32));
            } else {
                (unsafe { TeamClass::Coordinate_Move(this) });
            }
        }
    }
pub unsafe fn Add(this: *mut Self, mut obj: *mut FootClass) -> bool {
        ();
        ();
        if !(!(obj).is_null()) {
            return (false);
        }
        let mut typeindex: i32 = 0_i32;
        if !(unsafe { TeamClass::Can_Add((this).cast_const(), obj, &mut typeindex) }) {
            return (false);
        }
        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*obj).Team) }) {
            (unsafe {
                let _arg0: *mut FootClass = obj;
                TeamClass::Remove(
                    &raw mut (*(unsafe {
                        CCPtr_TeamClass_::operator_arrow(&raw const (*obj).Team)
                    })),
                    _arg0,
                    -1_i32,
                )
            });
        }
        (*this).Quantity[(typeindex) as usize].postfix_inc();
        (*obj).IsInitiated = ((unsafe {
            SmartPtr_FootClass_::operator_eq(&raw const (*this).Member, std::ptr::null_mut())
        }) as u32);
        (*obj).Member =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        (unsafe { SmartPtr_FootClass_::operator_assign_9(&raw mut (*this).Member, obj) });
        (unsafe { CCPtr_TeamClass_::operator_assign_12(&raw mut (*obj).Team, this) });
        if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) }) {
            (unsafe { FootClass::Attach_Trigger(&raw mut (*(obj as *mut FootClass)), (*this).Trigger) });
        }
        (*this).Total.postfix_inc();
        (*this).Risk += (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
        if (((*this).Zone) == (0 as i32)) {
            (unsafe {
                let _center: *mut i32 = &mut (*this).Zone;
                let _obj_center: *mut i32 = &mut (*this).ClosestMember;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        (*this).set_JustAltered((true as u32));
        (*this).set_IsAltered((*this).get_JustAltered());
        return (true);
    }
pub unsafe fn Can_Add(this: *const Self, mut obj: *mut FootClass, mut typeindex: *mut i32) -> bool {
        ();
        ();
        if (((unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*obj).Team) }).cast_const())
            == (this))
        {
            return (false);
        }
        if ((!(unsafe { _Is_It_Breathing_39((obj).cast_const()) }))
            || (unsafe { FootClass::In_Radio_Contact(&raw const (*(obj).cast_const())) }))
            || (unsafe {
                ((*obj).House.Ptr) != ((*this).House.Ptr)
            })
        {
            return (false);
        }
        if (((*obj).Mission as i32) != (MissionType_MISSION_NONE as i32))
            && (!(unsafe { MissionClass::Is_Recruitable_Mission((*obj).Mission) }))
        {
            return (false);
        }
        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*obj).Team) })
            && (((*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(
                    &raw const (*(unsafe {
                        CCPtr_TeamClass_::operator_arrow(&raw const (*obj).Team)
                    }))
                    .Class,
                )
            }))
            .RecruitPriority)
                >= ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .RecruitPriority))
        {
            return (false);
        }
        if ((((unsafe { AbstractClass::What_Am_I(&raw const (*(obj as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32))
            && (!(((*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(obj as *const TechnoClass))) }))
                .PrimaryWeapon)
                .is_null())))
            && (!((*obj).Ammo != 0))
        {
            return (false);
        }
        (*typeindex) = 0;
        'loop_: while ((*typeindex)
            < ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .ClassCount))
        {
            'for_body: {
                if (((*(unsafe {
                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Members[(*typeindex) as usize]
                    .Class)
                    == (unsafe { TechnoClass::Class_Of(&raw const (*(obj as *const TechnoClass))) }))
                {
                    break 'loop_;
                }
            }
            (*typeindex).postfix_inc();
        }
        if ((*typeindex)
            == ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .ClassCount))
        {
            return (false);
        }
        if (((*this).Quantity[(*typeindex) as usize] as i32)
            >= ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Members[(*typeindex) as usize]
                .Quantity))
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Remove(this: *mut Self, mut obj: *mut FootClass, mut typeindex: i32) -> bool {
        ();
        ();
        if (unsafe {
            let _l: *mut TeamClass = this;
            operator_ne_23(_l, &(*obj).Team)
        }) {
            return (true);
        }
        if (unsafe {
            ((*obj).Trigger.Ptr) == ((*this).Trigger.Ptr)
        }) && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House) }))
            .IsPlayerControl
            != 0))
        {
            (unsafe {
                FootClass::Attach_Trigger(&raw mut (*(obj as *mut FootClass)), {
                    let mut __v: CCPtr_TriggerClass_ = std::mem::zeroed();
                    CCPtr_TriggerClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                    __v
                })
            });
        }
        if ((typeindex) == (-1_i32)) {
            typeindex = 0;
            'loop_: while ((typeindex)
                < ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .ClassCount))
            {
                'for_body: {
                    if (((*(unsafe {
                        CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Members[(typeindex) as usize]
                        .Class)
                        == (unsafe { TechnoClass::Class_Of(&raw const (*(obj as *const TechnoClass))) }))
                    {
                        break 'loop_;
                    }
                }
                typeindex.postfix_inc();
            }
        }
        if ((typeindex)
            < ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .ClassCount))
        {
            (*this).Quantity[(typeindex) as usize].postfix_dec();
        }
        let mut initiated: bool = false;
        let mut prev: *mut FootClass = std::ptr::null_mut();
        let mut curr: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut found: bool = false;
        'loop_: while (!((curr).is_null())) && ((!(found)) || (!(initiated))) {
            if ((curr) == (obj)) {
                if !((prev).is_null()) {
                    (*prev).Member = (*curr).Member;
                } else {
                    (unsafe {
                        SmartPtr_FootClass_::operator_assign_9(
                            &raw mut (*this).Member,
                            (*curr).Member,
                        )
                    });
                }
                let mut temp: *mut FootClass = (*curr).Member;
                (*curr).Member = std::ptr::null_mut();
                (unsafe {
                    CCPtr_TeamClass_::operator_assign_12(
                        &raw mut (*curr).Team,
                        std::ptr::null_mut(),
                    )
                });
                (*curr).SuspendedMission = MissionType_MISSION_NONE;
                (*curr).SuspendedNavCom = (0 as i32);
                (*curr).SuspendedTarCom = (0 as i32);
                curr = temp;
                (*this).Total.postfix_dec();
                found = true;
                (*this).Risk -= (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
                continue 'loop_;
            }
            initiated = ((initiated as i32) | ((*curr).IsInitiated as i32)) != 0;
            prev = curr;
            curr = (*curr).Member;
        }
        (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*(obj as *mut FootClass))) });
        if (!(initiated))
            && (unsafe {
                SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
            })
        {
            (*(unsafe { SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member) }))
                .IsInitiated = (true as u32);
            (*this).Zone = (0 as i32);
        }
        (*this).set_JustAltered((true as u32));
        (*this).set_IsAltered((*this).get_JustAltered());
        return (true);
    }
pub unsafe fn Recruit(this: *mut Self, mut typeindex: i32) -> i32 {
        ();
        ();
        let mut center: u32 = (unsafe { As_Coord_43((*this).Zone) });
        if (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) })).Origin)
            != (-1_i32))
        {
            center = (unsafe {
                Cell_Coord_12(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28)).Waypoint[((*(unsafe {
                        CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Origin)
                        as usize],
                )
            });
        }
        let mut added: i32 = 0;
        if (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Members[(typeindex) as usize]
            .Quantity)
            > ((*this).Quantity[(typeindex) as usize] as i32))
        {
            'switch: {
                match {
                    ((unsafe {
                        TechnoTypeClass::What_Am_I(
                            &raw const (*(*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Members[(typeindex) as usize]
                                .Class),
                        )
                    }) as i32)
                } {
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                        || __v == (RTTIType_RTTI_INFANTRY as i32) =>
                    {
                        {
                            let mut best: *mut InfantryClass = std::ptr::null_mut();
                            let mut bestdist: i32 = -1_i32;
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        CNCList_InfantryClass_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_33,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut infantry: *mut InfantryClass = (unsafe {
                                            CNCList_InfantryClass_::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Infantry_33,
                                                )),
                                                index,
                                            )
                                        });
                                        let mut d: i32 = (unsafe {
                                            ObjectClass::Distance_6(&raw const (*(infantry as *const ObjectClass)), center)
                                        });
                                        if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                            && (unsafe {
                                                TeamClass::Can_Add(
                                                    (this).cast_const(),
                                                    (infantry as *mut FootClass),
                                                    &mut typeindex,
                                                )
                                            })
                                        {
                                            best = infantry;
                                            bestdist = d;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                            if !(best).is_null() {
                                (unsafe {
                                    TechnoClass::Assign_Target(&raw mut (*(best as *mut TechnoClass)), (0 as i32))
                                });
                                (unsafe { TeamClass::Add(this, (best as *mut FootClass)) });
                                added.postfix_inc();
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                    {
                        {
                            let mut best: *mut AircraftClass = std::ptr::null_mut();
                            let mut bestdist: i32 = -1_i32;
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        CNCList_AircraftClass_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Aircraft_35,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut aircraft: *mut AircraftClass = (unsafe {
                                            CNCList_AircraftClass_::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Aircraft_35,
                                                )),
                                                index,
                                            )
                                        });
                                        let mut d: i32 = (unsafe {
                                            ObjectClass::Distance_6(&raw const (*(aircraft as *const ObjectClass)), center)
                                        });
                                        if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                            && (unsafe {
                                                TeamClass::Can_Add(
                                                    (this).cast_const(),
                                                    (aircraft as *mut FootClass),
                                                    &mut typeindex,
                                                )
                                            })
                                        {
                                            best = aircraft;
                                            bestdist = d;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                            if !(best).is_null() {
                                (unsafe {
                                    TechnoClass::Assign_Target(&raw mut (*(best as *mut TechnoClass)), (0 as i32))
                                });
                                (unsafe { TeamClass::Add(this, (best as *mut FootClass)) });
                                added.postfix_inc();
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32)
                        || __v == (RTTIType_RTTI_UNIT as i32) =>
                    {
                        {
                            let mut best: *mut UnitClass = std::ptr::null_mut();
                            let mut bestdist: i32 = -1_i32;
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        CNCList_UnitClass_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_34,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut unit: *mut UnitClass = (unsafe {
                                            CNCList_UnitClass_::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Units_34,
                                                )),
                                                index,
                                            )
                                        });
                                        let mut d: i32 = (unsafe {
                                            ObjectClass::Distance_6(&raw const (*(unit as *const ObjectClass)), center)
                                        });
                                        if (unsafe {
                                            ((*unit).House.Ptr) == ((*this).House.Ptr)
                                        }) && ((((*unit).Class) as *const TechnoTypeClass)
                                            == ((*(unsafe {
                                                CCPtr_TeamTypeClass_::operator_arrow(
                                                    &raw const (*this).Class,
                                                )
                                            }))
                                            .Members
                                                [(typeindex) as usize]
                                                .Class))
                                        {
                                            if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                                && (unsafe {
                                                    TeamClass::Can_Add(
                                                        (this).cast_const(),
                                                        (unit as *mut FootClass),
                                                        &mut typeindex,
                                                    )
                                                })
                                            {
                                                best = unit;
                                                bestdist = d;
                                            }
                                        }
                                        if !(best).is_null() {
                                            (unsafe {
                                                TechnoClass::Assign_Target(&raw mut (*(best as *mut TechnoClass)),
                                                    (0 as i32),
                                                )
                                            });
                                            (unsafe { TeamClass::Add(this, (best as *mut FootClass)) });
                                            added.postfix_inc();
                                            let mut f: *mut FootClass = (unsafe {
                                                FootClass::Attached_Object(&raw const (*(best as *const FootClass)))
                                            });
                                            'loop__2: while !(f).is_null() {
                                                (unsafe { TeamClass::Add(this, f) });
                                                f = (((*f).Next as *mut ObjectClass)
                                                    as *mut FootClass);
                                            }
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_VESSELTYPE as i32)
                        || __v == (RTTIType_RTTI_VESSEL as i32) =>
                    {
                        {
                            let mut best: *mut VesselClass = std::ptr::null_mut();
                            let mut bestdist: i32 = -1_i32;
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        CNCList_VesselClass_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Vessels_36,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut vessel: *mut VesselClass = (unsafe {
                                            CNCList_VesselClass_::Ptr(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Vessels_36,
                                                )),
                                                index,
                                            )
                                        });
                                        let mut d: i32 = (unsafe {
                                            ObjectClass::Distance_6(&raw const (*(vessel as *const ObjectClass)), center)
                                        });
                                        if (unsafe {
                                            ((*vessel).House.Ptr) == ((*this).House.Ptr)
                                        }) && ((((*vessel).Class) as *const TechnoTypeClass)
                                            == ((*(unsafe {
                                                CCPtr_TeamTypeClass_::operator_arrow(
                                                    &raw const (*this).Class,
                                                )
                                            }))
                                            .Members
                                                [(typeindex) as usize]
                                                .Class))
                                        {
                                            if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                                && (unsafe {
                                                    TeamClass::Can_Add(
                                                        (this).cast_const(),
                                                        (vessel as *mut FootClass),
                                                        &mut typeindex,
                                                    )
                                                })
                                            {
                                                best = vessel;
                                                bestdist = d;
                                            }
                                        }
                                        if !(best).is_null() {
                                            (unsafe {
                                                TechnoClass::Assign_Target(&raw mut (*(best as *mut TechnoClass)),
                                                    (0 as i32),
                                                )
                                            });
                                            (unsafe { TeamClass::Add(this, (best as *mut FootClass)) });
                                            added.postfix_inc();
                                            let mut f: *mut FootClass = (unsafe {
                                                FootClass::Attached_Object(&raw const (*(best as *const FootClass)))
                                            });
                                            'loop__3: while !(f).is_null() {
                                                (unsafe { TeamClass::Add(this, f) });
                                                f = (((*f).Next as *mut ObjectClass)
                                                    as *mut FootClass);
                                            }
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        return (added);
    }
pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool) {
        ();
        ();
        if (((*this).Target) == (target)) {
            (*this).Target = (0 as i32);
        }
        if (((*this).MissionTarget) == (target)) {
            (*this).MissionTarget = (0 as i32);
        }
        if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) })
            && ((unsafe {
                TriggerClass::As_Target(
                    &raw const (*(unsafe {
                        CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                    })
                    .cast_const()),
                )
            }) == (target))
        {
            (unsafe {
                CCPtr_TriggerClass_::operator_assign_12(
                    &raw mut (*this).Trigger,
                    std::ptr::null_mut(),
                )
            });
        }
    }
pub unsafe fn Calc_Center(this: *const Self, mut center: *mut i32, close_member: *mut i32) {
        ();
        ();
        (*close_member) = (0 as i32);
        (*center) = (0 as i32);
        let mut team_member: *const FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) })
                .cast_const();
        if (team_member).is_null() {
            return;
        }
        if ((((*this).CurrentMission) >= (0)) && (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .MissionList[((*this).CurrentMission) as usize]
            .Mission as i32)
            == (TeamMissionType_TMISSION_HOUND_DOG as i32)))
        {
            if !(!(team_member).is_null()) {
                return;
            }
            let mut closest: *const FootClass = std::ptr::null();
            let mut distance: i32 = -1_i32;
            {
                let mut unit_index: i32 = 0;
                'loop_: while ((unit_index)
                    < (unsafe {
                        CNCList_UnitClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_34)),
                        )
                    }))
                {
                    'for_body: {
                        let mut trial_unit: *const FootClass = (unsafe {
                            CNCList_UnitClass_::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_34,
                                )),
                                unit_index,
                            ) as *const FootClass
                        });
                        if ((unsafe { _Is_It_Breathing_39(trial_unit) })
                            && (unsafe {
                                HouseClass::Is_Ally(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(
                                            &raw const (*trial_unit).House,
                                        )
                                    })
                                    .cast_const()),
                                    (unsafe {
                                        CCPtr_HouseClass_::to_pmutHouseClass(
                                            &raw const (*this).House,
                                        )
                                    })
                                    .cast_const(),
                                )
                            }))
                            && (((unsafe {
                                CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*trial_unit).Team)
                            })
                            .cast_const())
                                != (this))
                        {
                            let mut trial_distance: i32 = (unsafe {
                                ObjectClass::Distance_7(&raw const (*(team_member as *const ObjectClass)), (trial_unit as *const AbstractClass))
                            });
                            if ((distance) == (-1_i32)) || ((trial_distance) < (distance)) {
                                distance = trial_distance;
                                closest = trial_unit;
                            }
                        }
                    }
                    unit_index.postfix_inc();
                }
            }
            {
                let mut infantry_index: i32 = 0;
                'loop_: while ((infantry_index)
                    < (unsafe {
                        CNCList_InfantryClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_33,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut trial_infantry: *const FootClass = (unsafe {
                            CNCList_InfantryClass_::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_33,
                                )),
                                infantry_index,
                            ) as *const FootClass
                        });
                        if ((unsafe { _Is_It_Breathing_39(trial_infantry) })
                            && (unsafe {
                                HouseClass::Is_Ally(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(
                                            &raw const (*trial_infantry).House,
                                        )
                                    })
                                    .cast_const()),
                                    (unsafe {
                                        CCPtr_HouseClass_::to_pmutHouseClass(
                                            &raw const (*this).House,
                                        )
                                    })
                                    .cast_const(),
                                )
                            }))
                            && (((unsafe {
                                CCPtr_TeamClass_::to_pmutTeamClass(
                                    &raw const (*trial_infantry).Team,
                                )
                            })
                            .cast_const())
                                != (this))
                        {
                            let mut trial_distance: i32 = (unsafe {
                                ObjectClass::Distance_7(&raw const (*(team_member as *const ObjectClass)), (trial_infantry as *const AbstractClass))
                            });
                            if ((distance) == (-1_i32)) || ((trial_distance) < (distance)) {
                                distance = trial_distance;
                                closest = trial_infantry;
                            }
                        }
                    }
                    infantry_index.postfix_inc();
                }
            }
            {
                let mut vessel_index: i32 = 0;
                'loop_: while ((vessel_index)
                    < (unsafe {
                        CNCList_VesselClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_36)),
                        )
                    }))
                {
                    'for_body: {
                        let mut trial_vessel: *const FootClass = (unsafe {
                            CNCList_VesselClass_::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_36,
                                )),
                                vessel_index,
                            ) as *const FootClass
                        });
                        if ((unsafe { _Is_It_Breathing_39(trial_vessel) })
                            && (unsafe {
                                HouseClass::Is_Ally(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(
                                            &raw const (*trial_vessel).House,
                                        )
                                    })
                                    .cast_const()),
                                    (unsafe {
                                        CCPtr_HouseClass_::to_pmutHouseClass(
                                            &raw const (*this).House,
                                        )
                                    })
                                    .cast_const(),
                                )
                            }))
                            && (((unsafe {
                                CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*trial_vessel).Team)
                            })
                            .cast_const())
                                != (this))
                        {
                            let mut trial_distance: i32 = (unsafe {
                                ObjectClass::Distance_7(&raw const (*(team_member as *const ObjectClass)), (trial_vessel as *const AbstractClass))
                            });
                            if ((distance) == (-1_i32)) || ((trial_distance) < (distance)) {
                                distance = trial_distance;
                                closest = trial_vessel;
                            }
                        }
                    }
                    vessel_index.postfix_inc();
                }
            }
            if !(closest).is_null() {
                (*center) = (unsafe { AbstractClass::As_Target(&raw const (*(closest as *const AbstractClass))) });
                (*close_member) = (unsafe {
                    AbstractClass::As_Target(
                        &raw const (*((unsafe {
                            SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                        }) as *const AbstractClass)),
                    )
                });
            }
        } else {
            let mut x: i32 = 0;
            let mut y: i32 = 0;
            let mut dist: i32 = 0;
            let mut quantity: i32 = 0;
            let mut closest: *const FootClass = std::ptr::null();
            'loop_: while !((team_member).is_null()) {
                if (unsafe { _Is_It_Playing_40(team_member) }) {
                    x += (unsafe { Coord_X_6((*team_member).Coord) });
                    y += (unsafe { Coord_Y_7((*team_member).Coord) });
                    quantity.postfix_inc();
                    let mut try_dist: i32 = (unsafe {
                        ObjectClass::Distance_5(&raw const (*(team_member as *const ObjectClass)), (*this).Target)
                    });
                    if (!(dist != 0)) || ((try_dist) < (dist)) {
                        dist = try_dist;
                        closest = team_member;
                    }
                }
                team_member = ((*team_member).Member).cast_const();
            }
            if (quantity != 0) {
                x /= quantity;
                y /= quantity;
                let mut coord: u32 = (unsafe { XY_Coord_8((x as i32), (y as i32)) });
                (*center) = (unsafe { As_Target_45(coord) });
                if !((unsafe {
                    FootClass::Can_Enter_Cell(&raw const (*(closest as *const FootClass)),
                        (unsafe { As_Cell_42((*center)) }),
                    )
                }) != 0)
                {
                    (*center) = (unsafe {
                        As_Target_38(
                            (unsafe {
                                Coord_Cell_13(
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*(closest as *const ObjectClass))) }),
                                )
                            }),
                        )
                    });
                }
            }
            if !((closest).is_null()) {
                (*close_member) = (unsafe {
                    As_Target_38(
                        (unsafe {
                            Coord_Cell_13(
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(closest as *const ObjectClass))) }),
                            )
                        }),
                    )
                });
            }
        }
    }
pub unsafe fn Took_Damage(
        this: *mut Self,
        mut _a0: *mut FootClass,
        mut result: ResultType,
        mut source: *mut TechnoClass,
    ) {
        ();
        ();
        if ((result as i32) != (ResultType_RESULT_NONE as i32))
            && (!((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsSuicide
                != 0))
        {
            if !((*this).get_IsMoving() != 0) {
            } else {
                if ((((!(source).is_null())
                    && (!(unsafe {
                        TeamClass::Is_A_Member(
                            (this).cast_const(),
                            (source as *const c_void),
                        )
                    })))
                    && (!(unsafe {
                        SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member)
                    })
                    .is_null()))
                    && (((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*((unsafe {
                                SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                            }) as *const AbstractClass)),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32)))
                    && ((((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*((unsafe {
                                SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                            }) as *const AbstractClass)),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_VESSEL as i32))
                        || (unsafe {
                            VesselClass::operator_ne(
                                &raw const (*(((unsafe {
                                    SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member)
                                }) as *mut FootClass)
                                    as *mut VesselClass)),
                                VesselType_VESSEL_TRANSPORT,
                            )
                        }))
                {
                    if (((*this).Target)
                        != (unsafe { AbstractClass::As_Target(&raw const (*(source as *const AbstractClass))) }))
                    {
                        if (unsafe { Target_Legal_41((*this).Target) }) {
                            let mut techno: *mut TechnoClass =
                                (unsafe { As_Techno_46((*this).Target, true) });
                            if (!(techno).is_null())
                                && (!(((*(unsafe {
                                    TechnoClass::Class_Of(&raw const (*(techno).cast_const()))
                                }))
                                .PrimaryWeapon)
                                    .is_null()))
                            {
                                if (unsafe {
                                    TechnoClass::In_Range(
                                        &raw const (*(techno).cast_const()),
                                        (unsafe { As_Coord_43((*this).Zone) }),
                                        0,
                                    )
                                }) {
                                    return;
                                }
                            }
                        }
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                            || ((((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_VESSEL as i32))
                                && ((((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*((unsafe {
                                            SmartPtr_FootClass_::operator_arrow(
                                                &raw const (*this).Member,
                                            )
                                        }) as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe {
                                        AbstractClass::What_Am_I(
                                            &raw const (*((unsafe {
                                                SmartPtr_FootClass_::operator_arrow(
                                                    &raw const (*this).Member,
                                                )
                                            }) as *const AbstractClass)),
                                        )
                                    }) as i32)
                                        == (RTTIType_RTTI_INFANTRY as i32))))
                        {
                            return;
                        }
                        (*this).Target =
                            (unsafe { AbstractClass::As_Target(&raw const (*(source as *const AbstractClass))) });
                    }
                }
            }
        }
    }
pub unsafe fn Coordinate_Attack(this: *mut Self) {
        ();
        ();
        if !(unsafe { Target_Legal_41((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if ((unsafe { Is_Target_Cell_4((*this).Target) })
            && (unsafe {
                SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
            }))
            && (((unsafe {
                AbstractClass::What_Am_I(
                    &raw const (*((unsafe { TeamClass::Fetch_A_Leader((this).cast_const()) }) as *const AbstractClass)),
                )
            }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    (unsafe { As_Cell_42((*this).Target) }),
                )
            })) as *mut CellClass);
            let mut tt: TemplateType = (*cellptr).TType;
            if !(unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) }).is_null()
            {
                (*this).Target = (unsafe {
                    AbstractClass::As_Target(
                        &raw const (*((unsafe {
                            CellClass::Cell_Object(&raw const (*(cellptr).cast_const()))
                        }) as *const AbstractClass)),
                    )
                });
            } else {
                if ((((((((((tt as i32) != (TemplateType_TEMPLATE_BRIDGE1 as i32))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE2 as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE1H as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE2H as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_1A as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_1B as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_2A as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_2B as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_3A as i32)))
                    && ((tt as i32) != (TemplateType_TEMPLATE_BRIDGE_3B as i32))
                {
                    (*this).Target = 0;
                }
            }
        }
        if !(unsafe { Target_Legal_41((*this).Target) }) {
            (*this).set_IsNextMission( (true as u32));
        } else {
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            let mut unit: *mut FootClass =
                (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
            'loop_: while !((unit).is_null()) {
                (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
                if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                    if ((((*mission).Mission as i32) == (TeamMissionType_TMISSION_SPY as i32))
                        && (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32)))
                        && (unsafe {
                            InfantryClass::operator_eq(
                                &raw const (*(unit as *mut InfantryClass)),
                                InfantryType_INFANTRY_SPY,
                            )
                        })
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_CAPTURE,
                            )
                        });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (*this).Target) });
                    } else {
                        if ((((*unit).Mission as i32) != (MissionType_MISSION_ATTACK as i32))
                            && (((*unit).Mission as i32) != (MissionType_MISSION_ENTER as i32)))
                            && (((*unit).Mission as i32) != (MissionType_MISSION_CAPTURE as i32))
                        {
                            (unsafe {
                                FootClass::Transmit_Message(&raw mut (*(unit as *mut FootClass)),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                    MissionType_MISSION_ATTACK,
                                )
                            });
                            (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                            (unsafe {
                                FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32))
                            });
                        }
                    }
                    if (((*unit).TarCom) != ((*this).Target)) {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (*this).Target) });
                    }
                }
                unit = (*unit).Member;
            }
        }
    }
pub unsafe fn Coordinate_Regroup(this: *mut Self) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut retval: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if ((unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Zone) })
                    > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance))
                    && ((((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32))
                        || (!(unsafe { Target_Legal_41((*unit).TarCom) })))
                {
                    if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).Zone) });
                        retval = false;
                        if !((*unit).IsFormationMove != 0) {
                            (unsafe {
                                MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                    MissionType_MISSION_MOVE,
                                )
                            });
                            let mut dest: i16 = (unsafe {
                                FootClass::Adjust_Dest(
                                    &raw const (*(unit).cast_const()),
                                    (unsafe { As_Cell_42((*this).Zone) }),
                                )
                            });
                            (unsafe {
                                FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                    (unsafe { As_Target_38(dest) }),
                                )
                            });
                        } else {
                            retval = true;
                        }
                    }
                } else {
                    if (((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        return (retval);
    }
pub unsafe fn Coordinate_Do(this: *mut Self) {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut do_mission: MissionType =
            (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MissionList[((*this).CurrentMission) as usize]
                .Data
                .Mission;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if ((!(unsafe { Target_Legal_41((*unit).TarCom) }))
                    && (!(unsafe { Target_Legal_41((*unit).NavCom) })))
                    && ((unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Zone) })
                        > (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29))
                            .StrayDistance)
                            * (2)))
                {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                    });
                    (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).Zone) });
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                    });
                    let mut dest: i16 = (unsafe {
                        FootClass::Adjust_Dest(
                            &raw const (*(unit).cast_const()),
                            (unsafe { As_Cell_42((*this).Zone) }),
                        )
                    });
                    (unsafe {
                        FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                            (unsafe { As_Target_38(dest) }),
                        )
                    });
                } else {
                    if ((!(unsafe { Target_Legal_41((*unit).TarCom) }))
                        && (!(unsafe { Target_Legal_41((*unit).NavCom) })))
                        && (((*unit).Mission as i32) != (do_mission as i32))
                    {
                        (*unit).ArchiveTarget = (0 as i32);
                        (unsafe { MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), do_mission) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
    }
pub unsafe fn Coordinate_Move(this: *mut Self) {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut finished: bool = true;
        let mut found: bool = false;
        if !(unsafe { Target_Legal_41((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if (unsafe { Target_Legal_41((*this).Target) }) {
            if !(unsafe { TeamClass::Lagging_Units(this) }) {
                'loop_: while !((unit).is_null()) {
                    if (unsafe { TeamClass::Coordinate_Conscript(this, unit) }) {
                        finished = false;
                    }
                    if (((*unit).Mission as i32) == (MissionType_MISSION_UNLOAD as i32))
                        || (((*unit).MissionQueue as i32) == (MissionType_MISSION_UNLOAD as i32))
                    {
                        finished = false;
                    }
                    if ((unsafe { _Is_It_Playing_40((unit).cast_const()) })
                        && (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32)))
                        && (((*unit).MissionQueue as i32) != (MissionType_MISSION_UNLOAD as i32))
                    {
                        let mut stray: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance;
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            stray *= 3;
                        }
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                            && ((*(*(unit as *const InfantryClass)).Class).IsDog)
                        {
                            if (unsafe { Target_Legal_41((*unit).TarCom) }) {
                                stray = (*(unsafe {
                                    TechnoClass::Techno_Type_Class(&raw const (*(unit as *const TechnoClass)))
                                }))
                                .ThreatRange;
                            }
                            if (unsafe { Target_Legal_41((*unit).TarCom) })
                                && ((unsafe {
                                    let _target: i32 = (*unit).TarCom;
                                    ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), _target)
                                }) > (stray))
                            {
                                (unsafe {
                                    TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32))
                                });
                            }
                        }
                        found = true;
                        let mut dist: i32 = (unsafe {
                            ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Target)
                        });
                        if ((*unit).IsFormationMove != 0) {
                            if ((unsafe {
                                As_Target_38((unsafe { Coord_Cell_13((*unit).Coord) }))
                            }) != ((*unit).NavCom))
                            {
                                dist =
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29))
                                        .StrayDistance)
                                        + (1));
                            }
                        }
                        if ((dist) > (stray))
                            || (((((((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                                && (((*(unit as *mut AircraftClass)).Height) > (0)))
                                && (((unsafe {
                                    Coord_Cell_13(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }),
                                    )
                                }) as i32)
                                    != ((unsafe { As_Cell_42((*this).Target) }) as i32)))
                                && (!((*(*(unit as *mut AircraftClass)).Class).IsFixedWing)))
                                && (((*(unsafe {
                                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                                }))
                                .MissionList
                                    [(((*this).CurrentMission) + (1)) as usize]
                                    .Mission as i32)
                                    != (TeamMissionType_TMISSION_MOVE as i32)))
                        {
                            let mut wasform: bool = false;
                            if (((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32)) {
                                (unsafe {
                                    MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                            }
                            if (((*unit).NavCom) != ((*this).Target)) {
                                if (unsafe { Is_Target_Cell_4((*this).Target) })
                                    && ((*unit).IsFormationMove != 0)
                                {
                                    let mut newcell: i16 = (unsafe {
                                        FootClass::Adjust_Dest(
                                            &raw const (*(unit).cast_const()),
                                            (unsafe { As_Cell_42((*this).Target) }),
                                        )
                                    });
                                    if (((unsafe { Coord_Cell_13((*unit).Coord) }) as i32)
                                        != (newcell as i32))
                                    {
                                        (unsafe {
                                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                                (unsafe { As_Target_38(newcell) }),
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                                MissionType_MISSION_GUARD,
                                            )
                                        });
                                        (unsafe {
                                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                                (0 as i32),
                                            )
                                        });
                                        wasform = true;
                                    }
                                } else {
                                    (unsafe {
                                        FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                            (*this).Target,
                                        )
                                    });
                                }
                            }
                            if !(wasform) {
                                finished = false;
                            }
                        } else {
                            if (((*unit).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                                && ((!(unsafe { Target_Legal_41((*unit).NavCom) }))
                                    || ((unsafe { AbstractClass::Distance(this as *mut AbstractClass, (*unit).NavCom) })
                                        < (256)))
                            {
                                (unsafe {
                                    FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32))
                                });
                                (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*(unit as *mut FootClass))) });
                            }
                        }
                        if (unsafe { Target_Legal_41((*unit).NavCom) }) {
                            finished = false;
                        }
                    }
                    unit = (*unit).Member;
                }
            } else {
                finished = false;
            }
        }
        if !(found) {
            finished = false;
        }
        if (finished) && ((*this).get_IsMoving() != 0) {
            (*this).set_IsNextMission( (true as u32));
        }
    }
pub unsafe fn Lagging_Units(this: *mut Self) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut lag: bool = false;
        if (!((unit).is_null())) && ((*unit).IsFormationMove != 0) {
            (*this).set_IsLagging( (false as u32));
        }
        if !((*this).get_IsLagging() != 0) {
            return (false);
        }
        'loop_: while !((unit).is_null()) {
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                let mut stray: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance;
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    stray *= 3;
                }
                if ((unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).ClosestMember) })
                    > (stray))
                {
                    if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).ClosestMember)
                        });
                    }
                    lag = true;
                } else {
                    if (((*unit).Mission as i32) != (MissionType_MISSION_GUARD as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        (*this).set_IsLagging( (lag as u32));
        return (lag);
    }
pub unsafe fn TMission_Unload(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut finished: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if (unsafe { FootClass::Is_Something_Attached(&raw const (*(unit).cast_const())) })
                    || (((((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_UNIT as i32))
                        && (unsafe {
                            UnitClass::operator_eq(
                                &raw const (*(unit as *mut UnitClass)),
                                UnitType_UNIT_MINELAYER,
                            )
                        }))
                        && ((*unit).Ammo != 0))
                {
                    if (unsafe {
                        FootClass::Is_Something_Attached(&raw const (*(unit).cast_const()))
                    }) {
                        finished = false;
                    }
                    if ((unsafe {
                        CellClass::Cell_Building(
                            &raw const (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }),
                                )
                            })),
                        )
                    })
                    .is_null())
                        && (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
                    {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        finished = false;
                    }
                } else {
                    if ((*unit).IsALoaner != 0) {
                        (unsafe { TeamClass::Remove(this, unit, -1_i32) });
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                        (unsafe { MissionClass::Commence(&raw mut (*(unit as *mut MissionClass))) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).set_IsNextMission( (true as u32));
        }
        return (1);
    }
pub unsafe fn TMission_Load(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut trans: *mut FootClass = std::ptr::null_mut();
        'loop_: while (!((unit).is_null())) && ((trans).is_null()) {
            if ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(unit as *const TechnoClass))) })),
                )
            }) > (0))
            {
                trans = unit;
                break;
            }
            unit = (*unit).Member;
        }
        if (trans).is_null() {
            (*this).set_IsNextMission( (true as u32));
            return (1);
        }
        if (unsafe { FootClass::In_Radio_Contact(&raw const (*(trans).cast_const())) }) {
            return (1);
        }
        let mut finished: bool = true;
        unit = (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while (!((unit).is_null())) && (((*this).Total) > (1)) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) && ((unit) != (trans)) {
                if (((*unit).Mission as i32) != (MissionType_MISSION_ENTER as i32)) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_ENTER)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                    (unsafe {
                        FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                            (unsafe { AbstractClass::As_Target(&raw const (*(trans as *const AbstractClass))) }),
                        )
                    });
                    finished = false;
                    break;
                }
                finished = false;
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).set_IsNextMission( (true as u32));
        }
        return (1);
    }
pub unsafe fn Coordinate_Conscript(this: *mut Self, mut unit: *mut FootClass) -> bool {
        ();
        ();
        if (unsafe { _Is_It_Breathing_39((unit).cast_const()) }) && (!((*unit).IsInitiated != 0)) {
            if ((unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Zone) })
                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance))
            {
                if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                    (*unit).IsFormationMove = (false as u32);
                    (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).Zone) });
                }
                return (true);
            } else {
                (*unit).IsInitiated = (true as u32);
            }
        }
        return (false);
    }
pub unsafe fn Is_A_Member(this: *const Self, mut who: *const c_void) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((unit).is_null()) {
            if ((unit as *const c_void) == (who)) {
                return (true);
            }
            unit = (*unit).Member;
        }
        return (false);
    }
pub unsafe fn Suspend_Teams(mut priority: i32, mut house: *const HouseClass) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamClass = (unsafe {
                        TeamHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)),
                            index,
                        )
                    });
                    if ((!((team).is_null()))
                        && (((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*team).House)
                        })
                        .cast_const())
                            == (house)))
                        && (((*(unsafe {
                            CCPtr_TeamTypeClass_::operator_arrow(&raw const (*team).Class)
                        }))
                        .RecruitPriority)
                            < (priority))
                    {
                        let mut unit: *mut FootClass = (unsafe {
                            SmartPtr_FootClass_::to_pmutFootClass(&raw const (*team).Member)
                        });
                        'loop__4: while !(unsafe {
                            SmartPtr_FootClass_::to_pmutFootClass(&raw const (*team).Member)
                        })
                        .is_null()
                        {
                            (unsafe {
                                let _obj: *mut FootClass = (unsafe {
                                    SmartPtr_FootClass_::to_pmutFootClass(&raw const (*team).Member)
                                });
                                TeamClass::Remove(&raw mut (*team), _obj, -1_i32)
                            });
                        }
                        (*team).set_JustAltered((true as u32));
                        (*team).set_IsAltered((*team).get_JustAltered());
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut (*team).SuspendTimer,
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29))
                                    .SuspendDelay)
                                    * ((15) * (60))) as u32),
                            )
                        });
                        (*team).set_Suspended( (true as u32));
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Is_Leaving_Map(this: *const Self) -> bool {
        ();
        ();
        if ((*this).get_IsMoving() != 0) && (((*this).CurrentMission) >= (0)) {
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            if (((*mission).Mission as i32) == (TeamMissionType_TMISSION_MOVE as i32))
                && (!(unsafe {
                    MapClass::In_Radar(
                        &raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28)).Waypoint
                            [((*mission).Data.Value) as usize],
                    )
                }))
            {
                return (true);
            }
        }
        return (false);
    }
pub unsafe fn Has_Entered_Map(this: *const Self) -> bool {
        let mut ok: bool = true;
        let mut foot: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((foot).is_null()) {
            if !((*foot).IsLocked != 0) {
                ok = false;
                break;
            }
            foot = ((((*foot).Next) as *mut ObjectClass) as *mut FootClass);
        }
        return (ok);
    }
pub unsafe fn Scan_Limit(this: *mut Self) {
        (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
        let mut foot: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((foot).is_null()) {
            (unsafe { TechnoClass::Assign_Target(&raw mut (*(foot as *mut TechnoClass)), (0 as i32)) });
            (*foot).IsScanLimited = (true as u32);
            foot = (*foot).Member;
        }
    }
pub unsafe fn TMission_Formation(this: *mut Self) -> i32 {
        let mut member: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut mission: *const TeamMissionClass =
            (&mut (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
        (*this).Formation = (*mission).Data.Formation;
        let mut group: i32 = (((*this).ID) + (10));
        let mut xdir: i32 = 0;
        let mut ydir: i32 = 0;
        let mut evenodd: bool = true;
        let mut house: HousesType = if (!((member).is_null())) {
            (unsafe { ObjectClass::Owner(&raw const (*(member as *const ObjectClass))) })
        } else {
            HousesType_HOUSE_NONE
        };
        'switch: {
            match { ((*this).Formation as i32) } {
                __v if __v == (FormationType_FORMATION_NONE as i32) => {
                    'loop_: while !((member).is_null()) {
                        (*member).Group = 255;
                        (*member).XFormOffset = -2147483648_i32;
                        (*member).YFormOffset = -2147483648_i32;
                        (*member).IsFormationMove = (false as u32);
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_TIGHT as i32) => {
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = 0;
                        (*member).YFormOffset = 0;
                        (*member).IsFormationMove = (true as u32);
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_LOOSE as i32) => {
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_WEDGE_N as i32) => {
                    ydir = -(((*this).Total) / (2));
                    xdir = 0;
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = xdir;
                        (*member).YFormOffset = ydir;
                        (*member).IsFormationMove = (true as u32);
                        xdir = -xdir;
                        evenodd = ((evenodd as i32) ^ 1) != 0;
                        if !(evenodd) {
                            xdir -= 2;
                            ydir += 2;
                        }
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_WEDGE_E as i32) => {
                    xdir = (((*this).Total) / (2));
                    ydir = 0;
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = xdir;
                        (*member).YFormOffset = ydir;
                        (*member).IsFormationMove = (true as u32);
                        ydir = -ydir;
                        evenodd = ((evenodd as i32) ^ 1) != 0;
                        if !(evenodd) {
                            xdir -= 2;
                            ydir -= 2;
                        }
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_WEDGE_S as i32) => {
                    ydir = (((*this).Total) / (2));
                    xdir = 0;
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = xdir;
                        (*member).YFormOffset = ydir;
                        (*member).IsFormationMove = (true as u32);
                        xdir = -xdir;
                        evenodd = ((evenodd as i32) ^ 1) != 0;
                        if !(evenodd) {
                            xdir -= 2;
                            ydir -= 2;
                        }
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_WEDGE_W as i32) => {
                    xdir = -(((*this).Total) / (2));
                    ydir = 0;
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = xdir;
                        (*member).YFormOffset = ydir;
                        (*member).IsFormationMove = (true as u32);
                        ydir = -ydir;
                        evenodd = ((evenodd as i32) ^ 1) != 0;
                        if !(evenodd) {
                            xdir += 2;
                            ydir -= 2;
                        }
                        member = (*member).Member;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_LINE_NS as i32) => {
                    ydir = -(((*this).Total) / (2));
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = 0;
                        (*member).YFormOffset = ydir;
                        (*member).IsFormationMove = (true as u32);
                        member = (*member).Member;
                        ydir += 2;
                    }
                    break 'switch;
                }
                __v if __v == (FormationType_FORMATION_LINE_EW as i32) => {
                    xdir = -(((*this).Total) / (2));
                    'loop_: while !((member).is_null()) {
                        (*member).Group = group;
                        (*member).XFormOffset = xdir;
                        (*member).YFormOffset = 0;
                        (*member).IsFormationMove = (true as u32);
                        member = (*member).Member;
                        xdir += 2;
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        if (((*this).Formation as i32) != (FormationType_FORMATION_NONE as i32))
            && ((house as i32) != (HousesType_HOUSE_NONE as i32))
        {
            let team_form_data: *mut TeamFormDataStruct =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_27))
                    [(house) as usize];
            (*team_form_data).TeamSpeed[(group) as usize] = SpeedType_SPEED_WHEEL;
            (*team_form_data).TeamMaxSpeed[(group) as usize] = MPHType_MPH_LIGHT_SPEED;
            member = (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
            'loop_: while !((member).is_null()) {
                let mut mytype: RTTIType =
                    (unsafe { AbstractClass::What_Am_I(&raw const (*(member as *const AbstractClass))) });
                let mut memspeed: SpeedType = (0 as c_char);
                let mut memmax: MPHType = 0_u8;
                let mut speedcheck: bool = false;
                if ((mytype as i32) == (RTTIType_RTTI_INFANTRY as i32)) {
                    memspeed = SpeedType_SPEED_FOOT;
                    memmax = (*(*(member as *mut InfantryClass)).Class).MaxSpeed;
                    speedcheck = true;
                }
                if ((mytype as i32) == (RTTIType_RTTI_UNIT as i32)) {
                    memspeed = (*(*(member as *mut UnitClass)).Class).Speed;
                    memmax = (*(*(member as *mut UnitClass)).Class).MaxSpeed;
                    speedcheck = true;
                }
                if ((mytype as i32) == (RTTIType_RTTI_VESSEL as i32)) {
                    memspeed = (*(*(member as *mut VesselClass)).Class).Speed;
                    memmax = (*(*(member as *mut VesselClass)).Class).MaxSpeed;
                    speedcheck = true;
                }
                if speedcheck {
                    if ((memmax as i32) < ((*team_form_data).TeamMaxSpeed[(group) as usize] as i32))
                    {
                        (*team_form_data).TeamMaxSpeed[(group) as usize] = memmax;
                        (*team_form_data).TeamSpeed[(group) as usize] = memspeed;
                    }
                }
                member = (*member).Member;
            }
            member = (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
            'loop_: while !((member).is_null()) {
                (*member).FormationSpeed = (*team_form_data).TeamSpeed[(group) as usize];
                (*member).FormationMaxSpeed = (*team_form_data).TeamMaxSpeed[(group) as usize];
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(member as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (*member).FormationSpeed = SpeedType_SPEED_FOOT;
                    (*member).FormationMaxSpeed = MPHType_MPH_SLOW_ISH;
                }
                member = (*member).Member;
            }
        }
        (*this).set_IsNextMission( (true as u32));
        return (1);
    }
pub unsafe fn TMission_Attack(this: *mut Self) -> i32 {
        if (!(unsafe { Target_Legal_41((*this).MissionTarget) }))
            && (unsafe {
                SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
            })
        {
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            let mut candidate: *const FootClass =
                (unsafe { TeamClass::Fetch_A_Leader((this).cast_const()) }).cast_const();
            'switch: {
                match { ((*mission).Data.Quarry as i32) } {
                    __v if __v == (QuarryType_QUARRY_ANYTHING as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_BUILDINGS as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_BUILDINGS,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_HARVESTERS as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_TIBERIUM,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_INFANTRY as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_INFANTRY,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_VEHICLES as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_VEHICLES,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_FACTORIES as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_FACTORIES,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_DEFENSE as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_BASE_DEFENSE,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_THREAT as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_POWER as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_POWER,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (QuarryType_QUARRY_FAKES as i32) => {
                        (unsafe {
                            TeamClass::Assign_Mission_Target(
                                this,
                                (unsafe {
                                    FootClass::Greatest_Threat(&raw const (*(candidate as *const FootClass)),
                                        ThreatType_THREAT_FAKES,
                                    )
                                }),
                            )
                        });
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if !(unsafe { Target_Legal_41((*this).MissionTarget) }) {
                (*this).set_IsNextMission( (true as u32));
            }
        }
        (unsafe { TeamClass::Coordinate_Attack(this) });
        return (1);
    }
pub unsafe fn TMission_Spy(this: *mut Self) -> i32 {
        if (unsafe { Is_Target_Cell_4((*this).MissionTarget) }) {
            let mut cell: i16 = (unsafe { As_Cell_42((*this).MissionTarget) });
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            })) as *mut CellClass);
            let mut bldg: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) });
            if !((bldg).is_null()) {
                (unsafe {
                    TeamClass::Assign_Mission_Target(
                        this,
                        (unsafe { AbstractClass::As_Target(&raw const (*(bldg as *const AbstractClass))) }),
                    )
                });
                (unsafe { TeamClass::Coordinate_Attack(this) });
            }
        } else {
            if !(unsafe { Target_Legal_41((*this).MissionTarget) }) {
                (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
                (*this).set_IsNextMission( (true as u32));
            } else {
                (unsafe { TeamClass::Coordinate_Attack(this) });
            }
        }
        return (1);
    }
pub unsafe fn TMission_Follow(this: *mut Self) -> i32 {
        (unsafe {
            let _center: *mut i32 = &mut (*this).Zone;
            let _close_member: *mut i32 = &mut (*this).ClosestMember;
            TeamClass::Calc_Center((this).cast_const(), _center, _close_member)
        });
        (*this).Target = (*this).Zone;
        (unsafe { TeamClass::Coordinate_Move(this) });
        return (1);
    }
pub unsafe fn TMission_Loop(this: *mut Self) -> i32 {
        let mut mission: *const TeamMissionClass =
            (&mut (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
        (*this).CurrentMission = (((*mission).Data.Value) - (1));
        (*this).set_IsNextMission( (true as u32));
        return (1);
    }
pub unsafe fn TMission_Invulnerable(this: *mut Self) -> i32 {
        let mut foot: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((foot).is_null()) {
            (*foot).IronCurtainCountDown =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).IronCurtainDuration)
                    * ((15) * (60)));
            (unsafe { ObjectClass::Mark(&raw mut (*(foot as *mut ObjectClass)), MarkType_MARK_CHANGE) });
            foot = (*foot).Member;
        }
        (*this).set_IsNextMission( (true as u32));
        return (1);
    }
pub unsafe fn TMission_Set_Global(this: *mut Self) -> i32 {
        let mut mission: *const TeamMissionClass =
            (&mut (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
        (unsafe {
            ScenarioClass::Set_Global_To(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28)),
                (*mission).Data.Value,
                true,
            )
        });
        (*this).set_IsNextMission( (true as u32));
        return (1);
    }
pub unsafe fn TMission_Patrol(this: *mut Self) -> i32 {
        if !(unsafe { Target_Legal_41((*this).Target) }) {
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            if (((*mission).Data.Value as u32) < (101_u32)) {
                (unsafe {
                    TeamClass::Assign_Mission_Target(
                        this,
                        (unsafe {
                            As_Target_38(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_28)).Waypoint
                                    [((*mission).Data.Value) as usize],
                            )
                        }),
                    )
                });
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16))
            % (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).PatrolTime)
                * ((15) * (60))))
            == (0))
        {
            let mut leader: *mut FootClass =
                (unsafe { TeamClass::Fetch_A_Leader((this).cast_const()) });
            if !((leader).is_null()) {
                let mut target: i32 = (unsafe {
                    FootClass::Greatest_Threat(
                        &raw const (*(leader).cast_const()),
                        (unsafe {
                            operator_bitor_0(ThreatType_THREAT_NORMAL, ThreatType_THREAT_RANGE)
                        }),
                    )
                });
                if (unsafe { Target_Legal_41(target) }) {
                    (unsafe { TeamClass::Assign_Mission_Target(this, target) });
                } else {
                    (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
                }
            }
        }
        if (unsafe { Is_Target_Object_5((*this).Target) }) {
            (unsafe { TeamClass::Coordinate_Attack(this) });
        } else {
            (unsafe { TeamClass::Coordinate_Move(this) });
        }
        return (1);
    }
pub unsafe fn TMission_Deploy(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut finished: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_UNIT as i32))
                    && (unsafe {
                        UnitClass::operator_eq(
                            &raw const (*(unit as *mut UnitClass)),
                            UnitType_UNIT_MCV,
                        )
                    })
                {
                    if (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32)) {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        finished = false;
                    }
                }
                if ((((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_UNIT as i32))
                    && (unsafe {
                        UnitClass::operator_eq(
                            &raw const (*(unit as *mut UnitClass)),
                            UnitType_UNIT_MINELAYER,
                        )
                    }))
                    && (((*unit).Ammo) != (0))
                {
                    if (!(!(unsafe {
                        CellClass::Cell_Building(
                            &raw const (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }),
                                )
                            })),
                        )
                    })
                    .is_null()))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
                    {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        finished = false;
                    }
                }
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).set_IsNextMission( (true as u32));
        }
        return (1);
    }
pub unsafe fn Fetch_A_Leader(this: *const Self) -> *mut FootClass {
        let mut leader: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((leader).is_null()) {
            if (unsafe { _Is_It_Playing_40((leader).cast_const()) })
                && (unsafe { FootClass::Is_Weapon_Equipped(&raw const (*(leader).cast_const())) })
            {
                break;
            }
            leader = (*leader).Member;
        }
        if (leader).is_null() {
            leader = (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        }
        return (leader);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn _Is_It_Breathing_39(mut object: *const FootClass) -> bool {
    if (((object).is_null()) || (!((*object).IsActive != 0))) || (((*object).Strength) == (0)) {
        return (false);
    }
    if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_18)) != 0))
        && ((*object).IsInLimbo != 0)
    {
        return (false);
    }
    return (true);
}
pub unsafe fn _Is_It_Playing_40(mut object: *const FootClass) -> bool {
    if !(unsafe { _Is_It_Breathing_39(object) }) {
        return (false);
    }
    if (!((*object).IsInitiated != 0))
        && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
            != (RTTIType_RTTI_AIRCRAFT as i32))
    {
        return (false);
    }
    return (true);
}

pub unsafe fn __cpp2rust_init_globals() {}
// ---- globals, heaps, target registry, stub out-of-line methods (patch-restored) ----
pub static mut Frame_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Rec_19: std::cell::LazyCell<[CNCRec; 512]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_RecN_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_MissionRecruitable_22: std::cell::LazyCell<[bool; 64]> = std::cell::LazyCell::new(|| [true; 64]);
pub static mut Map_26: std::cell::LazyCell<Box<MapClass>> = std::cell::LazyCell::new(|| Box::new(unsafe { std::mem::zeroed() }));
pub static mut TeamFormData_27: std::cell::LazyCell<[TeamFormDataStruct; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_28: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Rule_29: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| RulesClass { StrayDistance: 2, SuspendDelay: 0, PatrolTime: 1, IronCurtainDuration: 0 });
pub static mut Session_30: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| SessionClass { Type: GameEnum_GAME_NORMAL });
pub static mut Teams_31: std::cell::LazyCell<TeamHeap> = std::cell::LazyCell::new(|| TeamHeap { Active: [false; 64] });
pub static mut Buildings_32: std::cell::LazyCell<CNCList_BuildingClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_33: std::cell::LazyCell<CNCList_InfantryClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_34: std::cell::LazyCell<CNCList_UnitClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_35: std::cell::LazyCell<CNCList_AircraftClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Vessels_36: std::cell::LazyCell<CNCList_VesselClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicTriggers_37: std::cell::LazyCell<CNCList_TriggerClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Houses_38: std::cell::LazyCell<[HouseClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TeamPool_39: std::cell::LazyCell<[TeamClass; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TargetReg_40: std::cell::LazyCell<Box<[*mut ObjectClass; 32768]>> = std::cell::LazyCell::new(|| Box::new([std::ptr::null_mut(); 32768]));
impl TeamHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        for i in 0..64 { if !(*this).Active[i] { (*this).Active[i] = true; return &raw mut pool[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamClass) -> i32 {
        let id = TeamHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) { for i in 0..64 { (*this).Active[i] = false; } }
    pub unsafe fn Count(this: *const Self) -> i32 { let mut n = 0; for i in 0..64 { if (*this).Active[i] { n += 1; } } n }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamClass {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        let mut n = -1;
        for i in 0..64 { if (*this).Active[i] { n += 1; if n == index { return &raw mut pool[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamClass) -> i32 {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        for i in 0..64 { if &raw const pool[i] == p { return i as i32; } }
        -1
    }
}
pub unsafe fn CNC_Register_41(mut obj: *mut ObjectClass) {
    if obj.is_null() { return; }
    let kind = (*obj).RTTI as usize;
    let id = (*obj).ID;
    if kind < 32 && id >= 0 && id < 1024 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_40))[kind * 1024 + id as usize] = obj;
    }
}
pub unsafe fn CNC_FindTarget_42(mut target: i32) -> *mut ObjectClass {
    let kind = Target_Kind_3(target) as usize;
    let id = Target_Value_2(target);
    if kind >= 32 || id < 0 || id >= 1024 { return std::ptr::null_mut(); }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_40))[kind * 1024 + id as usize]
}
pub unsafe fn As_Techno_46(mut target: i32, mut check_active: bool) -> *mut TechnoClass {
    let obj = CNC_FindTarget_42(target);
    if obj.is_null() { return std::ptr::null_mut(); }
    if check_active && (*obj).IsActive == 0 { return std::ptr::null_mut(); }
    obj as *mut TechnoClass
}
pub unsafe fn Target_Legal_41(mut target: i32) -> bool {
    if target == 0 { return false; }
    if Is_Target_Cell_4(target) { return true; }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return (*obj).IsActive != 0; }
    true
}
pub unsafe fn As_Coord_43(mut target: i32) -> u32 {
    if !Target_Legal_41(target) { return 0; }
    if Is_Target_Cell_4(target) { return Cell_Coord_12(Target_Value_2(target) as i16); }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return ObjectClass::Target_Coord(&raw const (*(obj as *const ObjectClass))); }
    0
}
pub unsafe fn As_Cell_42(mut target: i32) -> i16 { Coord_Cell_13(As_Coord_43(target)) }
pub unsafe fn As_Target_38(mut cell: i16) -> i32 { Build_Target_1(RTTIType_RTTI_CELL, cell as i32) }
pub unsafe fn As_Target_45(mut coord: u32) -> i32 { Build_Target_1(RTTIType_RTTI_CELL, Coord_Cell_13(coord) as i32) }
pub unsafe fn Percent_Chance_44(mut _percent: i32) -> bool { false }
pub unsafe fn sqrt_15(mut x: f64) -> f64 { x.sqrt() }
pub unsafe fn Sound_Effect_47(mut _sound: i32, mut _coord: u32) {}
impl HouseClass {
    pub unsafe fn As_Pointer(mut h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_38))[(h as i32) as usize]
    }
}
impl AbstractClass {
    pub unsafe fn Distance(this: *const Self, mut target: i32) -> i32 {
        Distance_14(0, As_Coord_43(target))
    }
}
impl ObjectClass {
    pub unsafe fn Distance_5(this: *const Self, mut target: i32) -> i32 {
        Distance_14((*this).Coord, As_Coord_43(target))
    }
    pub unsafe fn Distance_6(this: *const Self, mut coord: u32) -> i32 {
        Distance_14((*this).Coord, coord)
    }
    pub unsafe fn Distance_7(this: *const Self, obj: *const AbstractClass) -> i32 {
        Distance_14((*this).Coord, ObjectClass::Target_Coord(obj as *const ObjectClass))
    }
}
impl TeamClass {
    /// Shipped ~TeamClass (TEAM.CPP:288), dropped by cpp2rust.
    pub unsafe fn destruct(this: *mut Self) {
        let game_active = *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_GameActive_48);
        if game_active && CCPtr_TeamTypeClass_::Is_Valid(&raw const (*this).Class) {
            while !SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member).is_null() {
                let m = SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member);
                TeamClass::Remove(this, m, -1);
            }
            let cls = CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class);
            (*cls).Number -= 1;
            if CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) {
                let trig = CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger);
                if (*trig).AttachCount == 0 {
                    // shipped: delete (TriggerClass*)Trigger; Rust: leak (no free)
                }
                CCPtr_TriggerClass_::operator_assign_12(&raw mut (*this).Trigger, std::ptr::null_mut());
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (*this).IsActive = 1; (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7; (*this).Origin = -1;
        (*this).IniName[0] = 0;
    }
}
impl TechnoTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).Speed = SpeedType_SPEED_NONE; }
}
impl HouseTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).House = HousesType_HOUSE_NONE; }
}
pub static mut CNC_GameActive_48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
