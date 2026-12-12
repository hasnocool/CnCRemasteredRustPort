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
pub type TeamMissionType = libc::c_char;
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
pub type SpeedType = libc::c_char;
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
pub type StructType = libc::c_char;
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
pub type InfantryType = libc::c_char;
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
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type VesselType = libc::c_char;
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
pub struct CNCRec {
    pub Kind: i32,
    pub Obj: *mut ::libc::c_void,
    pub A: i32,
    pub B: i32,
}
pub unsafe fn CNC_Record_21(mut kind: i32, mut obj: *mut ::libc::c_void, mut a: i32, mut b: i32) {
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(u32, to_u32)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_16)) as u32);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = <CCPtr_TriggerTypeClass_>::zero_init();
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
impl CopyAssignableUnsafe for CCPtr_HouseClass_ {
    unsafe fn copy_assign(this: *mut Self, r: *const CCPtr_HouseClass_) -> *mut CCPtr_HouseClass_ {
        (*this).Ptr = (*r).Ptr;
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
#[cpp_from(*mut TeamClass , construct_1, value)]
#[cpp_into(*mut TeamClass , to_pmutTeamClass)]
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
impl CopyAssignableUnsafe for CCPtr_TeamClass_ {
    unsafe fn copy_assign(this: *mut Self, r: *const CCPtr_TeamClass_) -> *mut CCPtr_TeamClass_ {
        (*this).Ptr = (*r).Ptr;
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
#[cpp_from(*mut TriggerClass , construct_2, value)]
#[cpp_into(*mut TriggerClass , to_pmutTriggerClass)]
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
impl CopyAssignableUnsafe for CCPtr_TriggerClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        r: *const CCPtr_TriggerClass_,
    ) -> *mut CCPtr_TriggerClass_ {
        (*this).Ptr = (*r).Ptr;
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
#[cpp_from(*mut TeamTypeClass , construct_2, value)]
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
impl CopyAssignableUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        r: *const CCPtr_TeamTypeClass_,
    ) -> *mut CCPtr_TeamTypeClass_ {
        (*this).Ptr = (*r).Ptr;
        return &mut (*this);
    }
}
pub unsafe fn operator_ne_23(mut l: *mut TeamClass, r: *const CCPtr_TeamClass_) -> bool {
    return ((l)
        != ((unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*r)) }) as *mut TeamClass));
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
#[cpp_from(*mut FootClass , construct_2, value)]
#[cpp_into(*mut FootClass , to_pmutFootClass)]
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
impl CopyAssignableUnsafe for SmartPtr_FootClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        r: *const SmartPtr_FootClass_,
    ) -> *mut SmartPtr_FootClass_ {
        (*this).Ptr = (*r).Ptr;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WeaponTypeClass {}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null_mut());
        (&raw mut (*this).Speed).write(SpeedType_SPEED_NONE);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).ThreatRange).write(0);
        (&raw mut (*this).MaxPassengersVal).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub IsDog: bool,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDog).write(false);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub IsFixedWing: bool,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFixedWing).write(false);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselTypeClass {}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: anon_24,
}
impl DefaultConstructibleUnsafe for TeamMissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(TeamMissionType_TMISSION_NONE);
        (&raw mut (*this).Data).write(<anon_24>::default());
        (*this).Data.Value = 0;
    }
}
impl Default for TeamMissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionClass = <TeamMissionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMemberClass {
    pub Quantity: i32,
    pub Class: *const TechnoTypeClass,
}
impl DefaultConstructibleUnsafe for TeamMemberClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Quantity).write(0);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
}
impl Default for TeamMemberClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMemberClass = <TeamMemberClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 9],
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
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IsActive).write(1_u32);
        (&raw mut (*this).IsRoundAbout).write(0_u32);
        (&raw mut (*this).IsSuicide).write(0_u32);
        (&raw mut (*this).IsAutocreate).write(0_u32);
        (&raw mut (*this).IsPrebuilt).write(1_u32);
        (&raw mut (*this).IsReinforcable).write(1_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).RecruitPriority).write(7);
        (&raw mut (*this).InitNum).write(0_u8);
        (&raw mut (*this).MaxAllowed).write(0_u8);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Trigger);
        (&raw mut (*this).Origin).write(-1_i32);
        (&raw mut (*this).Number).write(0);
        (&raw mut (*this).MissionCount).write(0);
        (&raw mut (*this).MissionList).write(std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: TeamMissionClass = <TeamMissionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Members).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: TeamMemberClass = <TeamMemberClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    (*this).SaveLoadPadding[(i) as usize] = 0_u8;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsPlayerControl).write(0_u32);
        (&raw mut (*this).AllyFlag).write(false);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(CCPtr_TriggerTypeClass_, construct_1, ptr)]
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
        (unsafe { CNC_Record_21(20, (this as *mut ::libc::c_void), 0, 0) });
    }
    pub unsafe fn Spring(this: *mut Self, mut ev: TEventType) -> bool {
        return (*this).SpringResult;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).TargetVal;
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AttachCount).write(0);
        (&raw mut (*this).TargetVal).write((0 as i32));
        (&raw mut (*this).SpringResult).write(false);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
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
        return (unsafe { AbstractClass::Center_Coord(this) });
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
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
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        (unsafe { CNC_Record_21(9, (this as *mut ::libc::c_void), (mark as i32), 0) });
        return true;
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut m: MissionType) {
        (*this).Mission = m;
        (unsafe { CNC_Record_21(1, (this as *mut ::libc::c_void), (m as i32), 0) });
    }
    pub unsafe fn Commence(this: *mut Self) {
        (unsafe { CNC_Record_21(6, (this as *mut ::libc::c_void), 0, 0) });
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TechnoClass {
    pub House: CCPtr_HouseClass_,
    pub TarCom: i32,
    pub SuspendedTarCom: i32,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0 as i32));
        (&raw mut (*this).SuspendedTarCom).write((0 as i32));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        (unsafe { CNC_Record_21(2, (this as *mut ::libc::c_void), (t as i32), 0) });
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FootClass {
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        (unsafe { CNC_Record_21(3, (this as *mut ::libc::c_void), (t as i32), 0) });
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self) {
        (*this).Mission = MissionType_MISSION_GUARD;
        (unsafe { CNC_Record_21(4, (this as *mut ::libc::c_void), 0, 0) });
    }
    pub unsafe fn Attach_Trigger(this: *mut Self, mut t: CCPtr_TriggerClass_) {
        assign_unsafe!((*this).Trigger = t);
        (unsafe {
            CNC_Record_21(
                5,
                (this as *mut ::libc::c_void),
                ((t.Ptr as *mut ::libc::c_void) as i32),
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
        (unsafe { CNC_Record_21(8, (this as *mut ::libc::c_void), (msg as i32), 0) });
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct InfantryClass {
    pub Type: InfantryType,
    pub Class: *const InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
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
        (unsafe { CNC_Record_21(7, (this as *mut ::libc::c_void), (action as i32), 0) });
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct UnitClass {
    pub Type: UnitType,
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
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
        (unsafe { CNC_Record_21(11, (this as *mut ::libc::c_void), (cell as i32), 0) });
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct AircraftClass {
    pub Class: *const AircraftTypeClass,
    pub Height: i32,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Height).write(0);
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct VesselClass {
    pub Type: VesselType,
    pub Class: *const VesselTypeClass,
}
impl VesselClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct BuildingClass {
    pub Type: StructType,
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(((0) as TemplateType));
        (&raw mut (*this).Obj).write(std::ptr::null_mut());
        (&raw mut (*this).Bldg).write(std::ptr::null_mut());
        (&raw mut (*this).ThreatVal).write(0);
        (&raw mut (*this).InRadarVal).write(false);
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct ScenarioClass {
    pub Waypoint: [i16; 256],
}
impl ScenarioClass {
    pub unsafe fn Set_Global_To(this: *mut Self, mut v: i32, mut on: bool) {
        (unsafe {
            CNC_Record_21(
                10,
                (this as *mut ::libc::c_void),
                (v as i32),
                if on { 1 } else { 0 },
            )
        });
    }
    pub unsafe fn Do_BW_Fade(this: *mut Self) -> bool {
        (unsafe { CNC_Record_21(12, (this as *mut ::libc::c_void), 0, 0) });
        return true;
    }
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Waypoint).write([0_i16; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = 0_i16;
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub StrayDistance: i32,
    pub SuspendDelay: i32,
    pub PatrolTime: i32,
    pub IronCurtainDuration: i32,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StrayDistance).write(2);
        (&raw mut (*this).SuspendDelay).write(0);
        (&raw mut (*this).PatrolTime).write(1);
        (&raw mut (*this).IronCurtainDuration).write(0);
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
pub struct TeamHeap {
    pub Active: [bool; 64],
}
impl DefaultConstructibleUnsafe for TeamHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write([false; 64]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Active[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = <TeamHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct TeamFormDataStruct {
    pub TeamMaxSpeed: [MPHType; 64],
    pub TeamSpeed: [SpeedType; 64],
}
impl Default for TeamFormDataStruct {
    fn default() -> Self {
        unsafe {
            TeamFormDataStruct {
                TeamMaxSpeed: [0_u8; 64],
                TeamSpeed: [(0 as libc::c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TeamClass {
    pub Class: CCPtr_TeamTypeClass_,
    pub House: CCPtr_HouseClass_,
    pub IsForcedActive: u32,
    pub IsHasBeen: u32,
    pub IsFullStrength: u32,
    pub IsUnderStrength: u32,
    pub IsReforming: u32,
    pub IsLagging: u32,
    pub IsAltered: u32,
    pub JustAltered: u32,
    pub IsMoving: u32,
    pub IsNextMission: u32,
    pub IsLeaveMap: u32,
    pub Suspended: u32,
    pub Zone: i32,
    pub ClosestMember: i32,
    pub MissionTarget: i32,
    pub Target: i32,
    pub Total: i32,
    pub Risk: i32,
    pub Formation: FormationType,
    pub SuspendTimer: CDTimerClass_FrameTimerClass_,
    pub Trigger: CCPtr_TriggerClass_,
    CurrentMission: i32,
    TimeOut: CDTimerClass_FrameTimerClass_,
    Member: SmartPtr_FootClass_,
    Quantity: [u8; 5],
    SaveLoadPadding: [u8; 32],
}
impl TeamClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: *const TeamTypeClass,
        mut owner: *mut HouseClass,
    ) {
        CCPtr_TeamTypeClass_::construct_2(&raw mut (*this).Class, (type_ as *mut TeamTypeClass));
        CCPtr_HouseClass_::construct_2(&raw mut (*this).House, owner);
        (&raw mut (*this).IsForcedActive).write((false as u32));
        (&raw mut (*this).IsHasBeen).write((false as u32));
        (&raw mut (*this).IsFullStrength).write((false as u32));
        (&raw mut (*this).IsUnderStrength).write((true as u32));
        (&raw mut (*this).IsReforming).write((false as u32));
        (&raw mut (*this).IsLagging).write((false as u32));
        (&raw mut (*this).IsAltered).write((true as u32));
        (&raw mut (*this).JustAltered).write((false as u32));
        (&raw mut (*this).IsMoving).write((false as u32));
        (&raw mut (*this).IsNextMission).write((true as u32));
        (&raw mut (*this).IsLeaveMap).write((false as u32));
        (&raw mut (*this).Suspended).write((false as u32));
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
            let mut __tmp_0 = { ((*this).Quantity.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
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
                    let __p: *mut TriggerClass = Box::leak(Box::new(<TriggerClass>::zero_init()));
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Class, x);
        CCPtr_HouseClass_::construct_1(&raw mut (*this).House, x);
        (&raw mut (*this).IsForcedActive).write(0_u32);
        (&raw mut (*this).IsHasBeen).write(0_u32);
        (&raw mut (*this).IsFullStrength).write(0_u32);
        (&raw mut (*this).IsUnderStrength).write(0_u32);
        (&raw mut (*this).IsReforming).write(0_u32);
        (&raw mut (*this).IsLagging).write(0_u32);
        (&raw mut (*this).IsAltered).write(0_u32);
        (&raw mut (*this).JustAltered).write(0_u32);
        (&raw mut (*this).IsMoving).write(0_u32);
        (&raw mut (*this).IsNextMission).write(0_u32);
        (&raw mut (*this).IsLeaveMap).write(0_u32);
        (&raw mut (*this).Suspended).write(0_u32);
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
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn Is_Empty(this: *const Self) -> bool {
        return (((unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) })
            as *mut ::libc::c_void)
            .is_null());
    }
    pub unsafe fn Force_Active(this: *mut Self) {
        (*this).IsForcedActive = (true as u32);
        (*this).IsUnderStrength = (false as u32);
    }
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TeamClass::construct_2(this, std::ptr::null(), std::ptr::null_mut());
        }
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
        && (((unsafe { AbstractClass::What_Am_I(&raw const (*object)) }) as i32)
            != (RTTIType_RTTI_AIRCRAFT as i32))
    {
        return (false);
    }
    return (true);
}
impl TeamClass {
    pub unsafe fn Init() {
        (unsafe {
            TeamHeap::Free_All(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)))
        });
    }
}
impl TeamClass {
    pub unsafe fn operator_new_5(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TeamHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)))
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut TeamClass))) });
        }
        return (ptr);
    }
}
impl TeamClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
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
}
impl DestructibleUnsafe for TeamClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_17))
            && (unsafe { CCPtr_TeamTypeClass_::Is_Valid(&raw const (*this).Class) })
        {
            'loop_: while (unsafe {
                SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
            }) {
                (unsafe {
                    let _arg0: *mut FootClass = (unsafe {
                        SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member)
                    });
                    TeamClass::Remove(this, _arg0, -1_i32)
                });
            }
            (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Number
                .postfix_dec();
            if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) }) {
                if (((*(unsafe {
                    CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                }))
                .AttachCount)
                    == (0))
                {
                    {
                        let __p = ((unsafe {
                            CCPtr_TriggerClass_::to_pmutTriggerClass(&raw const (*this).Trigger)
                        }) as *mut TriggerClass);
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                (unsafe {
                    CCPtr_TriggerClass_::operator_assign_12(
                        &raw mut (*this).Trigger,
                        std::ptr::null_mut(),
                    )
                });
            }
        }
    }
}
impl TeamClass {}
impl TeamClass {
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
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_GUARD)
                    });
                    if nav {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                    }
                    if tar {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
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
}
impl TeamClass {
    pub unsafe fn AI(this: *mut Self) {
        ();
        ();
        let mut desired: i32 = 0;
        let mut old_under: i32 = ((*this).IsUnderStrength as i32);
        let mut old_full: i32 = ((*this).IsFullStrength as i32);
        if ((*this).Suspended != 0) {
            if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).SuspendTimer) })
                != (0_u32))
            {
                return;
            }
            (*this).Suspended = (false as u32);
        }
        if ((*this).IsAltered != 0) {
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
                (*this).IsFullStrength = ((((*this).Total) == (desired)) as u32);
                if ((*this).IsFullStrength != 0) {
                    (*this).IsHasBeen = (true as u32);
                }
                if ((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .IsReinforcable
                    != 0)
                {
                    if ((desired) > (2)) {
                        (*this).IsUnderStrength = ((((*this).Total) <= ((desired) / (3))) as u32);
                    } else {
                        (*this).IsUnderStrength = ((((*this).Total) < (desired)) as u32);
                    }
                } else {
                    (*this).IsUnderStrength = (!((*this).IsHasBeen != 0) as u32);
                }
                (*this).IsAltered = {
                    (*this).JustAltered = (false as u32);
                    (*this).JustAltered
                };
            } else {
                (*this).IsUnderStrength = (true as u32);
                (*this).IsFullStrength = (false as u32);
                (*this).Zone = (0 as i32);
                if ((*this).IsHasBeen != 0)
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).Type as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                {
                    if ((*this).IsLeaveMap != 0) {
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
                    {
                        let __p = this;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return;
                }
            }
            if ((old_under) != ((*this).IsUnderStrength as i32)) {
                (*this).IsReforming = (true as u32);
            }
        }
        if ((*this).IsMoving != 0) && ((*this).IsUnderStrength != 0) {
            (*this).IsMoving = (false as u32);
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
                                    WeaklyEqualityComparableWithUnsafe::equal(
                                        &raw const (*b).House,
                                        &(*this).House,
                                    )
                                }))
                                && (((*(*b).Class).PrimaryWeapon).is_null())
                            {
                                let mut cell: i16 = (unsafe {
                                    Coord_Cell_13(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*b)) }),
                                    )
                                });
                                let mut dist: i32 = ((unsafe {
                                    Distance_14(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*b)) }),
                                        (unsafe { As_Coord_43((*this).Zone) }),
                                    )
                                }) * ((unsafe {
                                    MapClass::Cell_Threat(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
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
        if (!((*this).IsMoving != 0))
            && (((*this).IsFullStrength != 0) || ((*this).IsForcedActive != 0))
        {
            (*this).IsMoving = (true as u32);
            (*this).IsHasBeen = (true as u32);
            (*this).IsUnderStrength = (false as u32);
            let mut techno: *mut FootClass =
                (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
            let mut doaction: DoType = if (unsafe { Percent_Chance_44(50) }) {
                DoType_DO_GESTURE1
            } else {
                DoType_DO_GESTURE2
            };
            'loop_: while !(techno).is_null() {
                if (unsafe { _Is_It_Breathing_39((techno).cast_const()) })
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*techno)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe {
                        InfantryClass::Do_Action(
                            &raw mut (*(techno as *mut InfantryClass)),
                            doaction,
                        )
                    });
                }
                if ((*this).IsReforming != 0) || ((*this).IsForcedActive != 0) {
                    (*techno).IsInitiated = (true as u32);
                }
                techno = (*techno).Member;
            }
            (*this).CurrentMission = -1_i32;
            (*this).IsNextMission = (true as u32);
        }
        if ((((*this).IsReforming != 0) || ((*this).IsMoving != 0))
            || (((*this).Zone) == (0 as i32)))
            || (((*this).ClosestMember) == (0 as i32))
        {
            (unsafe {
                let _center: *mut i32 = &mut (*this).Zone;
                let _obj_center: *mut i32 = &mut (*this).ClosestMember;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        if ((!((*this).IsMoving != 0))
            || ((!((*this).IsFullStrength != 0))
                && ((*(unsafe {
                    CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .IsReinforcable
                    != 0)))
            && (((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .IsHuman
                != 0))
                || (!((*this).IsHasBeen != 0)))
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
        }) && ((*this).IsHasBeen != 0)
        {
            if ((*this).IsLeaveMap != 0) {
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
            {
                let __p = this;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        if (((*this).IsMoving != 0) && (!((*this).IsReforming != 0)))
            && ((*this).IsNextMission != 0)
        {
            (*this).IsNextMission = (false as u32);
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
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_26,
                                                )),
                                                movecell,
                                                (*(unsafe {
                                                    TechnoClass::Techno_Type_Class(
                                                        &raw const (*leader),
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
                {
                    let __p = this;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                return;
            }
        }
        if (((unsafe {
            SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
        }) && ((*this).IsMoving != 0))
            && (!((*this).IsReforming != 0)))
            && (!((*this).IsUnderStrength != 0))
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
                            (*this).IsNextMission = (true as u32);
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
                            (*this).IsNextMission = (true as u32);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if ((*this).IsMoving != 0) {
                (*this).IsReforming = (!(unsafe { TeamClass::Coordinate_Regroup(this) }) as u32);
            } else {
                (unsafe { TeamClass::Coordinate_Move(this) });
            }
        }
    }
}
impl TeamClass {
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
            (unsafe { FootClass::Attach_Trigger(&raw mut (*obj), (*this).Trigger) });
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
        (*this).IsAltered = {
            (*this).JustAltered = (true as u32);
            (*this).JustAltered
        };
        return (true);
    }
}
impl TeamClass {
    pub unsafe fn Can_Add(this: *const Self, mut obj: *mut FootClass, typeindex: *mut i32) -> bool {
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
                WeaklyEqualityComparableWithUnsafe::not_equal(
                    &raw const (*obj).House,
                    &(*this).House,
                )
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
        if ((((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32))
            && (!(((*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*obj)) }))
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
                    == (unsafe { TechnoClass::Class_Of(&raw const (*obj)) }))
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
}
impl TeamClass {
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
            WeaklyEqualityComparableWithUnsafe::equal(&raw const (*obj).Trigger, &(*this).Trigger)
        }) && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House) }))
            .IsPlayerControl
            != 0))
        {
            (unsafe {
                FootClass::Attach_Trigger(&raw mut (*obj), {
                    let mut __v: CCPtr_TriggerClass_ = <CCPtr_TriggerClass_>::zero_init();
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
                        == (unsafe { TechnoClass::Class_Of(&raw const (*obj)) }))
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
        (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*obj)) });
        if (!(initiated))
            && (unsafe {
                SmartPtr_FootClass_::operator_ne(&raw const (*this).Member, std::ptr::null_mut())
            })
        {
            (*(unsafe { SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member) }))
                .IsInitiated = (true as u32);
            (*this).Zone = (0 as i32);
        }
        (*this).IsAltered = {
            (*this).JustAltered = (true as u32);
            (*this).JustAltered
        };
        return (true);
    }
}
impl TeamClass {
    unsafe fn Recruit(this: *mut Self, mut typeindex: i32) -> i32 {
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
                                            ObjectClass::Distance_6(&raw const (*infantry), center)
                                        });
                                        if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                            && (unsafe {
                                                TeamClass::Can_Add(
                                                    (this).cast_const(),
                                                    infantry,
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
                                    TechnoClass::Assign_Target(&raw mut (*best), (0 as i32))
                                });
                                (unsafe { TeamClass::Add(this, best) });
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
                                            ObjectClass::Distance_6(&raw const (*aircraft), center)
                                        });
                                        if (((d) < (bestdist)) || ((bestdist) == (-1_i32)))
                                            && (unsafe {
                                                TeamClass::Can_Add(
                                                    (this).cast_const(),
                                                    aircraft,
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
                                    TechnoClass::Assign_Target(&raw mut (*best), (0 as i32))
                                });
                                (unsafe { TeamClass::Add(this, best) });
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
                                            ObjectClass::Distance_6(&raw const (*unit), center)
                                        });
                                        if (unsafe {
                                            WeaklyEqualityComparableWithUnsafe::equal(
                                                &raw const (*unit).House,
                                                &(*this).House,
                                            )
                                        }) && (((*unit).Class)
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
                                                        unit,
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
                                                TechnoClass::Assign_Target(
                                                    &raw mut (*best),
                                                    (0 as i32),
                                                )
                                            });
                                            (unsafe { TeamClass::Add(this, best) });
                                            added.postfix_inc();
                                            let mut f: *mut FootClass = (unsafe {
                                                FootClass::Attached_Object(&raw const (*best))
                                            });
                                            'loop_: while !(f).is_null() {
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
                                            ObjectClass::Distance_6(&raw const (*vessel), center)
                                        });
                                        if (unsafe {
                                            WeaklyEqualityComparableWithUnsafe::equal(
                                                &raw const (*vessel).House,
                                                &(*this).House,
                                            )
                                        }) && (((*vessel).Class)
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
                                                        vessel,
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
                                                TechnoClass::Assign_Target(
                                                    &raw mut (*best),
                                                    (0 as i32),
                                                )
                                            });
                                            (unsafe { TeamClass::Add(this, best) });
                                            added.postfix_inc();
                                            let mut f: *mut FootClass = (unsafe {
                                                FootClass::Attached_Object(&raw const (*best))
                                            });
                                            'loop_: while !(f).is_null() {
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
}
impl TeamClass {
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
}
impl TeamClass {
    unsafe fn Calc_Center(this: *const Self, center: *mut i32, close_member: *mut i32) {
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
        if (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .MissionList[((*this).CurrentMission) as usize]
            .Mission as i32)
            == (TeamMissionType_TMISSION_HOUND_DOG as i32))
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
                            )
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
                                ObjectClass::Distance_7(&raw const (*team_member), trial_unit)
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
                            )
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
                                ObjectClass::Distance_7(&raw const (*team_member), trial_infantry)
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
                            )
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
                                ObjectClass::Distance_7(&raw const (*team_member), trial_vessel)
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
                (*center) = (unsafe { AbstractClass::As_Target(&raw const (*closest)) });
                (*close_member) = (unsafe {
                    AbstractClass::As_Target(
                        &raw const (*(unsafe {
                            SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                        })),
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
                        ObjectClass::Distance_5(&raw const (*team_member), (*this).Target)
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
                    FootClass::Can_Enter_Cell(
                        &raw const (*closest),
                        (unsafe { As_Cell_42((*center)) }),
                    )
                }) != 0)
                {
                    (*center) = (unsafe {
                        As_Target_38(
                            (unsafe {
                                Coord_Cell_13(
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*closest)) }),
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
                                (unsafe { ObjectClass::Center_Coord(&raw const (*closest)) }),
                            )
                        }),
                    )
                });
            }
        }
    }
}
impl TeamClass {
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
            if !((*this).IsMoving != 0) {
            } else {
                if ((((!(source).is_null())
                    && (!(unsafe {
                        TeamClass::Is_A_Member(
                            (this).cast_const(),
                            (source as *const ::libc::c_void),
                        )
                    })))
                    && (!(unsafe {
                        SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member)
                    })
                    .is_null()))
                    && (((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*(unsafe {
                                SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                            })),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32)))
                    && ((((unsafe {
                        AbstractClass::What_Am_I(
                            &raw const (*(unsafe {
                                SmartPtr_FootClass_::operator_arrow(&raw const (*this).Member)
                            })),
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
                        != (unsafe { AbstractClass::As_Target(&raw const (*source)) }))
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
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*source)) }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                            || ((((unsafe { AbstractClass::What_Am_I(&raw const (*source)) })
                                as i32)
                                == (RTTIType_RTTI_VESSEL as i32))
                                && ((((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(unsafe {
                                            SmartPtr_FootClass_::operator_arrow(
                                                &raw const (*this).Member,
                                            )
                                        })),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe {
                                        AbstractClass::What_Am_I(
                                            &raw const (*(unsafe {
                                                SmartPtr_FootClass_::operator_arrow(
                                                    &raw const (*this).Member,
                                                )
                                            })),
                                        )
                                    }) as i32)
                                        == (RTTIType_RTTI_INFANTRY as i32))))
                        {
                            return;
                        }
                        (*this).Target =
                            (unsafe { AbstractClass::As_Target(&raw const (*source)) });
                    }
                }
            }
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Attack(this: *mut Self) {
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
                    &raw const (*(unsafe { TeamClass::Fetch_A_Leader((this).cast_const()) })),
                )
            }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    (unsafe { As_Cell_42((*this).Target) }),
                )
            })) as *mut CellClass);
            let mut tt: TemplateType = (*cellptr).TType;
            if !(unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) }).is_null()
            {
                (*this).Target = (unsafe {
                    AbstractClass::As_Target(
                        &raw const (*(unsafe {
                            CellClass::Cell_Object(&raw const (*(cellptr).cast_const()))
                        })),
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
            (*this).IsNextMission = (true as u32);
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
                        && (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32)))
                        && (unsafe {
                            InfantryClass::operator_eq(
                                &raw const (*(unit as *mut InfantryClass)),
                                InfantryType_INFANTRY_SPY,
                            )
                        })
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_CAPTURE,
                            )
                        });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (*this).Target) });
                    } else {
                        if ((((*unit).Mission as i32) != (MissionType_MISSION_ATTACK as i32))
                            && (((*unit).Mission as i32) != (MissionType_MISSION_ENTER as i32)))
                            && (((*unit).Mission as i32) != (MissionType_MISSION_CAPTURE as i32))
                        {
                            (unsafe {
                                FootClass::Transmit_Message(
                                    &raw mut (*unit),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*unit),
                                    MissionType_MISSION_ATTACK,
                                )
                            });
                            (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                            (unsafe {
                                FootClass::Assign_Destination(&raw mut (*unit), (0 as i32))
                            });
                        }
                    }
                    if (((*unit).TarCom) != ((*this).Target)) {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (*this).Target) });
                    }
                }
                unit = (*unit).Member;
            }
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Regroup(this: *mut Self) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut retval: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if ((unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).Zone) })
                    > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance))
                    && ((((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32))
                        || (!(unsafe { Target_Legal_41((*unit).TarCom) })))
                {
                    if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (*this).Zone) });
                        retval = false;
                        if !((*unit).IsFormationMove != 0) {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*unit),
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
                                FootClass::Assign_Destination(
                                    &raw mut (*unit),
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
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        return (retval);
    }
}
impl TeamClass {
    unsafe fn Coordinate_Do(this: *mut Self) {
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
                    && ((unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).Zone) })
                        > (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29))
                            .StrayDistance)
                            * (2)))
                {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                    });
                    (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (*this).Zone) });
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                    });
                    let mut dest: i16 = (unsafe {
                        FootClass::Adjust_Dest(
                            &raw const (*(unit).cast_const()),
                            (unsafe { As_Cell_42((*this).Zone) }),
                        )
                    });
                    (unsafe {
                        FootClass::Assign_Destination(
                            &raw mut (*unit),
                            (unsafe { As_Target_38(dest) }),
                        )
                    });
                } else {
                    if ((!(unsafe { Target_Legal_41((*unit).TarCom) }))
                        && (!(unsafe { Target_Legal_41((*unit).NavCom) })))
                        && (((*unit).Mission as i32) != (do_mission as i32))
                    {
                        (*unit).ArchiveTarget = (0 as i32);
                        (unsafe { MissionClass::Assign_Mission(&raw mut (*unit), do_mission) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Move(this: *mut Self) {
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
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            stray *= 3;
                        }
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                            && ((*(*(unit as *const InfantryClass)).Class).IsDog)
                        {
                            if (unsafe { Target_Legal_41((*unit).TarCom) }) {
                                stray = (*(unsafe {
                                    TechnoClass::Techno_Type_Class(&raw const (*unit))
                                }))
                                .ThreatRange;
                            }
                            if (unsafe { Target_Legal_41((*unit).TarCom) })
                                && ((unsafe {
                                    let _target: i32 = (*unit).TarCom;
                                    ObjectClass::Distance_5(&raw const (*unit), _target)
                                }) > (stray))
                            {
                                (unsafe {
                                    TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32))
                                });
                            }
                        }
                        found = true;
                        let mut dist: i32 = (unsafe {
                            ObjectClass::Distance_5(&raw const (*unit), (*this).Target)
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
                            || (((((((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) })
                                as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                                && (((*(unit as *mut AircraftClass)).Height) > (0)))
                                && (((unsafe {
                                    Coord_Cell_13(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*unit)) }),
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
                                    MissionClass::Assign_Mission(
                                        &raw mut (*unit),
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
                                            FootClass::Assign_Destination(
                                                &raw mut (*unit),
                                                (unsafe { As_Target_38(newcell) }),
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*unit),
                                                MissionType_MISSION_GUARD,
                                            )
                                        });
                                        (unsafe {
                                            FootClass::Assign_Destination(
                                                &raw mut (*unit),
                                                (0 as i32),
                                            )
                                        });
                                        wasform = true;
                                    }
                                } else {
                                    (unsafe {
                                        FootClass::Assign_Destination(
                                            &raw mut (*unit),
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
                                    || ((unsafe { AbstractClass::Distance(this, (*unit).NavCom) })
                                        < (256)))
                            {
                                (unsafe {
                                    FootClass::Assign_Destination(&raw mut (*unit), (0 as i32))
                                });
                                (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*unit)) });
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
        if (finished) && ((*this).IsMoving != 0) {
            (*this).IsNextMission = (true as u32);
        }
    }
}
impl TeamClass {
    unsafe fn Lagging_Units(this: *mut Self) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut lag: bool = false;
        if (!((unit).is_null())) && ((*unit).IsFormationMove != 0) {
            (*this).IsLagging = (false as u32);
        }
        if !((*this).IsLagging != 0) {
            return (false);
        }
        'loop_: while !((unit).is_null()) {
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                let mut stray: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance;
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                    == (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    stray *= 3;
                }
                if ((unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).ClosestMember) })
                    > (stray))
                {
                    if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*unit), (*this).ClosestMember)
                        });
                    }
                    lag = true;
                } else {
                    if (((*unit).Mission as i32) != (MissionType_MISSION_GUARD as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        (*this).IsLagging = (lag as u32);
        return (lag);
    }
}
impl TeamClass {
    unsafe fn TMission_Unload(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut finished: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if (unsafe { FootClass::Is_Something_Attached(&raw const (*(unit).cast_const())) })
                    || (((((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*unit)) }),
                                )
                            })),
                        )
                    })
                    .is_null())
                        && (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
                    {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        finished = false;
                    }
                } else {
                    if ((*unit).IsALoaner != 0) {
                        (unsafe { TeamClass::Remove(this, unit, -1_i32) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                        (unsafe { MissionClass::Commence(&raw mut (*unit)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).IsNextMission = (true as u32);
        }
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Load(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut trans: *mut FootClass = std::ptr::null_mut();
        'loop_: while (!((unit).is_null())) && ((trans).is_null()) {
            if ((unsafe {
                TechnoTypeClass::Max_Passengers(
                    &raw const (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*unit)) })),
                )
            }) > (0))
            {
                trans = unit;
                break;
            }
            unit = (*unit).Member;
        }
        if (trans).is_null() {
            (*this).IsNextMission = (true as u32);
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
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_ENTER)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                    (unsafe {
                        FootClass::Assign_Destination(
                            &raw mut (*unit),
                            (unsafe { AbstractClass::As_Target(&raw const (*trans)) }),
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
            (*this).IsNextMission = (true as u32);
        }
        return (1);
    }
}
impl TeamClass {
    unsafe fn Coordinate_Conscript(this: *mut Self, mut unit: *mut FootClass) -> bool {
        ();
        ();
        if (unsafe { _Is_It_Breathing_39((unit).cast_const()) }) && (!((*unit).IsInitiated != 0)) {
            if ((unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).Zone) })
                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).StrayDistance))
            {
                if !(unsafe { Target_Legal_41((*unit).NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                    (*unit).IsFormationMove = (false as u32);
                    (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (*this).Zone) });
                }
                return (true);
            } else {
                (*unit).IsInitiated = (true as u32);
            }
        }
        return (false);
    }
}
impl TeamClass {
    unsafe fn Is_A_Member(this: *const Self, mut who: *const ::libc::c_void) -> bool {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((unit).is_null()) {
            if ((unit as *const ::libc::c_void) == (who)) {
                return (true);
            }
            unit = (*unit).Member;
        }
        return (false);
    }
}
impl TeamClass {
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
                        'loop_: while !(unsafe {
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
                        (*team).IsAltered = {
                            (*team).JustAltered = (true as u32);
                            (*team).JustAltered
                        };
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut (*team).SuspendTimer,
                                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29))
                                    .SuspendDelay)
                                    * ((15) * (60))) as u32),
                            )
                        });
                        (*team).Suspended = (true as u32);
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl TeamClass {
    pub unsafe fn Is_Leaving_Map(this: *const Self) -> bool {
        ();
        ();
        if ((*this).IsMoving != 0) && (((*this).CurrentMission) >= (0)) {
            let mut mission: *const TeamMissionClass = (&mut (*(unsafe {
                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
            if (((*mission).Mission as i32) == (TeamMissionType_TMISSION_MOVE as i32))
                && (!(unsafe {
                    MapClass::In_Radar(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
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
}
impl TeamClass {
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
}
impl TeamClass {
    pub unsafe fn Scan_Limit(this: *mut Self) {
        (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
        let mut foot: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((foot).is_null()) {
            (unsafe { TechnoClass::Assign_Target(&raw mut (*foot), (0 as i32)) });
            (*foot).IsScanLimited = (true as u32);
            foot = (*foot).Member;
        }
    }
}
impl TeamClass {
    unsafe fn TMission_Formation(this: *mut Self) -> i32 {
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
            (unsafe { ObjectClass::Owner(&raw const (*member)) })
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
                    (unsafe { AbstractClass::What_Am_I(&raw const (*member)) });
                let mut memspeed: SpeedType = (0 as libc::c_char);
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
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*member)) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (*member).FormationSpeed = SpeedType_SPEED_FOOT;
                    (*member).FormationMaxSpeed = MPHType_MPH_SLOW_ISH;
                }
                member = (*member).Member;
            }
        }
        (*this).IsNextMission = (true as u32);
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Attack(this: *mut Self) -> i32 {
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                                    FootClass::Greatest_Threat(
                                        &raw const (*candidate),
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
                (*this).IsNextMission = (true as u32);
            }
        }
        (unsafe { TeamClass::Coordinate_Attack(this) });
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Spy(this: *mut Self) -> i32 {
        if (unsafe { Is_Target_Cell_4((*this).MissionTarget) }) {
            let mut cell: i16 = (unsafe { As_Cell_42((*this).MissionTarget) });
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            })) as *mut CellClass);
            let mut bldg: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) });
            if !((bldg).is_null()) {
                (unsafe {
                    TeamClass::Assign_Mission_Target(
                        this,
                        (unsafe { AbstractClass::As_Target(&raw const (*bldg)) }),
                    )
                });
                (unsafe { TeamClass::Coordinate_Attack(this) });
            }
        } else {
            if !(unsafe { Target_Legal_41((*this).MissionTarget) }) {
                (unsafe { TeamClass::Assign_Mission_Target(this, (0 as i32)) });
                (*this).IsNextMission = (true as u32);
            } else {
                (unsafe { TeamClass::Coordinate_Attack(this) });
            }
        }
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Follow(this: *mut Self) -> i32 {
        (unsafe {
            let _center: *mut i32 = &mut (*this).Zone;
            let _close_member: *mut i32 = &mut (*this).ClosestMember;
            TeamClass::Calc_Center((this).cast_const(), _center, _close_member)
        });
        (*this).Target = (*this).Zone;
        (unsafe { TeamClass::Coordinate_Move(this) });
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Loop(this: *mut Self) -> i32 {
        let mut mission: *const TeamMissionClass =
            (&mut (*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MissionList[((*this).CurrentMission) as usize]
                as *mut TeamMissionClass)
                .cast_const();
        (*this).CurrentMission = (((*mission).Data.Value) - (1));
        (*this).IsNextMission = (true as u32);
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Invulnerable(this: *mut Self) -> i32 {
        let mut foot: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        'loop_: while !((foot).is_null()) {
            (*foot).IronCurtainCountDown =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_29)).IronCurtainDuration)
                    * ((15) * (60)));
            (unsafe { ObjectClass::Mark(&raw mut (*foot), MarkType_MARK_CHANGE) });
            foot = (*foot).Member;
        }
        (*this).IsNextMission = (true as u32);
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Set_Global(this: *mut Self) -> i32 {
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
        (*this).IsNextMission = (true as u32);
        return (1);
    }
}
impl TeamClass {
    unsafe fn TMission_Patrol(this: *mut Self) -> i32 {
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
}
impl TeamClass {
    unsafe fn TMission_Deploy(this: *mut Self) -> i32 {
        ();
        ();
        let mut unit: *mut FootClass =
            (unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member) });
        let mut finished: bool = true;
        'loop_: while !((unit).is_null()) {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if (unsafe { _Is_It_Playing_40((unit).cast_const()) }) {
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                    == (RTTIType_RTTI_UNIT as i32))
                    && (unsafe {
                        UnitClass::operator_eq(
                            &raw const (*(unit as *mut UnitClass)),
                            UnitType_UNIT_MCV,
                        )
                    })
                {
                    if (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32)) {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        finished = false;
                    }
                }
                if ((((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*unit)) }),
                                )
                            })),
                        )
                    })
                    .is_null()))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
                    {
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0 as i32)) });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0 as i32)) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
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
            (*this).IsNextMission = (true as u32);
        }
        return (1);
    }
}
impl TeamClass {
    unsafe fn Fetch_A_Leader(this: *const Self) -> *mut FootClass {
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
impl DefaultConstructibleUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_TeamTypeClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_TriggerClass_::default_constructor is never defined")
    }
}
impl CopyAssignableUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CCPtr_TriggerTypeClass_::copy_assign is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_AircraftClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_AircraftClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_BuildingClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_InfantryClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_TriggerClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_UnitClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_VesselClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_VesselClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for SmartPtr_FootClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SmartPtr_FootClass_::default_constructor is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_HouseClass_ {
    unsafe fn equal(this: *const Self, r: *const CCPtr_HouseClass_) -> bool {
        return (((*this).Ptr) == ((*r).Ptr));
    }
    unsafe fn not_equal(this: *const Self, r: *const CCPtr_HouseClass_) -> bool {
        return (((*this).Ptr) != ((*r).Ptr));
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TeamClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TeamClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TeamTypeClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TriggerClass_ {
    unsafe fn equal(this: *const Self, r: *const CCPtr_TriggerClass_) -> bool {
        return (((*this).Ptr) == ((*r).Ptr));
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TriggerTypeClass_::equal is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
