use std::ffi::{c_char, c_void};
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
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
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
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type ThemeType = c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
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
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_RADAR: StructType = 4;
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
pub const MissionType_MISSION_COUNT: MissionType = 10;
pub type EventType = c_char;
pub const EventType_EVENT_NONE: EventType = -1;
pub const EventType_EVENT_PLAYER_ENTERED: EventType = 0;
pub const EventType_EVENT_COUNT: EventType = 1;
pub type RTTIType = u32;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_COUNT: RTTIType = 5;
pub unsafe fn operator_inc_0(v: *mut FacingType) -> *mut FacingType {
    (*v) = ((((*v) as i32) + (1)) as FacingType);
    return &mut (*v);
}
pub unsafe fn operator_post_inc_1(v: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut old: FacingType = (*v);
    (*v) = ((((*v) as i32) + (1)) as FacingType);
    return (old);
}
pub unsafe fn operator_inc_2(v: *mut HousesType) -> *mut HousesType {
    (*v) = ((((*v) as i32) + (1)) as HousesType);
    return &mut (*v);
}
pub unsafe fn operator_post_inc_3(v: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*v);
    (*v) = ((((*v) as i32) + (1)) as HousesType);
    return (old);
}
pub unsafe fn operator_inc_4(v: *mut ScenarioVarType) -> *mut ScenarioVarType {
    (*v) = ((((*v) as i32) + (1)) as ScenarioVarType);
    return &mut (*v);
}
pub unsafe fn operator_post_inc_5(v: *mut ScenarioVarType, mut _a1: i32) -> ScenarioVarType {
    let mut old: ScenarioVarType = (*v);
    (*v) = ((((*v) as i32) + (1)) as ScenarioVarType);
    return (old);
}
pub unsafe fn XY_Cell_6(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn Cell_X_7(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_8(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn Cell_Coord_9(mut cell: i16) -> u32 {
    let mut low: u32 = ((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as u32);
    let mut high: u32 = (((((cell as i32) & (4032)) << (2)) as u32) | (128_u32));
    return ((((high) << (16)) | (low)) as u32);
}
pub unsafe fn Coord_Cell_10(mut coord: u32) -> i16 {
    return (((((coord) >> (8)) & (63_u32)) | ((((coord) >> (24)) & (63_u32)) << (6))) as i16);
}
pub unsafe fn Distance_11(mut coord1: i16, mut coord2: i16) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Cell_Y_8(coord1) }) - (unsafe { Cell_Y_8(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Cell_X_7(coord1) }) - (unsafe { Cell_X_7(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn Add_CRC_12(mut crc: *mut u32, mut val: u32) {
    let mut hibit: i32 = 0_i32;
    if ((((*crc) as u64) & (2147483648_u64)) != 0) {
        hibit = 1;
    } else {
        hibit = 0;
    }
    (*crc) <<= 1;
    (*crc) = (*crc).wrapping_add(val);
    (*crc) = (*crc).wrapping_add((hibit as u32));
}
pub unsafe fn Cardinal_To_Fixed_13(mut base: u32, mut cardinal: u32) -> u32 {
    if (base != 0) {
        return ((((cardinal) << (8)).wrapping_div(base)) & (65535_u32));
    }
    return ((65535) as u32);
}
pub unsafe fn Fixed_To_Cardinal_14(mut base: u32, mut fixed: u32) -> u32 {
    let mut temp: u32 =
        ((((((base).wrapping_mul(fixed)) as u32) as u64).wrapping_add((128_u64 as u64))) as u32);
    if ((((temp) >> (24)) & (255_u32)) != (0_u32)) {
        return ((65535) as u32);
    }
    return ((((temp) >> (8)) & (65535_u32)) as u32);
}
pub unsafe fn MPlayerID_To_ColorIndex_15(mut id: u16) -> PlayerColorType {
    return (((id as i32) >> (4)) as PlayerColorType);
}
pub unsafe fn MPlayerID_To_HousesType_16(mut id: u16) -> HousesType {
    return (((id as i32) & (15)) as HousesType);
}
pub unsafe fn Add_Long_To_Pointer_17(
    mut ptr: *mut c_void,
    mut off: i32,
) -> *mut c_char {
    return ((ptr as *mut c_char).offset((off) as isize));
}
pub unsafe fn _stricmp_18(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while true {
        let mut ca: i32 = (((*a) as u8) as i32);
        let mut cb: i32 = (((*b) as u8) as i32);
        if ((ca) >= (('A' as c_char) as i32)) && ((ca) <= (('Z' as c_char) as i32)) {
            ca += 32;
        }
        if ((cb) >= (('A' as c_char) as i32)) && ((cb) <= (('Z' as c_char) as i32)) {
            cb += 32;
        }
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        if ((ca) == (0)) {
            return (0);
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn IRandom_21(mut low: i32, mut high: i32) -> i32 {
    let mut r: u32 = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_RandomState_19)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_RandomState_19))
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_RandomCalls_20)).postfix_inc();
    r = (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_RandomState_19)) >> (16))
        & (32767_u32));
    if ((high) <= (low)) {
        return (low);
    }
    return ((low) + (((r).wrapping_rem(((((high) - (low)) + (1)) as u32))) as i32));
}
pub unsafe fn Random_Pick_22(mut low: i32, mut high: i32) -> i32 {
    return (unsafe { IRandom_21(low, high) });
}
pub unsafe fn Random_Pick_23(
    mut low: PlayerColorType,
    mut high: PlayerColorType,
) -> PlayerColorType {
    return ((unsafe { IRandom_21((low as i32), (high as i32)) }) as PlayerColorType);
}
pub unsafe fn CNC_Ini_RecordRead_57(mut bit: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ReadINIMask_46)) |= bit;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ReadINITotal_47)).postfix_inc();
}
pub unsafe fn CNC_Ini_RecordWrite_58(mut bit: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_WriteINIMask_48)) |= bit;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_WriteINITotal_49)).postfix_inc();
}
pub unsafe fn Clear_Scenario_59() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ClearScenarioCalls_31)).postfix_inc();
}
pub unsafe fn Fixup_Scenario_60() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_FixupScenarioCalls_32)).postfix_inc();
}
pub unsafe fn Force_CD_Available_61(mut cd: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ForceCDCalls_33)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ForceCDLastArg_34)) = cd;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ForceCDResult_25));
}
pub unsafe fn Prog_End_62(mut msg: *const c_char, mut _a1: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ProgEndCalls_35)).postfix_inc();
    (unsafe {
        let ___dest: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ProgEndLast_36)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(
            ___dest,
            if !(msg).is_null() { msg } else { c"".as_ptr() },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ProgEndLast_36))
        [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
}
pub unsafe fn GlyphX_Debug_Print_64(mut msg: *const c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_DebugPrintCalls_37)).postfix_inc();
    (unsafe {
        let ___dest: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_DebugPrintLast_38))
                .as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(
            ___dest,
            if !(msg).is_null() { msg } else { c"".as_ptr() },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_DebugPrintLast_38))
        [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
}
pub unsafe fn GlyphX_Assign_Houses_65() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_GlyphXAssignCalls_39)).postfix_inc();
}
pub unsafe fn Call_Back_66() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CallBackCalls_40)).postfix_inc();
}
pub unsafe fn CNC_Ini_ProfileFind_67(
    mut buffer: *const c_char,
    mut section: *const c_char,
    mut key: *const c_char,
    mut value_out: *mut *const c_char,
    mut value_len_out: *mut i32,
    mut line_value_start: *mut *const c_char,
) -> bool {
    let mut p: *const c_char = buffer;
    let mut in_section: bool = false;
    'loop_: while (!(p).is_null()) && ((*p) != 0) {
        let mut line_end: *const c_char = p;
        let mut q: *const c_char = std::ptr::null();
        'loop__2: while ((*line_end) != 0)
            && (((*line_end) as i32) != (('\n' as c_char) as i32))
        {
            line_end.postfix_inc();
        }
        q = p;
        'loop__3: while ((q) < (line_end))
            && ((((*q) as i32) == ((' ' as c_char) as i32))
                || (((*q) as i32) == (('\t' as c_char) as i32)))
        {
            q.postfix_inc();
        }
        if ((q) < (line_end)) && (((*q) as i32) == (('[' as c_char) as i32)) {
            let mut close: *const c_char = q.offset((1) as isize);
            'loop__4: while ((close) < (line_end))
                && (((*close) as i32) != ((']' as c_char) as i32))
            {
                close.postfix_inc();
            }
            {
                let mut len: i32 = ((((close as usize - (q.offset((1) as isize)) as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                let mut name: [c_char; 64] = [(0 as c_char); 64];
                let mut i: i32 = 0_i32;
                if ((len) > (63)) {
                    len = 63;
                }
                i = 0;
                'loop__5: while ((i) < (len)) {
                    'for_body: {
                        name[(i) as usize] = (*q.offset(((1) + (i)) as isize));
                    }
                    i.postfix_inc();
                }
                name[(len) as usize] = ('\0' as c_char);
                in_section =
                    ((unsafe { _stricmp_18((name.as_mut_ptr()).cast_const(), section) }) == (0));
            }
        } else if (in_section) && ((q) < (line_end)) {
            let mut eq: *const c_char = q;
            'loop__6: while ((eq) < (line_end)) && (((*eq) as i32) != (('=' as c_char) as i32))
            {
                eq.postfix_inc();
            }
            if ((eq) < (line_end)) {
                let mut klen: i32 = ((((eq as usize - q as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                let mut kname: [c_char; 64] = [(0 as c_char); 64];
                let mut i: i32 = 0_i32;
                'loop__7: while ((klen) > (0))
                    && ((((*q.offset(((klen) - (1)) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*q.offset(((klen) - (1)) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                {
                    klen.postfix_dec();
                }
                if ((klen) > (63)) {
                    klen = 63;
                }
                i = 0;
                'loop__8: while ((i) < (klen)) {
                    'for_body: {
                        kname[(i) as usize] = (*q.offset((i) as isize));
                    }
                    i.postfix_inc();
                }
                kname[(klen) as usize] = ('\0' as c_char);
                if ((unsafe { _stricmp_18((kname.as_mut_ptr()).cast_const(), key) }) == (0)) {
                    let mut v: *const c_char = eq.offset((1) as isize);
                    let mut vlen: i32 = 0_i32;
                    'loop__9: while ((v) < (line_end))
                        && ((((*v) as i32) == ((' ' as c_char) as i32))
                            || (((*v) as i32) == (('\t' as c_char) as i32)))
                    {
                        v.postfix_inc();
                    }
                    vlen = ((((line_end as usize - v as usize)
                        / ::std::mem::size_of::<c_char>())
                        as i64) as i32);
                    'loop__10: while ((vlen) > (0))
                        && (((*v.offset(((vlen) - (1)) as isize)) as i32)
                            == (('\r' as c_char) as i32))
                    {
                        vlen.postfix_dec();
                    }
                    if !(value_out).is_null() {
                        (*value_out) = v;
                    }
                    if !(value_len_out).is_null() {
                        (*value_len_out) = vlen;
                    }
                    if !(line_value_start).is_null() {
                        (*line_value_start) = v;
                    }
                    return (true);
                }
            }
        }
        p = if (((*line_end) as i32) == (('\n' as c_char) as i32)) {
            line_end.offset((1) as isize)
        } else {
            line_end
        };
    }
    return (false);
}
pub unsafe fn WWGetPrivateProfileString_68(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: *const c_char,
    mut output: *mut c_char,
    mut size: u32,
    mut buffer: *const c_char,
) -> u32 {
    let mut value: *const c_char = std::ptr::null();
    let mut vlen: i32 = 0;
    let mut n: u32 = 0_u32;
    if ((size) == (0_u32)) {
        return ((0) as u32);
    }
    if (unsafe {
        CNC_Ini_ProfileFind_67(
            buffer,
            section,
            key,
            (&mut value as *mut *const c_char),
            (&mut vlen as *mut i32),
            std::ptr::null_mut(),
        )
    }) {
        'loop_: while ((n) < ((size).wrapping_sub(1_u32))) && ((n as i32) < (vlen)) {
            (*output.offset((n) as isize)) = (*value.offset((n) as isize));
            n.postfix_inc();
        }
    } else if !(def).is_null() {
        'loop_: while ((n) < ((size).wrapping_sub(1_u32))) && ((*def.offset((n) as isize)) != 0) {
            (*output.offset((n) as isize)) = (*def.offset((n) as isize));
            n.postfix_inc();
        }
    }
    (*output.offset((n) as isize)) = ('\0' as c_char);
    return (n);
}
pub unsafe fn WWGetPrivateProfileInt_69(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: i32,
    mut buffer: *const c_char,
) -> i32 {
    let mut value: *const c_char = std::ptr::null();
    let mut vlen: i32 = 0;
    let mut tmp: [c_char; 64] = [(0 as c_char); 64];
    let mut i: i32 = 0_i32;
    if !(unsafe {
        CNC_Ini_ProfileFind_67(
            buffer,
            section,
            key,
            (&mut value as *mut *const c_char),
            (&mut vlen as *mut i32),
            std::ptr::null_mut(),
        )
    }) {
        return (def);
    }
    if ((vlen) > (63)) {
        vlen = 63;
    }
    i = 0;
    'loop_: while ((i) < (vlen)) {
        'for_body: {
            tmp[(i) as usize] = (*value.offset((i) as isize));
        }
        i.postfix_inc();
    }
    tmp[(vlen) as usize] = ('\0' as c_char);
    return (unsafe { cnc_atoi((tmp.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileString_71(
    mut section: *const c_char,
    mut key: *const c_char,
    mut value: *const c_char,
    mut buffer: *mut c_char,
) -> i32 {
    let mut vstart: *const c_char = std::ptr::null();
    let mut vlen: i32 = 0;
    let mut base: *mut c_char = buffer;
    if (unsafe {
        CNC_Ini_ProfileFind_67(
            (buffer).cast_const(),
            section,
            key,
            std::ptr::null_mut(),
            (&mut vlen as *mut i32),
            (&mut vstart as *mut *const c_char),
        )
    }) {
        let mut newlen: i32 = ((cnc_strlen(value)) as i32);
        let mut vend: *mut c_char = (vstart as *mut c_char).offset((vlen) as isize);
        {
            let mut __tmp_0 = { (vend.offset((newlen) as isize) as *mut c_void) };
            let mut __tmp_1 = { (vend as *const c_void) };
            let mut __tmp_2 = { (cnc_strlen((vend).cast_const())).wrapping_add(1_usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        {
            let mut __tmp_3 = { ((vstart as *mut c_char) as *mut c_void) };
            let mut __tmp_4 = { (value as *const c_void) };
            let mut __tmp_5 = { (newlen as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
            }
            __tmp_3
        };
        return (1);
    }
    {
        let mut end: *mut c_char = base.offset((cnc_strlen((base).cast_const())) as isize);
        let mut line: [c_char; 512] = [(0 as c_char); 512];
        if (unsafe {
            CNC_Ini_ProfileFind_67(
                (buffer).cast_const(),
                section,
                c"\x01\x02none".as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }) {}
        {
            let mut have_section: bool = false;
            let mut p: *const c_char = (buffer).cast_const();
            'loop_: while ((*p) != 0) {
                let mut le: *const c_char = p;
                'loop__11: while ((*le) != 0) && (((*le) as i32) != (('\n' as c_char) as i32)) {
                    le.postfix_inc();
                }
                if (((*p) as i32) == (('[' as c_char) as i32)) {
                    let mut name: [c_char; 64] = [(0 as c_char); 64];
                    let mut len: i32 = 0;
                    let mut q: *const c_char = p.offset((1) as isize);
                    'loop__12: while (((q) < (le))
                        && (((*q) as i32) != ((']' as c_char) as i32)))
                        && ((len) < (63))
                    {
                        name[(len.postfix_inc()) as usize] = (*q.postfix_inc());
                    }
                    name[(len) as usize] = ('\0' as c_char);
                    if ((unsafe { _stricmp_18((name.as_mut_ptr()).cast_const(), section) }) == (0))
                    {
                        have_section = true;
                    }
                }
                p = if (((*le) as i32) == (('\n' as c_char) as i32)) {
                    le.offset((1) as isize)
                } else {
                    le
                };
            }
            if !(have_section) {
                (unsafe {
                    cnc_sprintf(
                        line.as_mut_ptr(),
                        c"[%s]\r\n".as_ptr(),
                        Box::new([CrtArg::Str(section)]),
                    )
                });
                (unsafe { cnc_strcpy(end, (line.as_mut_ptr()).cast_const()) });
                end = (end).wrapping_add(cnc_strlen((line.as_mut_ptr()).cast_const()) as usize);
            }
        }
        (unsafe {
            cnc_sprintf(
                line.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([CrtArg::Str(key), CrtArg::Str(value)]),
            )
        });
        (unsafe { cnc_strcpy(end, (line.as_mut_ptr()).cast_const()) });
    }
    return (1);
}
pub unsafe fn WWWritePrivateProfileInt_74(
    mut section: *const c_char,
    mut key: *const c_char,
    mut value: i32,
    mut buffer: *mut c_char,
) -> i32 {
    let mut tmp: [c_char; 32] = [(0 as c_char); 32];
    (unsafe { cnc_sprintf(tmp.as_mut_ptr(), c"%d".as_ptr(), Box::new([(value).into()])) });
    return (unsafe {
        WWWritePrivateProfileString_71(section, key, (tmp.as_mut_ptr()).cast_const(), buffer)
    });
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCIniFileEntry {
    pub Name: [c_char; 64],
    pub Content: [c_char; 16384],
    pub Length: i32,
    pub Available: bool,
}
impl Default for CNCIniFileEntry {
    fn default() -> Self {
        unsafe {
            CNCIniFileEntry {
                Name: [(0 as c_char); 64],
                Content: [(0 as c_char); 16384],
                Length: 0_i32,
                Available: false,
            }
        }
    }
}
pub unsafe fn CNC_Ini_FindFile_77(
    mut name: *const c_char,
    mut create: bool,
) -> *mut CNCIniFileEntry {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_FilesCount_76))) {
        'for_body: {
            if ((cnc_strcmp(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Files_75))[(i) as usize]
                    .Name
                    .as_mut_ptr())
                .cast_const(),
                name,
            )) == (0))
            {
                return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Files_75))
                    [(i) as usize] as *mut CNCIniFileEntry);
            }
        }
        i.postfix_inc();
    }
    if (create) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_FilesCount_76)) < (16))
    {
        let mut e: *mut CNCIniFileEntry =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Files_75))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_FilesCount_76))
                    .postfix_inc()) as usize] as *mut CNCIniFileEntry);
        {
            let mut __tmp_6 = { (e as *mut c_void) };
            let mut byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<CNCIniFileEntry>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
        (unsafe {
            let ___dest: *mut c_char = (*e).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, name, ___n)
        });
        (*e).Available = true;
        return (e);
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub CNC_Name: [c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).CNC_Name).write([(0 as c_char); 64]);
        (unsafe { CCFileClass::Set_Name(this, name) });
    }
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = (*this).CNC_Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).CNC_Name
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        let mut e: *mut CNCIniFileEntry =
            (unsafe { CNC_Ini_FindFile_77((*this).CNC_Name.as_ptr(), false) });
        return ((!(e).is_null()) && ((*e).Available));
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: u32) -> u32 {
        let mut e: *mut CNCIniFileEntry =
            (unsafe { CNC_Ini_FindFile_77(((*this).CNC_Name.as_mut_ptr()).cast_const(), false) });
        let mut n: u32 = 0_u32;
        if (!(e).is_null()) && ((*e).Available) {
            let mut avail: u32 = ((*e).Length as u32);
            n = if ((size) < (avail)) { size } else { avail };
            {
                let mut __tmp_7 = { ((*e).Content.as_mut_ptr() as *const c_void) };
                let mut __tmp_8 = { (n as usize) };
                if __tmp_8 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_7, buffer, __tmp_8)
                }
                buffer
            };
        }
        return (n);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut c_void, mut size: u32) -> u32 {
        let mut e: *mut CNCIniFileEntry =
            (unsafe { CNC_Ini_FindFile_77(((*this).CNC_Name.as_mut_ptr()).cast_const(), true) });
        let mut n: u32 = size;
        if !(!(e).is_null()) {
            return ((0) as u32);
        }
        if ((n as usize) > (::std::mem::size_of::<[c_char; 16384]>())) {
            n = (::std::mem::size_of::<[c_char; 16384]>() as u32);
        }
        {
            let mut __tmp_9 = { ((*e).Content.as_mut_ptr() as *mut c_void) };
            let mut __tmp_10 = { (buffer).cast_const() };
            let mut __tmp_11 = { (n as usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        (*e).Length = (n as i32);
        (*e).Available = true;
        return (n);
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
pub struct ObjectClass {
    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).CNC_WhatAmI);
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        (*this).CNC_UnlimboCalls.postfix_inc();
        (*this).CNC_LastUnlimboCoord = coord;
        (*this).CNC_LastUnlimboDir = dir;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_UnlimboResult_24));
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
pub struct TechnoClass {
    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
}
impl TechnoClass {
    pub unsafe fn Set_Mission(this: *mut Self, mut mission: MissionType) {
        (*this).CNC_Mission = mission;
        (*this).CNC_SetMissionCalls.postfix_inc();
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
pub struct UnitClass {
    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
    pub CNC_Type: UnitType,
    pub CNC_House: HousesType,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: UnitType, mut house: HousesType) {
        (&raw mut (*this).CNC_Type).write(type_);
        (&raw mut (*this).CNC_House).write(house);
        (*this).CNC_WhatAmI = RTTIType_RTTI_UNIT;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ObjectsCreated_55)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitCount_80)) < (512)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitTypes_78))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitCount_80))
                    as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitHouses_79))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitCount_80))
                    as usize] = (house as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedUnitCount_80))
                .postfix_inc();
        }
    }
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (6))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (4))) });
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
    pub CNC_Type: InfantryType,
    pub CNC_House: HousesType,
}
impl InfantryClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: InfantryType, mut house: HousesType) {
        (&raw mut (*this).CNC_Type).write(type_);
        (&raw mut (*this).CNC_House).write(house);
        (*this).CNC_WhatAmI = RTTIType_RTTI_INFANTRY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ObjectsCreated_55)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryCount_83))
            < (512))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryTypes_81))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryCount_83))
                    as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryHouses_82))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryCount_83))
                    as usize] = (house as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_CreatedInfantryCount_83))
                .postfix_inc();
        }
    }
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (8))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (5))) });
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub Prefix: c_char,
    pub IniName: [c_char; 32],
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
    pub Name: [c_char; 12],
    pub IsHuman: bool,
    pub Credits: i32,
    pub InitialCredits: i32,
    pub ActLike: HousesType,
    pub BlitzTime: i32,
    pub FlagHome: i32,
    pub FlagLocation: i32,
    pub StartLocationOverride: i32,
    pub MaxUnit: i32,
    pub Class: *mut HouseTypeClass,
    pub CNC_InitCalls: i32,
    pub CNC_InitColor: i32,
    pub CNC_InitPref: i32,
    pub CNC_InitCredits: i32,
    pub CNC_HandicapCalls: i32,
    pub CNC_LastHandicap: i32,
    pub CNC_ClobberCalls: i32,
    pub CNC_AllyMask: u32,
    pub CNC_FlagAttachCalls: i32,
    pub CNC_FlagAttachPtr: *mut c_void,
    pub CNC_FlagAttachFlag: bool,
}
impl HouseClass {
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (1))) });
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (3))) });
    }
