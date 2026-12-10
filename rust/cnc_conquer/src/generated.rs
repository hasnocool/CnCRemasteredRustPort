use std::ffi::{c_char, c_void};
pub unsafe fn stricmp_0(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
}
pub unsafe fn _makepath_2(
    mut buf: *mut c_char,
    mut drive: *const c_char,
    mut dir: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*buf.offset((0) as isize)) = ('\0' as c_char);
    if !(name).is_null() {
        (unsafe { cnc_strcat(buf, name) });
    }
    if !(ext).is_null() {
        (unsafe { cnc_strcat(buf, ext) });
    }
}
pub type anon_4 = u32;
pub const anon_4_WWKEY_SHIFT_BIT: anon_4 = 256;
pub const anon_4_WWKEY_CTRL_BIT: anon_4 = 512;
pub const anon_4_WWKEY_ALT_BIT: anon_4 = 1024;
pub const anon_4_WWKEY_RLS_BIT: anon_4 = 2048;
pub const anon_4_WWKEY_VK_BIT: anon_4 = 4096;
pub const anon_4_WWKEY_DBL_BIT: anon_4 = 8192;
pub const anon_4_WWKEY_BTN_BIT: anon_4 = 32768;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_0: KeyNumType = 48;
pub const KeyNumType_KN_1: KeyNumType = 49;
pub const KeyNumType_KN_2: KeyNumType = 50;
pub const KeyNumType_KN_3: KeyNumType = 51;
pub const KeyNumType_KN_4: KeyNumType = 52;
pub const KeyNumType_KN_5: KeyNumType = 53;
pub const KeyNumType_KN_6: KeyNumType = 54;
pub const KeyNumType_KN_7: KeyNumType = 55;
pub const KeyNumType_KN_8: KeyNumType = 56;
pub const KeyNumType_KN_9: KeyNumType = 57;
pub const KeyNumType_KN_DOWN: KeyNumType = 40;
pub const KeyNumType_KN_DOWNLEFT: KeyNumType = 35;
pub const KeyNumType_KN_DOWNRIGHT: KeyNumType = 34;
pub const KeyNumType_KN_ESC: KeyNumType = 27;
pub const KeyNumType_KN_F1: KeyNumType = 112;
pub const KeyNumType_KN_HOME: KeyNumType = 36;
pub const KeyNumType_KN_LEFT: KeyNumType = 37;
pub const KeyNumType_KN_PGDN: KeyNumType = 34;
pub const KeyNumType_KN_PGUP: KeyNumType = 33;
pub const KeyNumType_KN_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_RIGHT: KeyNumType = 39;
pub const KeyNumType_KN_UP: KeyNumType = 38;
pub const KeyNumType_KN_UPLEFT: KeyNumType = 36;
pub const KeyNumType_KN_UPRIGHT: KeyNumType = 33;
pub const KeyNumType_KN_SHIFT_BIT: KeyNumType = 256;
pub const KeyNumType_KN_CTRL_BIT: KeyNumType = 512;
pub const KeyNumType_KN_ALT_BIT: KeyNumType = 1024;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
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
pub unsafe fn operator_inc_5(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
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
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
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
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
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
pub const StructType_STRUCT_FAKE_RADAR: StructType = 33;
pub const StructType_STRUCT_FAKE_CONST: StructType = 34;
pub const StructType_STRUCT_FAKE_STORAGE: StructType = 35;
pub const StructType_STRUCT_FAKE_POWER: StructType = 36;
pub const StructType_STRUCT_FAKE_BARRACKS: StructType = 37;
pub const StructType_STRUCT_FAKE_HELIPAD: StructType = 38;
pub const StructType_STRUCT_FAKE_REFINERY: StructType = 39;
pub const StructType_STRUCT_FAKE_SAM: StructType = 40;
pub const StructType_STRUCT_FAKE_AIRSTRIP: StructType = 41;
pub const StructType_STRUCT_FAKE_SHIP_YARD: StructType = 42;
pub const StructType_STRUCT_FAKE_SUB_PEN: StructType = 43;
pub const StructType_STRUCT_COUNT: StructType = 44;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_6(t: *mut TheaterType) -> TheaterType {
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return (*t);
}
pub unsafe fn operator_post_inc_7(t: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*t);
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return o;
}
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
pub const MPHType_MPH_NONE: MPHType = 0;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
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
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_AIR: SourceType = 4;
pub const SourceType_SOURCE_COUNT: SourceType = 5;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub unsafe fn operator_inc_8(s: *mut SourceType) -> SourceType {
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return (*s);
}
pub unsafe fn operator_post_inc_9(s: *mut SourceType, mut _a1: i32) -> SourceType {
    let mut o: SourceType = (*s);
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return o;
}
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
pub unsafe fn operator_inc_10(c: *mut CrateType) -> CrateType {
    (*c) = ((((*c) as i32) + (1)) as CrateType);
    return (*c);
}
pub unsafe fn operator_post_inc_11(c: *mut CrateType, mut _a1: i32) -> CrateType {
    let mut o: CrateType = (*c);
    (*c) = ((((*c) as i32) + (1)) as CrateType);
    return o;
}
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type ThemeType = c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type VQType = i32;
pub const VQType_VQ_NONE: VQType = -1;
pub const VQType_VQ_AAGUN: VQType = 0;
pub const VQType_VQ_MIG: VQType = 1;
pub const VQType_VQ_SFROZEN: VQType = 2;
pub const VQType_VQ_AIRFIELD: VQType = 3;
pub const VQType_VQ_BATTLE: VQType = 4;
pub const VQType_VQ_BMAP: VQType = 5;
pub const VQType_VQ_BOMBRUN: VQType = 6;
pub const VQType_VQ_DPTHCHRG: VQType = 7;
pub const VQType_VQ_GRVESTNE: VQType = 8;
pub const VQType_VQ_MONTPASS: VQType = 9;
pub const VQType_VQ_MTNKFACT: VQType = 10;
pub const VQType_VQ_CRONTEST: VQType = 11;
pub const VQType_VQ_OILDRUM: VQType = 12;
pub const VQType_VQ_ALLYEND: VQType = 13;
pub const VQType_VQ_RADRRAID: VQType = 14;
pub const VQType_VQ_SHIPYARD: VQType = 15;
pub const VQType_VQ_SHORBOMB: VQType = 16;
pub const VQType_VQ_SITDUCK: VQType = 17;
pub const VQType_VQ_SLNTSRVC: VQType = 18;
pub const VQType_VQ_SNOWBASE: VQType = 19;
pub const VQType_VQ_EXECUTE: VQType = 20;
pub const VQType_VQ_TITLE: VQType = 21;
pub const VQType_VQ_NUKESTOK: VQType = 22;
pub const VQType_VQ_V2ROCKET: VQType = 23;
pub const VQType_VQ_SEARCH: VQType = 24;
pub const VQType_VQ_BINOC: VQType = 25;
pub const VQType_VQ_ELEVATOR: VQType = 26;
pub const VQType_VQ_FROZEN: VQType = 27;
pub const VQType_VQ_MCV: VQType = 28;
pub const VQType_VQ_SHIPSINK: VQType = 29;
pub const VQType_VQ_SOVMCV: VQType = 30;
pub const VQType_VQ_TRINITY: VQType = 31;
pub const VQType_VQ_ALLYMORF: VQType = 32;
pub const VQType_VQ_APCESCPE: VQType = 33;
pub const VQType_VQ_BRDGTILT: VQType = 34;
pub const VQType_VQ_CRONFAIL: VQType = 35;
pub const VQType_VQ_STRAFE: VQType = 36;
pub const VQType_VQ_DESTROYR: VQType = 37;
pub const VQType_VQ_DOUBLE: VQType = 38;
pub const VQType_VQ_FLARE: VQType = 39;
pub const VQType_VQ_SNSTRAFE: VQType = 40;
pub const VQType_VQ_LANDING: VQType = 41;
pub const VQType_VQ_ONTHPRWL: VQType = 42;
pub const VQType_VQ_OVERRUN: VQType = 43;
pub const VQType_VQ_SNOWBOMB: VQType = 44;
pub const VQType_VQ_SOVCEMET: VQType = 45;
pub const VQType_VQ_TAKE_OFF: VQType = 46;
pub const VQType_VQ_TESLA: VQType = 47;
pub const VQType_VQ_SOVIET8: VQType = 48;
pub const VQType_VQ_SPOTTER: VQType = 49;
pub const VQType_VQ_SCENE1: VQType = 50;
pub const VQType_VQ_SCENE2: VQType = 51;
pub const VQType_VQ_SCENE4: VQType = 52;
pub const VQType_VQ_SOVFINAL: VQType = 53;
pub const VQType_VQ_ASSESS: VQType = 54;
pub const VQType_VQ_SOVIET10: VQType = 55;
pub const VQType_VQ_DUD: VQType = 56;
pub const VQType_VQ_MCV_LAND: VQType = 57;
pub const VQType_VQ_MCVBRDGE: VQType = 58;
pub const VQType_VQ_PERISCOP: VQType = 59;
pub const VQType_VQ_SHORBOM1: VQType = 60;
pub const VQType_VQ_SHORBOM2: VQType = 61;
pub const VQType_VQ_SOVBATL: VQType = 62;
pub const VQType_VQ_SOVTSTAR: VQType = 63;
pub const VQType_VQ_AFTRMATH: VQType = 64;
pub const VQType_VQ_SOVIET11: VQType = 65;
pub const VQType_VQ_MASASSLT: VQType = 66;
pub const VQType_VQ_REDINTRO: VQType = 67;
pub const VQType_VQ_SOVIET1: VQType = 68;
pub const VQType_VQ_SOVIET2: VQType = 69;
pub const VQType_VQ_SOVIET3: VQType = 70;
pub const VQType_VQ_SOVIET4: VQType = 71;
pub const VQType_VQ_SOVIET5: VQType = 72;
pub const VQType_VQ_SOVIET6: VQType = 73;
pub const VQType_VQ_SOVIET7: VQType = 74;
pub const VQType_VQ_INTRO_MOVIE: VQType = 75;
pub const VQType_VQ_AVERTED: VQType = 76;
pub const VQType_VQ_COUNTDWN: VQType = 77;
pub const VQType_VQ_MOVINGIN: VQType = 78;
pub const VQType_VQ_ALLIED10: VQType = 79;
pub const VQType_VQ_ALLIED12: VQType = 80;
pub const VQType_VQ_ALLIED5: VQType = 81;
pub const VQType_VQ_ALLIED6: VQType = 82;
pub const VQType_VQ_ALLIED8: VQType = 83;
pub const VQType_VQ_TANYA1: VQType = 84;
pub const VQType_VQ_TANYA2: VQType = 85;
pub const VQType_VQ_ALLY10B: VQType = 86;
pub const VQType_VQ_ALLY11: VQType = 87;
pub const VQType_VQ_ALLY14: VQType = 88;
pub const VQType_VQ_ALLY9: VQType = 89;
pub const VQType_VQ_SPY: VQType = 90;
pub const VQType_VQ_TOOFAR: VQType = 91;
pub const VQType_VQ_SOVIET12: VQType = 92;
pub const VQType_VQ_SOVIET13: VQType = 93;
pub const VQType_VQ_SOVIET9: VQType = 94;
pub const VQType_VQ_BEACHEAD: VQType = 95;
pub const VQType_VQ_SOVIET14: VQType = 96;
pub const VQType_VQ_SIZZLE: VQType = 97;
pub const VQType_VQ_SIZZLE2: VQType = 98;
pub const VQType_VQ_ANTEND: VQType = 99;
pub const VQType_VQ_ANTINTRO: VQType = 100;
pub const VQType_VQ_RETALIATION_ALLIED1: VQType = 101;
pub const VQType_VQ_RETALIATION_ALLIED2: VQType = 102;
pub const VQType_VQ_RETALIATION_ALLIED3: VQType = 103;
pub const VQType_VQ_RETALIATION_ALLIED4: VQType = 104;
pub const VQType_VQ_RETALIATION_ALLIED5: VQType = 105;
pub const VQType_VQ_RETALIATION_ALLIED6: VQType = 106;
pub const VQType_VQ_RETALIATION_ALLIED7: VQType = 107;
pub const VQType_VQ_RETALIATION_ALLIED8: VQType = 108;
pub const VQType_VQ_RETALIATION_ALLIED9: VQType = 109;
pub const VQType_VQ_RETALIATION_ALLIED10: VQType = 110;
pub const VQType_VQ_RETALIATION_SOVIET1: VQType = 111;
pub const VQType_VQ_RETALIATION_SOVIET2: VQType = 112;
pub const VQType_VQ_RETALIATION_SOVIET3: VQType = 113;
pub const VQType_VQ_RETALIATION_SOVIET4: VQType = 114;
pub const VQType_VQ_RETALIATION_SOVIET5: VQType = 115;
pub const VQType_VQ_RETALIATION_SOVIET6: VQType = 116;
pub const VQType_VQ_RETALIATION_SOVIET7: VQType = 117;
pub const VQType_VQ_RETALIATION_SOVIET8: VQType = 118;
pub const VQType_VQ_RETALIATION_SOVIET9: VQType = 119;
pub const VQType_VQ_RETALIATION_SOVIET10: VQType = 120;
pub const VQType_VQ_RETALIATION_WINA: VQType = 121;
pub const VQType_VQ_RETALIATION_WINS: VQType = 122;
pub const VQType_VQ_RETALIATION_ANTS: VQType = 123;
pub const VQType_VQ_COUNT: VQType = 124;
pub const VQType_VQ_FIRST: VQType = 0;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
pub type CommProtocolType = u32;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub const CommProtocolType_DEFAULT_COMM_PROTOCOL: CommProtocolType = 2;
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
pub type anon_12 = u32;
pub const anon_12_WINDOWX: anon_12 = 0;
pub const anon_12_WINDOWY: anon_12 = 1;
pub const anon_12_WINDOWWIDTH: anon_12 = 2;
pub const anon_12_WINDOWHEIGHT: anon_12 = 3;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_NORMAL_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_13_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_13_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_13() -> SHAPE_NORMAL_13_SyncCell<i32> {
    SHAPE_NORMAL_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_13: std::sync::OnceLock<SHAPE_NORMAL_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_13_get() -> &'static i32 {
    &SHAPE_NORMAL_13.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_13_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_13.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_13() });
    &mut (*(cell as *const SHAPE_NORMAL_13_SyncCell<i32> as *mut SHAPE_NORMAL_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_WIN_REL_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_WIN_REL_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_WIN_REL_14_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_WIN_REL_14_SyncCell<T> {}

unsafe fn __static_init_SHAPE_WIN_REL_14() -> SHAPE_WIN_REL_14_SyncCell<i32> {
    SHAPE_WIN_REL_14_SyncCell(unsafe {  16 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_WIN_REL_14: std::sync::OnceLock<SHAPE_WIN_REL_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_14_get() -> &'static i32 {
    &SHAPE_WIN_REL_14.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_14_get_mut() -> &'static mut i32 {
    let cell = SHAPE_WIN_REL_14.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_14() });
    &mut (*(cell as *const SHAPE_WIN_REL_14_SyncCell<i32> as *mut SHAPE_WIN_REL_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_CENTER_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_CENTER_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_CENTER_15_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_CENTER_15_SyncCell<T> {}

unsafe fn __static_init_SHAPE_CENTER_15() -> SHAPE_CENTER_15_SyncCell<i32> {
    SHAPE_CENTER_15_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_CENTER_15: std::sync::OnceLock<SHAPE_CENTER_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_15_get() -> &'static i32 {
    &SHAPE_CENTER_15.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_15_get_mut() -> &'static mut i32 {
    let cell = SHAPE_CENTER_15.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_15() });
    &mut (*(cell as *const SHAPE_CENTER_15_SyncCell<i32> as *mut SHAPE_CENTER_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_16_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_16_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_16() -> SHAPE_FADING_16_SyncCell<i32> {
    SHAPE_FADING_16_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_16: std::sync::OnceLock<SHAPE_FADING_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_16_get() -> &'static i32 {
    &SHAPE_FADING_16.get_or_init(|| unsafe { __static_init_SHAPE_FADING_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_16_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_16.get_or_init(|| unsafe { __static_init_SHAPE_FADING_16() });
    &mut (*(cell as *const SHAPE_FADING_16_SyncCell<i32> as *mut SHAPE_FADING_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_PREDATOR_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_PREDATOR_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_PREDATOR_17_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_PREDATOR_17_SyncCell<T> {}

unsafe fn __static_init_SHAPE_PREDATOR_17() -> SHAPE_PREDATOR_17_SyncCell<i32> {
    SHAPE_PREDATOR_17_SyncCell(unsafe {  512 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_PREDATOR_17: std::sync::OnceLock<SHAPE_PREDATOR_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_PREDATOR_17_get() -> &'static i32 {
    &SHAPE_PREDATOR_17.get_or_init(|| unsafe { __static_init_SHAPE_PREDATOR_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_PREDATOR_17_get_mut() -> &'static mut i32 {
    let cell = SHAPE_PREDATOR_17.get_or_init(|| unsafe { __static_init_SHAPE_PREDATOR_17() });
    &mut (*(cell as *const SHAPE_PREDATOR_17_SyncCell<i32> as *mut SHAPE_PREDATOR_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_18_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_18_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_18() -> SHAPE_GHOST_18_SyncCell<i32> {
    SHAPE_GHOST_18_SyncCell(unsafe {  4096 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_18: std::sync::OnceLock<SHAPE_GHOST_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_18_get() -> &'static i32 {
    &SHAPE_GHOST_18.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_18_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_18.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_18() });
    &mut (*(cell as *const SHAPE_GHOST_18_SyncCell<i32> as *mut SHAPE_GHOST_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MOUSE_NORMAL_19_SyncCell<T>(T);
impl<T> std::ops::Deref for MOUSE_NORMAL_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MOUSE_NORMAL_19_SyncCell<T> {}
unsafe impl<T> Send for MOUSE_NORMAL_19_SyncCell<T> {}

unsafe fn __static_init_MOUSE_NORMAL_19() -> MOUSE_NORMAL_19_SyncCell<i32> {
    MOUSE_NORMAL_19_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MOUSE_NORMAL_19: std::sync::OnceLock<MOUSE_NORMAL_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_NORMAL_19_get() -> &'static i32 {
    &MOUSE_NORMAL_19.get_or_init(|| unsafe { __static_init_MOUSE_NORMAL_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_NORMAL_19_get_mut() -> &'static mut i32 {
    let cell = MOUSE_NORMAL_19.get_or_init(|| unsafe { __static_init_MOUSE_NORMAL_19() });
    &mut (*(cell as *const MOUSE_NORMAL_19_SyncCell<i32> as *mut MOUSE_NORMAL_19_SyncCell<i32>)).0
}
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type MarkType = c_char;
pub const MarkType_MARK_NONE: MarkType = 0;
pub const MarkType_MARK_CHANGE: MarkType = 1;
pub const MarkType_MARK_UP: MarkType = 2;
pub const MarkType_MARK_DOWN: MarkType = 3;
pub type anon_20 = u32;
pub const anon_20_TPF_6PT_GRAD: anon_20 = 6;
pub const anon_20_TPF_FULLSHADOW: anon_20 = 64;
pub const anon_20_TPF_USE_GRAD_PAL: anon_20 = 16384;
pub type anon_21 = u32;
pub const anon_21_BENCH_GAME_FRAME: anon_21 = 0;
pub const anon_21_BENCH_PALETTE: anon_21 = 17;
pub unsafe fn Cell_X_22(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_23(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_24(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn XY_Coord_25(mut x: i32, mut y: i32) -> u64 {
    return ((((y as u32) << (16)) | (x as u32)) as u64);
}
pub unsafe fn Coord_Cell_26(mut coord: u64) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (0)) & (255_u64)) as i32);
        let _y: i32 = ((((coord) >> (16)) & (255_u64)) as i32);
        XY_Cell_24(_x, _y)
    });
}
pub unsafe fn Cell_Coord_27(mut cell: i16) -> u64 {
    return ((((((unsafe { Cell_X_22(cell) }) as u32) | ((128_u32) << (8)))
        | (((unsafe { Cell_Y_23(cell) }) as u32) << (16)))
        | ((128_u32) << (24))) as u64);
}
pub unsafe fn Coord_Whole_28(mut coord: u64) -> u64 {
    return (((coord) & (!65280_u64)) & (!4278190080_u64));
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TPoint2D {
    pub X: i32,
    pub Y: i32,
}
impl TPoint2D {
    pub unsafe fn construct(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RGBClass {
    pub R: u8,
    pub G: u8,
    pub B: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut r: i32, mut g: i32, mut b: i32) {
        (&raw mut (*this).R).write((r as u8));
        (&raw mut (*this).G).write((g as u8));
        (&raw mut (*this).B).write((b as u8));
    }
    pub unsafe fn Adjust(this: *mut Self, mut val: i32, other: *const RGBClass) {
        (*this).R = ((((((*this).R as i32) * (val)) / (255))
            + ((((*other).R as i32) * ((255) - (val))) / (255))) as u8);
        (*this).G = ((((((*this).G as i32) * (val)) / (255))
            + ((((*other).G as i32) * ((255) - (val))) / (255))) as u8);
        (*this).B = ((((((*this).B as i32) * (val)) / (255))
            + ((((*other).B as i32) * ((255) - (val))) / (255))) as u8);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub Color: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_1(this: *mut Self, mut i: i32) -> *mut RGBClass {
        return &mut (*this).Color[((i) & (255)) as usize];
    }
    pub unsafe fn operator_index_2(this: *const Self, mut i: i32) -> *const RGBClass {
        return &(*this).Color[((i) & (255)) as usize];
    }
    pub unsafe fn Set_3(this: *mut Self, mut _a0: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PaletteSet_36)).postfix_inc();
    }
    pub unsafe fn Set_4(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PaletteSet_36)).postfix_inc();
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            PaletteClass {
                Color: [<RGBClass>::default(); 256],
            }
        }
    }
}
pub type anon_60 = u32;
pub const anon_60_WHITE: anon_60 = 15;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Value: i32,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Value).write(v);
    }
    pub unsafe fn operator_add(this: *const Self, mut v: i32) -> i32 {
        return (((*this).Value) + (v));
    }
    pub unsafe fn Start(this: *mut Self) {}
}
impl Default for CDTimerClass_FrameTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub Value: i32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).Value) > (0));
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut v: i32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).Value = v;
        return &mut (*this);
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub Remain: i32,
}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, mut v: i32) {
        (*this).Remain = v;
    }
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if (((*this).Remain) > (0)) {
            (*this).Remain.postfix_dec();
        }
        return (*this).Remain;
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Buffer: *mut u8,
    pub W: i32,
    pub H: i32,
}
impl GraphicBufferClass {
pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut b: *mut u8) {
        (&raw mut (*this).Buffer).write(b);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
    }
pub unsafe fn Clear(this: *mut Self) {}
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer as *mut c_void);
    }
pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return this;
    }
pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return 0;
    }
pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return 0;
    }
pub unsafe fn Scale_Rotate(
        this: *mut Self,
        bm: *mut BitmapClass,
        mut pt: TPoint2D,
        mut scale: i32,
        mut rot: i32,
    ) {
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BitmapClass {
    pub W: i32,
    pub H: i32,
    pub Bits: *mut u8,
}
impl BitmapClass {
    pub unsafe fn construct(this: *mut Self, mut w: i32, mut h: i32, mut b: *mut u8) {
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (&raw mut (*this).Bits).write(b);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Page: *mut GraphicBufferClass,
}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut p: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Page).write(p);
    }
    pub unsafe fn Lock(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Unlock(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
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
pub struct UnitTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,

    pub Type: UnitType,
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
pub struct VesselTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,

    pub Type: VesselType,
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
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,

    pub Type: StructType,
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
pub struct InfantryTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,

    pub Type: InfantryType,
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
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,

    pub Type: AircraftType,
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
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut t: UnitType) -> *const UnitTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (UnitType_UNIT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_61))
            [(i) as usize];
    }
}
impl VesselTypeClass {
    pub unsafe fn As_Reference(mut t: VesselType) -> *const VesselTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (VesselType_VESSEL_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VesselTypeTable_62))
            [(i) as usize];
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut t: StructType) -> *const BuildingTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (StructType_STRUCT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_63))
            [(i) as usize];
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut t: InfantryType) -> *const InfantryTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (InfantryType_INFANTRY_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_64))
            [(i) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut t: AircraftType) -> *const AircraftTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (AircraftType_AIRCRAFT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_65))
            [(i) as usize];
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsPlayerControl: bool,
    pub IsDefeated: bool,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub CurBuildings: bool,
    pub CurUnits: bool,
    pub Center: u64,
    pub Class: *mut HouseTypeClass,
    pub Difficulty: DiffType,
    pub ScreenShakeTime: CDTimerClass_FrameTimerClass_,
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
pub struct ObjectClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
impl ObjectClass {
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return (*this).IsSelected;
    }
pub unsafe fn Center_Coord(this: *const Self) -> u64 {
        return (*this).Coord;
    }
pub unsafe fn Mark(this: *mut Self, mut _a0: MarkType) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Mark_52)).postfix_inc();
        return true;
    }
pub unsafe fn As_Target(this: *const Self) -> i64 {
        return (*this).TargetValue;
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return if !((*this).House).is_null() {
            (*(*(*this).House).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
    }
pub unsafe fn Select(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Select_29)).postfix_inc();
        if !((*this).IsSelected) {
            (*this).IsSelected = true;
            (unsafe {
                ObjectVector::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                    this,
                )
            });
        }
        return true;
    }
pub unsafe fn Unselect(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Unselect_30)).postfix_inc();
        (*this).IsSelected = false;
        (unsafe {
            ObjectVector::Delete(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                this,
            )
        });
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
#[derive(Copy, Clone)]
pub struct ObjectVector {
    pub P: [*mut ObjectClass; 128],
    pub N: i32,
}
impl ObjectVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *const Self, mut i: i32) -> *mut ObjectClass {
        return (*this).P[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut o: *mut ObjectClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = o;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut o: *mut ObjectClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).N)) {
                'for_body: {
                    if (((*this).P[(i) as usize]) == (o)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while ((j) < (((*this).N) - (1))) {
                                'for_body_2: {
                                    (*this).P[(j) as usize] = (*this).P[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).N.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for ObjectVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectVector = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,

    pub IsLeader: bool,
}
impl BuildingClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingHeap {
    pub P: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl BuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for BuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitHeap {
    pub P: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl UnitHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for UnitHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VesselHeap {
    pub P: [*mut VesselClass; 64],
    pub ActiveCount: i32,
}
impl VesselHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut VesselClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for VesselHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryHeap {
    pub P: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl InfantryHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for InfantryHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftHeap {
    pub P: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for AircraftHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TargetClass {
    pub Value: i64,
}
impl TargetClass {
    pub unsafe fn construct_1(this: *mut Self, mut v: i64) {
        (&raw mut (*this).Value).write(v);
    }
    pub unsafe fn construct_2(this: *mut Self, mut o: *const ObjectClass) {
        (&raw mut (*this).Value).write(if !(o).is_null() {
            (*o).TargetValue
        } else {
            0_i64
        });
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (*this).Value;
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_MEGAMISSION_F: EventClass_EventType = 3;
pub const EventClass_EventType_IDLE: EventClass_EventType = 4;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 5;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 6;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 7;
pub const EventClass_EventType_PLACE: EventClass_EventType = 8;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 9;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 10;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 11;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 12;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 13;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 14;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 15;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Target: i64,
    pub Mission: i32,
    pub House: HousesType,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut t: EventClass_EventType) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0_i64);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_2(this: *mut Self, mut t: EventClass_EventType, mut tg: i64) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_3(this: *mut Self, mut tg: i64, mut m: MissionType) {
        (&raw mut (*this).Type).write(EventClass_EventType_EMPTY);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write((m as i32));
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_4(this: *mut Self, mut t: EventClass_EventType, mut h: HousesType) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0_i64);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(h);
    }
    pub unsafe fn construct_5(this: *mut Self, mut t: EventClass_EventType, mut tg: TargetClass) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write((unsafe { TargetClass::to_i64(&raw const tg) }));
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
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
#[derive(Copy, Clone)]
pub struct EventVector {
    pub P: [EventClass; 128],
    pub N: i32,
}
impl EventVector {
    pub unsafe fn Add(this: *mut Self, e: *const EventClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = (*e);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_OutListAdd_33)).postfix_inc();
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut EventClass {
        return &mut (*this).P[(i) as usize];
    }
}
impl Default for EventVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventVector = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub NameBuf: [c_char; 256],
    pub Available: bool,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (&raw mut (*this).NameBuf).write([(0 as c_char); 256]);
        (&raw mut (*this).Available).write(false);
        (*this).NameBuf[(0) as usize] = ('\0' as c_char);
        if !(n).is_null() {
            (unsafe { cnc_strncpy((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (*this).Available;
    }
    pub unsafe fn Set_Name(this: *mut Self, mut n: *const c_char) {
        if !(n).is_null() {
            (unsafe { cnc_strncpy((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Open(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Read(this: *mut Self, mut _a0: *mut c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordRead_43)).postfix_inc();
        return 0;
    }
    pub unsafe fn Write(this: *mut Self, mut _a0: *const c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordWrite_42)).postfix_inc();
        return 0;
    }
    pub unsafe fn Close(this: *mut Self) {}
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return 0;
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessageClass {
    pub EditFlag: bool,
    pub InputResult: i32,
}
impl MessageClass {
    pub unsafe fn Is_Edit(this: *const Self) -> bool {
        return (*this).EditFlag;
    }
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: *const c_char,
        mut _a3: i32,
        mut _a4: i32,
    ) {
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut KeyNumType) -> i32 {
        return (*this).InputResult;
    }
    pub unsafe fn Manage(this: *mut Self) -> bool {
        return false;
    }
}
impl Default for MessageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Play: bool,
    pub Record: bool,
    pub Type: GameType,
    pub RecordFile: CCFileClass,
    pub Messages: MessageClass,
    pub MessageAddress: IPXAddressClass,
    pub ColorIdx: i32,
    pub MaxPlayers: i32,
    pub ObiWan: bool,
    pub TrapFrame: u64,
    pub TrapCheckHeap: bool,
    pub ProcessTimer: u64,
    pub ProcessTicks: u64,
    pub ProcessFrames: u64,
    pub CommProtocol: i32,
    pub DesiredFrameRate: i32,
    pub ModemService: bool,
}
impl SessionClass {
    pub unsafe fn Trap_Object(this: *mut Self) {}
    pub unsafe fn Free_Scenario_Descriptions(this: *mut Self) {}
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
#[derive(Copy, Clone, Default)]
pub struct LayerClass {}
impl LayerClass {
    pub unsafe fn Sort(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {}
impl SidebarClass {
    pub unsafe fn Scroll(this: *mut Self, mut _a0: bool, mut _a1: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_SidebarScroll_50)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub IsToRedraw: bool,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub TacticalCoord: u64,
    pub DesiredTacticalCoord: u64,
}
impl DisplayClass {
    pub unsafe fn Help_Text(this: *mut Self, mut _a0: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_HelpText_34)).postfix_inc();
    }
    pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut _a0: i32, mut _a1: bool) {}
    pub unsafe fn Revert_Mouse_Shape(this: *mut Self) {}
    pub unsafe fn Prev_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_51)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Next_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_51)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Center_Map_7(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_CenterMap_31)).postfix_inc();
    }
    pub unsafe fn Center_Map_8(this: *mut Self, mut c: u64) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_CenterMap_31)).postfix_inc();
        (*this).TacticalCoord = c;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_FlagRedraw_32)).postfix_inc();
    }
    pub unsafe fn Select_These(this: *mut Self, mut _a0: i32, mut _a1: u64) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_SelectThese_49)).postfix_inc();
    }
    pub unsafe fn Repair_Mode_Control(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Sell_Mode_Control(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Zoom_Mode_Control(this: *mut Self) {}
    pub unsafe fn Scroll_Map(this: *mut Self, mut _a0: DirType, mut _a1: i32, mut _a2: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ScrollMap_35)).postfix_inc();
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut KeyNumType, _a1: *mut i32, _a2: *mut i32) {}
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Validate(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut c: u64) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_SetTactical_48)).postfix_inc();
        (*this).TacticalCoord = c;
        (*this).DesiredTacticalCoord = c;
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn AI(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeAI_38)).postfix_inc();
    }
    pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        return ThemeType_THEME_NONE;
    }
    pub unsafe fn Queue_Song(this: *mut Self, mut _a0: ThemeType) {}
    pub unsafe fn Stop(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeStop_37)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub IsPaletteScroll: bool,
    pub GameSpeed: i32,
    pub KeyNext: KeyNumType,
    pub KeyPrevious: KeyNumType,
    pub KeyStop: KeyNumType,
    pub KeyGuard: KeyNumType,
    pub KeyScatter: KeyNumType,
    pub KeyHome1: KeyNumType,
    pub KeyHome2: KeyNumType,
    pub KeyBase: KeyNumType,
    pub KeyFormation: KeyNumType,
    pub KeyAlliance: KeyNumType,
    pub KeySelectView: KeyNumType,
    pub KeyRepair: KeyNumType,
    pub KeySell: KeyNumType,
    pub KeyMap: KeyNumType,
    pub KeySidebarUp: KeyNumType,
    pub KeySidebarDown: KeyNumType,
    pub KeyOption1: KeyNumType,
    pub KeyOption2: KeyNumType,
    pub KeyScrollLeft: KeyNumType,
    pub KeyScrollRight: KeyNumType,
    pub KeyScrollUp: KeyNumType,
    pub KeyScrollDown: KeyNumType,
    pub KeyTeam1: KeyNumType,
    pub KeyTeam2: KeyNumType,
    pub KeyTeam3: KeyNumType,
    pub KeyTeam4: KeyNumType,
    pub KeyTeam5: KeyNumType,
    pub KeyTeam6: KeyNumType,
    pub KeyTeam7: KeyNumType,
    pub KeyTeam8: KeyNumType,
    pub KeyTeam9: KeyNumType,
    pub KeyTeam10: KeyNumType,
    pub KeyBookmark1: KeyNumType,
    pub KeyBookmark2: KeyNumType,
    pub KeyBookmark3: KeyNumType,
    pub KeyBookmark4: KeyNumType,
}
impl OptionsClass {
    pub unsafe fn Process(this: *mut Self) {}
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsFromWChat: bool,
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
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub Views: [u64; 4],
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
pub struct VortexClass {}
impl VortexClass {
    pub unsafe fn Stop(this: *mut Self) {}
    pub unsafe fn Setup_Remap_Tables(this: *mut Self, mut _a0: TheaterType) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDEClass {}
impl DDEClass {
    pub unsafe fn Disable(this: *mut Self) {}
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Close(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXManagerClass {}
impl IPXManagerClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_ID(this: *mut Self, mut _a0: i32) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_Address(this: *mut Self, mut _a0: i32) -> *mut IPXAddressClass {
        return (&raw mut (*a_87_get_mut())
            as *mut IPXAddressClass);
    }
    pub unsafe fn Connection_Name(this: *mut Self, mut _a0: i32) -> *const c_char {
        return c"".as_ptr();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct a_87_SyncCell<T>(T);
impl<T> std::ops::Deref for a_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for a_87_SyncCell<T> {}
unsafe impl<T> Send for a_87_SyncCell<T> {}

unsafe fn __static_init_a_87() -> a_87_SyncCell<IPXAddressClass> {
    a_87_SyncCell(unsafe { 
    {
        let mut __v: IPXAddressClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static a_87: std::sync::OnceLock<a_87_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn a_87_get() -> &'static IPXAddressClass {
    &a_87.get_or_init(|| unsafe { __static_init_a_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn a_87_get_mut() -> &'static mut IPXAddressClass {
    let cell = a_87.get_or_init(|| unsafe { __static_init_a_87() });
    &mut (*(cell as *const a_87_SyncCell<IPXAddressClass> as *mut a_87_SyncCell<IPXAddressClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWKeyboardClass {}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMouseClass {}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, mut _a0: *mut GraphicBufferClass, mut _a1: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_MouseErase_47)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn AI(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub ElapsedTime: u64,
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MixFileClass {}
impl Default for MixFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MixFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn construct(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *mut c_void,
    ) {
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamFormDataStruct {
    pub TeamMaxSpeed: [MPHType; 10],
    pub TeamSpeed: [SpeedType; 10],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: *const c_char,
    pub Root: *const c_char,
    pub Suffix: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBox {}
impl WWMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: *const c_char,
    ) -> i32 {
        return 0;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseOldShapeDraw_140_SyncCell<T>(T);
impl<T> std::ops::Deref for UseOldShapeDraw_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseOldShapeDraw_140_SyncCell<T> {}
unsafe impl<T> Send for UseOldShapeDraw_140_SyncCell<T> {}

unsafe fn __static_init_UseOldShapeDraw_140() -> UseOldShapeDraw_140_SyncCell<bool> {
    UseOldShapeDraw_140_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static UseOldShapeDraw_140: std::sync::OnceLock<UseOldShapeDraw_140_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseOldShapeDraw_140_get() -> &'static bool {
    &UseOldShapeDraw_140.get_or_init(|| unsafe { __static_init_UseOldShapeDraw_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseOldShapeDraw_140_get_mut() -> &'static mut bool {
    let cell = UseOldShapeDraw_140.get_or_init(|| unsafe { __static_init_UseOldShapeDraw_140() });
    &mut (*(cell as *const UseOldShapeDraw_140_SyncCell<bool> as *mut UseOldShapeDraw_140_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamEvent_142_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamEvent_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamEvent_142_SyncCell<T> {}
unsafe impl<T> Send for TeamEvent_142_SyncCell<T> {}

unsafe fn __static_init_TeamEvent_142() -> TeamEvent_142_SyncCell<c_char> {
    TeamEvent_142_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static TeamEvent_142: std::sync::OnceLock<TeamEvent_142_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamEvent_142_get() -> &'static c_char {
    &TeamEvent_142.get_or_init(|| unsafe { __static_init_TeamEvent_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamEvent_142_get_mut() -> &'static mut c_char {
    let cell = TeamEvent_142.get_or_init(|| unsafe { __static_init_TeamEvent_142() });
    &mut (*(cell as *const TeamEvent_142_SyncCell<c_char> as *mut TeamEvent_142_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamNumber_143_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamNumber_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamNumber_143_SyncCell<T> {}
unsafe impl<T> Send for TeamNumber_143_SyncCell<T> {}

unsafe fn __static_init_TeamNumber_143() -> TeamNumber_143_SyncCell<c_char> {
    TeamNumber_143_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static TeamNumber_143: std::sync::OnceLock<TeamNumber_143_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamNumber_143_get() -> &'static c_char {
    &TeamNumber_143.get_or_init(|| unsafe { __static_init_TeamNumber_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamNumber_143_get_mut() -> &'static mut c_char {
    let cell = TeamNumber_143.get_or_init(|| unsafe { __static_init_TeamNumber_143() });
    &mut (*(cell as *const TeamNumber_143_SyncCell<c_char> as *mut TeamNumber_143_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormationEvent_144_SyncCell<T>(T);
impl<T> std::ops::Deref for FormationEvent_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormationEvent_144_SyncCell<T> {}
unsafe impl<T> Send for FormationEvent_144_SyncCell<T> {}

unsafe fn __static_init_FormationEvent_144() -> FormationEvent_144_SyncCell<c_char> {
    FormationEvent_144_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FormationEvent_144: std::sync::OnceLock<FormationEvent_144_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormationEvent_144_get() -> &'static c_char {
    &FormationEvent_144.get_or_init(|| unsafe { __static_init_FormationEvent_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormationEvent_144_get_mut() -> &'static mut c_char {
    let cell = FormationEvent_144.get_or_init(|| unsafe { __static_init_FormationEvent_144() });
    &mut (*(cell as *const FormationEvent_144_SyncCell<c_char> as *mut FormationEvent_144_SyncCell<c_char>)).0
}
pub unsafe fn Main_Game_145(mut argc: i32, mut argv: *mut *mut c_char) {
    if !(unsafe { Init_Game_147(argc, argv) }) {
        return;
    }
    'loop_: while (unsafe {
        Select_Game_148((*fade_146_get_mut()))
    }) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_103)) {
            return;
        }
        (*fade_146_get_mut()) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_104)) = 0;
        (*fade_146_get_mut()) = true;
        (unsafe {
            VortexClass::Stop(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_84)),
            )
        });
        (unsafe {
            VortexClass::Setup_Remap_Tables(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_84)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_83)).Theater,
            )
        });
        (unsafe {
            PaletteClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_55)),
                ((60) / (4)),
            )
        });
        (unsafe {
            WWKeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_89))),
            )
        });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play {
            (unsafe { Hide_Mouse_149() });
            (*TeamEvent_142_get_mut()) = (0 as c_char);
            (*TeamNumber_143_get_mut()) = (0 as c_char);
            (*FormationEvent_144_get_mut()) =
                (0 as c_char);
        } else {
            (unsafe { Show_Mouse_150() });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_INTERNET as i32))
        {
            (unsafe { Register_Game_Start_Time_151() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_117)) = false;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_118)) =
                std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_119)) = false;
        } else {
            (unsafe {
                DDEClass::Disable(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_85)),
                )
            });
        }
        'loop__3: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_110)) = false;
            if (unsafe { Main_Loop_152() }) {
                break;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) as i32)
                != (SpecialDialogType_SDLG_NONE as i32))
            {
                'switch: {
                    match {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) as i32)
                    } {
                        __v if __v == (SpecialDialogType_SDLG_SPECIAL as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    (*MOUSE_NORMAL_19_get_mut()),
                                    false,
                                )
                            });
                            (unsafe { Special_Dialog_153() });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_OPTIONS as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    (*MOUSE_NORMAL_19_get_mut()),
                                    false,
                                )
                            });
                            (unsafe {
                                OptionsClass::Process(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_81,
                                    )),
                                )
                            });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_SURRENDER as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                    (*MOUSE_NORMAL_19_get_mut()),
                                    false,
                                )
                            });
                            if (unsafe { Surrender_Dialog_154(312) }) {
                                (unsafe {
                                    let mut _e: EventClass = std::mem::zeroed();
                                    EventClass::construct_1(
                                        &raw mut _e,
                                        EventClass_EventType_DESTRUCT,
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_73,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) =
                                SpecialDialogType_SDLG_NONE;
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_79,
                                    )),
                                )
                            });
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            };
        }
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_117)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_118)).is_null())
        {
            (unsafe { Send_Statistics_Packet_155() });
        }
        (unsafe {
            PaletteClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_57)),
                ((60) / (2)),
            )
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_98)),
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Record)
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play)
        {
            (unsafe {
                CCFileClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                        .RecordFile,
                )
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_NULL_MODEM as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                == (GameType_GAME_MODEM as i32))
        {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play) {}
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                == (GameType_GAME_IPX as i32))
            {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play) {}
            }
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play {
            (unsafe { Show_Mouse_150() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type =
                GameType_GAME_NORMAL;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play = false;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_82)).IsFromWChat {
            (unsafe {
                TcpipManagerClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_86)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_82)).IsFromWChat = false;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_120)) = false;
            (unsafe {
                DDEClass::Delete_MPlayer_Game_Info(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_85)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type =
                GameType_GAME_NORMAL;
            (unsafe { Spawn_WChat_156(false) });
        }
    }
    (unsafe {
        SessionClass::Free_Scenario_Descriptions(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)),
        )
    });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct fade_146_SyncCell<T>(T);