pub unsafe fn Assign_Handicap(this: *mut Self, mut diff: DiffType) {
        (*this).CNC_HandicapCalls.postfix_inc();
        (*this).CNC_LastHandicap = (diff as i32);
    }
pub unsafe fn Init_Data(
        this: *mut Self,
        mut color: PlayerColorType,
        mut pref: HousesType,
        mut credits: i32,
    ) {
        (*this).CNC_InitCalls.postfix_inc();
        (*this).CNC_InitColor = (color as i32);
        (*this).CNC_InitPref = (pref as i32);
        (*this).CNC_InitCredits = credits;
    }
pub unsafe fn Clobber_All(this: *mut Self) {
        (*this).CNC_ClobberCalls.postfix_inc();
    }
pub unsafe fn Make_Ally(this: *mut Self, mut house: HousesType) {
        if ((house as i32) >= (0)) && ((house as i32) < (31)) {
            (*this).CNC_AllyMask |= ((1_u32) << (house as u32));
        }
    }
pub unsafe fn Flag_Attach(this: *mut Self, mut unit: *mut UnitClass, mut attach: bool) {
        (*this).CNC_FlagAttachCalls.postfix_inc();
        (*this).CNC_FlagAttachPtr = (unit as *mut c_void);
        (*this).CNC_FlagAttachFlag = attach;
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (0)) || ((house as i32) >= (HousesType_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Houses_138))
            [(house as i32) as usize] as *mut HouseClass);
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
pub type anon_84 = u32;
pub const anon_84_ACTION_BEGIN_PRODUCTION: anon_84 = 1;
pub type anon_85 = u32;
pub const anon_85_PERSISTANT: anon_85 = 1;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Name: [c_char; 32],
    pub Event: EventType,
    pub Action: i32,
    pub House: HousesType,
    pub IsPersistant: i32,
    pub AttachCount: i32,
}
impl TriggerClass {
pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).Name
            [((::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (2))) });
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char, mut _a1: bool) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (1))) });
    }