impl<T> std::ops::Deref for fade_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for fade_146_SyncCell<T> {}
unsafe impl<T> Send for fade_146_SyncCell<T> {}

unsafe fn __static_init_fade_146() -> fade_146_SyncCell<bool> {
    fade_146_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static fade_146: std::sync::OnceLock<fade_146_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn fade_146_get() -> &'static bool {
    &fade_146.get_or_init(|| unsafe { __static_init_fade_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn fade_146_get_mut() -> &'static mut bool {
    let cell = fade_146.get_or_init(|| unsafe { __static_init_fade_146() });
    &mut (*(cell as *const fade_146_SyncCell<bool> as *mut fade_146_SyncCell<bool>)).0
}
pub unsafe fn Keyboard_Process_157(mut input: *mut KeyNumType) {
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut index: i32 = 0_i32;
    if (((*input) as i32) == (KeyNumType_KN_NONE as i32)) {
        return;
    }
    (unsafe { Message_Input_158(input) });
    let mut plain: KeyNumType = ((((*input) as i32)
        & (!((((anon_4_WWKEY_SHIFT_BIT as i32) | (anon_4_WWKEY_ALT_BIT as i32))
            | (anon_4_WWKEY_CTRL_BIT as i32))
            | (anon_4_WWKEY_VK_BIT as i32)))) as KeyNumType);
    let mut key: KeyNumType = ((((*input) as i32) & (!(anon_4_WWKEY_VK_BIT as i32))) as KeyNumType);
    let mut action: i32 = 0;
    if ((((*input) as i32) & (anon_4_WWKEY_SHIFT_BIT as i32)) != 0) {
        action = 1;
    }
    if ((((*input) as i32) & (anon_4_WWKEY_ALT_BIT as i32)) != 0) {
        action = 3;
    }
    if ((((*input) as i32) & (anon_4_WWKEY_CTRL_BIT as i32)) != 0) {
        action = 2;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyNext as i32))
    {
        if (action != 0) {
            obj = (unsafe {
                DisplayClass::Prev_Object(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    if ((unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                0,
                            )
                        })
                    } else {
                        std::ptr::null_mut()
                    },
                )
            });
        } else {
            obj = (unsafe {
                DisplayClass::Next_Object(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    if ((unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                0,
                            )
                        })
                    } else {
                        std::ptr::null_mut()
                    },
                )
            });
        }
        if !((obj).is_null()) {
            (unsafe { Unselect_All_159() });
            (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
            (unsafe {
                DisplayClass::Center_Map_7(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    true,
                )
            });
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyPrevious as i32))
    {
        if (action != 0) {
            obj = (unsafe {
                DisplayClass::Next_Object(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    if ((unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                0,
                            )
                        })
                    } else {
                        std::ptr::null_mut()
                    },
                )
            });
        } else {
            obj = (unsafe {
                DisplayClass::Prev_Object(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    if ((unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                0,
                            )
                        })
                    } else {
                        std::ptr::null_mut()
                    },
                )
            });
        }
        if !((obj).is_null()) {
            (unsafe { Unselect_All_159() });
            (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
            (unsafe {
                DisplayClass::Center_Map_7(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    true,
                )
            });
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyStop as i32))
    {
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) != 0)
        {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                    )
                }))
            {
                'for_body: {
                    let mut tech: *const ObjectClass = (unsafe {
                        ObjectVector::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    if (!((tech).is_null()))
                        && ((unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) })
                            || ((unsafe { ObjectClass::Can_Player_Fire(&raw const (*tech) as *const ObjectClass) })
                                && (((unsafe { ObjectClass::What_Am_I(&raw const (*tech) as *const ObjectClass) })
                                    as i32)
                                    != (RTTIType_RTTI_BUILDING as i32))))
                    {
                        (unsafe {
                            let mut _e: EventClass = std::mem::zeroed();
                            EventClass::construct_5(&raw mut _e, EventClass_EventType_IDLE, {
                                let mut __v: TargetClass = std::mem::zeroed();
                                TargetClass::construct_2(&raw mut __v, tech as *const ObjectClass);
                                __v
                            });
                            EventVector::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_73,
                                )),
                                &mut _e,
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyGuard as i32))
    {
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) != 0)
        {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                    )
                }))
            {
                'for_body: {
                    let mut tech: *const ObjectClass = (unsafe {
                        ObjectVector::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    if ((!((tech).is_null()))
                        && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) }))
                        && (unsafe { ObjectClass::Can_Player_Fire(&raw const (*tech) as *const ObjectClass) })
                    {
                        {
                            let mut __tmp_0: TargetClass = std::mem::zeroed();
                            (unsafe {
                                let mut _e: EventClass = std::mem::zeroed();
                                EventClass::construct_3(
                                    &raw mut _e,
                                    (unsafe {
                                        TargetClass::to_i64(
                                            &(*{
                                                TargetClass::construct_2(&raw mut __tmp_0, tech as *const ObjectClass);
                                                &mut __tmp_0
                                            }),
                                        )
                                    }),
                                    MissionType_MISSION_GUARD_AREA,
                                );
                                EventVector::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_73,
                                    )),
                                    &mut _e,
                                )
                            })
                        };
                    }
                }
                index.postfix_inc();
            }
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyScatter as i32))
    {
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) != 0)
        {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                    )
                }))
            {
                'for_body: {
                    let mut tech: *const ObjectClass = (unsafe {
                        ObjectVector::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    if (!((tech).is_null()))
                        && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) })
                    {
                        (unsafe {
                            let mut _e: EventClass = std::mem::zeroed();
                            EventClass::construct_5(&raw mut _e, EventClass_EventType_SCATTER, {
                                let mut __v: TargetClass = std::mem::zeroed();
                                TargetClass::construct_2(&raw mut __v, tech as *const ObjectClass);
                                __v
                            });
                            EventVector::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_73,
                                )),
                                &mut _e,
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && (((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyHome1 as i32))
            || ((key as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyHome2 as i32)))
    {
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) != 0)
        {
            (unsafe {
                DisplayClass::Center_Map_7(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    true,
                )
            });
            (*input) = KeyNumType_KN_NONE;
        } else {
            (*input) = (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBase;
        }
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBase as i32))
    {
        (unsafe { Unselect_All_159() });
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).CurBuildings {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_68)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_68,
                            )),
                            index,
                        )
                    });
                    if (((!((building).is_null())) && (!((*building).IsInLimbo)))
                        && (((*building).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_CONST,
                            )
                        })
                    {
                        (unsafe { Unselect_All_159() });
                        (unsafe { ObjectClass::Select(&raw mut (*building) as *mut ObjectClass) });
                        if (*building).IsLeader {
                            break 'loop_;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) == (0))
            && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).CurUnits)
        {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        UnitHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                            index,
                        )
                    });
                    if (((!((unit).is_null())) && (!((*unit).IsInLimbo)))
                        && (((*unit).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))))
                        && (unsafe {
                            UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_MCV)
                        })
                    {
                        (unsafe { Unselect_All_159() });
                        (unsafe { ObjectClass::Select(&raw mut (*unit) as *mut ObjectClass) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }) != 0)
        {
            (unsafe {
                DisplayClass::Center_Map_7(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
        } else {
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).Center)
                != (0_u64))
            {
                (unsafe {
                    DisplayClass::Center_Map_8(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).Center,
                    )
                });
            }
        }
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                true,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyFormation as i32))
    {
        (unsafe { Toggle_Formation_160() });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyAlliance as i32))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_NORMAL as i32))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_112))
        {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                )
            }) != 0)
                && (!((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).IsDefeated))
            {
                if (((unsafe {
                    ObjectClass::Owner(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                0,
                            )
                        })
                        .cast_const()),
                    )
                }) as i32)
                    != ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).Class)
                        .House as i32))
                {
                    (unsafe {
                        let mut _e: EventClass = std::mem::zeroed();
                        EventClass::construct_4(
                            &raw mut _e,
                            EventClass_EventType_ALLY,
                            (unsafe {
                                ObjectClass::Owner(
                                    &raw const (*(unsafe {
                                        ObjectVector::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_67,
                                            )),
                                            0,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }),
                        );
                        EventVector::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_73)),
                            &mut _e,
                        )
                    });
                }
            }
        }
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeySelectView as i32))
    {
        (unsafe {
            let _arg1: u64 = (unsafe {
                let _x: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)).TacLeptonWidth;
                let _y: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)).TacLeptonHeight;
                XY_Coord_25(_x, _y)
            });
            DisplayClass::Select_These(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                0,
                _arg1,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyRepair as i32))
    {
        (unsafe {
            DisplayClass::Repair_Mode_Control(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                -1_i32,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeySell as i32))
    {
        (unsafe {
            DisplayClass::Sell_Mode_Control(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                -1_i32,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyMap as i32))
    {
        (unsafe {
            DisplayClass::Zoom_Mode_Control(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeySidebarUp as i32))
    {
        (unsafe {
            SidebarClass::Scroll(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)) as *mut SidebarClass,
                true,
                -1_i32,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeySidebarDown as i32))
    {
        (unsafe {
            SidebarClass::Scroll(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)) as *mut SidebarClass,
                false,
                -1_i32,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && (((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyOption1 as i32))
            || ((key as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyOption2
                    as i32)))
    {
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                0,
            )
        });
        (unsafe { Queue_Options_161() });
        (*input) = KeyNumType_KN_NONE;
    }
    let mut distance: i32 = 256;
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyScrollLeft as i32))
    {
        (unsafe {
            DisplayClass::Scroll_Map(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                DirType_DIR_W,
                distance,
                true,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyScrollRight as i32))
    {
        (unsafe {
            DisplayClass::Scroll_Map(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                DirType_DIR_E,
                distance,
                true,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyScrollUp as i32))
    {
        (unsafe {
            DisplayClass::Scroll_Map(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                DirType_DIR_N,
                distance,
                true,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((key as i32) != (0))
        && ((key as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyScrollDown as i32))
    {
        (unsafe {
            DisplayClass::Scroll_Map(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                DirType_DIR_S,
                distance,
                true,
            )
        });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam1 as i32))
            || ((plain as i32) == (KeyNumType_KN_1 as i32)))
    {
        (unsafe { Handle_Team_162(0, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam2 as i32))
            || ((plain as i32) == (KeyNumType_KN_2 as i32)))
    {
        (unsafe { Handle_Team_162(1, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam3 as i32))
            || ((plain as i32) == (KeyNumType_KN_3 as i32)))
    {
        (unsafe { Handle_Team_162(2, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam4 as i32))
            || ((plain as i32) == (KeyNumType_KN_4 as i32)))
    {
        (unsafe { Handle_Team_162(3, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam5 as i32))
            || ((plain as i32) == (KeyNumType_KN_5 as i32)))
    {
        (unsafe { Handle_Team_162(4, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam6 as i32))
            || ((plain as i32) == (KeyNumType_KN_6 as i32)))
    {
        (unsafe { Handle_Team_162(5, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam7 as i32))
            || ((plain as i32) == (KeyNumType_KN_7 as i32)))
    {
        (unsafe { Handle_Team_162(6, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam8 as i32))
            || ((plain as i32) == (KeyNumType_KN_8 as i32)))
    {
        (unsafe { Handle_Team_162(7, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam9 as i32))
            || ((plain as i32) == (KeyNumType_KN_9 as i32)))
    {
        (unsafe { Handle_Team_162(8, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if (((*input) as i32) != (0))
        && (((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyTeam10 as i32))
            || ((plain as i32) == (KeyNumType_KN_0 as i32)))
    {
        (unsafe { Handle_Team_162(9, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((((*input) as i32) != (0))
        && ((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBookmark1 as i32)))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_113)))
    {
        (unsafe { Handle_View_163(0, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((((*input) as i32) != (0))
        && ((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBookmark2 as i32)))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_113)))
    {
        (unsafe { Handle_View_163(1, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((((*input) as i32) != (0))
        && ((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBookmark3 as i32)))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_113)))
    {
        (unsafe { Handle_View_163(2, action) });
        (*input) = KeyNumType_KN_NONE;
    }
    if ((((*input) as i32) != (0))
        && ((plain as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).KeyBookmark4 as i32)))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_113)))
    {
        (unsafe { Handle_View_163(3, action) });
        (*input) = KeyNumType_KN_NONE;
    }
}
pub unsafe fn Toggle_Formation_160() {}
pub unsafe fn Message_Input_158(mut input: *mut KeyNumType) {
    let mut rc: i32 = 0_i32;
    let mut txt: [c_char; 152] = [(0 as c_char); 152];
    let mut id: i32 = 0_i32;
    let mut copy_input: KeyNumType = 0_u32;
    if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_SKIRMISH as i32)))
        && (((*input) as i32) >= (KeyNumType_KN_F1 as i32)))
        && (((*input) as i32)
            < ((KeyNumType_KN_F1 as i32)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).MaxPlayers))))
        && (!(unsafe {
            MessageClass::Is_Edit(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Messages,
            )
        }))
    {
        {
            let mut __tmp_1 = { (txt.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..40_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_NULL_MODEM as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                == (GameType_GAME_MODEM as i32))
        {
            if (((*input) as i32) == (KeyNumType_KN_F1 as i32))
                || (((*input) as i32)
                    == (((KeyNumType_KN_F1 as i32)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                            .MaxPlayers))
                        - (1)))
            {
                (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_165(228) })) });
                (unsafe {
                    let _arg0: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ColorIdx;
                    MessageClass::Add_Edit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                            .Messages,
                        _arg0,
                        (((anon_20_TPF_6PT_GRAD as i32) | (anon_20_TPF_USE_GRAD_PAL as i32))
                            | (anon_20_TPF_FULLSHADOW as i32)),
                        (txt.as_mut_ptr()).cast_const(),
                        0,
                        ((232) * (2)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        false,
                    )
                });
            }
        } else if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_IPX as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                == (GameType_GAME_INTERNET as i32)))
            && (!(unsafe {
                MessageClass::Is_Edit(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                        .Messages,
                )
            }))
        {
            if (((*input) as i32)
                == (((KeyNumType_KN_F1 as i32)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).MaxPlayers))
                    - (1)))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).MessageAddress = {
                    let mut __v: IPXAddressClass = std::mem::zeroed();
                    
                    __v
                };
                (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_165(227) })) });
                (unsafe {
                    let _arg0: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ColorIdx;
                    MessageClass::Add_Edit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                            .Messages,
                        _arg0,
                        (((anon_20_TPF_6PT_GRAD as i32) | (anon_20_TPF_USE_GRAD_PAL as i32))
                            | (anon_20_TPF_FULLSHADOW as i32)),
                        (txt.as_mut_ptr()).cast_const(),
                        0,
                        ((232) * (2)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        false,
                    )
                });
            } else if ((((*input) as i32) - (KeyNumType_KN_F1 as i32))
                < (unsafe {
                    IPXManagerClass::Num_Connections(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_88)),
                    )
                }))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ObiWan))
            {
                id = (unsafe {
                    IPXManagerClass::Connection_ID(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_88)),
                        (((*input) as i32) - (KeyNumType_KN_F1 as i32)),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).MessageAddress = (*(unsafe {
                    IPXManagerClass::Connection_Address(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_88)),
                        id,
                    )
                }));
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        (unsafe { Text_String_165(226) }),
                        Box::new([cnc_conquer_crt_str(unsafe {
                            IPXManagerClass::Connection_Name(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_88)),
                                id,
                            )
                        })]),
                    )
                });
                (unsafe {
                    let _arg0: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ColorIdx;
                    MessageClass::Add_Edit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                            .Messages,
                        _arg0,
                        (((anon_20_TPF_6PT_GRAD as i32) | (anon_20_TPF_USE_GRAD_PAL as i32))
                            | (anon_20_TPF_FULLSHADOW as i32)),
                        (txt.as_mut_ptr()).cast_const(),
                        0,
                        ((232) * (2)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        false,
                    )
                });
            }
        }
    }
    copy_input = (*input);
    rc = (unsafe {
        MessageClass::Input(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Messages,
            input,
        )
    });
    if ((rc) == (1))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                false,
            )
        });
    }
    if ((rc) == (2))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_NORMAL as i32))
    {
        if ((copy_input as i32) == (KeyNumType_KN_ESC as i32)) {
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    true,
                )
            });
        } else {
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    false,
                )
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)).IsToRedraw = true;
    }
    if ((((rc) == (3)) || ((rc) == (4)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_NORMAL as i32)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_SKIRMISH as i32))
    {}
}
pub unsafe fn Color_Cycle_167() {
    let mut changed: bool = false;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).IsPaletteScroll {
        if !(unsafe {
            CDTimerClass_SystemTimerClass_::to_bool(
                &raw const (*_ftimer_169_get_mut()),
            )
        }) {
            (unsafe {
                CDTimerClass_SystemTimerClass_::operator_assign_4(
                    &raw mut (*_ftimer_169_get_mut()),
                    ((60) / (6)),
                )
            });
            if (*_up_170_get_mut()) {
                (*val_171_get_mut()) += 20;
                if ((*val_171_get_mut()) > (150)) {
                    (*val_171_get_mut()) = 150;
                    (*_up_170_get_mut()) = false;
                }
            } else {
                (*val_171_get_mut()) -= 20;
                if ((*val_171_get_mut()) < (32)) {
                    (*val_171_get_mut()) = 32;
                    (*_up_170_get_mut()) = true;
                }
            }
            (*(unsafe {
                PaletteClass::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56)),
                    255,
                )
            })) = (*(unsafe {
                PaletteClass::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_55)),
                    (anon_60_WHITE as i32),
                )
            }));
            (unsafe {
                RGBClass::Adjust(
                    &raw mut (*(unsafe {
                        PaletteClass::operator_index_1(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut InGamePalette_56,
                            )),
                            255,
                        )
                    })),
                    (*val_171_get_mut()),
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_58)),
                )
            });
            (*(unsafe {
                PaletteClass::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56)),
                    (((6) * (16)) + (7)),
                )
            })) = {
                let mut __v: RGBClass = std::mem::zeroed();
                RGBClass::construct_1(&raw mut __v, 255, 80, 80);
                __v
            };
            (unsafe {
                RGBClass::Adjust(
                    &raw mut (*(unsafe {
                        PaletteClass::operator_index_1(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut InGamePalette_56,
                            )),
                            (((6) * (16)) + (7)),
                        )
                    })),
                    (*val_171_get_mut()),
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_58)),
                )
            });
            changed = true;
        }
        if !(unsafe {
            CDTimerClass_SystemTimerClass_::to_bool(
                &raw const (*_timer_168_get_mut()),
            )
        }) {
            (unsafe {
                CDTimerClass_SystemTimerClass_::operator_assign_4(
                    &raw mut (*_timer_168_get_mut()),
                    ((60) / (4)),
                )
            });
            let mut first: RGBClass = (*(unsafe {
                PaletteClass::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56)),
                    ((((6) * (16)) + (7)) - (1)),
                )
            }));
            {
                let mut index: i32 = ((((6) * (16)) + (7)) - (1));
                'loop_: while ((index) >= ((6) * (16))) {
                    'for_body: {
                        (*(unsafe {
                            PaletteClass::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut InGamePalette_56,
                                )),
                                index,
                            )
                        })) = (*(unsafe {
                            PaletteClass::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut InGamePalette_56,
                                )),
                                ((index) - (1)),
                            )
                        }));
                    }
                    index.postfix_dec();
                }
            }
            (*(unsafe {
                PaletteClass::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56)),
                    ((6) * (16)),
                )
            })) = first;
            changed = true;
        }
        if changed {
            (unsafe { BStart_172((anon_21_BENCH_PALETTE as i32)) });
            (unsafe {
                PaletteClass::Set_4(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_56)),
                )
            });
            (unsafe { BEnd_173((anon_21_BENCH_PALETTE as i32)) });
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _timer_168_SyncCell<T>(T);
impl<T> std::ops::Deref for _timer_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _timer_168_SyncCell<T> {}
unsafe impl<T> Send for _timer_168_SyncCell<T> {}

unsafe fn __static_init__timer_168() -> _timer_168_SyncCell<CDTimerClass_SystemTimerClass_> {
    _timer_168_SyncCell(unsafe { 
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _timer_168: std::sync::OnceLock<_timer_168_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _timer_168_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &_timer_168.get_or_init(|| unsafe { __static_init__timer_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _timer_168_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = _timer_168.get_or_init(|| unsafe { __static_init__timer_168() });
    &mut (*(cell as *const _timer_168_SyncCell<CDTimerClass_SystemTimerClass_> as *mut _timer_168_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ftimer_169_SyncCell<T>(T);
impl<T> std::ops::Deref for _ftimer_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ftimer_169_SyncCell<T> {}
unsafe impl<T> Send for _ftimer_169_SyncCell<T> {}

unsafe fn __static_init__ftimer_169() -> _ftimer_169_SyncCell<CDTimerClass_SystemTimerClass_> {
    _ftimer_169_SyncCell(unsafe { 
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _ftimer_169: std::sync::OnceLock<_ftimer_169_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_169_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &_ftimer_169.get_or_init(|| unsafe { __static_init__ftimer_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_169_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = _ftimer_169.get_or_init(|| unsafe { __static_init__ftimer_169() });
    &mut (*(cell as *const _ftimer_169_SyncCell<CDTimerClass_SystemTimerClass_> as *mut _ftimer_169_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _up_170_SyncCell<T>(T);
impl<T> std::ops::Deref for _up_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _up_170_SyncCell<T> {}
unsafe impl<T> Send for _up_170_SyncCell<T> {}

unsafe fn __static_init__up_170() -> _up_170_SyncCell<bool> {
    _up_170_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static _up_170: std::sync::OnceLock<_up_170_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _up_170_get() -> &'static bool {
    &_up_170.get_or_init(|| unsafe { __static_init__up_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _up_170_get_mut() -> &'static mut bool {
    let cell = _up_170.get_or_init(|| unsafe { __static_init__up_170() });
    &mut (*(cell as *const _up_170_SyncCell<bool> as *mut _up_170_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct val_171_SyncCell<T>(T);
impl<T> std::ops::Deref for val_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for val_171_SyncCell<T> {}
unsafe impl<T> Send for val_171_SyncCell<T> {}

unsafe fn __static_init_val_171() -> val_171_SyncCell<i32> {
    val_171_SyncCell(unsafe {  255 
    })
}

/// The static, initialised exactly once.
pub static val_171: std::sync::OnceLock<val_171_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn val_171_get() -> &'static i32 {
    &val_171.get_or_init(|| unsafe { __static_init_val_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn val_171_get_mut() -> &'static mut i32 {
    let cell = val_171.get_or_init(|| unsafe { __static_init_val_171() });
    &mut (*(cell as *const val_171_SyncCell<i32> as *mut val_171_SyncCell<i32>)).0
}
pub unsafe fn Call_Back_174() {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_122)) != 0) {
        (unsafe { Sound_Callback_175() });
        (unsafe {
            ThemeClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_80)))
        });
        (unsafe { Speak_AI_176() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_INTERNET as i32))
    {
        (unsafe { IPX_Call_Back_177() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
        == (GameType_GAME_NULL_MODEM as i32))
        || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_MODEM as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ModemService))
    {}
}
pub unsafe fn IPX_Call_Back_177() {}
pub unsafe fn Language_Name_178(mut basename: *const c_char) -> *const c_char {
    if !(!(basename).is_null()) {
        return std::ptr::null();
    }
    (unsafe {
        cnc_sprintf(
            (*_fullname_179_get_mut()).as_mut_ptr(),
            c"%s.ENG".as_ptr(),
            Box::new([cnc_conquer_crt_str(basename)]),
        )
    });
    return ((*_fullname_179_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _fullname_179_SyncCell<T>(T);
impl<T> std::ops::Deref for _fullname_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _fullname_179_SyncCell<T> {}
unsafe impl<T> Send for _fullname_179_SyncCell<T> {}

unsafe fn __static_init__fullname_179() -> _fullname_179_SyncCell<[c_char; 512]> {
    _fullname_179_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static _fullname_179: std::sync::OnceLock<_fullname_179_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _fullname_179_get() -> &'static [c_char; 512] {
    &_fullname_179.get_or_init(|| unsafe { __static_init__fullname_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _fullname_179_get_mut() -> &'static mut [c_char; 512] {
    let cell = _fullname_179.get_or_init(|| unsafe { __static_init__fullname_179() });
    &mut (*(cell as *const _fullname_179_SyncCell<[c_char; 512]> as *mut _fullname_179_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Source_From_Name_180(mut name: *const c_char) -> SourceType {
    if !(name).is_null() {
        {
            let mut source: SourceType = SourceType_SOURCE_FIRST;
            'loop_: while ((source as i32) < (SourceType_SOURCE_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_137))
                                [(source) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (source);
                    }
                }
                (unsafe {
                    let _s: *mut SourceType = &mut source;
                    operator_post_inc_9(_s, 0)
                });
            }
        }
    }
    return (SourceType_SOURCE_NONE);
}
pub unsafe fn Name_From_Source_181(mut source: SourceType) -> *const c_char {
    if ((source as u32) < (SourceType_SOURCE_COUNT as u32)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_137))
            [(source) as usize]);
    }
    return (c"None").as_ptr();
}
pub unsafe fn Theater_From_Name_182(mut name: *const c_char) -> TheaterType {
    let mut index: TheaterType = (0 as c_char);
    if !(name).is_null() {
        index = TheaterType_THEATER_FIRST;
        'loop_: while ((index as i32) < (TheaterType_THEATER_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_0(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_136))
                            [(index) as usize]
                            .Name,
                    )
                }) == (0))
                {
                    return (index);
                }
            }
            (unsafe {
                let _t: *mut TheaterType = &mut index;
                operator_post_inc_7(_t, 0)
            });
        }
    }
    return (TheaterType_THEATER_NONE);
}
pub unsafe fn KN_To_Facing_183(mut input: i32) -> FacingType {
    input &= !(((KeyNumType_KN_ALT_BIT as i32) | (KeyNumType_KN_SHIFT_BIT as i32))
        | (KeyNumType_KN_CTRL_BIT as i32));
    'switch: {
        match { input } {
            __v if __v == (KeyNumType_KN_LEFT as i32) => {
                return (FacingType_FACING_W);
            }
            __v if __v == (KeyNumType_KN_RIGHT as i32) => {
                return (FacingType_FACING_E);
            }
            __v if __v == (KeyNumType_KN_UP as i32) => {
                return (FacingType_FACING_N);
            }
            __v if __v == (KeyNumType_KN_DOWN as i32) => {
                return (FacingType_FACING_S);
            }
            __v if __v == (KeyNumType_KN_UPLEFT as i32) => {
                return (FacingType_FACING_NW);
            }
            __v if __v == (KeyNumType_KN_UPRIGHT as i32) => {
                return (FacingType_FACING_NE);
            }
            __v if __v == (KeyNumType_KN_DOWNLEFT as i32) => {
                return (FacingType_FACING_SW);
            }
            __v if __v == (KeyNumType_KN_DOWNRIGHT as i32) => {
                return (FacingType_FACING_SE);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (FacingType_FACING_NONE);
}
pub unsafe fn Sync_Delay_184() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpareTicks_126)) +=
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125));
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125)) != 0) {
        (unsafe { Color_Cycle_167() });
        (unsafe { Call_Back_174() });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_90))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_96))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            let mut input: KeyNumType = KeyNumType_KN_NONE;
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_157(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
        }
    }
    (unsafe { Color_Cycle_167() });
    (unsafe { Call_Back_174() });
}
pub unsafe fn Main_Loop_152() -> bool {
    let mut input: KeyNumType = 0_u32;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut framedelay: i32 = 0_i32;
    (unsafe { Mono_Set_Cursor_185(0, 0) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)) {
        return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)));
    }
    (unsafe { Check_For_Focus_Loss_186() });
    (unsafe { Reallocate_Big_Shape_Buffer_187() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_123))
        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).TrapFrame))
    {
        (unsafe {
            SessionClass::Trap_Object(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ProcessTimer =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_124));
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).TrapCheckHeap {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Trap_Check_Heap_116)) = true;
    }
    (unsafe { BStart_172((anon_21_BENCH_GAME_FRAME as i32)) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_122)) != 0)
        && (((unsafe {
            ThemeClass::What_Is_Playing(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_80)),
            )
        }) as i32)
            == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_80)),
                ThemeType_THEME_PICK_ANOTHER,
            )
        });
    }
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            != (GameType_GAME_SKIRMISH as i32)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).CommProtocol)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125)) = 0;
        } else {
            framedelay = ((60)
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).DesiredFrameRate));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125)) = framedelay;
        }
    } else {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).GameSpeed) != (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125)) =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).GameSpeed)
                    + (if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94)))
                        .Difficulty as i32)
                        == (DiffType_DIFF_EASY as i32))
                    {
                        1
                    } else {
                        0
                    }))
                    - (if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94)))
                        .Difficulty as i32)
                        == (DiffType_DIFF_HARD as i32))
                    {
                        1
                    } else {
                        0
                    }));
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_125)) =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_81)).GameSpeed)
                    + (if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94)))
                        .Difficulty as i32)
                        == (DiffType_DIFF_EASY as i32))
                    {
                        1
                    } else {
                        0
                    }));
        }
    }
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_127)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_106))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_90))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_96))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_157(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Record)
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play)
    {
        (unsafe { Do_Record_Playback_188() });
    }
    (unsafe {
        LayerClass::Sort(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_76))
                [(LayerType_LAYER_GROUND) as usize],
        )
    });
    (unsafe {
        LogicClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_91)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_110)) = false;
    if (unsafe {
        MessageClass::Manage(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Messages,
        )
    }) {
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_97)),
            )
        });
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                true,
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ProcessTicks =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ProcessTicks).wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_124)).wrapping_sub(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).ProcessTimer,
            )),
        );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
        .ProcessFrames
        .postfix_inc();
    (unsafe { Queue_AI_189() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_92)).ElapsedTime =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Score_92)).ElapsedTime)
            .wrapping_add((((60) / (15)) as u64));
    (unsafe { Call_Back_174() });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_107)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_117)))
        {
            (unsafe { Register_Game_End_Time_190() });
            (unsafe { Send_Statistics_Packet_155() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_90))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_96))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_108)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_107)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_109)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                0,
            )
        });
        (unsafe { Do_Win_191() });
        return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)));
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_108)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_117)))
        {
            (unsafe { Register_Game_End_Time_190() });
            (unsafe { Send_Statistics_Packet_155() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_90))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_96))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_107)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_108)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_109)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                0,
            )
        });
        (unsafe { Do_Lose_192() });
        return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)));
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_109)) {
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_90))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_96))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_107)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_108)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_109)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                0,
            )
        });
        (unsafe { Do_Restart_193() });
        return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)));
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_123)).postfix_inc();
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Check_Map_114)) {
        if !(unsafe {
            DisplayClass::Validate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
            )
        }) {
            if ((unsafe {
                WWMessageBox::Process(
                    &mut <WWMessageBox>::default(),
                    c"Map Error!".as_ptr(),
                    c"Stop".as_ptr(),
                    c"Continue".as_ptr(),
                )
            }) == (0))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)) = false;
            }
            (unsafe {
                DisplayClass::Validate(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                )
            });
        }
    }
    (unsafe { BEnd_173((anon_21_BENCH_GAME_FRAME as i32)) });
    (unsafe { Sync_Delay_184() });
    return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_105)));
}
pub unsafe fn Rebuild_Interpolated_Palette_194(mut interpal: *mut u8) {
    {
        let mut y: i32 = 0;
        'loop_: while ((y) < (255)) {
            'for_body: {
                {
                    let mut x: i32 = ((y) + (1));
                    'loop__4: while ((x) < (256)) {
                        'for_body_3: {
                            (*(interpal.offset((((y) * (256)) + (x)) as isize))) =
                                (*(interpal.offset((((x) * (256)) + (y)) as isize)));
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolatedPalettes_195_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolatedPalettes_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolatedPalettes_195_SyncCell<T> {}
unsafe impl<T> Send for InterpolatedPalettes_195_SyncCell<T> {}

unsafe fn __static_init_InterpolatedPalettes_195() -> InterpolatedPalettes_195_SyncCell<[*mut u8; 100]> {
    InterpolatedPalettes_195_SyncCell(unsafe {  [std::ptr::null_mut(); 100] 
    })
}

/// The static, initialised exactly once.
pub static InterpolatedPalettes_195: std::sync::OnceLock<InterpolatedPalettes_195_SyncCell<[*mut u8; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_195_get() -> &'static [*mut u8; 100] {
    &InterpolatedPalettes_195.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_195_get_mut() -> &'static mut [*mut u8; 100] {
    let cell = InterpolatedPalettes_195.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_195() });
    &mut (*(cell as *const InterpolatedPalettes_195_SyncCell<[*mut u8; 100]> as *mut InterpolatedPalettes_195_SyncCell<[*mut u8; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PalettesRead_196_SyncCell<T>(T);
impl<T> std::ops::Deref for PalettesRead_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PalettesRead_196_SyncCell<T> {}
unsafe impl<T> Send for PalettesRead_196_SyncCell<T> {}

unsafe fn __static_init_PalettesRead_196() -> PalettesRead_196_SyncCell<i32> {
    PalettesRead_196_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static PalettesRead_196: std::sync::OnceLock<PalettesRead_196_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_196_get() -> &'static i32 {
    &PalettesRead_196.get_or_init(|| unsafe { __static_init_PalettesRead_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_196_get_mut() -> &'static mut i32 {
    let cell = PalettesRead_196.get_or_init(|| unsafe { __static_init_PalettesRead_196() });
    &mut (*(cell as *const PalettesRead_196_SyncCell<i32> as *mut PalettesRead_196_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteCounter_197_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteCounter_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteCounter_197_SyncCell<T> {}
unsafe impl<T> Send for PaletteCounter_197_SyncCell<T> {}

unsafe fn __static_init_PaletteCounter_197() -> PaletteCounter_197_SyncCell<u32> {
    PaletteCounter_197_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static PaletteCounter_197: std::sync::OnceLock<PaletteCounter_197_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_197_get() -> &'static u32 {
    &PaletteCounter_197.get_or_init(|| unsafe { __static_init_PaletteCounter_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_197_get_mut() -> &'static mut u32 {
    let cell = PaletteCounter_197.get_or_init(|| unsafe { __static_init_PaletteCounter_197() });
    &mut (*(cell as *const PaletteCounter_197_SyncCell<u32> as *mut PaletteCounter_197_SyncCell<u32>)).0
}
pub unsafe fn Load_Interpolated_Palettes_198(
    mut filename: *const c_char,
    mut add: i32,
) -> i32 {
    let mut num_palettes: i32 = 0;
    let mut i: i32 = 0_i32;
    let mut start_palette: i32 = 0_i32;
    (*PalettesRead_196_get_mut()) = 0;
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, filename);
    if !(add != 0) {
        i = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                (*InterpolatedPalettes_195_get_mut())
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        start_palette = 0;
    } else {
        start_palette = 0;
        'loop_: while ((start_palette as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !(!((*InterpolatedPalettes_195_get_mut())
                    [(start_palette) as usize])
                    .is_null())
                {
                    break 'loop_;
                }
            }
            start_palette.postfix_inc();
        }
    }
    if !(unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"AAGUN.VQP".as_ptr()) });
    }
    if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { CCFileClass::Open(&raw mut file, 0) });
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                ((&mut num_palettes as *mut i32) as *mut c_void),
                4,
            )
        });
        i = 0;
        'loop_: while ((i) < (num_palettes)) {
            'for_body: {
                (*InterpolatedPalettes_195_get_mut())
                    [((i) + (start_palette)) as usize] =
                    ((malloc_unsafe(65536_usize)) as *mut u8);
                {
                    let mut __tmp_2 = {
                        ((*InterpolatedPalettes_195_get_mut())
                            [((i) + (start_palette)) as usize]
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_2 as *mut u8;
                    for offset in 0..65536_usize {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_2
                };
                {
                    let mut y: i32 = 0;
                    'loop__5: while ((y) < (256)) {
                        'for_body_4: {
                            (unsafe {
                                let _arg0: *mut c_void = ((*InterpolatedPalettes_195_get_mut())[((i) + (start_palette)) as usize]
                                    .offset(((y) * (256)) as isize)
                                    as *mut c_void);
                                let _arg1: i32 = ((y) + (1));
                                CCFileClass::Read(&raw mut file, _arg0, _arg1)
                            });
                        }
                        y.postfix_inc();
                    }
                }
                (unsafe {
                    Rebuild_Interpolated_Palette_194(
                        (*InterpolatedPalettes_195_get_mut())
                            [((i) + (start_palette)) as usize],
                    )
                });
            }
            i.postfix_inc();
        }
        (*PalettesRead_196_get_mut()) = 1;
        (unsafe { CCFileClass::Close(&raw mut file) });
    }
    (*PaletteCounter_197_get_mut()) = 0_u32;
    return (num_palettes);
}
pub unsafe fn Free_Interpolated_Palettes_199() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !((*InterpolatedPalettes_195_get_mut())
                    [(i) as usize])
                    .is_null()
                {
                    free_unsafe(
                        ((*InterpolatedPalettes_195_get_mut())
                            [(i) as usize] as *mut c_void),
                    );
                    (*InterpolatedPalettes_195_get_mut())
                        [(i) as usize] = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Play_Movie_200(
    mut name: *const c_char,
    mut theme: ThemeType,
    mut clrscrn: bool,
    mut immediate: bool,
) {
    if ((cnc_strcmp(name, c"x".as_ptr())) == (0)) || ((cnc_strcmp(name, c"X".as_ptr())) == (0))
    {
        return;
    }
    (unsafe { Play_Movie_GlyphX_201(name, theme, immediate) });
    return;
}
pub unsafe fn Play_Movie_202(
    mut name: VQType,
    mut theme: ThemeType,
    mut clrscrn: bool,
    mut immediate: bool,
) {
    if ((name as i32) != (VQType_VQ_NONE as i32)) {
        if ((name as i32) == (VQType_VQ_REDINTRO as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsVQ640_121)) = true;
        }
        (unsafe {
            Play_Movie_200(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_139))[(name) as usize],
                theme,
                clrscrn,
                immediate,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsVQ640_121)) = false;
    }
}
pub unsafe fn Unselect_All_159() {
    'loop_: while ((unsafe {
        ObjectVector::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
        )
    }) != 0)
    {
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                        0,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_203(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                        0,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Unselect_All_Except_204(mut object: *mut ObjectClass) {
    let mut index: i32 = 0;
    'loop_: while ((index)
        < (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        }))
    {
        if ((unsafe {
            ObjectVector::operator_index(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                index,
            )
        }) == (object))
        {
            index.postfix_inc();
            continue 'loop_;
        }
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                        index,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_203(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                        index,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Fading_Table_Name_205(
    mut base: *const c_char,
    mut theater: TheaterType,
) -> *const c_char {
    let mut root: [c_char; 256] = [(0 as c_char); 256];
    (unsafe {
        cnc_sprintf(
            root.as_mut_ptr(),
            c"%1.1s%s".as_ptr(),
            Box::new([
                cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_136))[(theater) as usize].Root)),
                cnc_conquer_crt_str(base),
            ]),
        )
    });
    (unsafe {
        _makepath_2(
            (*_buffer_206_get_mut()).as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            (root.as_mut_ptr()).cast_const(),
            c".MRF".as_ptr(),
        )
    });
    return ((*_buffer_206_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _buffer_206_SyncCell<T>(T);
impl<T> std::ops::Deref for _buffer_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _buffer_206_SyncCell<T> {}
unsafe impl<T> Send for _buffer_206_SyncCell<T> {}

unsafe fn __static_init__buffer_206() -> _buffer_206_SyncCell<[c_char; 512]> {
    _buffer_206_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static _buffer_206: std::sync::OnceLock<_buffer_206_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _buffer_206_get() -> &'static [c_char; 512] {
    &_buffer_206.get_or_init(|| unsafe { __static_init__buffer_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _buffer_206_get_mut() -> &'static mut [c_char; 512] {
    let cell = _buffer_206.get_or_init(|| unsafe { __static_init__buffer_206() });
    &mut (*(cell as *const _buffer_206_SyncCell<[c_char; 512]> as *mut _buffer_206_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Get_Radar_Icon_207(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    let mut lp: i32 = 0_i32;
    let mut framelp: i32 = 0_i32;
    let mut pixel: c_char = (0 as c_char);
    let mut retval: *mut c_char = std::ptr::null_mut();
    let mut buffer: *mut c_char = std::ptr::null_mut();
    if !(!(shapefile).is_null()) {
        return std::ptr::null();
    }
    let mut pixel_width: i32 = (unsafe { Get_Build_Frame_Width_210(shapefile) });
    let mut pixel_height: i32 = (unsafe { Get_Build_Frame_Height_211(shapefile) });
    let mut icon_width: i32 = (((pixel_width) + (12)) / (24));
    let mut icon_height: i32 = (((pixel_height) + (12)) / (24));
    if ((frames) == (-1_i32)) {
        frames = (unsafe { Get_Build_Frame_Count_212(shapefile) });
    }
    buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((((icon_width) * (icon_height)) * (9)) * (frames)) + (2)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if !(!(buffer).is_null()) {
        return std::ptr::null();
    }
    retval = buffer;
    (*buffer.postfix_inc()) = (icon_width as c_char);
    (*buffer.postfix_inc()) = (icon_height as c_char);
    let mut val: i32 = ((24) / (zoomfactor));
    framelp = 0;
    'loop_: while ((framelp) < (frames)) {
        'for_body: {
            let mut ptr: *mut c_void = std::ptr::null_mut();
            if !(({
                ptr = ((unsafe {
                    Build_Frame_213(
                        shapefile,
                        ((shapenum) + (framelp)),
                        (unsafe {
                            GraphicBufferClass::Get_Buffer(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_99,
                                )),
                            )
                        }),
                    )
                }) as *mut c_void);
                ptr
            })
            .is_null())
            {
                ptr = (unsafe { Get_Shape_Header_Data_214(ptr) });
                {
                    let mut icony: i32 = 0;
                    'loop__6: while ((icony) < (icon_height)) {
                        'for_body_5: {
                            {
                                let mut iconx: i32 = 0;
                                'loop__7: while ((iconx) < (icon_width)) {
                                    'for_body_6: {
                                        {
                                            let mut y: i32 = 0;
                                            'loop__8: while ((y) < (zoomfactor)) {
                                                'for_body_7: {
                                                    {
                                                        let mut x: i32 = 0;
                                                        'loop__9: while ((x) < (zoomfactor)) {
                                                            'for_body_8: {
                                                                let mut getx: i32 = ((((iconx)
                                                                    * (24))
                                                                    + ((x) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                let mut gety: i32 = ((((icony)
                                                                    * (24))
                                                                    + ((y) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                if ((getx) < (pixel_width))
                                                                    && ((gety) < (pixel_height))
                                                                {
                                                                    lp = 0;
                                                                    'loop__10: while ((lp) < (9)) {
                                                                        'for_body_9: {
                                                                            pixel = ( * ( ( ptr as *mut c_char ) . offset ( ( ( ( ( ( ( ( gety ) - ( (*_offy_209_get_mut()) [ ( lp ) as usize ] ) ) ) ) * ( pixel_width ) ) ) ) as isize ) . offset ( ( getx ) as isize ) . offset ( - ( ( (*_offx_208_get_mut()) [ ( lp ) as usize ] ) as isize ) ) ) ) ;
                                                                            if ((pixel as i32)
                                                                                == (4))
                                                                            {
                                                                                pixel = (0 as c_char) ;
                                                                            }
                                                                            if (pixel != 0) {
                                                                                break 'loop__10;
                                                                            }
                                                                        }
                                                                        lp.postfix_inc();
                                                                    }
                                                                    (*buffer.postfix_inc()) = pixel;
                                                                } else {
                                                                    (*buffer.postfix_inc()) =
                                                                        (0 as c_char);
                                                                }
                                                            }
                                                            x.postfix_inc();
                                                        }
                                                    }
                                                }
                                                y.postfix_inc();
                                            }
                                        }
                                    }
                                    iconx.postfix_inc();
                                }
                            }
                        }
                        icony.postfix_inc();
                    }
                }
            } else {
                buffer = (buffer).wrapping_add((((icon_width) * (icon_height)) * (9)) as usize);
            }
        }
        framelp.postfix_inc();
    }
    return ((retval) as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offx_208_SyncCell<T>(T);
impl<T> std::ops::Deref for _offx_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offx_208_SyncCell<T> {}
unsafe impl<T> Send for _offx_208_SyncCell<T> {}

unsafe fn __static_init__offx_208() -> _offx_208_SyncCell<[i32; 9]> {
    _offx_208_SyncCell(unsafe {  [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] 
    })
}

/// The static, initialised exactly once.
pub static _offx_208: std::sync::OnceLock<_offx_208_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offx_208_get() -> &'static [i32; 9] {
    &_offx_208.get_or_init(|| unsafe { __static_init__offx_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offx_208_get_mut() -> &'static mut [i32; 9] {
    let cell = _offx_208.get_or_init(|| unsafe { __static_init__offx_208() });
    &mut (*(cell as *const _offx_208_SyncCell<[i32; 9]> as *mut _offx_208_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offy_209_SyncCell<T>(T);
impl<T> std::ops::Deref for _offy_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offy_209_SyncCell<T> {}
unsafe impl<T> Send for _offy_209_SyncCell<T> {}

unsafe fn __static_init__offy_209() -> _offy_209_SyncCell<[i32; 9]> {
    _offy_209_SyncCell(unsafe {  [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] 
    })
}

/// The static, initialised exactly once.
pub static _offy_209: std::sync::OnceLock<_offy_209_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offy_209_get() -> &'static [i32; 9] {
    &_offy_209.get_or_init(|| unsafe { __static_init__offy_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offy_209_get_mut() -> &'static mut [i32; 9] {
    let cell = _offy_209.get_or_init(|| unsafe { __static_init__offy_209() });
    &mut (*(cell as *const _offy_209_SyncCell<[i32; 9]> as *mut _offy_209_SyncCell<[i32; 9]>)).0
}
pub unsafe fn CC_Draw_Shape_215(
    mut object: *const ObjectClass,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: DirType,
    mut virtualscale: i64,
    mut width: i32,
    mut height: i32,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        if ((width) == (0)) {
            width = (unsafe { Get_Build_Frame_Width_210(shapefile) });
        }
        if ((height) == (0)) {
            height = (unsafe { Get_Build_Frame_Height_211(shapefile) });
        }
        (unsafe {
            DLL_Draw_Intercept_216(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                rotation,
                virtualscale,
                std::ptr::null(),
                (HousesType_HOUSE_NONE as c_char),
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_217(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata, rotation,
        )
    });
}
pub unsafe fn CC_Draw_Shape_218(
    mut object: *const ObjectClass,
    mut shape_file_name: *const c_char,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: DirType,
    mut virtualscale: i64,
    mut override_owner: c_char,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        let mut width: i32 = (unsafe { Get_Build_Frame_Width_210(shapefile) });
        let mut height: i32 = (unsafe { Get_Build_Frame_Height_211(shapefile) });
        (unsafe {
            DLL_Draw_Intercept_216(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                rotation,
                virtualscale,
                shape_file_name,
                override_owner,
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_217(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata, rotation,
        )
    });
}
pub unsafe fn CC_Draw_Pip_219(
    mut object: *const ObjectClass,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: DirType,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        (unsafe { DLL_Draw_Pip_Intercept_220(object, shapenum) });
        return;
    }
    (unsafe {
        CC_Draw_Shape_217(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata, rotation,
        )
    });
}
pub unsafe fn CC_Draw_Shape_217(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: DirType,
) {
    let mut predoffset: i32 = 0_i32;
    let mut shape_pointer: u64 = 0_u64;
    if (((flags) & (*SHAPE_GHOST_18_get_mut())) != 0)
        && (!(!(ghostdata).is_null()))
    {
        ghostdata = (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialGhost_77));
    }
    if (((flags) & (*SHAPE_FADING_16_get_mut())) != 0)
        && (!(!(fadingdata).is_null()))
    {
        fadingdata = (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_78));
    };
    if !(!(*_xbuffer_221_get_mut()).is_null()) {
        (*_xbuffer_221_get_mut()) =
            ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..131072_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    }
    if (!((shapefile).is_null())) && ((shapenum) != (-1_i32)) {
        let mut width: i32 = (unsafe { Get_Build_Frame_Width_210(shapefile) });
        let mut height: i32 = (unsafe { Get_Build_Frame_Height_211(shapefile) });
        shape_pointer = (unsafe {
            Build_Frame_213(
                shapefile,
                shapenum,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_101))
                    as *mut c_void),
            )
        });
        if (shape_pointer != 0) {
            let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct(&raw mut draw_window, 
                    (unsafe {
                        GraphicBufferClass::Get_Graphic_Buffer(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_95,
                            ))),
                        )
                    }),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_102))
                        [(window) as usize][(anon_12_WINDOWX) as usize])
                        + (unsafe {
                            GraphicBufferClass::Get_XPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_95,
                                ))),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_102))
                        [(window) as usize][(anon_12_WINDOWY) as usize])
                        + (unsafe {
                            GraphicBufferClass::Get_YPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_95,
                                ))),
                            )
                        })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_102))
                        [(window) as usize][(anon_12_WINDOWWIDTH) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_102))
                        [(window) as usize][(anon_12_WINDOWHEIGHT) as usize]
                );
            let mut buffer: *mut u8 = (shape_pointer as *mut u8);
            (*UseOldShapeDraw_140_get_mut()) = false;
            if ((rotation as i32) != (DirType_DIR_N as i32)) {
                (*UseOldShapeDraw_140_get_mut()) = true;
                buffer =
                    ((unsafe { Get_Shape_Header_Data_214((shape_pointer as *mut c_void)) })
                        as *mut u8);
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Rotate_115)) {
                } else {
                    let mut bm: BitmapClass = std::mem::zeroed();
    BitmapClass::construct(&raw mut bm, width, height, buffer);
                    width *= 2;
                    height *= 2;
                    {
                        let mut __tmp_3 = {
                            ((*_xbuffer_221_get_mut())
                                as *mut c_void)
                        };
                        let mut byte_0 = __tmp_3 as *mut u8;
                        for offset in 0..131072_usize {
                            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                        }
                        __tmp_3
                    };
                    let mut gb: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut gb, 
                            width,
                            height,
                            (*_xbuffer_221_get_mut())
                        );
                    let mut pt: TPoint2D = std::mem::zeroed();
    TPoint2D::construct(&raw mut pt, ((width) / (2)), ((height) / (2)));
                    (unsafe {
                        GraphicBufferClass::Scale_Rotate(
                            &raw mut gb,
                            &mut bm,
                            pt,
                            256,
                            ((256) - ((rotation as i32) - (64))),
                        )
                    });
                    buffer = (*_xbuffer_221_get_mut());
                }
            }
            if (((flags)
                & ((*SHAPE_FADING_16_get_mut())
                    | (*SHAPE_PREDATOR_17_get_mut())))
                == ((*SHAPE_FADING_16_get_mut())
                    | (*SHAPE_PREDATOR_17_get_mut())))
            {
                flags = ((flags)
                    & (!((*SHAPE_FADING_16_get_mut())
                        | (*SHAPE_PREDATOR_17_get_mut()))));
                flags =
                    ((flags) | (*SHAPE_GHOST_18_get_mut()));
                ghostdata = (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialGhost_77));
            }
            predoffset = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_123)) as i32);
            if ((x)
                > (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_102))
                    [(window) as usize][(anon_12_WINDOWWIDTH) as usize])
                    << (2)))
            {
                predoffset = -predoffset;
            }
            if (unsafe { GraphicViewPortClass::Lock(&raw mut draw_window) }) {
                if (((flags)
                    & ((*SHAPE_GHOST_18_get_mut())
                        | (*SHAPE_FADING_16_get_mut())))
                    == ((*SHAPE_GHOST_18_get_mut())
                        | (*SHAPE_FADING_16_get_mut())))
                {
                    (unsafe {
                        Buffer_Frame_To_Page_222(
                            x,
                            y,
                            width,
                            height,
                            buffer,
                            &mut draw_window,
                            ((flags) | (64)),
                            ghostdata,
                            fadingdata,
                            1,
                            predoffset,
                        )
                    });
                } else {
                    if (((flags)
                        & (*SHAPE_FADING_16_get_mut()))
                        != 0)
                    {
                        (unsafe {
                            Buffer_Frame_To_Page_223(
                                x,
                                y,
                                width,
                                height,
                                buffer,
                                &mut draw_window,
                                ((flags) | (64)),
                                fadingdata,
                                1,
                                predoffset,
                            )
                        });
                    } else {
                        if (((flags)
                            & (*SHAPE_PREDATOR_17_get_mut()))
                            != 0)
                        {
                            (unsafe {
                                Buffer_Frame_To_Page_224(
                                    x,
                                    y,
                                    width,
                                    height,
                                    buffer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    predoffset,
                                )
                            });
                        } else {
                            (unsafe {
                                Buffer_Frame_To_Page_225(
                                    x,
                                    y,
                                    width,
                                    height,
                                    buffer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    ghostdata,
                                    predoffset,
                                )
                            });
                        }
                    }
                }
                (unsafe { GraphicViewPortClass::Unlock(&raw mut draw_window) });
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _xbuffer_221_SyncCell<T>(T);
impl<T> std::ops::Deref for _xbuffer_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _xbuffer_221_SyncCell<T> {}
unsafe impl<T> Send for _xbuffer_221_SyncCell<T> {}

unsafe fn __static_init__xbuffer_221() -> _xbuffer_221_SyncCell<*mut u8> {
    _xbuffer_221_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _xbuffer_221: std::sync::OnceLock<_xbuffer_221_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _xbuffer_221_get() -> &'static *mut u8 {
    &_xbuffer_221.get_or_init(|| unsafe { __static_init__xbuffer_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _xbuffer_221_get_mut() -> &'static mut *mut u8 {
    let cell = _xbuffer_221.get_or_init(|| unsafe { __static_init__xbuffer_221() });
    &mut (*(cell as *const _xbuffer_221_SyncCell<*mut u8> as *mut _xbuffer_221_SyncCell<*mut u8>)).0
}
pub unsafe fn Shape_Dimensions_226(
    mut shapedata: *const c_void,
    mut shapenum: i32,
) -> Rect {
    let mut rect: Rect = std::mem::zeroed();
    if (((shapedata).is_null()) || ((shapenum) < (0)))
        || ((shapenum) > (unsafe { Get_Build_Frame_Count_212(shapedata) }))
    {
        return (rect);
    }
    let mut shape: *mut c_char = std::ptr::null_mut();
    let mut sh: *mut c_void = ((unsafe {
        Build_Frame_213(
            shapedata,
            shapenum,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_101))
                as *mut c_void),
        )
    }) as *mut c_void);
    if (sh).is_null() {
        return (rect);
    }
    shape = ((unsafe { Get_Shape_Header_Data_214(sh) }) as *mut c_char);
    let mut width: i32 = (unsafe { Get_Build_Frame_Width_210(shapedata) });
    let mut height: i32 = (unsafe { Get_Build_Frame_Height_211(shapedata) });
    rect.X = 0;
    rect.Y = 0;
    let mut xlimit: i32 = ((width) - (1));
    let mut ylimit: i32 = ((height) - (1));
    {
        let mut y: i32 = 0;
        'loop_: while ((y) <= (ylimit)) {
            'for_body: {
                {
                    let mut x: i32 = 0;
                    'loop__11: while ((x) <= (xlimit)) {
                        'for_body_10: {
                            if (((*shape.offset((((y) * (width)) + (x)) as isize)) as i32) != (0)) {
                                rect.Y = y;
                                rect.X = x;
                                y = ((ylimit) + (1));
                                break 'loop__11;
                            }
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
    {
        let mut y: i32 = ylimit;
        'loop_: while ((y) >= (rect.Y)) {
            'for_body: {
                {
                    let mut x: i32 = xlimit;
                    'loop__12: while ((x) >= (0)) {
                        'for_body_11: {
                            if (((*shape.offset((((y) * (width)) + (x)) as isize)) as i32) != (0)) {
                                rect.Height = (((y) - (rect.Y)) + (1));
                                xlimit = x;
                                y = ((rect.Y) - (1));
                                break 'loop__12;
                            }
                        }
                        x.postfix_dec();
                    }
                }
            }
            y.postfix_dec();
        }
    }
    {
        let mut x: i32 = 0;
        'loop_: while ((x) < (rect.X)) {
            'for_body: {
                {
                    let mut y: i32 = rect.Y;
                    'loop__13: while ((y) < ((rect.Y) + (rect.Height))) {
                        'for_body_12: {
                            if (((*shape.offset((((y) * (width)) + (x)) as isize)) as i32) != (0)) {
                                rect.X = x;
                                x = rect.X;
                                break 'loop__13;
                            }
                        }
                        y.postfix_inc();
                    }
                }
            }
            x.postfix_inc();
        }
    }
    {
        let mut x: i32 = ((width) - (1));
        'loop_: while ((x) >= (xlimit)) {
            'for_body: {
                {
                    let mut y: i32 = rect.Y;
                    'loop__14: while ((y) < ((rect.Y) + (rect.Height))) {
                        'for_body_13: {
                            if (((*shape.offset((((y) * (width)) + (x)) as isize)) as i32) != (0)) {
                                rect.Width = (((x) - (rect.X)) + (1));
                                x = ((xlimit) - (1));
                                break 'loop__14;
                            }
                        }
                        y.postfix_inc();
                    }
                }
            }
            x.postfix_dec();
        }
    }
    rect.X -= ((width) / (2));
    rect.Y -= ((height) / (2));
    return (rect);
}
pub unsafe fn Fetch_Techno_Type_227(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    'switch: {
        match { (type_ as i32) } {
            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) || __v == (RTTIType_RTTI_UNIT as i32) => {
                return (unsafe { UnitTypeClass::As_Reference(((id) as UnitType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_VESSELTYPE as i32)
                || __v == (RTTIType_RTTI_VESSEL as i32) =>
            {
                return (unsafe { VesselTypeClass::As_Reference(((id) as VesselType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32)
                || __v == (RTTIType_RTTI_BUILDING as i32) =>
            {
                return (unsafe { BuildingTypeClass::As_Reference(((id) as StructType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                || __v == (RTTIType_RTTI_INFANTRY as i32) =>
            {
                return (unsafe { InfantryTypeClass::As_Reference(((id) as InfantryType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
            {
                return (unsafe { AircraftTypeClass::As_Reference(((id) as AircraftType)) as *const TechnoTypeClass });
            }
            _ => {
                break 'switch;
            }
        }
    };
    return std::ptr::null();
}
pub unsafe fn VQA_PauseAudio_228() {}
pub unsafe fn VQ_Call_Back_229(mut _a0: *mut u8, mut _a1: i64) -> i64 {
    return 0_i64;
}
pub unsafe fn Handle_Team_162(mut team: i32, mut action: i32) {
    let mut index: i32 = 0_i32;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Record {
        (*TeamNumber_143_get_mut()) = (team as c_char);
        (*TeamEvent_142_get_mut()) =
            ((((action as c_char) as i32) + (1)) as c_char);
    }
    let team_form_data: *mut TeamFormDataStruct =
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93))
            [((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_94))).Class).House)
                as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) = true;
    'switch: {
        match { action } {
            __v if __v == 3 || __v == 0 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_67,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut ObjectClass = (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                index,
                            )
                        });
                        if (unsafe { ObjectClass::Is_Foot(&raw const (*(obj).cast_const())) })
                            && (((*(obj as *mut FootClass)).Group) != (team))
                        {
                            (unsafe { Unselect_All_159() });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        VesselHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_70)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut VesselClass = (unsafe {
                            VesselHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_70,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_69,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_71,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_71,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_72,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_72,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                if ((action) == (3)) {
                    (unsafe {
                        DisplayClass::Center_Map_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        )
                    });
                    (unsafe {
                        DisplayClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                            true,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == 1 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_69,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        VesselHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_70)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut VesselClass = (unsafe {
                            VesselHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_70,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_71,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_71,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_72,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_72,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == 2 => {
                let mut minx: i64 = 2147483647_i64;
                let mut miny: i64 = 2147483647_i64;
                let mut maxx: i64 = 0_i64;
                let mut maxy: i64 = 0_i64;
                (*team_form_data).TeamSpeed[(team) as usize] = SpeedType_SPEED_WHEEL;
                (*team_form_data).TeamMaxSpeed[(team) as usize] = MPHType_MPH_LIGHT_SPEED;
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_69,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = 255;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                                (unsafe {
                                    ObjectClass::Mark(&raw mut (*obj) as *mut ObjectClass, MarkType_MARK_CHANGE)
                                });
                                let mut xc: i64 = ((unsafe {
                                    Cell_X_22(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                let mut yc: i64 = ((unsafe {
                                    Cell_Y_23(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                if ((xc) < (minx)) {
                                    minx = xc;
                                }
                                if ((xc) > (maxx)) {
                                    maxx = xc;
                                }
                                if ((yc) < (miny)) {
                                    miny = yc;
                                }
                                if ((yc) > (maxy)) {
                                    maxy = yc;
                                }
                                if (((*(*obj).Class).MaxSpeed as i32)
                                    < ((*team_form_data).TeamMaxSpeed[(team) as usize] as i32))
                                {
                                    (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                        (*(*obj).Class).MaxSpeed;
                                    (*team_form_data).TeamSpeed[(team) as usize] =
                                        (*(*obj).Class).Speed;
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        VesselHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_70)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut VesselClass = (unsafe {
                            VesselHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_70,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                                (unsafe {
                                    ObjectClass::Mark(&raw mut (*obj) as *mut ObjectClass, MarkType_MARK_CHANGE)
                                });
                                let mut xc: i64 = ((unsafe {
                                    Cell_X_22(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                let mut yc: i64 = ((unsafe {
                                    Cell_Y_23(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                if ((xc) < (minx)) {
                                    minx = xc;
                                }
                                if ((xc) > (maxx)) {
                                    maxx = xc;
                                }
                                if ((yc) < (miny)) {
                                    miny = yc;
                                }
                                if ((yc) > (maxy)) {
                                    maxy = yc;
                                }
                                if (((*(*obj).Class).MaxSpeed as i32)
                                    < ((*team_form_data).TeamMaxSpeed[(team) as usize] as i32))
                                {
                                    (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                        (*(*obj).Class).MaxSpeed;
                                    (*team_form_data).TeamSpeed[(team) as usize] =
                                        (*(*obj).Class).Speed;
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_71,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_71,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = 255;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                                (unsafe {
                                    ObjectClass::Mark(&raw mut (*obj) as *mut ObjectClass, MarkType_MARK_CHANGE)
                                });
                                let mut xc: i64 = ((unsafe {
                                    Cell_X_22(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                let mut yc: i64 = ((unsafe {
                                    Cell_Y_23(
                                        (unsafe {
                                            Coord_Cell_26(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*obj) as *const ObjectClass)
                                                }),
                                            )
                                        }),
                                    )
                                }) as i64);
                                if ((xc) < (minx)) {
                                    minx = xc;
                                }
                                if ((xc) > (maxx)) {
                                    maxx = xc;
                                }
                                if ((yc) < (miny)) {
                                    miny = yc;
                                }
                                if ((yc) > (maxy)) {
                                    maxy = yc;
                                }
                                if (((*(*obj).Class).MaxSpeed as i32)
                                    < ((*team_form_data).TeamMaxSpeed[(team) as usize] as i32))
                                {
                                    (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                        (*(*obj).Class).MaxSpeed;
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_72,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_72,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = 255;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                                (unsafe {
                                    ObjectClass::Mark(&raw mut (*obj) as *mut ObjectClass, MarkType_MARK_CHANGE)
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_69)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_69,
                                )),
                                index,
                            )
                        });
                        if ((((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl))
                            && (((*obj).Group) == (team)))
                            && (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) })
                        {
                            (*obj).XFormOffset = {
                                (*obj).YFormOffset = -2147483648_i32;
                                (*obj).YFormOffset
                            };
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_71,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_71,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && ((*(*obj).House).IsPlayerControl)
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = 255;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                            }
                            if (((*obj).Group) == (team))
                                && (unsafe {
                                    ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass)
                                })
                            {
                                (*obj).XFormOffset = {
                                    (*obj).YFormOffset = -2147483648_i32;
                                    (*obj).YFormOffset
                                };
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) = true;
}
pub unsafe fn Handle_View_163(mut view: i32, mut action: i32) {
    if (((view as u32) as usize)
        < ((::std::mem::size_of::<[u64; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<u64>() as usize))))
    {
        if ((action) == (0)) {
            (unsafe {
                DisplayClass::Set_Tactical_Position(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    (unsafe {
                        Coord_Whole_28(
                            (unsafe {
                                Cell_Coord_27(
                                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_83))
                                        .Views[(view) as usize])
                                        .wrapping_sub(((((128) * (4)) * (2)) as u64)))
                                    .wrapping_sub((((5) * (2)) as u64)))
                                        as i16),
                                )
                            }),
                        )
                    }),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                    true,
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_83)).Views[(view) as usize] =
                (((((unsafe {
                    Coord_Cell_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)).TacticalCoord,
                    )
                }) as i32)
                    + (((128) * (4)) * (2)))
                    + ((5) * (2))) as u64);
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _CD_Volume_Label_230_SyncCell<T>(T);
impl<T> std::ops::Deref for _CD_Volume_Label_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _CD_Volume_Label_230_SyncCell<T> {}
unsafe impl<T> Send for _CD_Volume_Label_230_SyncCell<T> {}

unsafe fn __static_init__CD_Volume_Label_230() -> _CD_Volume_Label_230_SyncCell<[*mut c_char; 4]> {
    _CD_Volume_Label_230_SyncCell(unsafe { 
        [
            (c"CD1".as_ptr()).cast_mut(),
            (c"CD2".as_ptr()).cast_mut(),
            (c"CD3".as_ptr()).cast_mut(),
            (c"CD4".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _CD_Volume_Label_230: std::sync::OnceLock<_CD_Volume_Label_230_SyncCell<[*mut c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _CD_Volume_Label_230_get() -> &'static [*mut c_char; 4] {
    &_CD_Volume_Label_230.get_or_init(|| unsafe { __static_init__CD_Volume_Label_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _CD_Volume_Label_230_get_mut() -> &'static mut [*mut c_char; 4] {
    let cell = _CD_Volume_Label_230.get_or_init(|| unsafe { __static_init__CD_Volume_Label_230() });
    &mut (*(cell as *const _CD_Volume_Label_230_SyncCell<[*mut c_char; 4]> as *mut _CD_Volume_Label_230_SyncCell<[*mut c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Num_Volumes_231_SyncCell<T>(T);
impl<T> std::ops::Deref for _Num_Volumes_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Num_Volumes_231_SyncCell<T> {}
unsafe impl<T> Send for _Num_Volumes_231_SyncCell<T> {}

unsafe fn __static_init__Num_Volumes_231() -> _Num_Volumes_231_SyncCell<i32> {
    _Num_Volumes_231_SyncCell(unsafe { 
    (((::std::mem::size_of::<[*mut c_char; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<*mut c_char>() as usize))) as i32)

    })
}

/// The static, initialised exactly once.
pub static _Num_Volumes_231: std::sync::OnceLock<_Num_Volumes_231_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Num_Volumes_231_get() -> &'static i32 {
    &_Num_Volumes_231.get_or_init(|| unsafe { __static_init__Num_Volumes_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Num_Volumes_231_get_mut() -> &'static mut i32 {
    let cell = _Num_Volumes_231.get_or_init(|| unsafe { __static_init__Num_Volumes_231() });
    &mut (*(cell as *const _Num_Volumes_231_SyncCell<i32> as *mut _Num_Volumes_231_SyncCell<i32>)).0
}
pub unsafe fn Get_CD_Index_232(mut cd_drive: i32, mut timeout: i32) -> i32 {
    let mut volume_name: [c_char; 128] = [(0 as c_char); 128];
    let mut buffer: [c_char; 128] = [(0 as c_char); 128];
    let mut filename_length: u32 = 0_u32;
    let mut misc_dword: u32 = 0_u32;
    let mut count: i32 = 0;
    let mut timer: CountDownTimerClass = std::mem::zeroed();
    (unsafe { CountDownTimerClass::Set(&raw mut timer, timeout) });
    'loop_: while true {
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%c:\\".as_ptr(),
                Box::new([((('A' as c_char) as i32) + (cd_drive)).into()]),
            )
        });
        if ((unsafe {
            let _volume_name: *mut c_char =
                (&mut volume_name[(0) as usize] as *mut c_char);
            let _size: u64 = (::std::mem::size_of::<[c_char; 128]>() as u64);
            GetVolumeInformation_233(
                (buffer.as_mut_ptr() as *const c_char),
                _volume_name,
                _size,
                std::ptr::null_mut(),
                ((&mut filename_length as *mut u32) as *mut u64),
                ((&mut misc_dword as *mut u32) as *mut u64),
                std::ptr::null_mut(),
                0_u64,
            )
        }) != 0)
        {
            (unsafe {
                cnc_sprintf(
                    buffer.as_mut_ptr(),
                    c"%c:\\main.mix".as_ptr(),
                    Box::new([((('A' as c_char) as i32) + (cd_drive)).into()]),
                )
            });
            let mut handle: *mut c_void = (unsafe {
                CreateFile_234(
                    (buffer.as_mut_ptr()).cast_const(),
                    2147483648_u64,
                    1_u64,
                    std::ptr::null_mut(),
                    3_u64,
                    128_u64,
                    std::ptr::null_mut(),
                )
            });
            if ((handle) != (-1_i32 as *mut c_void)) {
                (unsafe { CloseHandle_235(handle) });
                {
                    let mut i: i32 = 0;
                    'loop__15: while ((i)
                        < (*_Num_Volumes_231_get_mut()))
                    {
                        'for_body: {
                            if !((unsafe {
                                stricmp_0(
                                    ((*_CD_Volume_Label_230_get_mut())[(i) as usize])
                                        .cast_const(),
                                    (volume_name.as_mut_ptr()).cast_const(),
                                )
                            }) != 0)
                            {
                                return (i);
                            }
                        }
                        i.postfix_inc();
                    }
                }
            } else {
                if !(count != 0) {
                    count.postfix_inc();
                } else {
                    return -1_i32;
                }
            }
        } else {
            if !((unsafe { CountDownTimerClass::Time(&raw mut timer) }) != 0) {
                return -1_i32;
            }
            let mut val: i32 = ((unsafe { GetLastError_236() }) as i32);
            if ((val) != (21)) {
                return -1_i32;
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Force_CD_Available_237(mut cd: i32) -> bool {
    if ((*_last_238_get_mut()) != (cd)) || ((cd) == (1000)) {
        if ((cd) != (1000)) {
            (*_last_238_get_mut()) = cd;
        }
        (unsafe {
            ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_80)))
        });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_130)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_130));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_130)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_131)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_131));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_131)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_132)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_132));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_132)) = std::ptr::null_mut();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_132)) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"MAIN.MIX".as_ptr(),
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_128))
                    as *mut i32) as *mut c_void),
            );
            __p as *mut MixFileClass
        };
        assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_132)).is_null()));
        if {
            let mut __tmp_4: CCFileClass = std::mem::zeroed();
            (unsafe {
                CCFileClass::Is_Available(
                    &(*{
                        CCFileClass::construct_1(&raw mut __tmp_4, c"MOVIES1.MIX".as_ptr());
                        &mut __tmp_4
                    }),
                )
            })
        } {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129)) = {
                let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                MFCD::construct(
                    __p,
                    c"MOVIES1.MIX".as_ptr(),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_128))
                        as *mut i32) as *mut c_void),
                );
            __p as *mut MixFileClass
            };
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129)) = {
                let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                MFCD::construct(
                    __p,
                    c"MOVIES2.MIX".as_ptr(),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_128))
                        as *mut i32) as *mut c_void),
                );
            __p as *mut MixFileClass
            };
        }
        assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_129)).is_null()));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_130)) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"GENERAL.MIX".as_ptr(),
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_128))
                    as *mut i32) as *mut c_void),
            );
            __p as *mut MixFileClass
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_131)) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"SCORES.MIX".as_ptr(),
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_128))
                    as *mut i32) as *mut c_void),
            );
            __p as *mut MixFileClass
        };
    }
    return true;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _last_238_SyncCell<T>(T);