pub unsafe fn As_Pointer(mut name: *const c_char) -> *mut TriggerClass {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_TriggersCount_87)))
        {
            'for_body: {
                if ((cnc_strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Triggers_86))
                        [(i) as usize]
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                    if !(name).is_null() {
                        name
                    } else {
                        c"".as_ptr()
                    },
                )) == (0))
                {
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Triggers_86))
                        [(i) as usize]
                        .Ptr);
                }
            }
            i.postfix_inc();
        }
        return std::ptr::null_mut();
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
pub struct CNCIniTriggerEntry {
    pub Name: [c_char; 32],
    pub Ptr: *mut TriggerClass,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
    pub CNC_Owner: HousesType,
    pub CNC_Type: StructType,
    pub Trigger: *mut TriggerClass,
}
impl BuildingClass {
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return ((*this).CNC_Owner);
    }
    pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return (((*this).CNC_Type as i32) == (type_ as i32));
    }
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (9))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (6))) });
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
pub struct TeamTypeClass {}
impl TeamTypeClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (0))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char, mut _a1: bool) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (0))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
impl TemplateClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (4))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {}
impl TerrainClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (5))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (7))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (7))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (11))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (8))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (12))) });
    }
    pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (9))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub CNC_Techno: *mut TechnoClass,
    pub CNC_LandOverride: i32,
    pub CNC_OverrideCalls: i32,
}
impl CellClass {
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        return ((*this).CNC_Techno);
    }
    pub unsafe fn Override_Land_Type(this: *mut Self, mut land: LandType) {
        (*this).CNC_LandOverride = (land as i32);
        (*this).CNC_OverrideCalls.postfix_inc();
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
    pub Array: [CellClass; 4096],
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[((cell as u32) & ((((64) * (64)) - (1)) as u32)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[((cell as u32) & ((((64) * (64)) - (1)) as u32)) as usize]);
    }
    pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (3))) });
    }
    pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (2))) });
    }
    pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *mut c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapReadBinaryCalls_50))
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapReadBinaryResult_26));
    }
    pub unsafe fn Read_Binary_File(
        this: *mut Self,
        mut name: *mut c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapReadBinaryFileCalls_51))
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(
            &mut *&raw mut CNC_Ini_MapReadBinaryFileResult_27,
        ));
    }
    pub unsafe fn Write_Binary(this: *mut Self, mut root: *mut c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapWriteBinaryCalls_52))
            .postfix_inc();
    }
    pub unsafe fn Overpass(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapOverpassCalls_53)).postfix_inc();
    }
    pub unsafe fn Place_Random_Crate(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_MapPlaceCrateCalls_54))
            .postfix_inc();
    }
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_InRadarResult_28));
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
#[derive(Copy, Clone, Default)]
pub struct BaseClass {}
impl BaseClass {
    pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordRead_57(((1_u32) << (10))) });
    }
    pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { CNC_Ini_RecordWrite_58(((1_u32) << (10))) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeControlClass {}
impl ThemeControlClass {
    pub unsafe fn From_Name(this: *mut Self, mut name: *const c_char) -> ThemeType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ThemeFromNameCalls_41))
            .postfix_inc();
        (unsafe {
            let ___dest: *mut c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ThemeFromNameLast_42))
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ThemeFromNameLast_42))
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ThemeFromName_29));
    }
    pub unsafe fn Base_Name(this: *mut Self, mut theme: ThemeType) -> *const c_char {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_ThemeBaseName_43))
            .as_mut_ptr())
        .cast_const();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsJurassic: bool,
    pub IsEasy: bool,
    pub IsDifficult: bool,
    pub IsCaptureTheFlag: bool,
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
pub struct CNCIniBuildingHeap {
    pub Array: [*mut BuildingClass; 64],
    pub CNC_Count: i32,
    pub CNC_Length: i32,
}
impl CNCIniBuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).CNC_Count);
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return ((*this).CNC_Length);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Array[(index) as usize]);
    }
}
impl Default for CNCIniBuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CNCIniBuildingHeap = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCIniUnitHeap {
    pub Array: [*mut UnitClass; 512],
    pub CNC_Count: i32,
    pub CNC_Length: i32,
}
impl CNCIniUnitHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).CNC_Count);
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return ((*this).CNC_Length);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Array[(index) as usize]);
    }
}
impl Default for CNCIniUnitHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CNCIniUnitHeap = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCIniInfantryHeap {
    pub Array: [*mut InfantryClass; 512],
    pub CNC_Count: i32,
    pub CNC_Length: i32,
}
impl CNCIniInfantryHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).CNC_Count);
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return ((*this).CNC_Length);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Array[(index) as usize]);
    }
}
impl Default for CNCIniInfantryHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CNCIniInfantryHeap = std::mem::zeroed();

                __v
            }
        }
    }
}

impl HouseTypeClass {
pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (HousesType_HOUSE_COUNT as i32)) {
            idx = 0;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseTypes_139))
            [(idx) as usize]);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> HousesType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseFromNameCalls_44))
            .postfix_inc();
        (unsafe {
            let ___dest: *mut c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseFromNameLast_45))
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseFromNameLast_45))
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseFromNameResult_30));
    }
}