impl<T> std::ops::Deref for _last_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _last_238_SyncCell<T> {}
unsafe impl<T> Send for _last_238_SyncCell<T> {}

unsafe fn __static_init__last_238() -> _last_238_SyncCell<i32> {
    _last_238_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static _last_238: std::sync::OnceLock<_last_238_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _last_238_get() -> &'static i32 {
    &_last_238.get_or_init(|| unsafe { __static_init__last_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _last_238_get_mut() -> &'static mut i32 {
    let cell = _last_238.get_or_init(|| unsafe { __static_init__last_238() });
    &mut (*(cell as *const _last_238_SyncCell<i32> as *mut _last_238_SyncCell<i32>)).0
}
pub unsafe fn Disk_Space_Available_239() -> u64 {
    return 2147483647_u64;
}
pub unsafe fn Do_Record_Playback_188() {
    let mut count: i32 = 0_i32;
    let mut tgt: i64 = 0_i64;
    let mut i: i32 = 0_i32;
    let mut coord: u64 = 0_u64;
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut sum: u64 = 0_u64;
    let mut sum2: u64 = 0_u64;
    let mut ltgt: u64 = 0_u64;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Record {
        (unsafe {
            let _arg0: *const c_void = ((&mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut Map_79,
            ))
            .DesiredTacticalCoord as *mut u64)
                as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        count = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67)),
            )
        });
        (unsafe {
            let _arg0: *const c_void = ((&mut count as *mut i32) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        sum = 0_u64;
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                ltgt = ((unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                }) as u64);
                sum = (sum).wrapping_add(ltgt);
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arg0: *const c_void = ((&mut sum as *mut u64) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                tgt = (unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_67,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                });
                (unsafe {
                    let _arg0: *const c_void =
                        ((&mut tgt as *mut i64) as *const c_void);
                    let _arg1: i32 = (::std::mem::size_of::<i64>() as i32);
                    CCFileClass::Write(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                            .RecordFile,
                        _arg0,
                        _arg1,
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*TeamEvent_142_get_mut())
                    as *mut c_char) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*TeamNumber_143_get_mut())
                    as *mut c_char) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*FormationEvent_144_get_mut())
                    as *mut c_char) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93)).as_mut_ptr()
                    as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<[TeamFormDataStruct; 20]>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_133))
                    as *mut u64) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormSpeed_134))
                    as *mut SpeedType) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<SpeedType>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *const c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMaxSpeed_135))
                    as *mut SpeedType) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<SpeedType>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (*TeamEvent_142_get_mut()) = (0 as c_char);
        (*TeamNumber_143_get_mut()) = (0 as c_char);
        (*FormationEvent_144_get_mut()) = (0 as c_char);
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Play {
        if (((unsafe {
            let _arg0: *mut c_void = ((&mut coord as *mut u64) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<u64>()))
        {
            if ((coord)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)).DesiredTacticalCoord))
            {
                (unsafe {
                    DisplayClass::Set_Tactical_Position(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)),
                        coord,
                    )
                });
            }
        }
        if (((unsafe {
            let _arg0: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<i32>()))
        {
            sum = 0_u64;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_67,
                        )),
                    )
                }))
            {
                'for_body: {
                    ltgt = ((unsafe {
                        ObjectClass::As_Target(
                            &raw const (*(unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_67,
                                    )),
                                    i,
                                )
                            })
                            .cast_const()),
                        )
                    }) as u64);
                    sum = (sum).wrapping_add(ltgt);
                }
                i.postfix_inc();
            }
            (unsafe {
                let _arg0: *mut c_void = ((&mut sum2 as *mut u64) as *mut c_void);
                let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
                CCFileClass::Read(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                        .RecordFile,
                    _arg0,
                    _arg1,
                )
            });
            if ((sum2) != (sum)) {
                (unsafe { Unselect_All_159() });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) = true;
            i = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    if (((unsafe {
                        let _arg0: *mut c_void =
                            ((&mut tgt as *mut i64) as *mut c_void);
                        let _arg1: i32 = (::std::mem::size_of::<i64>() as i32);
                        CCFileClass::Read(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75))
                                .RecordFile,
                            _arg0,
                            _arg1,
                        )
                    }) as usize)
                        == (::std::mem::size_of::<i64>()))
                    {
                        obj = (unsafe { As_Object_240(tgt) });
                        if (!(obj).is_null()) && ((sum2) != (sum)) {
                            (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) =
                                false;
                        }
                    }
                }
                i.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111)) = true;
        }
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*TeamEvent_142_get_mut())
                    as *mut c_char) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*TeamNumber_143_get_mut())
                    as *mut c_char) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*FormationEvent_144_get_mut())
                    as *mut c_char) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<c_char>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        if ((*TeamEvent_142_get_mut()) != 0) {
            (unsafe {
                Handle_Team_162(
                    ((*TeamNumber_143_get_mut()) as i32),
                    (((*TeamEvent_142_get_mut()) as i32)
                        - (1)),
                )
            });
        }
        if ((*FormationEvent_144_get_mut()) != 0) {
            (unsafe { Toggle_Formation_160() });
        }
        (unsafe {
            let _arg0: *mut c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_93)).as_mut_ptr()
                    as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<[TeamFormDataStruct; 20]>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_133))
                    as *mut u64) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormSpeed_134))
                    as *mut SpeedType) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<SpeedType>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            let _arg0: *mut c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMaxSpeed_135))
                    as *mut SpeedType) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<SpeedType>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).RecordFile,
                _arg0,
                _arg1,
            )
        });
        (unsafe {
            DisplayClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_79)))
        });
    }
}
pub unsafe fn Hires_Load_241(mut name: *mut c_char) -> *mut c_void {
    let mut filename: [c_char; 30] = [(0 as c_char); 30];
    let mut length: i32 = 0_i32;
    let mut return_ptr: *mut c_void = std::ptr::null_mut();
    (unsafe {
        cnc_sprintf(
            filename.as_mut_ptr(),
            c"H%s".as_ptr(),
            Box::new([cnc_conquer_crt_str(name as *const c_char)]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (filename.as_mut_ptr()).cast_const());
    if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
        length = (unsafe { CCFileClass::Size(&raw mut file) });
        return_ptr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(length as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        (unsafe { CCFileClass::Read(&raw mut file, return_ptr, length) });
        return (return_ptr);
    } else {
        return std::ptr::null_mut();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Crate_From_Name_242(mut name: *const c_char) -> CrateType {
    if !((name).is_null()) {
        {
            let mut crate_: CrateType = CrateType_CRATE_FIRST;
            'loop_: while ((crate_ as i32) < (CrateType_CRATE_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_0(
                            name,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateNames_138))
                                [(crate_) as usize],
                        )
                    }) == (0))
                    {
                        return (crate_);
                    }
                }
                (unsafe {
                    let _c: *mut CrateType = &mut crate_;
                    operator_post_inc_11(_c, 0)
                });
            }
        }
    }
    return (CrateType_CRATE_MONEY);
}
pub unsafe fn Owner_From_Name_243(mut text: *const c_char) -> i32 {
    let mut ownable: i32 = 0;
    if ((unsafe { stricmp_0(text, c"soviet".as_ptr()) }) == (0)) {
        ownable = ((ownable as i64)
            | ((((1_i64) << (HousesType_HOUSE_USSR as i32))
                | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                | ((1_i64) << (HousesType_HOUSE_BAD as i32)))) as i32;
    } else {
        if ((unsafe { stricmp_0(text, c"allies".as_ptr()) }) == (0))
            || ((unsafe { stricmp_0(text, c"allied".as_ptr()) }) == (0))
        {
            ownable = ((ownable as i64)
                | ((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))) as i32;
        } else {
            let mut h: HousesType = (unsafe { HouseTypeClass::From_Name(text) });
            if ((h as i32) != (HousesType_HOUSE_NONE as i32))
                && (((h as i32) < (HousesType_HOUSE_MULTI1 as i32))
                    || ((h as i32) > (HousesType_HOUSE_MULTI8 as i32)))
            {
                ownable |= ((1) << (h as i32));
            }
        }
    }
    return (ownable);
}
pub unsafe fn Shake_The_Screen_244(mut shakes: i32, mut house: HousesType) {
    {
        let mut h: c_char = (HousesType_HOUSE_FIRST as c_char);
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                if ((house as i32) != (HousesType_HOUSE_NONE as i32))
                    && ((h as i32) != (house as i32))
                {
                    break 'for_body;
                }
                let mut hptr: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((h) as HousesType)) });
                if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                    (*hptr).ScreenShakeTime = {
                        let mut __v: CDTimerClass_FrameTimerClass_ =
                            std::mem::zeroed();
                        CDTimerClass_FrameTimerClass_::construct_1(
                            &raw mut __v,
                            ((unsafe {
                                CDTimerClass_FrameTimerClass_::operator_add(
                                    &raw const (*hptr).ScreenShakeTime,
                                    shakes,
                                )
                            }) + (shakes)),
                        );
                        __v
                    };
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::Start(&raw mut (*hptr).ScreenShakeTime)
                    });
                }
            }
            h.prefix_inc();
        }
    }
}
pub unsafe fn List_Copy_245(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
    if ((dest).is_null()) || ((dest).is_null()) {
        return;
    }
    'loop_: while ((len) > (0)) {
        (*dest) = (*source);
        if (((*dest) as i32) == (32767)) {
            break;
        }
        dest.postfix_inc();
        source.postfix_inc();
        len.postfix_dec();
    }
}
pub unsafe fn Game_Registry_Key_246() -> *const c_char {
    return ((*szKey_247_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct szKey_247_SyncCell<T>(T);
impl<T> std::ops::Deref for szKey_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for szKey_247_SyncCell<T> {}
unsafe impl<T> Send for szKey_247_SyncCell<T> {}

unsafe fn __static_init_szKey_247() -> szKey_247_SyncCell<[c_char; 47]> {
    szKey_247_SyncCell(unsafe { 
        std::mem::transmute(*b"SOFTWARE\\Westwood\\Red Alert Windows 95 Edition\0")
    
    })
}

/// The static, initialised exactly once.
pub static szKey_247: std::sync::OnceLock<szKey_247_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn szKey_247_get() -> &'static [c_char; 47] {
    &szKey_247.get_or_init(|| unsafe { __static_init_szKey_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn szKey_247_get_mut() -> &'static mut [c_char; 47] {
    let cell = szKey_247.get_or_init(|| unsafe { __static_init_szKey_247() });
    &mut (*(cell as *const szKey_247_SyncCell<[c_char; 47]> as *mut szKey_247_SyncCell<[c_char; 47]>)).0
}
pub unsafe fn Is_Counterstrike_Installed_248() -> bool {
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {
    *SHAPE_NORMAL_13_get();
    *SHAPE_WIN_REL_14_get();
    *SHAPE_CENTER_15_get();
    *SHAPE_FADING_16_get();
    *SHAPE_PREDATOR_17_get();
    *SHAPE_GHOST_18_get();
    *MOUSE_NORMAL_19_get();
    *UseOldShapeDraw_140_get();
    *TeamEvent_142_get();
    *TeamNumber_143_get();
    *FormationEvent_144_get();
    *InterpolatedPalettes_195_get();
    *PalettesRead_196_get();
    *PaletteCounter_197_get();
    *_CD_Volume_Label_230_get();
    *_Num_Volumes_231_get();
}
// ---- globals storage, tables, stub-TU free functions (patch-restored) ----
pub static mut CNC_InitGame_Result: i32 = 1;
pub static mut CNC_SelectGame_Count: i32 = 0;
pub static mut CNC_Rec_GlyphDebug_Plain: i32 = 0;
pub static mut CNC_Rec_PlayMovieGlyphX_Plain: i32 = 0;
pub static mut CNC_Rec_QueueAI_Plain: i32 = 0;
pub static mut CNC_Rec_SoundCallback_Plain: i32 = 0;
pub static mut CNC_Rec_SpeakAI_Plain: i32 = 0;
pub static mut CNC_Rec_DLLDraw_Plain: i32 = 0;
pub static mut CNC_Rec_MonoCursor_Plain: i32 = 0;
pub static mut CNC_Rec_Bench_Plain: i32 = 0;
pub static mut CNC_HouseTypeTable_Rust: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
macro_rules! cnc_lazy_zeroed { ($name:ident, $t:ty) => {
    pub static mut $name: std::cell::LazyCell<$t> =
        std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<$t>() });
} }
cnc_lazy_zeroed!(AllowVoice_111, bool);
cnc_lazy_zeroed!(BlackColor_58, RGBClass);
cnc_lazy_zeroed!(BlackPalette_57, PaletteClass);
cnc_lazy_zeroed!(Buildings_68, BuildingHeap);
cnc_lazy_zeroed!(CNC_AircraftTypeTable_65, [AircraftTypeClass; 7]);
cnc_lazy_zeroed!(CNC_BuildingTypeTable_63, [BuildingTypeClass; 44]);
cnc_lazy_zeroed!(CNC_InfantryTypeTable_64, [InfantryTypeClass; 24]);
cnc_lazy_zeroed!(CNC_Rec_CenterMap_31, i32);
cnc_lazy_zeroed!(CNC_Rec_FlagRedraw_32, i32);
cnc_lazy_zeroed!(CNC_Rec_HelpText_34, i32);
cnc_lazy_zeroed!(CNC_Rec_Mark_52, i32);
cnc_lazy_zeroed!(CNC_Rec_MouseErase_47, i32);
cnc_lazy_zeroed!(CNC_Rec_OutListAdd_33, i32);
cnc_lazy_zeroed!(CNC_Rec_PaletteSet_36, i32);
cnc_lazy_zeroed!(CNC_Rec_PrevNext_51, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordRead_43, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordWrite_42, i32);
cnc_lazy_zeroed!(CNC_Rec_ScrollMap_35, i32);
cnc_lazy_zeroed!(CNC_Rec_Select_29, i32);
cnc_lazy_zeroed!(CNC_Rec_SelectThese_49, i32);
cnc_lazy_zeroed!(CNC_Rec_SetTactical_48, i32);
cnc_lazy_zeroed!(CNC_Rec_SidebarScroll_50, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeAI_38, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeStop_37, i32);
cnc_lazy_zeroed!(CNC_Rec_Unselect_30, i32);
cnc_lazy_zeroed!(CNC_HouseTable_60, [HouseClass; 20]);
cnc_lazy_zeroed!(CNC_UnitTypeTable_61, [UnitTypeClass; 14]);
cnc_lazy_zeroed!(CNC_VesselTypeTable_62, [VesselTypeClass; 5]);
cnc_lazy_zeroed!(ChronalVortex_84, VortexClass);
cnc_lazy_zeroed!(ConnectionLost_119, bool);
cnc_lazy_zeroed!(CurrentObject_67, ObjectVector);
cnc_lazy_zeroed!(DDEServer_85, DDEClass);
cnc_lazy_zeroed!(Debug_Check_Map_114, bool);
cnc_lazy_zeroed!(Debug_Flag_112, bool);
cnc_lazy_zeroed!(Debug_Map_113, bool);
cnc_lazy_zeroed!(Debug_Rotate_115, bool);
cnc_lazy_zeroed!(Debug_Trap_Check_Heap_116, bool);
cnc_lazy_zeroed!(FadingShade_78, *const c_void);
cnc_lazy_zeroed!(FastKey_128, i32);
cnc_lazy_zeroed!(FormMaxSpeed_135, SpeedType);
cnc_lazy_zeroed!(FormMove_133, u64);
cnc_lazy_zeroed!(FormSpeed_134, SpeedType);
cnc_lazy_zeroed!(Frame_123, u64);
cnc_lazy_zeroed!(FrameTimer_125, i32);
cnc_lazy_zeroed!(GamePalette_55, PaletteClass);
cnc_lazy_zeroed!(GameStatisticsPacketSent_117, bool);
cnc_lazy_zeroed!(GeneralMix_130, *mut MixFileClass);
cnc_lazy_zeroed!(HidPage_96, GraphicBufferClass);
cnc_lazy_zeroed!(HiddenPage_97, GraphicBufferClass);
cnc_lazy_zeroed!(InGamePalette_56, PaletteClass);
cnc_lazy_zeroed!(Infantry_71, InfantryHeap);
cnc_lazy_zeroed!(Aircraft_72, AircraftHeap);
cnc_lazy_zeroed!(Ipx_88, IPXManagerClass);
cnc_lazy_zeroed!(IsVQ640_121, bool);
cnc_lazy_zeroed!(Keyboard_89, *mut WWKeyboardClass);
cnc_lazy_zeroed!(Layer_76, [LayerClass; 4]);
cnc_lazy_zeroed!(LogicPage_95, *mut GraphicBufferClass);
cnc_lazy_zeroed!(Logic_91, LogicClass);
cnc_lazy_zeroed!(MainMix_132, *mut MixFileClass);
cnc_lazy_zeroed!(Map_79, DisplayClass);
cnc_lazy_zeroed!(MoviesMix_129, *mut MixFileClass);
cnc_lazy_zeroed!(Options_81, OptionsClass);
cnc_lazy_zeroed!(OutList_73, EventVector);
cnc_lazy_zeroed!(PacketLater_118, *mut c_void);
cnc_lazy_zeroed!(PlayerLoses_108, bool);
cnc_lazy_zeroed!(PlayerPtr_94, *mut HouseClass);
cnc_lazy_zeroed!(PlayerRestarts_109, bool);
cnc_lazy_zeroed!(PlayerWins_107, bool);
cnc_lazy_zeroed!(RunningAsDLL_103, bool);
cnc_lazy_zeroed!(SampleType_122, i32);
cnc_lazy_zeroed!(Scen_83, ScenarioClass);
cnc_lazy_zeroed!(ScenarioInit_104, i32);
cnc_lazy_zeroed!(Score_92, ScoreClass);
cnc_lazy_zeroed!(ScoreMix_131, *mut MixFileClass);
cnc_lazy_zeroed!(Session_75, SessionClass);
cnc_lazy_zeroed!(SpareTicks_126, i32);
cnc_lazy_zeroed!(SpawnedFromWChat_120, bool);
cnc_lazy_zeroed!(Special_82, SpecialClass);
cnc_lazy_zeroed!(SpecialDialog_127, SpecialDialogType);
cnc_lazy_zeroed!(SpecialGhost_77, *const c_void);
cnc_lazy_zeroed!(SysMemPage_99, GraphicBufferClass);
cnc_lazy_zeroed!(TeamFormData_93, [TeamFormDataStruct; 20]);
cnc_lazy_zeroed!(Theme_80, ThemeClass);
cnc_lazy_zeroed!(TickCount_124, u64);
cnc_lazy_zeroed!(TimeQuake_110, bool);
cnc_lazy_zeroed!(Units_69, UnitHeap);
cnc_lazy_zeroed!(VQ640_100, GraphicBufferClass);
cnc_lazy_zeroed!(Vessels_70, VesselHeap);
cnc_lazy_zeroed!(VisiblePage_98, GraphicBufferClass);
cnc_lazy_zeroed!(WWMouse_90, *mut WWMouseClass);
cnc_lazy_zeroed!(WindowList_102, [[i32; 4]; 9]);
cnc_lazy_zeroed!(Winsock_86, TcpipManagerClass);
cnc_lazy_zeroed!(_ShapeBuffer_101, *mut u8);
pub static mut GameActive_105: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameInFocus_106: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut SourceName_137: std::cell::LazyCell<[*const c_char; 5]> = std::cell::LazyCell::new(|| [
    b"North\0".as_ptr() as *const c_char, b"East\0".as_ptr() as *const c_char,
    b"South\0".as_ptr() as *const c_char, b"West\0".as_ptr() as *const c_char,
    b"Air\0".as_ptr() as *const c_char,
]);
pub static mut CrateNames_138: std::cell::LazyCell<[*const c_char; 18]> = std::cell::LazyCell::new(|| [
    b"Money\0".as_ptr() as *const c_char, b"Unit\0".as_ptr() as *const c_char,
    b"ParaBomb\0".as_ptr() as *const c_char, b"HealBase\0".as_ptr() as *const c_char,
    b"Cloak\0".as_ptr() as *const c_char, b"Explosion\0".as_ptr() as *const c_char,
    b"Napalm\0".as_ptr() as *const c_char, b"Squad\0".as_ptr() as *const c_char,
    b"Darkness\0".as_ptr() as *const c_char, b"Reveal\0".as_ptr() as *const c_char,
    b"Sonar\0".as_ptr() as *const c_char, b"Armor\0".as_ptr() as *const c_char,
    b"Speed\0".as_ptr() as *const c_char, b"Firepower\0".as_ptr() as *const c_char,
    b"ICBM\0".as_ptr() as *const c_char, b"TimeQuake\0".as_ptr() as *const c_char,
    b"Invulnerability\0".as_ptr() as *const c_char, b"ChronalVortex\0".as_ptr() as *const c_char,
]);
pub static mut Theaters_136: std::cell::LazyCell<[TheaterDataType; 3]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: b"TEMPERATE\0".as_ptr() as *const c_char, Root: b"TEMPERAT\0".as_ptr() as *const c_char, Suffix: b"TEM\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"SNOW\0".as_ptr() as *const c_char, Root: b"SNOW\0".as_ptr() as *const c_char, Suffix: b"SNO\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"INTERIOR\0".as_ptr() as *const c_char, Root: b"INTERIOR\0".as_ptr() as *const c_char, Suffix: b"INT\0".as_ptr() as *const c_char },
]);
pub static mut VQName_139: std::cell::LazyCell<[*const c_char; 124]> = std::cell::LazyCell::new(|| [
        b"AAGUN\0".as_ptr() as *const c_char,
        b"MIG\0".as_ptr() as *const c_char,
        b"SFROZEN\0".as_ptr() as *const c_char,
        b"AIRFIELD\0".as_ptr() as *const c_char,
        b"BATTLE\0".as_ptr() as *const c_char,
        b"BMAP\0".as_ptr() as *const c_char,
        b"BOMBRUN\0".as_ptr() as *const c_char,
        b"DPTHCHRG\0".as_ptr() as *const c_char,
        b"GRVESTNE\0".as_ptr() as *const c_char,
        b"MONTPASS\0".as_ptr() as *const c_char,
        b"MTNKFACT\0".as_ptr() as *const c_char,
        b"CRONTEST\0".as_ptr() as *const c_char,
        b"OILDRUM\0".as_ptr() as *const c_char,
        b"ALLIEND\0".as_ptr() as *const c_char,
        b"RADRRAID\0".as_ptr() as *const c_char,
        b"SHIPYARD\0".as_ptr() as *const c_char,
        b"SHORBOMB\0".as_ptr() as *const c_char,
        b"SITDUCK\0".as_ptr() as *const c_char,
        b"SLNTSRVC\0".as_ptr() as *const c_char,
        b"SNOWBASE\0".as_ptr() as *const c_char,
        b"EXECUTE\0".as_ptr() as *const c_char,
        b"REDINTRO\0".as_ptr() as *const c_char,
        b"NUKESTOK\0".as_ptr() as *const c_char,
        b"V2ROCKET\0".as_ptr() as *const c_char,
        b"SEARCH\0".as_ptr() as *const c_char,
        b"BINOC\0".as_ptr() as *const c_char,
        b"ELEVATOR\0".as_ptr() as *const c_char,
        b"FROZEN\0".as_ptr() as *const c_char,
        b"MCV\0".as_ptr() as *const c_char,
        b"SHIPSINK\0".as_ptr() as *const c_char,
        b"SOVMCV\0".as_ptr() as *const c_char,
        b"TRINITY\0".as_ptr() as *const c_char,
        b"ALLYMORF\0".as_ptr() as *const c_char,
        b"APCESCPE\0".as_ptr() as *const c_char,
        b"BRDGTILT\0".as_ptr() as *const c_char,
        b"CRONFAIL\0".as_ptr() as *const c_char,
        b"STRAFE\0".as_ptr() as *const c_char,
        b"DESTROYR\0".as_ptr() as *const c_char,
        b"DOUBLE\0".as_ptr() as *const c_char,
        b"FLARE\0".as_ptr() as *const c_char,
        b"SNSTRAFE\0".as_ptr() as *const c_char,
        b"LANDING\0".as_ptr() as *const c_char,
        b"ONTHPRWL\0".as_ptr() as *const c_char,
        b"OVERRUN\0".as_ptr() as *const c_char,
        b"SNOWBOMB\0".as_ptr() as *const c_char,
        b"SOVCEMET\0".as_ptr() as *const c_char,
        b"TAKE_OFF\0".as_ptr() as *const c_char,
        b"TESLA\0".as_ptr() as *const c_char,
        b"SOVIET8\0".as_ptr() as *const c_char,
        b"SPOTTER\0".as_ptr() as *const c_char,
        b"ALLY1\0".as_ptr() as *const c_char,
        b"ALLY2\0".as_ptr() as *const c_char,
        b"ALLY4\0".as_ptr() as *const c_char,
        b"SOVFINAL\0".as_ptr() as *const c_char,
        b"ASSESS\0".as_ptr() as *const c_char,
        b"SOVIET10\0".as_ptr() as *const c_char,
        b"DUD\0".as_ptr() as *const c_char,
        b"MCV_LAND\0".as_ptr() as *const c_char,
        b"MCVBRDGE\0".as_ptr() as *const c_char,
        b"PERISCOP\0".as_ptr() as *const c_char,
        b"SHORBOM1\0".as_ptr() as *const c_char,
        b"SHORBOM2\0".as_ptr() as *const c_char,
        b"SOVBATL\0".as_ptr() as *const c_char,
        b"SOVTSTAR\0".as_ptr() as *const c_char,
        b"AFTRMATH\0".as_ptr() as *const c_char,
        b"SOVIET11\0".as_ptr() as *const c_char,
        b"MASASSLT\0".as_ptr() as *const c_char,
        b"ENGLISH\0".as_ptr() as *const c_char,
        b"SOVIET1\0".as_ptr() as *const c_char,
        b"SOVIET2\0".as_ptr() as *const c_char,
        b"SOVIET3\0".as_ptr() as *const c_char,
        b"SOVIET4\0".as_ptr() as *const c_char,
        b"SOVIET5\0".as_ptr() as *const c_char,
        b"SOVIET6\0".as_ptr() as *const c_char,
        b"SOVIET7\0".as_ptr() as *const c_char,
        b"PROLOG\0".as_ptr() as *const c_char,
        b"AVERTED\0".as_ptr() as *const c_char,
        b"COUNTDWN\0".as_ptr() as *const c_char,
        b"MOVINGIN\0".as_ptr() as *const c_char,
        b"ALLY10\0".as_ptr() as *const c_char,
        b"ALLY12\0".as_ptr() as *const c_char,
        b"ALLY5\0".as_ptr() as *const c_char,
        b"ALLY6\0".as_ptr() as *const c_char,
        b"ALLY8\0".as_ptr() as *const c_char,
        b"TANYA1\0".as_ptr() as *const c_char,
        b"TANYA2\0".as_ptr() as *const c_char,
        b"ALLY10B\0".as_ptr() as *const c_char,
        b"ALLY11\0".as_ptr() as *const c_char,
        b"ALLY14\0".as_ptr() as *const c_char,
        b"ALLY9\0".as_ptr() as *const c_char,
        b"SPY\0".as_ptr() as *const c_char,
        b"TOOFAR\0".as_ptr() as *const c_char,
        b"SOVIET12\0".as_ptr() as *const c_char,
        b"SOVIET13\0".as_ptr() as *const c_char,
        b"SOVIET9\0".as_ptr() as *const c_char,
        b"BEACHEAD\0".as_ptr() as *const c_char,
        b"SOVIET14\0".as_ptr() as *const c_char,
        b"SIZZLE\0".as_ptr() as *const c_char,
        b"SIZZLE2\0".as_ptr() as *const c_char,
        b"ANTEND\0".as_ptr() as *const c_char,
        b"ANTINTRO\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED1\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED2\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED3\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED4\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED5\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED6\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED7\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED8\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED9\0".as_ptr() as *const c_char,
        b"RETALIATION_ALLIED10\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET1\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET2\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET3\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET4\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET5\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET6\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET7\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET8\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET9\0".as_ptr() as *const c_char,
        b"RETALIATION_SOVIET10\0".as_ptr() as *const c_char,
        b"RETALIATION_WINA\0".as_ptr() as *const c_char,
        b"RETALIATION_WINS\0".as_ptr() as *const c_char,
        b"RETALIATION_ANTS\0".as_ptr() as *const c_char
]);
pub unsafe fn cnc_conquer_tables_init() {
    let units = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_61);
    for i in 0..14 { (*units)[i].IType = i as i32; (*units)[i].IRTTI = RTTIType_RTTI_UNITTYPE; (*units)[i].Type = i as UnitType; }
    let vessels = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VesselTypeTable_62);
    for i in 0..5 { (*vessels)[i].IType = i as i32; (*vessels)[i].IRTTI = RTTIType_RTTI_VESSELTYPE; (*vessels)[i].Type = i as VesselType; }
    let buildings = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_63);
    for i in 0..44 { (*buildings)[i].IType = i as i32; (*buildings)[i].IRTTI = RTTIType_RTTI_BUILDINGTYPE; (*buildings)[i].Type = i as StructType; }
    let infantry = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_64);
    for i in 0..24 { (*infantry)[i].IType = i as i32; (*infantry)[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; (*infantry)[i].Type = i as InfantryType; }
    let aircraft = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_65);
    for i in 0..7 { (*aircraft)[i].IType = i as i32; (*aircraft)[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; (*aircraft)[i].Type = i as AircraftType; }
    let htypes = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypeTable_Rust);
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_60);
    for i in 0..20 {
        (*htypes)[i].House = i as HousesType;
        (*houses)[i].Class = &raw mut (*htypes)[i];
    }
    let allow = std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_111);
    *allow = true;
}
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if name.is_null() { return HousesType_HOUSE_NONE; }
        let names: [&[u8]; 20] = [b"Spain\0", b"Greece\0", b"USSR\0", b"England\0", b"Ukraine\0", b"Germany\0", b"France\0", b"Turkey\0", b"Good\0", b"Bad\0", b"Neutral\0", b"JP\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0", b"Multi7\0", b"Multi8\0"];
        for i in 0..20 {
            if stricmp_0(name, names[i].as_ptr() as *const c_char) == 0 { return i as HousesType; }
        }
        HousesType_HOUSE_NONE
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_60);
        &raw mut (*houses)[h as usize]
    }
}
pub unsafe fn cnc_conquer_crt_str(p: *const c_char) -> CrtArg { CrtArg::Str(p) }
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst;
    while *d != 0 { d = d.add(1); }
    let mut s = src;
    while *s != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0;
    dst
}
pub unsafe fn Get_Shape_Header_Data_214(ptr: *mut c_void) -> *mut c_void { ptr }
pub unsafe fn As_Object_240(target: i64) -> *mut ObjectClass {
    let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_67);
    for i in 0..(*cur).N {
        let o = (*cur).P[i as usize];
        if !o.is_null() && (*o).TargetValue == target { return o; }
    }
    macro_rules! scan { ($heap:ident, $t:ty) => {{
        let heap = std::cell::LazyCell::force_mut(&mut *&raw mut $heap);
        for i in 0..(*heap).ActiveCount {
            let o: *mut $t = (*heap).P[i as usize];
            if !o.is_null() && (*o).TargetValue == target { return o as *mut ObjectClass; }
        }
    }} }
    scan!(Units_69, UnitClass);
    scan!(Vessels_70, VesselClass);
    scan!(Infantry_71, InfantryClass);
    scan!(Aircraft_72, AircraftClass);
    scan!(Buildings_68, BuildingClass);
    std::ptr::null_mut()
}
pub unsafe fn Init_Game_147(_argc: i32, _argv: *mut *mut c_char) -> bool { CNC_InitGame_Result != 0 }
pub unsafe fn Select_Game_148(_fade: bool) -> bool {
    if CNC_SelectGame_Count > 0 { CNC_SelectGame_Count -= 1; return true; }
    false
}
pub unsafe fn Hide_Mouse_149() {}
pub unsafe fn Show_Mouse_150() {}
pub unsafe fn Register_Game_Start_Time_151() {}
pub unsafe fn Special_Dialog_153() {}
pub unsafe fn Surrender_Dialog_154(_txt: i32) -> bool { false }
pub unsafe fn Send_Statistics_Packet_155() {}
pub unsafe fn Spawn_WChat_156(_can_launch: bool) -> bool { false }
pub unsafe fn Queue_Options_161() {}
pub unsafe fn Text_String_165(_txt: i32) -> *const c_char { b"\0".as_ptr() as *const c_char }
pub unsafe fn BStart_172(_bench: i32) { CNC_Rec_Bench_Plain += 1; }
pub unsafe fn BEnd_173(_bench: i32) { CNC_Rec_Bench_Plain += 1; }
pub unsafe fn Sound_Callback_175() { CNC_Rec_SoundCallback_Plain += 1; }
pub unsafe fn Speak_AI_176() { CNC_Rec_SpeakAI_Plain += 1; }
pub unsafe fn Mono_Set_Cursor_185(_x: i32, _y: i32) { CNC_Rec_MonoCursor_Plain += 1; }
pub unsafe fn Check_For_Focus_Loss_186() {}
pub unsafe fn Reallocate_Big_Shape_Buffer_187() {}
pub unsafe fn Queue_AI_189() { CNC_Rec_QueueAI_Plain += 1; }
pub unsafe fn Register_Game_End_Time_190() {}
pub unsafe fn Do_Win_191() {}
pub unsafe fn Do_Lose_192() {}
pub unsafe fn Do_Restart_193() {}
pub unsafe fn Play_Movie_GlyphX_201(_name: *const c_char, _theme: ThemeType, _immediate: bool) { CNC_Rec_PlayMovieGlyphX_Plain += 1; }
pub unsafe fn GlyphX_Debug_Print_203(_txt: *const c_char) { CNC_Rec_GlyphDebug_Plain += 1; }
pub unsafe fn Get_Build_Frame_Width_210(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Height_211(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Count_212(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Build_Frame_213(_shapefile: *const c_void, _shapenum: i32, _buffer: *mut c_void) -> u64 { 0 }
pub unsafe fn DLL_Draw_Intercept_216(_shape_number: i32, _x: i32, _y: i32, _width: i32, _height: i32, _flags: i32, _object: *const ObjectClass, _rotation: DirType, _scale: i64, _shape_file_name: *const c_char, _override_owner: c_char) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Pip_Intercept_220(_object: *const ObjectClass, _pip: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn Buffer_Frame_To_Page_222(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _ghostdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_223(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_224(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_225(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut u8, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _predoffset: i32) {}
pub unsafe fn GetVolumeInformation_233(_root: *const c_char, _volume_name: *mut c_char, _size: u64, _serial: *mut u64, _max_len: *mut u64, _flags: *mut u64, _fs_name: *mut c_char, _fs_size: u64) -> i32 { 0 }
pub unsafe fn CreateFile_234(_name: *const c_char, _access: u64, _share: u64, _sec: *mut c_void, _disp: u64, _attr: u64, _tmpl: *mut c_void) -> *mut c_void { (-1_isize) as *mut c_void }
pub unsafe fn CloseHandle_235(_h: *mut c_void) -> i32 { 1 }
pub unsafe fn GetLastError_236() -> u64 { 0 }