pub unsafe fn Set_Scenario_Name_140(
    mut buf: *mut c_char,
    mut scenario: i32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    let mut c_player: c_char = (0 as c_char);
    let mut c_dir: c_char = (0 as c_char);
    let mut c_var: c_char = (0 as c_char);
    let mut i: ScenarioVarType = (0 as c_char);
    let mut fname: [c_char; 18] = [(0 as c_char); 18];
    'switch: {
        match { (player as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                c_player =
                    (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_GOOD) })).Prefix;
                break 'switch;
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                c_player =
                    (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_BAD) })).Prefix;
                break 'switch;
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_JP as i32) => {
                c_player = (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_JP) })).Prefix;
                break 'switch;
            }
            _ => {
                c_player =
                    (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_MULTI1) })).Prefix;
                break 'switch;
            }
        }
    };
    'switch: {
        match { (dir as i32) } {
            __v if __v == (ScenarioDirType_SCEN_DIR_EAST as i32) => {
                c_dir = ('E' as c_char);
                break 'switch;
            }
            __v if __v == (ScenarioDirType_SCEN_DIR_WEST as i32) => {
                c_dir = ('W' as c_char);
                break 'switch;
            }
            _ => {
                c_dir = if ((unsafe { Random_Pick_22(0, 1) }) == (0)) {
                    ('W' as c_char)
                } else {
                    ('E' as c_char)
                };
                break 'switch;
            }
        }
    };
    if ((var as i32) == (ScenarioVarType_SCEN_VAR_NONE as i32)) {
        i = ScenarioVarType_SCEN_VAR_FIRST;
        'loop_: while ((i as i32) < (ScenarioVarType_SCEN_VAR_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    cnc_sprintf(
                        fname.as_mut_ptr(),
                        c"SC%c%02d%c%c.INI".as_ptr(),
                        Box::new([
                            (c_player as i32).into(),
                            (scenario).into(),
                            (c_dir as i32).into(),
                            ((('A' as c_char) as i32) + (i as i32)).into(),
                        ]),
                    )
                });
                if !({
                    let mut __tmp_12: CCFileClass = std::mem::zeroed();
                    (unsafe {
                        CCFileClass::Is_Available(
                            &(*{
                                CCFileClass::construct_1(
                                    &raw mut __tmp_12,
                                    (fname.as_mut_ptr()).cast_const(),
                                );
                                &mut __tmp_12
                            }),
                        )
                    })
                }) {
                    break 'loop_;
                }
            }
            (unsafe {
                let _v: *mut ScenarioVarType = &mut i;
                operator_post_inc_5(_v, 0)
            });
        }
        if ((i as i32) == (ScenarioVarType_SCEN_VAR_FIRST as i32)) {
            c_var = ('X' as c_char);
        } else {
            c_var = (((('A' as c_char) as i32)
                + (unsafe { Random_Pick_22(0, ((i as i32) - (1))) }))
                as c_char);
        }
    } else {
        'switch: {
            match { (var as i32) } {
                __v if __v == (ScenarioVarType_SCEN_VAR_A as i32) => {
                    c_var = ('A' as c_char);
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_B as i32) => {
                    c_var = ('B' as c_char);
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_C as i32) => {
                    c_var = ('C' as c_char);
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_D as i32) => {
                    c_var = ('D' as c_char);
                    break 'switch;
                }
                _ => {
                    c_var = ('L' as c_char);
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        cnc_sprintf(
            buf,
            c"SC%c%02d%c%c".as_ptr(),
            Box::new([
                (c_player as i32).into(),
                (scenario).into(),
                (c_dir as i32).into(),
                (c_var as i32).into(),
            ]),
        )
    });
}
pub unsafe fn Read_Scenario_Ini_141(mut root: *mut c_char, mut fresh: bool) -> bool {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut fname: [c_char; 18] = [(0 as c_char); 18];
    let mut buf: [c_char; 128] = [(0 as c_char); 128];
    let mut len: i32 = 0_i32;
    let mut val: u8 = 0_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_inc();
    buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88));
    {
        let mut __tmp_13 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_13 as *mut u8;
        for offset in
            0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_13
    };
    if fresh {
        (unsafe { Clear_Scenario_59() });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) != (-2_i32)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) >= (20_u32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) < (60_u32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
                == (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 2;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) != (1_u32)) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) >= (60_u32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = -1_i32;
                } else {
                    'switch: {
                        match {
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
                        } {
                            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 0;
                                break 'switch;
                            }
                            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 1;
                                break 'switch;
                            }
                            _ => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) =
                                    -1_i32;
                                break 'switch;
                            }
                        }
                    };
                }
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = -1_i32;
            }
        }
    }
    if !(unsafe {
        Force_CD_Available_61((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)))
    }) {
        (unsafe { Prog_End_62(c"Read_Scenario_Ini - CD not found".as_ptr(), true) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_115)) {
            cpp2rust_exit(1);
        }
    }
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([CrtArg::Str(root)]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (fname.as_mut_ptr()).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { GlyphX_Debug_Print_64(c"Failed to find scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((fname.as_mut_ptr()).cast_const()) });
        return (false);
    } else {
        (unsafe { GlyphX_Debug_Print_64(c"Opened scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((fname.as_mut_ptr()).cast_const()) });
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (buffer as *mut c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89))
                    .wrapping_sub(1_u32),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92)) = 0_u32;
    len = ((cnc_strlen((buffer).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                val = ((*buffer.offset((i) as isize)) as u8);
                (unsafe {
                    Add_CRC_12(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92))
                            as *mut u32),
                        (val as u32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_99)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_100)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie2_102)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win2".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie3_103)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win3".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie4_104)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win4".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_105)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_106)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) <= (15_u32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91));
        } else if (((unsafe {
            _stricmp_18(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                    .cast_const(),
                c"scg30ea".as_ptr(),
            )
        }) == (0))
            || ((unsafe {
                _stricmp_18(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97))
                        .as_mut_ptr())
                    .cast_const(),
                    c"scg90ea".as_ptr(),
                )
            }) == (0)))
            || ((unsafe {
                _stricmp_18(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97))
                        .as_mut_ptr())
                    .cast_const(),
                    c"scb22ea".as_ptr(),
                )
            }) == (0))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) = 15_u32;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) = ((unsafe {
                WWGetPrivateProfileInt_69(
                    c"Basic".as_ptr(),
                    c"BuildLevel".as_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) as i32),
                    (buffer).cast_const(),
                )
            })
                as u32);
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsJurassic)
        && (*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_114))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) = 98_u32;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)) = ThemeType_THEME_NONE;
    (unsafe {
        let _output: *mut c_char = buf.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 128]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            c"No Theme".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)) = (unsafe {
        ThemeControlClass::From_Name(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_133)),
            (buf.as_mut_ptr()).cast_const(),
        )
    });
    (unsafe { TeamTypeClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { HouseClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { TriggerClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
            buffer,
        )
    });
    (unsafe { Call_Back_66() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            WWGetPrivateProfileString_68(
                c"Basic".as_ptr(),
                c"Player".as_ptr(),
                c"GoodGuy".as_ptr(),
                buf.as_mut_ptr(),
                127_u32,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) = (unsafe {
            WWGetPrivateProfileInt_69(
                c"Basic".as_ptr(),
                c"CarryOverMoney".as_ptr(),
                100,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) = ((unsafe {
            Cardinal_To_Fixed_13(
                100_u32,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
            )
        })
            as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)) = (unsafe {
            WWGetPrivateProfileInt_69(
                c"Basic".as_ptr(),
                c"CarryOverCap".as_ptr(),
                -1_i32,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108)) = (unsafe {
            HouseClass::As_Pointer(
                (unsafe { HouseTypeClass::From_Name((buf.as_mut_ptr()).cast_const()) }),
            )
        });
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).IsHuman = true;
        let mut carryover: i32 = 0_i32;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)) != (-1_i32)) {
            carryover = (if (((unsafe {
                Fixed_To_Cardinal_14(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110)) as u32),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
                )
            }) as i32)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)))
            {
                ((unsafe {
                    Fixed_To_Cardinal_14(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110))
                            as u32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112))
                            as u32),
                    )
                }) as i32)
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111))
            });
        } else {
            carryover = ((unsafe {
                Fixed_To_Cardinal_14(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110)) as u32),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
                )
            }) as i32);
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).Credits += carryover;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).InitialCredits +=
            carryover;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsJurassic {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).ActLike =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_109));
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsEasy {
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))),
                    DiffType_DIFF_EASY,
                )
            });
        } else if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsDifficult {
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))),
                    DiffType_DIFF_HARD,
                )
            });
        }
    } else {
        (unsafe { GlyphX_Assign_Houses_65() });
    }
    if fresh {
        if !(unsafe {
            MapClass::Read_Binary(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                root,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92))
                    as *mut u32),
            )
        }) {
            (unsafe { TemplateClass::Read_INI(buffer) });
        }
    }
    (unsafe { Call_Back_66() });
    (unsafe { TerrainClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { UnitClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { AircraftClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { InfantryClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { BuildingClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe {
        BaseClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_132)),
            buffer,
        )
    });
    (unsafe { Call_Back_66() });
    (unsafe { OverlayClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { SmudgeClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    let mut stage: *mut c_char =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize]
            as *mut c_char);
    (*stage) = ('\0' as c_char);
    let mut index: i32 = 1;
    'loop_: while true {
        let mut len: i32 = ((((::std::mem::size_of::<[c_char; 512]>() as u64).wrapping_sub(
            (cnc_strlen(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98)).as_mut_ptr())
                    .cast_const(),
            ) as u64),
        ))
        .wrapping_sub(1_u64)) as i32);
        if ((len) <= (0)) {
            break;
        }
        let mut buff: [c_char; 16] = [(0 as c_char); 16];
        (unsafe {
            cnc_sprintf(
                buff.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(index.postfix_inc()).into()]),
            )
        });
        (*stage) = ('\0' as c_char);
        (unsafe {
            WWGetPrivateProfileString_68(
                c"Briefing".as_ptr(),
                (buff.as_mut_ptr()).cast_const(),
                c"".as_ptr(),
                stage,
                (len as u32),
                (buffer).cast_const(),
            )
        });
        if ((cnc_strlen((stage).cast_const())) == (0_usize)) {
            break;
        }
        (unsafe { cnc_strcat(stage, c" ".as_ptr()) });
        stage = (stage).wrapping_add(cnc_strlen((stage).cast_const()) as usize);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize] as i32)
        == (('\0' as c_char) as i32))
    {
        {
            let mut __tmp_14 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                    as *mut c_void)
            };
            let mut byte_0 = __tmp_14 as *mut u8;
            for offset in
                0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_14
        };
        {
            let mut __tmp_15: CCFileClass = std::mem::zeroed();
            (unsafe {
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(&raw mut __tmp_15, c"MISSION.INI".as_ptr());
                        &mut __tmp_15
                    }),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                        as *mut c_void),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)),
                )
            })
        };
        let mut buffer: *mut c_char = (unsafe {
            let _ptr: *mut c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                    as *mut c_void);
            let _off: i32 = ((cnc_strlen(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88)).cast_const(),
            )) as i32);
            Add_Long_To_Pointer_17(_ptr, _off)
        });
        let mut work: *mut c_char =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize]
                as *mut c_char);
        let mut index: i32 = 1;
        'loop_: while true {
            let mut buff: [c_char; 16] = [(0 as c_char); 16];
            (unsafe {
                cnc_sprintf(
                    buff.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([(index.postfix_inc()).into()]),
                )
            });
            (*work) = ('\0' as c_char);
            (unsafe {
                WWGetPrivateProfileString_68(
                    (root).cast_const(),
                    (buff.as_mut_ptr()).cast_const(),
                    c"".as_ptr(),
                    work,
                    ((((::std::mem::size_of::<[c_char; 512]>() as u64).wrapping_sub(
                        (cnc_strlen(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))
                                .as_mut_ptr())
                            .cast_const(),
                        ) as u64),
                    ))
                    .wrapping_sub(1_u64)) as u32),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88)).cast_const(),
                )
            });
            if ((cnc_strlen((work).cast_const())) == (0_usize)) {
                break;
            }
            (unsafe { cnc_strcat(work, c" ".as_ptr()) });
            work = (work).wrapping_add(cnc_strlen((work).cast_const()) as usize);
        }
    }
    (unsafe {
        MapClass::Overpass(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)))
    });
    (unsafe { Call_Back_66() });
    if ((unsafe {
        _stricmp_18(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                .cast_const(),
            c"scb07ea".as_ptr(),
        )
    }) == (0))
    {
        (unsafe {
            CellClass::Override_Land_Type(
                &raw mut (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                        2795_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_18(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                .cast_const(),
            c"scb09ea".as_ptr(),
        )
    }) == (0))
    {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    CNCIniBuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_135)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        CNCIniBuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_135,
                            )),
                            index,
                        )
                    });
                    if ((!((building).is_null()))
                        && (((unsafe {
                            BuildingClass::Owner(&raw const (*(building).cast_const()))
                        }) as i32)
                            == (HousesType_HOUSE_GOOD as i32)))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_RADAR,
                            )
                        })
                    {
                        (*building).Trigger =
                            (unsafe { TriggerClass::As_Pointer(c"dely".as_ptr()) });
                        if !((*building).Trigger).is_null() {
                            (*(*building).Trigger).AttachCount.postfix_inc();
                        }
                        break 'loop_;
                    }
                }
                index.prefix_inc();
            }
        }
    }
    if ((unsafe {
        _stricmp_18(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                .cast_const(),
            c"scb10eb".as_ptr(),
        )
    }) == (0))
    {
        (unsafe {
            CellClass::Override_Land_Type(
                &raw mut (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                        2015_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_18(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                .cast_const(),
            c"scb13eb".as_ptr(),
        )
    }) == (0))
    {
        let mut prod: *mut TriggerClass = {
            let mut __p: *mut TriggerClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
        (unsafe { TriggerClass::Set_Name(&raw mut (*prod), c"prod".as_ptr()) });
        (*prod).Event = EventType_EVENT_PLAYER_ENTERED;
        (*prod).Action = (anon_84_ACTION_BEGIN_PRODUCTION as i32);
        (*prod).House = HousesType_HOUSE_BAD;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_130))[(276) as usize] = prod;
        (*prod).AttachCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_130))[(340) as usize] = prod;
        (*prod).AttachCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_130))[(404) as usize] = prod;
        (*prod).AttachCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_130))[(468) as usize] = prod;
        (*prod).AttachCount.postfix_inc();
        let mut xxxx: *mut TriggerClass = (unsafe { TriggerClass::As_Pointer(c"xxxx".as_ptr()) });
        assert!(!((xxxx).is_null()));
        (*xxxx).IsPersistant = (anon_85_PERSISTANT as i32);
    }
    if ((unsafe {
        _stricmp_18(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_97)).as_mut_ptr())
                .cast_const(),
            c"scb13ec".as_ptr(),
        )
    }) == (0))
    {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    CNCIniBuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_135)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        CNCIniBuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_135,
                            )),
                            index,
                        )
                    });
                    if (((!((building).is_null()))
                        && (((unsafe {
                            BuildingClass::Owner(&raw const (*(building).cast_const()))
                        }) as i32)
                            == (HousesType_HOUSE_GOOD as i32)))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_RADAR,
                            )
                        }))
                        && (((*building).Trigger).is_null())
                    {
                        (*building).Trigger =
                            (unsafe { TriggerClass::As_Pointer(c"delx".as_ptr()) });
                        if !((*building).Trigger).is_null() {
                            (*(*building).Trigger).AttachCount.postfix_inc();
                        }
                        break 'loop_;
                    }
                }
                index.prefix_inc();
            }
        }
    }
    (unsafe { Fixup_Scenario_60() });
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        != (GameType_GAME_NORMAL as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_2PLAYER as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
    {
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_123)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_116)))
        {
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBlitz_128)) = 0;
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_116)) {
            let mut save_init: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)) = 0;
            (unsafe { Create_Units_143() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)) = save_init;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_122)) != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_117)))
                {
                    'for_body: {
                        (unsafe {
                            MapClass::Place_Random_Crate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    (unsafe { Call_Back_66() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_dec();
    return (true);
}
pub unsafe fn Read_Scenario_Ini_File_144(
    mut scenario_file_name: *mut c_char,
    mut bin_file_name: *mut c_char,
    mut root: *const c_char,
    mut fresh: bool,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_inc();
    let mut buffer: *mut c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88));
    {
        let mut __tmp_16 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_16 as *mut u8;
        for offset in
            0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_16
    };
    let mut buf: [c_char; 128] = [(0 as c_char); 128];
    let mut len: i32 = 0_i32;
    let mut val: u8 = 0_u8;
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (scenario_file_name).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { GlyphX_Debug_Print_64(c"Failed to find scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((scenario_file_name).cast_const()) });
        return (false);
    } else {
        (unsafe { GlyphX_Debug_Print_64(c"Opened scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((scenario_file_name).cast_const()) });
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (buffer as *mut c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89))
                    .wrapping_sub(1_u32),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92)) = 0_u32;
    len = ((cnc_strlen((buffer).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                val = ((*buffer.offset((i) as isize)) as u8);
                (unsafe {
                    Add_CRC_12(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92))
                            as *mut u32),
                        (val as u32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_99)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_100)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie2_102)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win2".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie3_103)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win3".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie4_104)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win4".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_105)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_106)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) = ((unsafe {
            WWGetPrivateProfileInt_69(
                c"Basic".as_ptr(),
                c"BuildLevel".as_ptr(),
                98,
                (buffer).cast_const(),
            )
        }) as u32);
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsJurassic)
        && (*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_114))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) = 98_u32;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)) = ThemeType_THEME_NONE;
    (unsafe {
        let _output: *mut c_char = buf.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 128]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            c"No Theme".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)) = (unsafe {
        ThemeControlClass::From_Name(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_133)),
            (buf.as_mut_ptr()).cast_const(),
        )
    });
    (unsafe { TeamTypeClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { HouseClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { TriggerClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
            buffer,
        )
    });
    (unsafe { Call_Back_66() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            WWGetPrivateProfileString_68(
                c"Basic".as_ptr(),
                c"Player".as_ptr(),
                c"GoodGuy".as_ptr(),
                buf.as_mut_ptr(),
                127_u32,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) = (unsafe {
            WWGetPrivateProfileInt_69(
                c"Basic".as_ptr(),
                c"CarryOverMoney".as_ptr(),
                100,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) = ((unsafe {
            Cardinal_To_Fixed_13(
                100_u32,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
            )
        })
            as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)) = (unsafe {
            WWGetPrivateProfileInt_69(
                c"Basic".as_ptr(),
                c"CarryOverCap".as_ptr(),
                -1_i32,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108)) = (unsafe {
            HouseClass::As_Pointer(
                (unsafe { HouseTypeClass::From_Name((buf.as_mut_ptr()).cast_const()) }),
            )
        });
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).IsHuman = true;
        let mut carryover: i32 = 0_i32;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)) != (-1_i32)) {
            carryover = (if (((unsafe {
                Fixed_To_Cardinal_14(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110)) as u32),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
                )
            }) as i32)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)))
            {
                ((unsafe {
                    Fixed_To_Cardinal_14(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110))
                            as u32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112))
                            as u32),
                    )
                }) as i32)
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111))
            });
        } else {
            carryover = ((unsafe {
                Fixed_To_Cardinal_14(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_110)) as u32),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
                )
            }) as i32);
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).Credits += carryover;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).InitialCredits +=
            carryover;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsJurassic {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).ActLike =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_109));
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsEasy {
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))),
                    DiffType_DIFF_EASY,
                )
            });
        } else if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsDifficult {
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))),
                    DiffType_DIFF_HARD,
                )
            });
        }
    } else {
        (unsafe { GlyphX_Assign_Houses_65() });
    }
    if fresh {
        if !(unsafe {
            MapClass::Read_Binary_File(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                bin_file_name,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92))
                    as *mut u32),
            )
        }) {
            (unsafe { TemplateClass::Read_INI(buffer) });
        }
    }
    (unsafe { Call_Back_66() });
    (unsafe { TerrainClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { UnitClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { AircraftClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { InfantryClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { BuildingClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe {
        BaseClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_132)),
            buffer,
        )
    });
    (unsafe { Call_Back_66() });
    (unsafe { OverlayClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    (unsafe { SmudgeClass::Read_INI(buffer) });
    (unsafe { Call_Back_66() });
    let mut stage: *mut c_char =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize]
            as *mut c_char);
    (*stage) = ('\0' as c_char);
    let mut index: i32 = 1;
    'loop_: while true {
        let mut len: i32 = ((((::std::mem::size_of::<[c_char; 512]>() as u64).wrapping_sub(
            (cnc_strlen(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98)).as_mut_ptr())
                    .cast_const(),
            ) as u64),
        ))
        .wrapping_sub(1_u64)) as i32);
        if ((len) <= (0)) {
            break;
        }
        let mut buff: [c_char; 16] = [(0 as c_char); 16];
        (unsafe {
            cnc_sprintf(
                buff.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(index.postfix_inc()).into()]),
            )
        });
        (*stage) = ('\0' as c_char);
        (unsafe {
            WWGetPrivateProfileString_68(
                c"Briefing".as_ptr(),
                (buff.as_mut_ptr()).cast_const(),
                c"".as_ptr(),
                stage,
                (len as u32),
                (buffer).cast_const(),
            )
        });
        if ((cnc_strlen((stage).cast_const())) == (0_usize)) {
            break;
        }
        (unsafe { cnc_strcat(stage, c" ".as_ptr()) });
        stage = (stage).wrapping_add(cnc_strlen((stage).cast_const()) as usize);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize] as i32)
        == (('\0' as c_char) as i32))
    {
        {
            let mut __tmp_17 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                    as *mut c_void)
            };
            let mut byte_0 = __tmp_17 as *mut u8;
            for offset in
                0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_17
        };
        {
            let mut __tmp_18: CCFileClass = std::mem::zeroed();
            (unsafe {
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(&raw mut __tmp_18, c"MISSION.INI".as_ptr());
                        &mut __tmp_18
                    }),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                        as *mut c_void),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)),
                )
            })
        };
        let mut buffer: *mut c_char = (unsafe {
            let _ptr: *mut c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88))
                    as *mut c_void);
            let _off: i32 = ((cnc_strlen(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88)).cast_const(),
            )) as i32);
            Add_Long_To_Pointer_17(_ptr, _off)
        });
        let mut work: *mut c_char =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))[(0) as usize]
                as *mut c_char);
        let mut index: i32 = 1;
        'loop_: while true {
            let mut buff: [c_char; 16] = [(0 as c_char); 16];
            (unsafe {
                cnc_sprintf(
                    buff.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([(index.postfix_inc()).into()]),
                )
            });
            (*work) = ('\0' as c_char);
            (unsafe {
                WWGetPrivateProfileString_68(
                    root,
                    (buff.as_mut_ptr()).cast_const(),
                    c"".as_ptr(),
                    work,
                    ((((::std::mem::size_of::<[c_char; 512]>() as u64).wrapping_sub(
                        (cnc_strlen(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_98))
                                .as_mut_ptr())
                            .cast_const(),
                        ) as u64),
                    ))
                    .wrapping_sub(1_u64)) as u32),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88)).cast_const(),
                )
            });
            if ((cnc_strlen((work).cast_const())) == (0_usize)) {
                break;
            }
            (unsafe { cnc_strcat(work, c" ".as_ptr()) });
            work = (work).wrapping_add(cnc_strlen((work).cast_const()) as usize);
        }
    }
    (unsafe {
        MapClass::Overpass(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)))
    });
    (unsafe { Call_Back_66() });
    (unsafe { Fixup_Scenario_60() });
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
        != (GameType_GAME_NORMAL as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_2PLAYER as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
    {
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_123)) != 0))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_116)))
        {
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBlitz_128)) = 0;
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_116)) {
            let mut save_init: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)) = 0;
            (unsafe { Create_Units_143() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)) = save_init;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_122)) != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_117)))
                {
                    'for_body: {
                        (unsafe {
                            MapClass::Place_Random_Crate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    (unsafe { Call_Back_66() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_dec();
    return (true);
}
pub unsafe fn Read_Movies_From_Scenario_Ini_145(
    mut root: *mut c_char,
    mut fresh: bool,
) -> bool {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut fname: [c_char; 18] = [(0 as c_char); 18];
    let mut len: i32 = 0_i32;
    let mut val: u8 = 0_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_inc();
    buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88));
    {
        let mut __tmp_19 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_19 as *mut u8;
        for offset in
            0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_19
    };
    if fresh {
        (unsafe { Clear_Scenario_59() });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) != (-2_i32)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) >= (20_u32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) < (60_u32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_94)) as i32)
                == (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 2;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) != (1_u32)) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)) >= (60_u32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = -1_i32;
                } else {
                    'switch: {
                        match {
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32)
                        } {
                            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 0;
                                break 'switch;
                            }
                            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = 1;
                                break 'switch;
                            }
                            _ => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) =
                                    -1_i32;
                                break 'switch;
                            }
                        }
                    };
                }
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)) = -1_i32;
            }
        }
    }
    if !(unsafe {
        Force_CD_Available_61((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_93)))
    }) {
        (unsafe { Prog_End_62(c"Read_Scenario_Ini - CD not found".as_ptr(), true) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_115)) {
            cpp2rust_exit(1);
        }
    }
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([CrtArg::Str(root)]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (fname.as_mut_ptr()).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { GlyphX_Debug_Print_64(c"Failed to find scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((fname.as_mut_ptr()).cast_const()) });
        return (false);
    } else {
        (unsafe { GlyphX_Debug_Print_64(c"Opened scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_64((fname.as_mut_ptr()).cast_const()) });
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (buffer as *mut c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89))
                    .wrapping_sub(1_u32),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92)) = 0_u32;
    len = ((cnc_strlen((buffer).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                val = ((*buffer.offset((i) as isize)) as u8);
                (unsafe {
                    Add_CRC_12(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_92))
                            as *mut u32),
                        (val as u32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_99)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_100)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie2_102)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win2".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie3_103)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win3".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie4_104)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Win4".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_105)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_106)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            c"x".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)) = ThemeType_THEME_NONE;
    (unsafe {
        let _output: *mut c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MovieThemeName_107)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 18]>() as u32);
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            c"No Theme".as_ptr(),
            _output,
            _size,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90)).postfix_dec();
    return (true);
}
pub unsafe fn Write_Scenario_Ini_146(mut root: *mut c_char) {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut fname: [c_char; 18] = [(0 as c_char); 18];
    let mut house: HousesType = (0 as c_char);
    let mut file: CCFileClass = std::mem::zeroed();
    buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_88));
    {
        let mut __tmp_20 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_20 as *mut u8;
        for offset in
            0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_20
    };
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_95)) as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                house = HousesType_HOUSE_GOOD;
                break 'switch;
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                house = HousesType_HOUSE_BAD;
                break 'switch;
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_JP as i32) => {
                house = HousesType_HOUSE_JP;
                break 'switch;
            }
            _ => {
                house = HousesType_HOUSE_MULTI1;
                break 'switch;
            }
        }
    };
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([CrtArg::Str(root)]),
        )
    });
    (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
    if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (buffer as *mut c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89))
                    .wrapping_sub(1_u32),
            )
        });
    } else {
        (unsafe {
            cnc_sprintf(
                buffer,
                c"; Scenario %d control for house %s.\r\n".as_ptr(),
                Box::new([
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_91)).into(),
                    CrtArg::Str((*(unsafe { HouseTypeClass::As_Reference(house) })).IniName.as_mut_ptr()),
                ]),
            )
        });
    }
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_99)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_100)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Win2".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Win3".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Win4".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_101)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_105)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_106)).as_mut_ptr())
                .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Player".as_ptr(),
            ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108))).Class)
                .IniName
                .as_mut_ptr())
            .cast_const(),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileString_71(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            (unsafe {
                ThemeControlClass::Base_Name(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_133)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_113)),
                )
            }),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileInt_74(
            c"Basic".as_ptr(),
            c"BuildLevel".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96)) as i32),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileInt_74(
            c"Basic".as_ptr(),
            c"CarryOverMoney".as_ptr(),
            ((unsafe {
                Fixed_To_Cardinal_14(
                    100_u32,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_112)) as u32),
                )
            }) as i32),
            buffer,
        )
    });
    (unsafe {
        WWWritePrivateProfileInt_74(
            c"Basic".as_ptr(),
            c"CarryOverCap".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverCap_111)),
            buffer,
        )
    });
    (unsafe { TeamTypeClass::Write_INI(buffer, true) });
    (unsafe { TriggerClass::Write_INI(buffer, true) });
    (unsafe {
        MapClass::Write_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
            buffer,
        )
    });
    (unsafe {
        MapClass::Write_Binary(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
            root,
        )
    });
    (unsafe { HouseClass::Write_INI(buffer) });
    (unsafe { UnitClass::Write_INI(buffer) });
    (unsafe { InfantryClass::Write_INI(buffer) });
    (unsafe { BuildingClass::Write_INI(buffer) });
    (unsafe { TerrainClass::Write_INI(buffer) });
    (unsafe { OverlayClass::Write_INI(buffer) });
    (unsafe { SmudgeClass::Write_INI(buffer) });
    (unsafe {
        BaseClass::Write_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_132)),
            buffer,
        )
    });
    (unsafe {
        let _buffer: *mut c_void = (buffer as *mut c_void);
        let _size: u32 = ((cnc_strlen((buffer).cast_const())) as u32);
        CCFileClass::Write(&raw mut file, _buffer, _size)
    });
    {
        let mut __tmp_21 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_21 as *mut u8;
        for offset in
            0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89)) as usize)
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_21
    };
    (unsafe { CCFileClass::Set_Name(&raw mut file, c"MASTER.INI".as_ptr()) });
    if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (buffer as *mut c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_89))
                    .wrapping_sub(1_u32),
            )
        });
    } else {
        (unsafe {
            cnc_sprintf(
                buffer,
                c"; Master Trigger & Team List.\r\n".as_ptr(),
                Box::new([]),
            )
        });
    }
    (unsafe { TeamTypeClass::Write_INI(buffer, false) });
    (unsafe { TriggerClass::Write_INI(buffer, false) });
    (unsafe {
        let _buffer: *mut c_void = (buffer as *mut c_void);
        let _size: u32 = ((cnc_strlen((buffer).cast_const())) as u32);
        CCFileClass::Write(&raw mut file, _buffer, _size)
    });
}
pub unsafe fn Assign_Houses_147() {
    let mut house: HousesType = (0 as c_char);
    let mut pref_house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut house_used: [bool; 6] = [false; 6];
    let mut color_used: [bool; 16] = [false; 16];
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut color: PlayerColorType = (0 as c_char);
    let mut house2: HousesType = (0 as c_char);
    let mut housep2: *mut HouseClass = std::ptr::null_mut();
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            house_used[(i) as usize] = false;
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            color_used[(i) as usize] = false;
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_117))) {
        'for_body: {
            j = (unsafe {
                Random_Pick_22(
                    0,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118)) - (1)),
                )
            });
            if house_used[(j) as usize] {
                i.postfix_dec();
                break 'for_body;
            }
            house = (((j) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            pref_house = (unsafe {
                MPlayerID_To_HousesType_16(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_125))[(i) as usize]
                        as u16),
                )
            });
            color = (unsafe {
                MPlayerID_To_ColorIndex_15(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_125))[(i) as usize]
                        as u16),
                )
            });
            housep = (unsafe { HouseClass::As_Pointer(house) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_126))[(i) as usize] =
                house;
            house_used[(j) as usize] = true;
            color_used[(color) as usize] = true;
            {
                let mut __tmp_22 = { ((*housep).Name.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_22 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_22
            };
            (unsafe {
                cnc_strncpy(
                    (*housep).Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_127))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    (((12) - (1)) as usize),
                )
            });
            (*housep).IsHuman = true;
            (unsafe {
                HouseClass::Init_Data(
                    &raw mut (*housep),
                    color,
                    pref_house,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_121)),
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_125))[(i) as usize]
                as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_119)) as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_108)) = housep;
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118))) {
        'for_body: {
            if ((house_used[(i) as usize] as i32) == (false as i32)) {
                house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
                pref_house = (((unsafe { IRandom_21(0, 1) }) + (HousesType_HOUSE_GOOD as i32))
                    as HousesType);
                'loop__13: while true {
                    color = (unsafe {
                        Random_Pick_23(PlayerColorType_REMAP_FIRST, PlayerColorType_REMAP_LAST)
                    });
                    if ((color_used[(color) as usize] as i32) == (false as i32)) {
                        break;
                    };
                }
                housep = (unsafe { HouseClass::As_Pointer(house) });
                house_used[(i) as usize] = true;
                color_used[(color) as usize] = true;
                (*housep).IsHuman = false;
                (unsafe {
                    HouseClass::Init_Data(
                        &raw mut (*housep),
                        color,
                        pref_house,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_121)),
                    )
                });
            }
        }
        i.postfix_inc();
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118))))
    {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if (*housep).IsHuman {
                break 'for_body;
            }
            house2 = HousesType_HOUSE_MULTI1;
            'loop__14: while ((house2 as i32)
                < ((HousesType_HOUSE_MULTI1 as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118))))
            {
                'for_body_2: {
                    housep2 = (unsafe { HouseClass::As_Pointer(house2) });
                    if (*housep2).IsHuman {
                        break 'for_body_2;
                    }
                    (unsafe { HouseClass::Make_Ally(&raw mut (*housep), house2) });
                }
                (unsafe {
                    let _v: *mut HousesType = &mut house2;
                    operator_post_inc_3(_v, 0)
                });
            }
        }
        (unsafe {
            let _v: *mut HousesType = &mut house;
            operator_post_inc_3(_v, 0)
        });
    }
}
pub unsafe fn Remove_AI_Players_148() {
    let mut i: i32 = 0_i32;
    let mut house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if (((*housep).IsHuman as i32) == (false as i32)) {
                (unsafe { HouseClass::Clobber_All(&raw mut (*housep)) });
            }
        }
        i.postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReserveInfantryIndex_149_SyncCell<T>(T);
impl<T> std::ops::Deref for ReserveInfantryIndex_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReserveInfantryIndex_149_SyncCell<T> {}
unsafe impl<T> Send for ReserveInfantryIndex_149_SyncCell<T> {}

unsafe fn __static_init_ReserveInfantryIndex_149() -> ReserveInfantryIndex_149_SyncCell<i32> {
    ReserveInfantryIndex_149_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ReserveInfantryIndex_149: std::sync::OnceLock<ReserveInfantryIndex_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReserveInfantryIndex_149_get() -> &'static i32 {
    &ReserveInfantryIndex_149.get_or_init(|| unsafe { __static_init_ReserveInfantryIndex_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReserveInfantryIndex_149_get_mut() -> &'static mut i32 {
    let cell = ReserveInfantryIndex_149.get_or_init(|| unsafe { __static_init_ReserveInfantryIndex_149() });
    &mut (*(cell as *const ReserveInfantryIndex_149_SyncCell<i32> as *mut ReserveInfantryIndex_149_SyncCell<i32>)).0
}
pub unsafe fn Reserve_Infantry_150() {
    if ((unsafe {
        CNCIniInfantryHeap::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_137)),
        )
    }) == (unsafe {
        CNCIniInfantryHeap::Length(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_137)),
        )
    })) {
        {
            let mut __p = (unsafe {
                CNCIniInfantryHeap::Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_137)),
                    (*ReserveInfantryIndex_149_get_mut()),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ReserveInfantryIndex_149_get_mut()) =
            (((*ReserveInfantryIndex_149_get_mut()) + (1))
                % (unsafe {
                    CNCIniInfantryHeap::Length(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_137)),
                    )
                }));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReserveUnitIndex_151_SyncCell<T>(T);
impl<T> std::ops::Deref for ReserveUnitIndex_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReserveUnitIndex_151_SyncCell<T> {}
unsafe impl<T> Send for ReserveUnitIndex_151_SyncCell<T> {}

unsafe fn __static_init_ReserveUnitIndex_151() -> ReserveUnitIndex_151_SyncCell<i32> {
    ReserveUnitIndex_151_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ReserveUnitIndex_151: std::sync::OnceLock<ReserveUnitIndex_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReserveUnitIndex_151_get() -> &'static i32 {
    &ReserveUnitIndex_151.get_or_init(|| unsafe { __static_init_ReserveUnitIndex_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReserveUnitIndex_151_get_mut() -> &'static mut i32 {
    let cell = ReserveUnitIndex_151.get_or_init(|| unsafe { __static_init_ReserveUnitIndex_151() });
    &mut (*(cell as *const ReserveUnitIndex_151_SyncCell<i32> as *mut ReserveUnitIndex_151_SyncCell<i32>)).0
}
pub unsafe fn Reserve_Unit_152() {
    if ((unsafe {
        CNCIniUnitHeap::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_136)),
        )
    }) == (unsafe {
        CNCIniUnitHeap::Length(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_136)),
        )
    })) {
        {
            let mut __p = (unsafe {
                CNCIniUnitHeap::Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_136)),
                    (*ReserveUnitIndex_151_get_mut()),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ReserveUnitIndex_151_get_mut()) =
            (((*ReserveUnitIndex_151_get_mut()) + (1))
                % (unsafe {
                    CNCIniUnitHeap::Length(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_136)),
                    )
                }));
    }
}
pub unsafe fn Create_Units_143() {
    let mut tot_units: i32 = 0_i32;
    let mut tot_infantry: i32 = 0_i32;
    let mut waypts: [i16; 26] = [0_i16; 26];
    let mut num_waypts: i32 = 0_i32;
    let mut h: HousesType = (0 as c_char);
    let mut hptr: *mut HouseClass = std::ptr::null_mut();
    let mut centroid: i16 = 0_i16;
    let mut centerpt: i16 = 0_i16;
    let mut u_limit: i32 = 0_i32;
    let mut i_limit: i32 = 0_i32;
    let mut obj: *mut TechnoClass = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut scaleval: i32 = 0_i32;
    (*ReserveInfantryIndex_149_get_mut()) = {
        (*ReserveUnitIndex_151_get_mut()) = 0;
        (*ReserveUnitIndex_151_get_mut())
    };
    i = 0;
    'loop_: while ((i) < (anon_153_NUM_UNIT_CATEGORIES as i32)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96))
                >= ((*utable_155_get_mut())[(i) as usize]
                    .MinLevel as u32))
            {
                u_limit = i;
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (anon_153_NUM_INFANTRY_CATEGORIES as i32)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_96))
                >= ((*utable_155_get_mut())[(i) as usize]
                    .MinLevel as u32))
            {
                i_limit = i;
            }
        }
        i.postfix_inc();
    }
    tot_units =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_124)) * (2)) / (3));
    i = 0;
    'loop_: while ((i) <= (u_limit)) {
        'for_body: {
            (*num_units_156_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_units)) {
        'for_body: {
            (*num_units_156_get_mut())[(j) as usize]
                .postfix_inc();
            j.postfix_inc();
            if ((j) > (u_limit)) {
                j = 0;
            }
        }
        i.postfix_inc();
    }
    tot_infantry =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_124)) - (tot_units));
    i = 0;
    'loop_: while ((i) <= (i_limit)) {
        'for_body: {
            (*num_infantry_159_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_infantry)) {
        'for_body: {
            (*num_infantry_159_get_mut())[(j) as usize]
                .postfix_inc();
            j.postfix_inc();
            if ((j) > (i_limit)) {
                j = 0;
            }
        }
        i.postfix_inc();
    }
    num_waypts = 0;
    i = 0;
    'loop_: while ((i) < (26)) {
        'for_body: {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_129))[(i) as usize]
                as i32)
                != (-1_i32))
            {
                waypts[(num_waypts) as usize] =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_129))[(i) as usize];
                num_waypts.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    h = HousesType_HOUSE_MULTI1;
    'loop_: while ((h as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118))))
    {
        'for_body: {
            hptr = (unsafe { HouseClass::As_Pointer(h) });
            if !(!(hptr).is_null()) {
                break 'for_body;
            }
            centroid = waypts[((*hptr).StartLocationOverride) as usize];
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_120)) != 0) {
                if (*hptr).IsHuman {
                    scaleval = 1;
                } else {
                    let mut ai_player_count: i32 =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_118))
                            - (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_117)));
                    scaleval = 1;
                }
                (unsafe { Reserve_Unit_152() });
                obj = {
                    let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                    UnitClass::construct_1(__p, UnitType_UNIT_MCV, h);
                    __p as *mut TechnoClass
                };
                if !(unsafe {
                    ObjectClass::Unlimbo(obj as *mut ObjectClass,
                        (unsafe { Cell_Coord_9(centroid) }),
                        DirType_DIR_N,
                    )
                }) {
                    if !((unsafe { Scan_Place_Object_160(obj as *mut ObjectClass, centroid) }) != 0) {
                        {
                            let mut __p = obj;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        obj = std::ptr::null_mut();
                    }
                }
                if !(obj).is_null() {
                    (*hptr).FlagHome = 0;
                    (*hptr).FlagLocation = 0;
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134))
                        .IsCaptureTheFlag
                    {
                        (unsafe {
                            HouseClass::Flag_Attach(&raw mut (*hptr), (obj as *mut UnitClass), true)
                        });
                    }
                }
            } else {
                scaleval = 1;
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_134)).IsCaptureTheFlag {
                    (unsafe { Reserve_Unit_152() });
                    obj = {
                        let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                        UnitClass::construct_1(__p, UnitType_UNIT_MHQ, h);
                        __p as *mut TechnoClass
                    };
                    (unsafe {
                        ObjectClass::Unlimbo(obj as *mut ObjectClass,
                            (unsafe { Cell_Coord_9(centroid) }),
                            DirType_DIR_N,
                        )
                    });
                    (*hptr).FlagHome = 0;
                    (*hptr).FlagLocation = 0;
                }
            }
            (*hptr).MaxUnit =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_124))
                    * (scaleval));
            i = 0;
            'loop__15: while ((i) <= (u_limit)) {
                'for_body_3: {
                    centerpt = (unsafe { Clip_Scatter_161(centroid, 4) });
                    j = 0;
                    'loop__16: while ((j)
                        < (((*num_units_156_get_mut())
                            [(i) as usize])
                            * (scaleval)))
                    {
                        'for_body_4: {
                            if (((*hptr).ActLike as i32) == (HousesType_HOUSE_GOOD as i32)) {
                                k = 0;
                                'loop__17: while ((k)
                                    < ((*utable_155_get_mut())[(i) as usize]
                                        .GDICount))
                                {
                                    'for_body_5: {
                                        (unsafe { Reserve_Unit_152() });
                                        obj = {
                                            let mut __p: *mut UnitClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            UnitClass::construct_1(
                                                __p,
                                                (*utable_155_get_mut())
                                                    [(i) as usize]
                                                    .GDIType,
                                                h,
                                            );
                                            __p as *mut TechnoClass
                                        };
                                        if !((unsafe { Scan_Place_Object_160(obj as *mut ObjectClass, centerpt) }) != 0)
                                        {
                                            {
                                                let mut __p = obj;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        } else {
                                            if !((*hptr).IsHuman) {
                                                (unsafe {
                                                    TechnoClass::Set_Mission(
                                                        &raw mut (*obj),
                                                        MissionType_MISSION_GUARD_AREA,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    k.postfix_inc();
                                }
                            } else {
                                k = 0;
                                'loop__18: while ((k)
                                    < ((*utable_155_get_mut())[(i) as usize]
                                        .NODCount))
                                {
                                    'for_body_6: {
                                        (unsafe { Reserve_Unit_152() });
                                        obj = {
                                            let mut __p: *mut UnitClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            UnitClass::construct_1(
                                                __p,
                                                (*utable_155_get_mut())
                                                    [(i) as usize]
                                                    .NODType,
                                                h,
                                            );
                                            __p as *mut TechnoClass
                                        };
                                        if !((unsafe { Scan_Place_Object_160(obj as *mut ObjectClass, centerpt) }) != 0)
                                        {
                                            {
                                                let mut __p = obj;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        } else {
                                            if !((*hptr).IsHuman) {
                                                (unsafe {
                                                    TechnoClass::Set_Mission(
                                                        &raw mut (*obj),
                                                        MissionType_MISSION_GUARD_AREA,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    k.postfix_inc();
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop__19: while ((i) <= (i_limit)) {
                'for_body_7: {
                    centerpt = (unsafe { Clip_Scatter_161(centroid, 4) });
                    j = 0;
                    'loop__20: while ((j)
                        < (((*num_infantry_159_get_mut())
                            [(i) as usize])
                            * (scaleval)))
                    {
                        'for_body_8: {
                            if (((*hptr).ActLike as i32) == (HousesType_HOUSE_GOOD as i32)) {
                                k = 0;
                                'loop__21: while ((k)
                                    < ((*itable_158_get_mut())[(i) as usize]
                                        .GDICount))
                                {
                                    'for_body_9: {
                                        (unsafe { Reserve_Infantry_150() });
                                        obj = {
                                            let mut __p: *mut InfantryClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            InfantryClass::construct_1(
                                                __p,
                                                (*itable_158_get_mut())
                                                    [(i) as usize]
                                                    .GDIType,
                                                h,
                                            );
                                            __p as *mut TechnoClass
                                        };
                                        if !((unsafe { Scan_Place_Object_160(obj as *mut ObjectClass, centerpt) }) != 0)
                                        {
                                            {
                                                let mut __p = obj;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        } else {
                                            if !((*hptr).IsHuman) {
                                                (unsafe {
                                                    TechnoClass::Set_Mission(
                                                        &raw mut (*obj),
                                                        MissionType_MISSION_GUARD_AREA,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    k.postfix_inc();
                                }
                            } else {
                                k = 0;
                                'loop__22: while ((k)
                                    < ((*itable_158_get_mut())[(i) as usize]
                                        .NODCount))
                                {
                                    'for_body_10: {
                                        (unsafe { Reserve_Infantry_150() });
                                        obj = {
                                            let mut __p: *mut InfantryClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            InfantryClass::construct_1(
                                                __p,
                                                (*itable_158_get_mut())
                                                    [(i) as usize]
                                                    .NODType,
                                                h,
                                            );
                                            __p as *mut TechnoClass
                                        };
                                        if !((unsafe { Scan_Place_Object_160(obj as *mut ObjectClass, centerpt) }) != 0)
                                        {
                                            {
                                                let mut __p = obj;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        } else {
                                            if !((*hptr).IsHuman) {
                                                (unsafe {
                                                    TechnoClass::Set_Mission(
                                                        &raw mut (*obj),
                                                        MissionType_MISSION_GUARD_AREA,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    k.postfix_inc();
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            let _v: *mut HousesType = &mut h;
            operator_post_inc_3(_v, 0)
        });
    }
}
pub type anon_153 = u32;
pub const anon_153_NUM_UNIT_CATEGORIES: anon_153 = 8;
pub const anon_153_NUM_INFANTRY_CATEGORIES: anon_153 = 5;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_154 {
    pub MinLevel: i32,
    pub GDICount: i32,
    pub GDIType: UnitType,
    pub NODCount: i32,
    pub NODType: UnitType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct utable_155_SyncCell<T>(T);
impl<T> std::ops::Deref for utable_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for utable_155_SyncCell<T> {}
unsafe impl<T> Send for utable_155_SyncCell<T> {}

unsafe fn __static_init_utable_155() -> utable_155_SyncCell<[anon_154; 8]> {
    utable_155_SyncCell(unsafe {
    [
        anon_154 {
            MinLevel: 0,
            GDICount: 1,
            GDIType: UnitType_UNIT_MTANK,
            NODCount: 2,
            NODType: UnitType_UNIT_LTANK,
        },
        anon_154 {
            MinLevel: 2,
            GDICount: 1,
            GDIType: UnitType_UNIT_JEEP,
            NODCount: 1,
            NODType: UnitType_UNIT_BUGGY,
        },
        anon_154 {
            MinLevel: 3,
            GDICount: 1,
            GDIType: UnitType_UNIT_MLRS,
            NODCount: 1,
            NODType: UnitType_UNIT_ARTY,
        },
        anon_154 {
            MinLevel: 4,
            GDICount: 1,
            GDIType: UnitType_UNIT_APC,
            NODCount: 2,
            NODType: UnitType_UNIT_BUGGY,
        },
        anon_154 {
            MinLevel: 5,
            GDICount: 1,
            GDIType: UnitType_UNIT_JEEP,
            NODCount: 1,
            NODType: UnitType_UNIT_BIKE,
        },
        anon_154 {
            MinLevel: 5,
            GDICount: 2,
            GDIType: UnitType_UNIT_JEEP,
            NODCount: 1,
            NODType: UnitType_UNIT_FTANK,
        },
        anon_154 {
            MinLevel: 6,
            GDICount: 1,
            GDIType: UnitType_UNIT_MSAM,
            NODCount: 1,
            NODType: UnitType_UNIT_MSAM,
        },
        anon_154 {
            MinLevel: 7,
            GDICount: 1,
            GDIType: UnitType_UNIT_HTANK,
            NODCount: 2,
            NODType: UnitType_UNIT_STANK,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static utable_155: std::sync::OnceLock<utable_155_SyncCell<[anon_154; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn utable_155_get() -> &'static [anon_154; 8] {
    &utable_155.get_or_init(|| unsafe { __static_init_utable_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn utable_155_get_mut() -> &'static mut [anon_154; 8] {
    let cell = utable_155.get_or_init(|| unsafe { __static_init_utable_155() });
    &mut (*(cell as *const utable_155_SyncCell<[anon_154; 8]> as *mut utable_155_SyncCell<[anon_154; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_units_156_SyncCell<T>(T);
impl<T> std::ops::Deref for num_units_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_units_156_SyncCell<T> {}
unsafe impl<T> Send for num_units_156_SyncCell<T> {}

unsafe fn __static_init_num_units_156() -> num_units_156_SyncCell<[i32; 8]> {
    num_units_156_SyncCell(unsafe {  [0_i32; 8]
    })
}

/// The static, initialised exactly once.
pub static num_units_156: std::sync::OnceLock<num_units_156_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_units_156_get() -> &'static [i32; 8] {
    &num_units_156.get_or_init(|| unsafe { __static_init_num_units_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_units_156_get_mut() -> &'static mut [i32; 8] {
    let cell = num_units_156.get_or_init(|| unsafe { __static_init_num_units_156() });
    &mut (*(cell as *const num_units_156_SyncCell<[i32; 8]> as *mut num_units_156_SyncCell<[i32; 8]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_157 {
    pub MinLevel: i32,
    pub GDICount: i32,
    pub GDIType: InfantryType,
    pub NODCount: i32,
    pub NODType: InfantryType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct itable_158_SyncCell<T>(T);
impl<T> std::ops::Deref for itable_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for itable_158_SyncCell<T> {}
unsafe impl<T> Send for itable_158_SyncCell<T> {}

unsafe fn __static_init_itable_158() -> itable_158_SyncCell<[anon_157; 5]> {
    itable_158_SyncCell(unsafe {
    [
        anon_157 {
            MinLevel: 0,
            GDICount: 1,
            GDIType: InfantryType_INFANTRY_E1,
            NODCount: 1,
            NODType: InfantryType_INFANTRY_E1,
        },
        anon_157 {
            MinLevel: 1,
            GDICount: 1,
            GDIType: InfantryType_INFANTRY_E2,
            NODCount: 1,
            NODType: InfantryType_INFANTRY_E3,
        },
        anon_157 {
            MinLevel: 3,
            GDICount: 1,
            GDIType: InfantryType_INFANTRY_E3,
            NODCount: 1,
            NODType: InfantryType_INFANTRY_E3,
        },
        anon_157 {
            MinLevel: 5,
            GDICount: 1,
            GDIType: InfantryType_INFANTRY_E3,
            NODCount: 1,
            NODType: InfantryType_INFANTRY_E4,
        },
        anon_157 {
            MinLevel: 7,
            GDICount: 1,
            GDIType: InfantryType_INFANTRY_RAMBO,
            NODCount: 1,
            NODType: InfantryType_INFANTRY_RAMBO,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static itable_158: std::sync::OnceLock<itable_158_SyncCell<[anon_157; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn itable_158_get() -> &'static [anon_157; 5] {
    &itable_158.get_or_init(|| unsafe { __static_init_itable_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn itable_158_get_mut() -> &'static mut [anon_157; 5] {
    let cell = itable_158.get_or_init(|| unsafe { __static_init_itable_158() });
    &mut (*(cell as *const itable_158_SyncCell<[anon_157; 5]> as *mut itable_158_SyncCell<[anon_157; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_infantry_159_SyncCell<T>(T);
impl<T> std::ops::Deref for num_infantry_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_infantry_159_SyncCell<T> {}
unsafe impl<T> Send for num_infantry_159_SyncCell<T> {}

unsafe fn __static_init_num_infantry_159() -> num_infantry_159_SyncCell<[i32; 5]> {
    num_infantry_159_SyncCell(unsafe {  [0_i32; 5]
    })
}

/// The static, initialised exactly once.
pub static num_infantry_159: std::sync::OnceLock<num_infantry_159_SyncCell<[i32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_infantry_159_get() -> &'static [i32; 5] {
    &num_infantry_159.get_or_init(|| unsafe { __static_init_num_infantry_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_infantry_159_get_mut() -> &'static mut [i32; 5] {
    let cell = num_infantry_159.get_or_init(|| unsafe { __static_init_num_infantry_159() });
    &mut (*(cell as *const num_infantry_159_SyncCell<[i32; 5]> as *mut num_infantry_159_SyncCell<[i32; 5]>)).0
}
pub unsafe fn Scan_Place_Object_160(mut obj: *mut ObjectClass, mut cell: i16) -> i32 {
    let mut dist: i32 = 0_i32;
    let mut rot: FacingType = (0 as c_char);
    let mut fcounter: FacingType = (0 as c_char);
    let mut tryval: i32 = 0_i32;
    let mut newcell: i16 = 0_i16;
    let mut techno: *mut TechnoClass = std::ptr::null_mut();
    let mut skipit: i32 = 0_i32;
    if (unsafe {
        MapClass::In_Radar(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
            cell,
        )
    }) {
        techno = (unsafe {
            CellClass::Cell_Techno(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)),
                        cell,
                    )
                })),
            )
        });
        if (!(!(techno).is_null()))
            || ((((unsafe { ObjectClass::What_Am_I(techno as *const ObjectClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
                && (((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32)))
        {
            if (unsafe {
                ObjectClass::Unlimbo(obj as *mut ObjectClass,
                    (unsafe { Cell_Coord_9(cell) }),
                    DirType_DIR_N,
                )
            }) {
                return ((true) as i32);
            }
        }
    }
    dist = 1;
    'loop_: while ((dist) < (32)) {
        'for_body: {
            rot = ((unsafe {
                IRandom_21((FacingType_FACING_N as i32), (FacingType_FACING_NW as i32))
            }) as FacingType);
            tryval = 0;
            'loop__23: while ((tryval) < (2)) {
                'for_body_11: {
                    fcounter = FacingType_FACING_N;
                    'loop__24: while ((fcounter as i32) <= (FacingType_FACING_NW as i32)) {
                        'for_body_12: {
                            skipit = (false as i32);
                            newcell = (unsafe { Clip_Move_162(cell, rot, dist) });
                            if ((tryval) > (0)) {
                                newcell = (unsafe { Clip_Scatter_161(newcell, 1) });
                            }
                            if ((newcell as i32) == (cell as i32)) {
                                skipit = (true as i32);
                            }
                            if !(skipit != 0) {
                                techno = (unsafe {
                                    CellClass::Cell_Techno(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_131,
                                                )),
                                                newcell,
                                            )
                                        })),
                                    )
                                });
                                if (!(!(techno).is_null()))
                                    || ((((unsafe { ObjectClass::What_Am_I(techno as *const ObjectClass) })
                                        as i32)
                                        == (RTTIType_RTTI_INFANTRY as i32))
                                        && (((unsafe {
                                            ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                                        }) as i32)
                                            == (RTTIType_RTTI_INFANTRY as i32)))
                                {
                                    if (unsafe {
                                        ObjectClass::Unlimbo(obj as *mut ObjectClass,
                                            (unsafe { Cell_Coord_9(newcell) }),
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        return ((true) as i32);
                                    }
                                }
                            }
                            (unsafe {
                                let _v: *mut FacingType = &mut rot;
                                operator_post_inc_1(_v, 0)
                            });
                            if ((rot as i32) > (FacingType_FACING_NW as i32)) {
                                rot = FacingType_FACING_N;
                            }
                        }
                        (unsafe {
                            let _v: *mut FacingType = &mut fcounter;
                            operator_post_inc_1(_v, 0)
                        });
                    }
                }
                tryval.postfix_inc();
            }
        }
        dist.postfix_inc();
    }
    return ((false) as i32);
}
pub unsafe fn Sort_Cells_163(mut cells: *mut i16, mut numcells: i32, mut outcells: *mut i16) {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut num_sorted: i32 = 0;
    let mut num_unsorted: i32 = numcells;
    j = (unsafe { Random_Pick_22(0, ((numcells) - (1))) });
    (*outcells.offset((0) as isize)) = (*cells.offset((j) as isize));
    num_sorted.postfix_inc();
    k = j;
    'loop_: while ((k) < ((num_unsorted) - (1))) {
        'for_body: {
            (*cells.offset((k) as isize)) = (*cells.offset(((k) + (1)) as isize));
        }
        k.postfix_inc();
    }
    num_unsorted.postfix_dec();
    i = 0;
    'loop_: while ((i) < (numcells)) {
        'for_body: {
            j = (unsafe { Furthest_Cell_164(outcells, num_sorted, cells, num_unsorted) });
            (*outcells.offset((num_sorted) as isize)) = (*cells.offset((j) as isize));
            num_sorted.postfix_inc();
            k = j;
            'loop__25: while ((k) < ((num_unsorted) - (1))) {
                'for_body_13: {
                    (*cells.offset((k) as isize)) = (*cells.offset(((k) + (1)) as isize));
                }
                k.postfix_inc();
            }
            num_unsorted.postfix_dec();
        }
        i.postfix_inc();
    }
}
pub unsafe fn Furthest_Cell_164(
    mut cells: *mut i16,
    mut numcells: i32,
    mut tcells: *mut i16,
    mut numtcells: i32,
) -> i32 {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut mindist: i32 = 0_i32;
    let mut maxmindist: i32 = 0_i32;
    let mut maxmin_idx: i32 = 0_i32;
    let mut dist: i32 = 0_i32;
    maxmindist = 0;
    maxmin_idx = 0;
    i = 0;
    'loop_: while ((i) < (numtcells)) {
        'for_body: {
            mindist = 65535;
            j = 0;
            'loop__26: while ((j) < (numcells)) {
                'for_body_14: {
                    dist = (unsafe {
                        Distance_11(
                            (*tcells.offset((i) as isize)),
                            (*cells.offset((j) as isize)),
                        )
                    });
                    if ((dist) <= (mindist)) {
                        mindist = dist;
                    }
                }
                j.postfix_inc();
            }
            if ((mindist) >= (maxmindist)) {
                maxmindist = mindist;
                maxmin_idx = i;
            }
        }
        i.postfix_inc();
    }
    return (maxmin_idx);
}
pub unsafe fn Clip_Scatter_161(mut cell: i16, mut maxdist: i32) -> i16 {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut xdist: i32 = 0_i32;
    let mut ydist: i32 = 0_i32;
    let mut xmin: i32 = 0_i32;
    let mut xmax: i32 = 0_i32;
    let mut ymin: i32 = 0_i32;
    let mut ymax: i32 = 0_i32;
    x = (unsafe { Cell_X_7(cell) });
    y = (unsafe { Cell_Y_8(cell) });
    xmin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellX;
    xmax =
        (((xmin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellWidth)) - (1));
    ymin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellY;
    ymax = (((ymin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellHeight))
        - (1));
    xdist = (unsafe { IRandom_21(0, maxdist) });
    if ((unsafe { IRandom_21(0, 1) }) == (0)) {
        x += xdist;
        if ((x) > (xmax)) {
            x = xmax;
        }
    } else {
        x -= xdist;
        if ((x) < (xmin)) {
            x = xmin;
        }
    }
    ydist = (unsafe { IRandom_21(0, maxdist) });
    if ((unsafe { IRandom_21(0, 1) }) == (0)) {
        y += ydist;
        if ((y) > (ymax)) {
            y = ymax;
        }
    } else {
        y -= ydist;
        if ((y) < (ymin)) {
            y = ymin;
        }
    }
    return (unsafe { XY_Cell_6(x, y) });
}
pub unsafe fn Clip_Move_162(mut cell: i16, mut facing: FacingType, mut dist: i32) -> i16 {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut xmin: i32 = 0_i32;
    let mut xmax: i32 = 0_i32;
    let mut ymin: i32 = 0_i32;
    let mut ymax: i32 = 0_i32;
    x = (unsafe { Cell_X_7(cell) });
    y = (unsafe { Cell_Y_8(cell) });
    xmin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellX;
    xmax =
        (((xmin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellWidth)) - (1));
    ymin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellY;
    ymax = (((ymin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_131)).MapCellHeight))
        - (1));
    'switch: {
        match { (facing as i32) } {
            __v if __v == (FacingType_FACING_N as i32) => {
                y -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_NE as i32) => {
                x += dist;
                y -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_E as i32) => {
                x += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_SE as i32) => {
                x += dist;
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_S as i32) => {
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_SW as i32) => {
                x -= dist;
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_W as i32) => {
                x -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_NW as i32) => {
                x -= dist;
                y -= dist;
                break 'switch;
            }
            _ => {}
        }
    };
    if ((x) > (xmax)) {
        x = xmax;
    }
    if ((x) < (xmin)) {
        x = xmin;
    }
    if ((y) > (ymax)) {
        y = ymax;
    }
    if ((y) < (ymin)) {
        y = ymin;
    }
    return (unsafe { XY_Cell_6(x, y) });
}
pub unsafe fn __cpp2rust_init_globals() {
    *ReserveInfantryIndex_149_get();
    *ReserveUnitIndex_151_get();
}

// -- Stub state, defined here (the C++ side is cpp/extracted/ini_td/
// -- inistub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. Names carry cpp2rust's numeric
// -- suffixes for this TU order; main() asserts each one is referenced.
pub static mut CNC_Ini_ShapeStorage: [c_char; 16384] = [0; 16384];
pub static mut CNC_Ini_RandomState_19: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 1);
pub static mut CNC_Ini_RandomCalls_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_UnlimboResult_24: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_ForceCDResult_25: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_MapReadBinaryResult_26: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_MapReadBinaryFileResult_27: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_InRadarResult_28: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_ThemeFromName_29: std::cell::LazyCell<ThemeType> = std::cell::LazyCell::new(|| -1);
pub static mut CNC_Ini_HouseFromNameResult_30: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ClearScenarioCalls_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_FixupScenarioCalls_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ForceCDCalls_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ForceCDLastArg_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ProgEndCalls_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ProgEndLast_36: std::cell::LazyCell<[c_char; 128]> = std::cell::LazyCell::new(|| [0; 128]);
pub static mut CNC_Ini_DebugPrintCalls_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_DebugPrintLast_38: std::cell::LazyCell<[c_char; 128]> = std::cell::LazyCell::new(|| [0; 128]);
pub static mut CNC_Ini_GlyphXAssignCalls_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CallBackCalls_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ThemeFromNameCalls_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ThemeFromNameLast_42: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_ThemeBaseName_43: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_HouseFromNameCalls_44: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_HouseFromNameLast_45: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_ReadINIMask_46: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ReadINITotal_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_WriteINIMask_48: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_WriteINITotal_49: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapReadBinaryCalls_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapReadBinaryFileCalls_51: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapWriteBinaryCalls_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapOverpassCalls_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapPlaceCrateCalls_54: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ObjectsCreated_55: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_Files_75: std::cell::LazyCell<[CNCIniFileEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_FilesCount_76: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CreatedUnitTypes_78: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedUnitHouses_79: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedUnitCount_80: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CreatedInfantryTypes_81: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedInfantryHouses_82: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedInfantryCount_83: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_Triggers_86: std::cell::LazyCell<[CNCIniTriggerEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_TriggersCount_87: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut _ShapeBuffer_88: std::cell::LazyCell<*mut c_char> = std::cell::LazyCell::new(|| std::ptr::addr_of_mut!(CNC_Ini_ShapeStorage) as *mut c_char);
pub static mut _ShapeBufferSize_89: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 16384);
pub static mut ScenarioInit_90: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Scenario_91: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioCRC_92: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut RequiredCD_93: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_94: std::cell::LazyCell<GameType> = std::cell::LazyCell::new(|| 0);
pub static mut ScenPlayer_95: std::cell::LazyCell<ScenarioPlayerType> = std::cell::LazyCell::new(|| -1);
pub static mut BuildLevel_96: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioName_97: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut BriefingText_98: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut IntroMovie_99: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut BriefMovie_100: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie_101: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie2_102: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie3_103: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie4_104: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut LoseMovie_105: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut ActionMovie_106: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut MovieThemeName_107: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut PlayerPtr_108: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Whom_109: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| -1);
pub static mut CarryOverMoney_110: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverCap_111: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverPercent_112: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut TransitTheme_113: std::cell::LazyCell<ThemeType> = std::cell::LazyCell::new(|| -1);
pub static mut AreThingiesEnabled_114: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RunningAsDLL_115: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_116: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut MPlayerCount_117: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerMax_118: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerLocalID_119: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_120: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCredits_121: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerGoodies_122: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerGhosts_123: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerUnitCount_124: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerID_125: std::cell::LazyCell<[u8; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_126: std::cell::LazyCell<[HousesType; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerNames_127: std::cell::LazyCell<[[c_char; 12]; 6]> = std::cell::LazyCell::new(|| [[0; 12]; 6]);
pub static mut MPlayerBlitz_128: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Waypoint_129: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [-1; 28]);
pub static mut CellTriggers_130: std::cell::LazyCell<[*mut TriggerClass; 4096]> = std::cell::LazyCell::new(|| [std::ptr::null_mut(); 4096]);
pub static mut Map_131: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_132: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Theme_133: std::cell::LazyCell<ThemeControlClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_134: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_135: std::cell::LazyCell<CNCIniBuildingHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_136: std::cell::LazyCell<CNCIniUnitHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_137: std::cell::LazyCell<CNCIniInfantryHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_Houses_138: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_HouseTypes_139: std::cell::LazyCell<[HouseTypeClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

/// Restore the static-initializer state `inistub.cpp` sets (house-type
/// prefixes/names, HouseClass back-pointers and defaults, map dimensions).
/// Idempotent; the wrapper's reset calls it before harness setup.
pub unsafe fn CNC_Ini_InitStatics() {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Houses_138);
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseTypes_139);
    // Indexed by HousesType value: HOUSE_GOOD=0, HOUSE_BAD=1,
    // HOUSE_NEUTRAL=2, HOUSE_JP=3, HOUSE_MULTI1..6=4..9.
    let prefixes: [c_char; 10] = [b'G' as c_char, b'B' as c_char, b'N' as c_char, b'J' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char];
    let names: [&str; 10] = ["GoodGuy", "BadGuy", "Neutral", "JP", "Multi1", "Multi2", "Multi3", "Multi4", "Multi5", "Multi6"];
    for i in 0..10usize {
        types[i].Prefix = prefixes[i];
        let nb = names[i].as_bytes();
        let mut j = 0usize;
        while j < nb.len() && j < 31 {
            types[i].IniName[j] = nb[j] as c_char;
            j += 1;
        }
        types[i].IniName[j] = 0;
        houses[i].ActLike = -1;
        houses[i].Class = &mut types[i];
    }
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_131);
    map.MapCellX = 0;
    map.MapCellY = 0;
    map.MapCellWidth = 64;
    map.MapCellHeight = 64;
}

/// `exit()` lowering (the shipped unit exits when the CD is missing and
/// the game is not running as a DLL).
pub unsafe fn cpp2rust_exit(code: i32) {
    std::process::exit(code);
}

/// `strcat` has no libcshim spelling; the unbounded strncat is it.
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    cnc_strncat(dest, src, usize::MAX)
}
