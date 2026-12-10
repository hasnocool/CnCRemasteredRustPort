use std::ffi::{c_char, c_void};
pub unsafe fn Init_Lrotl_0(mut x: u32, mut n: i32) -> u32 {
    return (((x) << (n)) | ((x) >> ((32) - (n))));
}
pub unsafe fn strupr_1(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn strrev_2(mut s: *mut c_char) -> *mut c_char {
    let mut n: i32 = ((cnc_strlen((s).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((n) / (2))) {
            'for_body: {
                let mut t: c_char = (*s.offset((i) as isize));
                (*s.offset((i) as isize)) = (*s.offset((((n) - (1)) - (i)) as isize));
                (*s.offset((((n) - (1)) - (i)) as isize)) = t;
            }
            i.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn stricmp_3(mut a: *const c_char, mut b: *const c_char) -> i32 {
    return cnc_strcasecmp(a, b);
}
pub unsafe fn strnicmp_4(
    mut a: *const c_char,
    mut b: *const c_char,
    mut n: usize,
) -> i32 {
    return (unsafe { strncasecmp_5(a, b, n) });
}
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
pub unsafe fn operator_inc_6(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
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
pub unsafe fn operator_inc_7(mut p: *mut PlayerColorType) -> PlayerColorType {
    (*p) = ((((*p) as i32) + (1)) as PlayerColorType);
    return (*p);
}
pub unsafe fn operator_post_inc_8(mut p: *mut PlayerColorType, mut _a1: i32) -> PlayerColorType {
    let mut o: PlayerColorType = (*p);
    (unsafe {
        let _p: *mut PlayerColorType = p;
        operator_inc_7(_p)
    });
    return o;
}
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type ThemeType = c_char;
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
pub unsafe fn operator_dec_9(v: *mut VQType) -> *mut VQType {
    (*v) = ((((*v) as i32) - (1)) as VQType);
    return v;
}
pub unsafe fn operator_post_dec_10(v: *mut VQType, mut _a1: i32) -> VQType {
    let mut o: VQType = (*v);
    (unsafe {
        let _v: *mut VQType = v;
        operator_dec_9(_v)
    });
    return o;
}
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type ScenarioPlayerType = i32;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = i32;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = i32;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub type ModemGameType = u32;
pub const ModemGameType_MODEM_NULL_HOST: ModemGameType = 0;
pub const ModemGameType_MODEM_NULL_JOIN: ModemGameType = 1;
pub const ModemGameType_MODEM_DIALER: ModemGameType = 2;
pub const ModemGameType_MODEM_ANSWERER: ModemGameType = 3;
pub type CommProtocolType = u32;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub const CommProtocolType_DEFAULT_COMM_PROTOCOL: CommProtocolType = 0;
pub type MouseType = u32;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_N: MouseType = 1;
pub const MouseType_MOUSE_NE: MouseType = 2;
pub const MouseType_MOUSE_E: MouseType = 3;
pub const MouseType_MOUSE_SE: MouseType = 4;
pub const MouseType_MOUSE_S: MouseType = 5;
pub const MouseType_MOUSE_SW: MouseType = 6;
pub const MouseType_MOUSE_W: MouseType = 7;
pub const MouseType_MOUSE_NW: MouseType = 8;
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type VoxType = i32;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_FIRST: VoxType = 0;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STRUCT_COUNT_11_SyncCell<T>(T);
impl<T> std::ops::Deref for STRUCT_COUNT_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STRUCT_COUNT_11_SyncCell<T> {}
unsafe impl<T> Send for STRUCT_COUNT_11_SyncCell<T> {}

unsafe fn __static_init_STRUCT_COUNT_11() -> STRUCT_COUNT_11_SyncCell<i32> {
    STRUCT_COUNT_11_SyncCell(unsafe {  87 
    })
}

/// The static, initialised exactly once.
pub static STRUCT_COUNT_11: std::sync::OnceLock<STRUCT_COUNT_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STRUCT_COUNT_11_get() -> &'static i32 {
    &STRUCT_COUNT_11.get_or_init(|| unsafe { __static_init_STRUCT_COUNT_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STRUCT_COUNT_11_get_mut() -> &'static mut i32 {
    let cell = STRUCT_COUNT_11.get_or_init(|| unsafe { __static_init_STRUCT_COUNT_11() });
    &mut (*(cell as *const STRUCT_COUNT_11_SyncCell<i32> as *mut STRUCT_COUNT_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AIRCRAFT_COUNT_12_SyncCell<T>(T);
impl<T> std::ops::Deref for AIRCRAFT_COUNT_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AIRCRAFT_COUNT_12_SyncCell<T> {}
unsafe impl<T> Send for AIRCRAFT_COUNT_12_SyncCell<T> {}

unsafe fn __static_init_AIRCRAFT_COUNT_12() -> AIRCRAFT_COUNT_12_SyncCell<i32> {
    AIRCRAFT_COUNT_12_SyncCell(unsafe {  7 
    })
}

/// The static, initialised exactly once.
pub static AIRCRAFT_COUNT_12: std::sync::OnceLock<AIRCRAFT_COUNT_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AIRCRAFT_COUNT_12_get() -> &'static i32 {
    &AIRCRAFT_COUNT_12.get_or_init(|| unsafe { __static_init_AIRCRAFT_COUNT_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AIRCRAFT_COUNT_12_get_mut() -> &'static mut i32 {
    let cell = AIRCRAFT_COUNT_12.get_or_init(|| unsafe { __static_init_AIRCRAFT_COUNT_12() });
    &mut (*(cell as *const AIRCRAFT_COUNT_12_SyncCell<i32> as *mut AIRCRAFT_COUNT_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INFANTRY_COUNT_13_SyncCell<T>(T);
impl<T> std::ops::Deref for INFANTRY_COUNT_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INFANTRY_COUNT_13_SyncCell<T> {}
unsafe impl<T> Send for INFANTRY_COUNT_13_SyncCell<T> {}

unsafe fn __static_init_INFANTRY_COUNT_13() -> INFANTRY_COUNT_13_SyncCell<i32> {
    INFANTRY_COUNT_13_SyncCell(unsafe {  26 
    })
}

/// The static, initialised exactly once.
pub static INFANTRY_COUNT_13: std::sync::OnceLock<INFANTRY_COUNT_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INFANTRY_COUNT_13_get() -> &'static i32 {
    &INFANTRY_COUNT_13.get_or_init(|| unsafe { __static_init_INFANTRY_COUNT_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INFANTRY_COUNT_13_get_mut() -> &'static mut i32 {
    let cell = INFANTRY_COUNT_13.get_or_init(|| unsafe { __static_init_INFANTRY_COUNT_13() });
    &mut (*(cell as *const INFANTRY_COUNT_13_SyncCell<i32> as *mut INFANTRY_COUNT_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BULLET_COUNT_14_SyncCell<T>(T);
impl<T> std::ops::Deref for BULLET_COUNT_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BULLET_COUNT_14_SyncCell<T> {}
unsafe impl<T> Send for BULLET_COUNT_14_SyncCell<T> {}

unsafe fn __static_init_BULLET_COUNT_14() -> BULLET_COUNT_14_SyncCell<i32> {
    BULLET_COUNT_14_SyncCell(unsafe {  18 
    })
}

/// The static, initialised exactly once.
pub static BULLET_COUNT_14: std::sync::OnceLock<BULLET_COUNT_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BULLET_COUNT_14_get() -> &'static i32 {
    &BULLET_COUNT_14.get_or_init(|| unsafe { __static_init_BULLET_COUNT_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BULLET_COUNT_14_get_mut() -> &'static mut i32 {
    let cell = BULLET_COUNT_14.get_or_init(|| unsafe { __static_init_BULLET_COUNT_14() });
    &mut (*(cell as *const BULLET_COUNT_14_SyncCell<i32> as *mut BULLET_COUNT_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ANIM_COUNT_15_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIM_COUNT_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIM_COUNT_15_SyncCell<T> {}
unsafe impl<T> Send for ANIM_COUNT_15_SyncCell<T> {}

unsafe fn __static_init_ANIM_COUNT_15() -> ANIM_COUNT_15_SyncCell<i32> {
    ANIM_COUNT_15_SyncCell(unsafe {  89 
    })
}

/// The static, initialised exactly once.
pub static ANIM_COUNT_15: std::sync::OnceLock<ANIM_COUNT_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIM_COUNT_15_get() -> &'static i32 {
    &ANIM_COUNT_15.get_or_init(|| unsafe { __static_init_ANIM_COUNT_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIM_COUNT_15_get_mut() -> &'static mut i32 {
    let cell = ANIM_COUNT_15.get_or_init(|| unsafe { __static_init_ANIM_COUNT_15() });
    &mut (*(cell as *const ANIM_COUNT_15_SyncCell<i32> as *mut ANIM_COUNT_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UNIT_COUNT_16_SyncCell<T>(T);
impl<T> std::ops::Deref for UNIT_COUNT_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UNIT_COUNT_16_SyncCell<T> {}
unsafe impl<T> Send for UNIT_COUNT_16_SyncCell<T> {}

unsafe fn __static_init_UNIT_COUNT_16() -> UNIT_COUNT_16_SyncCell<i32> {
    UNIT_COUNT_16_SyncCell(unsafe {  22 
    })
}

/// The static, initialised exactly once.
pub static UNIT_COUNT_16: std::sync::OnceLock<UNIT_COUNT_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UNIT_COUNT_16_get() -> &'static i32 {
    &UNIT_COUNT_16.get_or_init(|| unsafe { __static_init_UNIT_COUNT_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UNIT_COUNT_16_get_mut() -> &'static mut i32 {
    let cell = UNIT_COUNT_16.get_or_init(|| unsafe { __static_init_UNIT_COUNT_16() });
    &mut (*(cell as *const UNIT_COUNT_16_SyncCell<i32> as *mut UNIT_COUNT_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VESSEL_COUNT_17_SyncCell<T>(T);
impl<T> std::ops::Deref for VESSEL_COUNT_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VESSEL_COUNT_17_SyncCell<T> {}
unsafe impl<T> Send for VESSEL_COUNT_17_SyncCell<T> {}

unsafe fn __static_init_VESSEL_COUNT_17() -> VESSEL_COUNT_17_SyncCell<i32> {
    VESSEL_COUNT_17_SyncCell(unsafe {  7 
    })
}

/// The static, initialised exactly once.
pub static VESSEL_COUNT_17: std::sync::OnceLock<VESSEL_COUNT_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VESSEL_COUNT_17_get() -> &'static i32 {
    &VESSEL_COUNT_17.get_or_init(|| unsafe { __static_init_VESSEL_COUNT_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VESSEL_COUNT_17_get_mut() -> &'static mut i32 {
    let cell = VESSEL_COUNT_17.get_or_init(|| unsafe { __static_init_VESSEL_COUNT_17() });
    &mut (*(cell as *const VESSEL_COUNT_17_SyncCell<i32> as *mut VESSEL_COUNT_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEMPLATE_COUNT_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TEMPLATE_COUNT_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEMPLATE_COUNT_18_SyncCell<T> {}
unsafe impl<T> Send for TEMPLATE_COUNT_18_SyncCell<T> {}

unsafe fn __static_init_TEMPLATE_COUNT_18() -> TEMPLATE_COUNT_18_SyncCell<i32> {
    TEMPLATE_COUNT_18_SyncCell(unsafe {  401 
    })
}

/// The static, initialised exactly once.
pub static TEMPLATE_COUNT_18: std::sync::OnceLock<TEMPLATE_COUNT_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEMPLATE_COUNT_18_get() -> &'static i32 {
    &TEMPLATE_COUNT_18.get_or_init(|| unsafe { __static_init_TEMPLATE_COUNT_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEMPLATE_COUNT_18_get_mut() -> &'static mut i32 {
    let cell = TEMPLATE_COUNT_18.get_or_init(|| unsafe { __static_init_TEMPLATE_COUNT_18() });
    &mut (*(cell as *const TEMPLATE_COUNT_18_SyncCell<i32> as *mut TEMPLATE_COUNT_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TERRAIN_COUNT_19_SyncCell<T>(T);
impl<T> std::ops::Deref for TERRAIN_COUNT_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TERRAIN_COUNT_19_SyncCell<T> {}
unsafe impl<T> Send for TERRAIN_COUNT_19_SyncCell<T> {}

unsafe fn __static_init_TERRAIN_COUNT_19() -> TERRAIN_COUNT_19_SyncCell<i32> {
    TERRAIN_COUNT_19_SyncCell(unsafe {  35 
    })
}

/// The static, initialised exactly once.
pub static TERRAIN_COUNT_19: std::sync::OnceLock<TERRAIN_COUNT_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TERRAIN_COUNT_19_get() -> &'static i32 {
    &TERRAIN_COUNT_19.get_or_init(|| unsafe { __static_init_TERRAIN_COUNT_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TERRAIN_COUNT_19_get_mut() -> &'static mut i32 {
    let cell = TERRAIN_COUNT_19.get_or_init(|| unsafe { __static_init_TERRAIN_COUNT_19() });
    &mut (*(cell as *const TERRAIN_COUNT_19_SyncCell<i32> as *mut TERRAIN_COUNT_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OVERLAY_COUNT_20_SyncCell<T>(T);
impl<T> std::ops::Deref for OVERLAY_COUNT_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OVERLAY_COUNT_20_SyncCell<T> {}
unsafe impl<T> Send for OVERLAY_COUNT_20_SyncCell<T> {}

unsafe fn __static_init_OVERLAY_COUNT_20() -> OVERLAY_COUNT_20_SyncCell<i32> {
    OVERLAY_COUNT_20_SyncCell(unsafe {  25 
    })
}

/// The static, initialised exactly once.
pub static OVERLAY_COUNT_20: std::sync::OnceLock<OVERLAY_COUNT_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OVERLAY_COUNT_20_get() -> &'static i32 {
    &OVERLAY_COUNT_20.get_or_init(|| unsafe { __static_init_OVERLAY_COUNT_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OVERLAY_COUNT_20_get_mut() -> &'static mut i32 {
    let cell = OVERLAY_COUNT_20.get_or_init(|| unsafe { __static_init_OVERLAY_COUNT_20() });
    &mut (*(cell as *const OVERLAY_COUNT_20_SyncCell<i32> as *mut OVERLAY_COUNT_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SMUDGE_COUNT_21_SyncCell<T>(T);
impl<T> std::ops::Deref for SMUDGE_COUNT_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SMUDGE_COUNT_21_SyncCell<T> {}
unsafe impl<T> Send for SMUDGE_COUNT_21_SyncCell<T> {}

unsafe fn __static_init_SMUDGE_COUNT_21() -> SMUDGE_COUNT_21_SyncCell<i32> {
    SMUDGE_COUNT_21_SyncCell(unsafe {  15 
    })
}

/// The static, initialised exactly once.
pub static SMUDGE_COUNT_21: std::sync::OnceLock<SMUDGE_COUNT_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_COUNT_21_get() -> &'static i32 {
    &SMUDGE_COUNT_21.get_or_init(|| unsafe { __static_init_SMUDGE_COUNT_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_COUNT_21_get_mut() -> &'static mut i32 {
    let cell = SMUDGE_COUNT_21.get_or_init(|| unsafe { __static_init_SMUDGE_COUNT_21() });
    &mut (*(cell as *const SMUDGE_COUNT_21_SyncCell<i32> as *mut SMUDGE_COUNT_21_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InitStubRecord {
    pub MFCDNews: i32,
    pub MFCDCache: i32,
    pub ThemeQueue: i32,
    pub ThemeFade: i32,
    pub MsgBox: i32,
    pub PlayMovie: i32,
    pub HeapSet: i32,
    pub HeapClear: i32,
    pub CCPtrSet: i32,
    pub InitHeap: i32,
    pub OneTime: i32,
    pub ForceCD: i32,
    pub LastMovie: i32,
    pub LastTheme: i32,
    pub LastMsg1: i32,
    pub LastMsg2: i32,
    pub LastMsg3: i32,
    pub LastHeapSize: i32,
    pub SetSocketCount: i32,
    pub LastSocket: i32,
    pub EmergencyExitCount: i32,
    pub ProgEndCount: i32,
    pub MessageBoxResult: i32,
    pub MainMenuResult: i32,
    pub DifficultyResult: i32,
    pub ForceCDResult: i32,
    pub AftermathInstalled: bool,
    pub CounterstrikeInstalled: bool,
    pub WinsockInitResult: bool,
    pub DDEInfo: bool,
    pub LoadOptionsResult: bool,
    pub StartScenarioResult: bool,
    pub ExpansionDialogResult: bool,
    pub InitNetworkResult: bool,
    pub RemoteConnectResult: bool,
    pub RegInstalled: bool,
    pub RegValue: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_23 {
    pub Composite: i32,
    pub Buffer: [c_char; 4],
}
impl Default for anon_23 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CRCEngine {
    CRC: i32,
    Index: i32,
    StagingBuffer: anon_23,
}
impl CRCEngine {
pub unsafe fn construct(this: *mut Self, mut initial: i32) {
        (&raw mut (*this).CRC).write(initial);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).StagingBuffer).write(<anon_23>::default());
        (*this).StagingBuffer.Composite = 0;
    }
pub unsafe fn operator_call_2(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
unsafe fn Buffer_Needs_Data(this: *const Self) -> bool {
        return (((*this).Index) != (0));
    }
unsafe fn Value(this: *const Self) -> i32 {
        if (unsafe { CRCEngine::Buffer_Needs_Data(this) }) {
            return ((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32).wrapping_add((*this).StagingBuffer.Composite);
        }
        return ((*this).CRC);
    }
pub unsafe fn operator_call_3(this: *mut Self, mut datum: c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const c_char = (buffer as *const c_char);
            let mut bytes_left: i32 = length;
            'loop_: while (bytes_left != 0)
                && (unsafe { CRCEngine::Buffer_Needs_Data((this).cast_const()) })
            {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
            'loop_: while ((bytes_left) >= (::std::mem::size_of::<i32>() as i32)) {
                let mut composite: i32 = (*(dataptr as *const i32));
                (*this).CRC =
                    ((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32).wrapping_add(composite);
                dataptr = (dataptr).wrapping_add((::std::mem::size_of::<i32>() as usize) as usize);
                bytes_left -= (::std::mem::size_of::<i32>() as i32);
            }
            'loop_: while ((bytes_left) > (0)) {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
        }
        return (unsafe { CRCEngine::Value((this).cast_const()) });
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = std::mem::zeroed();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PKey {
    pub Value: i32,
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 32],
    pub BrightColor: i32,
    pub Color: i32,
    pub Shadow: i32,
    pub Background: i32,
    pub Corners: i32,
    pub Highlight: i32,
    pub Bright: i32,
    pub Underline: i32,
    pub Bar: i32,
    pub Box: i32,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub Data: [u8; 768],
    pub SetCount: i32,
    pub LastFade: i32,
}
impl PaletteClass {
    pub unsafe fn Get_Data_2(this: *mut Self) -> *mut u8 {
        return ((*this).Data).as_mut_ptr();
    }
    pub unsafe fn Get_Data_3(this: *const Self) -> *const u8 {
        return ((*this).Data).as_ptr();
    }
    pub unsafe fn Set_4(this: *mut Self) {
        (*this).SetCount.postfix_inc();
        (*this).LastFade = -1_i32;
    }
    pub unsafe fn Set_5(this: *mut Self, mut fade: i32) {
        (*this).SetCount.postfix_inc();
        (*this).LastFade = fade;
    }
    pub unsafe fn Set_6(this: *mut Self, mut fade: i32, mut callback: Option<unsafe fn()>) {
        (*this).SetCount.postfix_inc();
        (*this).LastFade = fade;
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Pixels: [u8; 64000],
    pub ClearCount: i32,
    pub BlitCount: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut p: *mut c_void) {
        (&raw mut (*this).Pixels).write([0_u8; 64000]);
        (&raw mut (*this).ClearCount).write(0);
        (&raw mut (*this).BlitCount).write(0);
        {
            let mut __tmp_4 = { ((*this).Pixels.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 64000]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCount.postfix_inc();
        {
            let mut __tmp_5 = { ((*this).Pixels.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 64000]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
    }
    pub unsafe fn Blit(this: *mut Self, src: *mut GraphicBufferClass) {
        (*this).BlitCount.postfix_inc();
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
    pub unsafe fn Get_Pixel(this: *const Self, mut x: i32, mut y: i32) -> i32 {
        if ((((x) < (0)) || ((x) >= (320))) || ((y) < (0))) || ((y) >= (200)) {
            return 0;
        }
        return ((*this).Pixels[(((y) * (320)) + (x)) as usize] as i32);
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (320);
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (200);
    }
    pub unsafe fn Scale(
        this: *mut Self,
        src: *mut GraphicBufferClass,
        mut a: i32,
        mut b: i32,
        mut c: i32,
        mut d: i32,
        mut e: i32,
        mut f: i32,
        mut g: i32,
        mut h: i32,
    ) {
    }
    pub unsafe fn Set_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut v: i32) {
        if ((((x) < (0)) || ((x) >= (320))) || ((y) < (0))) || ((y) >= (200)) {
            return;
        }
        (*this).Pixels[(((y) * (320)) + (x)) as usize] = (v as u8);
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
#[derive(Copy, Clone)]
pub struct Buffer {
    pub BufferSize: i64,
}
impl Buffer {
    pub unsafe fn construct_1(this: *mut Self, mut size: i64) {
        (&raw mut (*this).BufferSize).write(size);
    }
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = std::mem::zeroed();
                Buffer::construct_1(&raw mut __v, 0_i64);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDFileClass {}
impl CDFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {}
pub unsafe fn Get_Search_Path(mut index: i32) -> *const c_char {
        return std::ptr::null();
    }
}
impl Default for CDFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i64,
    pub Pos: i64,
    pub NameBuf: [c_char; 260],
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0_i64);
        (&raw mut (*this).Pos).write(0_i64);
        (&raw mut (*this).NameBuf).write([(0 as c_char); 260]);
        {
            let mut __tmp_7 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
        if !(filename).is_null() {
            {
                (unsafe {
                    let ___dest: *mut c_char = (*this).NameBuf.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 260]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, filename, ___n)
                });
                (*this).NameBuf[((::std::mem::size_of::<[c_char; 260]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char)
            };
        } else {
            (*this).NameBuf[(0) as usize] = (0 as c_char);
        }
    }
pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return if (*StubRecord_22_get_mut()).RegInstalled {
            1
        } else {
            0
        };
    }
pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Pos = 0_i64;
        return 1;
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_8 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const c_void)
            };
            let mut __tmp_9 = { (n as usize) };
            if __tmp_9 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, buffer, __tmp_9)
            }
            buffer
        };
        (*this).Pos += n;
        return n;
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > (::std::mem::size_of::<[u8; 8192]>() as i64)) {
            n = ((::std::mem::size_of::<[u8; 8192]>() as i64) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_10 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *mut c_void)
            };
            let mut __tmp_11 = { (n as usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy_nonoverlapping(buffer, __tmp_10, __tmp_11)
            }
            __tmp_10
        };
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).DataLen)) {
            (*this).DataLen = (*this).Pos;
        }
        return n;
    }
pub unsafe fn Size(this: *mut Self) -> i64 {
        return (*this).DataLen;
    }
pub unsafe fn Close(this: *mut Self) {}
pub unsafe fn Set_Search_Drives(mut drives: *const c_char) -> i32 {
        return 0;
    }
pub unsafe fn Is_There_Search_Drives() -> bool {
        return false;
    }
pub unsafe fn Clear_Search_Drives() -> i32 {
        return (0);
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
pub struct RAMFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i64,
    pub Pos: i64,
}
impl RAMFileClass {
    pub unsafe fn construct(this: *mut Self, mut data: *const c_void, mut size: i64) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0_i64);
        (&raw mut (*this).Pos).write(0_i64);
        {
            let mut __tmp_13 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_13 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_13
        };
        if (!(data).is_null()) && ((size) > (0_i64)) {
            let mut n: i64 = if ((size) < (::std::mem::size_of::<[u8; 8192]>() as i64)) {
                size
            } else {
                (::std::mem::size_of::<[u8; 8192]>() as i64)
            };
            {
                let mut __tmp_14 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
                let mut __tmp_15 = { (n as usize) };
                if __tmp_15 != 0 {
                    ::std::ptr::copy_nonoverlapping(data, __tmp_14, __tmp_15)
                }
                __tmp_14
            };
            (*this).DataLen = n;
        }
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_16 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const c_void)
            };
            let mut __tmp_17 = { (n as usize) };
            if __tmp_17 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_16, buffer, __tmp_17)
            }
            buffer
        };
        (*this).Pos += n;
        return n;
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        return (*this).DataLen;
    }
}
impl Default for RAMFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i64,
    pub Pos: i64,
}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0_i64);
        (&raw mut (*this).Pos).write(0_i64);
        {
            let mut __tmp_18 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_18 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_18
        };
    }
    pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_19 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const c_void)
            };
            let mut __tmp_20 = { (n as usize) };
            if __tmp_20 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, buffer, __tmp_20)
            }
            buffer
        };
        (*this).Pos += n;
        return n;
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        return (*this).DataLen;
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct INIClass {
    pub LoadCount: i32,
}
impl INIClass {
    pub unsafe fn Load_2(this: *mut Self, mut file: CCFileClass) -> bool {
        (*this).LoadCount.postfix_inc();
        return true;
    }
    pub unsafe fn Load_3(this: *mut Self, mut file: CCFileClass, mut force: bool) -> bool {
        return (unsafe { INIClass::Load_2(this, file) });
    }
    pub unsafe fn Load_4(this: *mut Self, mut file: RAMFileClass) -> bool {
        (*this).LoadCount.postfix_inc();
        return true;
    }
    pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut def: *const c_char,
        mut buffer: *mut c_char,
        mut len: i32,
    ) -> bool {
        return false;
    }
    pub unsafe fn Get_PKey(this: *const Self, mut fast: bool) -> PKey {
        let mut k: PKey = std::mem::zeroed();
        k.Value = if fast { 111 } else { 222 };
        return k;
    }
}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MFCD {
    pub NameBuf: [c_char; 64],
}
impl MFCD {
    pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const c_char,
        mut key: *mut PKey,
    ) {
        (&raw mut (*this).NameBuf).write([(0 as c_char); 64]);
        if !(filename).is_null() {
            {
                (unsafe {
                    let ___dest: *mut c_char = (*this).NameBuf.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 64]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, filename, ___n)
                });
                (*this).NameBuf[((::std::mem::size_of::<[c_char; 64]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char)
            };
        } else {
            (*this).NameBuf[(0) as usize] = (0 as c_char);
        }
        (*StubRecord_22_get_mut())
            .MFCDNews
            .postfix_inc();
    }
    pub unsafe fn Cache(mut filename: *const c_char) -> bool {
        (*StubRecord_22_get_mut())
            .MFCDCache
            .postfix_inc();
        return true;
    }
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_char {
        let mut h: u32 = 0_u32;
        if !(filename).is_null() {
            {
                let mut p: *const c_char = filename;
                'loop_: while ((*p) != 0) {
                    'for_body: {
                        h = ((h).wrapping_mul((31_u32 as u32))).wrapping_add((((*p) as u8) as u32));
                    }
                    p.postfix_inc();
                }
            }
        }
        return (((*pool_59_get_mut())
            .as_mut_ptr()
            .offset(((h).wrapping_rem((2048_u32 as u32))) as isize))
            as *const c_char);
    }
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct pool_59_SyncCell<T>(T);
impl<T> std::ops::Deref for pool_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for pool_59_SyncCell<T> {}
unsafe impl<T> Send for pool_59_SyncCell<T> {}

unsafe fn __static_init_pool_59() -> pool_59_SyncCell<[u8; 4096]> {
    pool_59_SyncCell(unsafe {  [0_u8; 4096] 
    })
}

/// The static, initialised exactly once.
pub static pool_59: std::sync::OnceLock<pool_59_SyncCell<[u8; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn pool_59_get() -> &'static [u8; 4096] {
    &pool_59.get_or_init(|| unsafe { __static_init_pool_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn pool_59_get_mut() -> &'static mut [u8; 4096] {
    let cell = pool_59.get_or_init(|| unsafe { __static_init_pool_59() });
    &mut (*(cell as *const pool_59_SyncCell<[u8; 4096]> as *mut pool_59_SyncCell<[u8; 4096]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn Stop(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .ThemeFade
            .postfix_inc();
    }
    pub unsafe fn Play_Song(this: *mut Self, mut theme: ThemeType) {
        (*StubRecord_22_get_mut())
            .ThemeQueue
            .postfix_inc();
    }
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: ThemeType) {
        (*StubRecord_22_get_mut())
            .ThemeQueue
            .postfix_inc();
        (*StubRecord_22_get_mut()).LastTheme = (theme as i32);
    }
    pub unsafe fn Fade_Out(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .ThemeFade
            .postfix_inc();
    }
    pub unsafe fn Scan() {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsShadowGrow: u32,
    pub IsSpeedBuild: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsInert: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsFromWChat: u32,
    pub IsJurassic: u32,
    pub IsEasy: u32,
    pub IsDifficult: u32,
    pub IsMonoEnabled: u32,
    pub IsJuvenile: u32,
}
impl SpecialClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).IsShadowGrow = {
            (*this).IsSpeedBuild = {
                (*this).IsFromInstall = {
                    (*this).IsCaptureTheFlag = {
                        (*this).IsInert = {
                            (*this).IsThreePoint = {
                                (*this).IsTGrowth = {
                                    (*this).IsTSpread = {
                                        (*this).IsFromWChat = {
                                            (*this).IsJurassic = {
                                                (*this).IsEasy = {
                                                    (*this).IsDifficult = {
                                                        (*this).IsMonoEnabled = {
                                                            (*this).IsJuvenile = 0_u32;
                                                            (*this).IsJuvenile
                                                        };
                                                        (*this).IsMonoEnabled
                                                    };
                                                    (*this).IsDifficult
                                                };
                                                (*this).IsEasy
                                            };
                                            (*this).IsJurassic
                                        };
                                        (*this).IsFromWChat
                                    };
                                    (*this).IsTSpread
                                };
                                (*this).IsTGrowth
                            };
                            (*this).IsThreePoint
                        };
                        (*this).IsInert
                    };
                    (*this).IsCaptureTheFlag
                };
                (*this).IsFromInstall
            };
            (*this).IsSpeedBuild
        };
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
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub MaxPlayers: i32,
    pub VesselMax: i32,
    pub UnitMax: i32,
    pub FactoryMax: i32,
    pub TerrainMax: i32,
    pub TemplateMax: i32,
    pub SmudgeMax: i32,
    pub OverlayMax: i32,
    pub InfantryMax: i32,
    pub BulletMax: i32,
    pub BuildingMax: i32,
    pub AnimMax: i32,
    pub AircraftMax: i32,
    pub TriggerMax: i32,
    pub TeamTypeMax: i32,
    pub TeamMax: i32,
    pub TrigTypeMax: i32,
    pub ProcessCount: i32,
}
impl RulesClass {
    pub unsafe fn Process(this: *mut Self, ini: *mut INIClass) {
        (*this).ProcessCount.postfix_inc();
    }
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
pub struct GameOptionsClass {
    pub ScoreVolume: i32,
    pub MultiScoreVolume: i32,
    pub ScenarioIndex: i32,
}
impl GameOptionsClass {
    pub unsafe fn Load_Settings(this: *mut Self) {}
    pub unsafe fn One_Time(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub Net: [u8; 4],
    pub Node: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).Net).write(<[u8; 4]>::default());
        (&raw mut (*this).Node).write(<[u8; 6]>::default());
        {
            let mut __tmp_21 = { ((*this).Net.as_mut_ptr() as *mut c_void) };
            let mut __tmp_22 = { (net as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_22,
                    __tmp_21,
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            __tmp_21
        };
        {
            let mut __tmp_23 = { ((*this).Node.as_mut_ptr() as *mut c_void) };
            let mut __tmp_24 = { (node as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_24,
                    __tmp_23,
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            __tmp_23
        };
    }
}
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
pub struct MessageListStub {
    pub InitCount: i32,
    pub LastWidth: i32,
}
impl MessageListStub {
    pub unsafe fn Init_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut a: i32,
        mut b: i32,
        mut c: i32,
    ) {
    }
    pub unsafe fn Init_3(
        this: *mut Self,
        mut a: i32,
        mut b: i32,
        mut c: i32,
        mut d: i32,
        mut e: i32,
        mut f: i32,
        mut g: i32,
        mut h: i32,
        mut i: i32,
        mut j: i32,
        mut width: i32,
    ) {
        (*this).InitCount.postfix_inc();
        (*this).LastWidth = width;
    }
}
impl Default for MessageListStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MPlayerScoreStub {
    pub Name: [c_char; 32],
    pub Wins: i32,
    pub Kills: [i32; 4],
}
impl Default for MPlayerScoreStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MPlayerScoreStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
    pub MaxPlayers: i32,
    pub GamesPlayed: i32,
    pub NumScores: i32,
    pub CurGame: i32,
    pub Score: [MPlayerScoreStub; 8],
    pub ObiWan: bool,
    pub ProcessTicks: i32,
    pub ProcessFrames: i32,
    pub DesiredFrameRate: i32,
    pub Play: bool,
    pub Record: bool,
    pub LoadGame: bool,
    pub Attract: bool,
    pub IsBridge: bool,
    pub NetStealth: bool,
    pub NetProtect: bool,
    pub AllowSolo: i32,
    pub ModemType: i32,
    pub OptionsFile: [c_char; 260],
    pub BridgeNet: IPXAddressClass,
    pub RecordFile: CCFileClass,
    pub Messages: MessageListStub,
    pub ScenarioIsOfficial: bool,
}
impl SessionClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
    pub unsafe fn Save(this: *mut Self, file: *mut CCFileClass) {
        let mut v: i32 = ((*this).Type as i32);
        (unsafe {
            let _buffer: *const c_void = ((&mut v as *mut i32) as *const c_void);
            let _size: i64 = (::std::mem::size_of::<i32>() as i64);
            CCFileClass::Write(&raw mut (*file), _buffer, _size)
        });
    }
    pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass) {
        let mut v: i32 = 0;
        (unsafe {
            let _buffer: *mut c_void = ((&mut v as *mut i32) as *mut c_void);
            let _size: i64 = (::std::mem::size_of::<i32>() as i64);
            CCFileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (*this).Type = ((v) as GameType);
    }
    pub unsafe fn Create_Connections(this: *mut Self) {}
    pub unsafe fn Create_TEN_Connections(this: *mut Self) {}
    pub unsafe fn Create_MPATH_Connections(this: *mut Self) {}
    pub unsafe fn Read_MultiPlayer_Settings(this: *mut Self) {}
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
pub struct CountDownTimerClass {
    pub Remaining: i32,
}
impl CountDownTimerClass {
    pub unsafe fn operator_assign_1(this: *mut Self, mut v: i32) -> *mut CountDownTimerClass {
        (*this).Remaining = v;
        return &mut (*this);
    }
    pub unsafe fn Stop(this: *mut Self) {
        (*this).Remaining = 0;
    }
    pub unsafe fn Set_4(this: *mut Self, mut ticks: i32, mut start: bool) {
        (*this).Remaining = ticks;
    }
    pub unsafe fn Set_5(this: *mut Self, mut ticks: i32) {
        (*this).Remaining = ticks;
    }
    pub unsafe fn Time(this: *mut Self) -> bool {
        return false;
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
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub MissionTimer: CountDownTimerClass,
    pub CDifficulty: DiffType,
    pub Difficulty: DiffType,
    pub CarryOverMoney: i32,
    pub ScenarioName: [c_char; 32],
    pub Scenario: i32,
    pub RandomNumber: i64,
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(this: *mut Self, mut name: *const c_char) {
        if !(name).is_null() {
            {
                (unsafe {
                    let ___dest: *mut c_char = (*this).ScenarioName.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 32]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, name, ___n)
                });
                (*this).ScenarioName[((::std::mem::size_of::<[c_char; 32]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char)
            };
        }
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
pub struct SidebarClass {
    pub ActivateCount: i32,
}
impl SidebarClass {
    pub unsafe fn Activate(this: *mut Self, mut on: i32) {
        (*this).ActivateCount.postfix_inc();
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
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub PendingObjectPtr: i32,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
    pub ShadowPage: *mut GraphicBufferClass,
}
impl DisplayClass {
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {}
    pub unsafe fn Set_Default_Mouse(this: *mut Self, mut mouse: MouseType, mut hide: bool) {}
    pub unsafe fn One_Time(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Free_Cells(this: *mut Self) {}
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
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoListStub {}
impl DoListStub {
    pub unsafe fn Init(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDEClass {}
impl DDEClass {
    pub unsafe fn Enable(this: *mut Self) {}
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> bool {
        return (*StubRecord_22_get_mut()).DDEInfo;
    }
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {
        (*StubRecord_22_get_mut()).DDEInfo = false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WinsockClass {}
impl WinsockClass {
    pub unsafe fn Init(this: *mut Self) -> bool {
        return (*StubRecord_22_get_mut()).WinsockInitResult;
    }
    pub unsafe fn Set_Host_Address(this: *mut Self, addr: *const IPXAddressClass) {}
    pub unsafe fn Start_Server(this: *mut Self) {}
    pub unsafe fn Start_Client(this: *mut Self) {}
    pub unsafe fn Read(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> bool {
        return false;
    }
    pub unsafe fn Close(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IpxClass {}
impl IpxClass {
    pub unsafe fn Set_Socket(this: *mut Self, mut socket: u16) {
        (*StubRecord_22_get_mut())
            .SetSocketCount
            .postfix_inc();
        (*StubRecord_22_get_mut()).LastSocket =
            (socket as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWKeyboardClass {}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Check(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Clear() {}
    pub unsafe fn Check() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*SchemePtr_81_get_mut()) = scheme;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ChronalVortexClass {}
impl ChronalVortexClass {
    pub unsafe fn Stop(this: *mut Self) {}
    pub unsafe fn Setup_Remap_Tables(this: *mut Self, mut theater: TheaterType) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub {
    pub HeapSize: i32,
    pub SetCount: i32,
    pub ClearCount: i32,
}
impl HeapStub {
    pub unsafe fn Set_Heap(this: *mut Self, mut size: i32) {
        (*this).HeapSize = size;
        (*this).SetCount.postfix_inc();
        (*StubRecord_22_get_mut())
            .HeapSet
            .postfix_inc();
        (*StubRecord_22_get_mut()).LastHeapSize = size;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCount.postfix_inc();
        (*StubRecord_22_get_mut())
            .HeapClear
            .postfix_inc();
    }
}
impl Default for HeapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {}
impl HouseClass {
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {}
impl ObjectTypeClass {
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {}
impl HouseTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {}
impl AnimTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn Init_Heap() {
        (*StubRecord_22_get_mut())
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*StubRecord_22_get_mut())
            .OneTime
            .postfix_inc();
    }
}
pub type LoadOptionsClass_LoadEnum = u32;
pub const LoadOptionsClass_LoadEnum_LOAD: LoadOptionsClass_LoadEnum = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LoadOptionsClass {}
impl LoadOptionsClass {
    pub unsafe fn construct(this: *mut Self, mut e: LoadOptionsClass_LoadEnum) {}
    pub unsafe fn Process(this: *mut Self) -> bool {
        return (*StubRecord_22_get_mut()).LoadOptionsResult;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBoxClass {}
impl WWMessageBoxClass {
    pub unsafe fn Process_1(
        this: *mut Self,
        mut msg: i32,
        mut b1: i32,
        mut b2: i32,
        mut b3: i32,
        mut preserve: bool,
    ) -> i32 {
        (*StubRecord_22_get_mut())
            .MsgBox
            .postfix_inc();
        (*StubRecord_22_get_mut()).LastMsg1 = msg;
        (*StubRecord_22_get_mut()).LastMsg2 = b1;
        (*StubRecord_22_get_mut()).LastMsg3 = b2;
        return (*StubRecord_22_get_mut()).MessageBoxResult;
    }
    pub unsafe fn Process_2(
        this: *mut Self,
        mut msg: *const c_char,
        mut b1: i32,
        mut b2: i32,
        mut b3: i32,
        mut preserve: bool,
    ) -> i32 {
        (*StubRecord_22_get_mut())
            .MsgBox
            .postfix_inc();
        (*StubRecord_22_get_mut()).LastMsg1 =
            if !(msg).is_null() {
                ((cnc_strlen(msg)) as i32)
            } else {
                0
            };
        (*StubRecord_22_get_mut()).LastMsg2 = b1;
        (*StubRecord_22_get_mut()).LastMsg3 = b2;
        return (*StubRecord_22_get_mut()).MessageBoxResult;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StubRandomClass {
    pub ByteCount: i32,
    pub BitCount: i32,
    pub Accum: i64,
}
impl StubRandomClass {
    pub unsafe fn Seed_Byte(this: *mut Self, mut v: i32) {
        (*this).ByteCount.postfix_inc();
        (*this).Accum += (v as i64);
    }
    pub unsafe fn Seed_Bit(this: *mut Self, mut v: i32) {
        (*this).BitCount.postfix_inc();
        (*this).Accum += (v as i64);
    }
}
impl Default for StubRandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StubRandomClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIN32_FIND_DATA {
    pub cFileName: [c_char; 260],
}
impl Default for WIN32_FIND_DATA {
    fn default() -> Self {
        unsafe {
            WIN32_FIND_DATA {
                cFileName: [(0 as c_char); 260],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMouseStub {}
impl WWMouseStub {
    pub unsafe fn Erase_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass, mut hide: bool) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {}
pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        return (unsafe { StubMixRetrieve_276(name) });
    }
pub unsafe fn Cache(mut name: *const c_char) {
        (*StubRecord_22_get_mut())
            .MFCDCache
            .postfix_inc();
    }
pub unsafe fn Free_All() {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AllSurfacesStub {
    pub SurfacesRestored: i32,
}
impl Default for AllSurfacesStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesStub = std::mem::zeroed();
                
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
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBox {}
impl CCMessageBox {
    pub unsafe fn Process_1(
        this: *mut Self,
        mut text: *const c_char,
        mut button: i32,
    ) -> i32 {
        return (0);
    }
    pub unsafe fn Process_2(this: *mut Self, mut text: i32, mut button: i32) -> i32 {
        return (0);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MEMORYSTATUS {
    pub dwLength: u64,
    pub dwMemoryLoad: u64,
    pub dwTotalPhys: u64,
    pub dwAvailPhys: u64,
    pub dwTotalPageFile: u64,
    pub dwAvailPageFile: u64,
    pub dwTotalVirtual: u64,
    pub dwAvailVirtual: u64,
    pub dwAvailExtendedVirtual: u64,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRecord_22_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRecord_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRecord_22_SyncCell<T> {}
unsafe impl<T> Send for StubRecord_22_SyncCell<T> {}

unsafe fn __static_init_StubRecord_22() -> StubRecord_22_SyncCell<InitStubRecord> {
    StubRecord_22_SyncCell(unsafe {  <InitStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static StubRecord_22: std::sync::OnceLock<StubRecord_22_SyncCell<InitStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_22_get() -> &'static InitStubRecord {
    &StubRecord_22.get_or_init(|| unsafe { __static_init_StubRecord_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_22_get_mut() -> &'static mut InitStubRecord {
    let cell = StubRecord_22.get_or_init(|| unsafe { __static_init_StubRecord_22() });
    &mut (*(cell as *const StubRecord_22_SyncCell<InitStubRecord> as *mut StubRecord_22_SyncCell<InitStubRecord>)).0
}
pub unsafe fn Stub_ResetRecord_223() {
    (*StubRecord_22_get_mut()).MFCDNews = 0;
    (*StubRecord_22_get_mut()).MFCDCache = 0;
    (*StubRecord_22_get_mut()).ThemeQueue = 0;
    (*StubRecord_22_get_mut()).ThemeFade = 0;
    (*StubRecord_22_get_mut()).MsgBox = 0;
    (*StubRecord_22_get_mut()).PlayMovie = 0;
    (*StubRecord_22_get_mut()).HeapSet = 0;
    (*StubRecord_22_get_mut()).HeapClear = 0;
    (*StubRecord_22_get_mut()).CCPtrSet = 0;
    (*StubRecord_22_get_mut()).InitHeap = 0;
    (*StubRecord_22_get_mut()).OneTime = 0;
    (*StubRecord_22_get_mut()).ForceCD = 0;
    (*StubRecord_22_get_mut()).LastMovie = -1_i32;
    (*StubRecord_22_get_mut()).LastTheme = -999_i32;
    (*StubRecord_22_get_mut()).LastMsg1 = 0;
    (*StubRecord_22_get_mut()).LastMsg2 = 0;
    (*StubRecord_22_get_mut()).LastMsg3 = 0;
    (*StubRecord_22_get_mut()).LastHeapSize = 0;
    (*StubRecord_22_get_mut()).SetSocketCount = 0;
    (*StubRecord_22_get_mut()).LastSocket = 0;
    (*StubRecord_22_get_mut()).EmergencyExitCount = 0;
    (*StubRecord_22_get_mut()).ProgEndCount = 0;
    (*StubRecord_22_get_mut()).MessageBoxResult = 0;
    (*StubRecord_22_get_mut()).MainMenuResult = 6;
    (*StubRecord_22_get_mut()).DifficultyResult = 2;
    (*StubRecord_22_get_mut()).ForceCDResult = 1;
    (*StubRecord_22_get_mut()).AftermathInstalled = false;
    (*StubRecord_22_get_mut()).CounterstrikeInstalled = false;
    (*StubRecord_22_get_mut()).WinsockInitResult = false;
    (*StubRecord_22_get_mut()).DDEInfo = false;
    (*StubRecord_22_get_mut()).LoadOptionsResult = false;
    (*StubRecord_22_get_mut()).StartScenarioResult = true;
    (*StubRecord_22_get_mut()).ExpansionDialogResult = false;
    (*StubRecord_22_get_mut()).InitNetworkResult = false;
    (*StubRecord_22_get_mut()).RemoteConnectResult = false;
    (*StubRecord_22_get_mut()).RegInstalled = false;
    (*StubRecord_22_get_mut()).RegValue = 0_u32;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_24_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_24_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_24_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_24() -> ColorRemaps_24_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_24: std::sync::OnceLock<ColorRemaps_24_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_24_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_24.get_or_init(|| unsafe { __static_init_ColorRemaps_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_24_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_24.get_or_init(|| unsafe { __static_init_ColorRemaps_24() });
    &mut (*(cell as *const ColorRemaps_24_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_24_SyncCell<[RemapControlType; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreyScheme_25_SyncCell<T>(T);
impl<T> std::ops::Deref for GreyScheme_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreyScheme_25_SyncCell<T> {}
unsafe impl<T> Send for GreyScheme_25_SyncCell<T> {}

unsafe fn __static_init_GreyScheme_25() -> GreyScheme_25_SyncCell<RemapControlType> {
    GreyScheme_25_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GreyScheme_25: std::sync::OnceLock<GreyScheme_25_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_25_get() -> &'static RemapControlType {
    &GreyScheme_25.get_or_init(|| unsafe { __static_init_GreyScheme_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_25_get_mut() -> &'static mut RemapControlType {
    let cell = GreyScheme_25.get_or_init(|| unsafe { __static_init_GreyScheme_25() });
    &mut (*(cell as *const GreyScheme_25_SyncCell<RemapControlType> as *mut GreyScheme_25_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetalScheme_26_SyncCell<T>(T);
impl<T> std::ops::Deref for MetalScheme_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetalScheme_26_SyncCell<T> {}
unsafe impl<T> Send for MetalScheme_26_SyncCell<T> {}

unsafe fn __static_init_MetalScheme_26() -> MetalScheme_26_SyncCell<RemapControlType> {
    MetalScheme_26_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MetalScheme_26: std::sync::OnceLock<MetalScheme_26_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetalScheme_26_get() -> &'static RemapControlType {
    &MetalScheme_26.get_or_init(|| unsafe { __static_init_MetalScheme_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetalScheme_26_get_mut() -> &'static mut RemapControlType {
    let cell = MetalScheme_26.get_or_init(|| unsafe { __static_init_MetalScheme_26() });
    &mut (*(cell as *const MetalScheme_26_SyncCell<RemapControlType> as *mut MetalScheme_26_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_27_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_27_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_27_SyncCell<T> {}

unsafe fn __static_init_CCPalette_27() -> CCPalette_27_SyncCell<*mut u8> {
    CCPalette_27_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static CCPalette_27: std::sync::OnceLock<CCPalette_27_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_27_get() -> &'static *mut u8 {
    &CCPalette_27.get_or_init(|| unsafe { __static_init_CCPalette_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_27_get_mut() -> &'static mut *mut u8 {
    let cell = CCPalette_27.get_or_init(|| unsafe { __static_init_CCPalette_27() });
    &mut (*(cell as *const CCPalette_27_SyncCell<*mut u8> as *mut CCPalette_27_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_28_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_28_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_28_SyncCell<T> {}

unsafe fn __static_init_WhitePalette_28() -> WhitePalette_28_SyncCell<*mut u8> {
    WhitePalette_28_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_28: std::sync::OnceLock<WhitePalette_28_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_28_get() -> &'static *mut u8 {
    &WhitePalette_28.get_or_init(|| unsafe { __static_init_WhitePalette_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_28_get_mut() -> &'static mut *mut u8 {
    let cell = WhitePalette_28.get_or_init(|| unsafe { __static_init_WhitePalette_28() });
    &mut (*(cell as *const WhitePalette_28_SyncCell<*mut u8> as *mut WhitePalette_28_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_29_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_29_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_29_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_29() -> BlackPalette_29_SyncCell<*mut u8> {
    BlackPalette_29_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_29: std::sync::OnceLock<BlackPalette_29_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_29_get() -> &'static *mut u8 {
    &BlackPalette_29.get_or_init(|| unsafe { __static_init_BlackPalette_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_29_get_mut() -> &'static mut *mut u8 {
    let cell = BlackPalette_29.get_or_init(|| unsafe { __static_init_BlackPalette_29() });
    &mut (*(cell as *const BlackPalette_29_SyncCell<*mut u8> as *mut BlackPalette_29_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_30_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_30_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_30_SyncCell<T> {}

unsafe fn __static_init_GamePalette_30() -> GamePalette_30_SyncCell<*mut u8> {
    GamePalette_30_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_30: std::sync::OnceLock<GamePalette_30_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_30_get() -> &'static *mut u8 {
    &GamePalette_30.get_or_init(|| unsafe { __static_init_GamePalette_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_30_get_mut() -> &'static mut *mut u8 {
    let cell = GamePalette_30.get_or_init(|| unsafe { __static_init_GamePalette_30() });
    &mut (*(cell as *const GamePalette_30_SyncCell<*mut u8> as *mut GamePalette_30_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_31_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_31_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_31_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_31() -> OriginalPalette_31_SyncCell<*mut u8> {
    OriginalPalette_31_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_31: std::sync::OnceLock<OriginalPalette_31_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_31_get() -> &'static *mut u8 {
    &OriginalPalette_31.get_or_init(|| unsafe { __static_init_OriginalPalette_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_31_get_mut() -> &'static mut *mut u8 {
    let cell = OriginalPalette_31.get_or_init(|| unsafe { __static_init_OriginalPalette_31() });
    &mut (*(cell as *const OriginalPalette_31_SyncCell<*mut u8> as *mut OriginalPalette_31_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_32_SyncCell<T> {}
unsafe impl<T> Send for Palette_32_SyncCell<T> {}

unsafe fn __static_init_Palette_32() -> Palette_32_SyncCell<*mut u8> {
    Palette_32_SyncCell(unsafe { 
    (*CurrentPalette_33_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static Palette_32: std::sync::OnceLock<Palette_32_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_32_get() -> &'static *mut u8 {
    &Palette_32.get_or_init(|| unsafe { __static_init_Palette_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_32_get_mut() -> &'static mut *mut u8 {
    let cell = Palette_32.get_or_init(|| unsafe { __static_init_Palette_32() });
    &mut (*(cell as *const Palette_32_SyncCell<*mut u8> as *mut Palette_32_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_33_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_33_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_33_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_33() -> CurrentPalette_33_SyncCell<[u8; 768]> {
    CurrentPalette_33_SyncCell(unsafe {  [0_u8; 768] 
    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_33: std::sync::OnceLock<CurrentPalette_33_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_33_get() -> &'static [u8; 768] {
    &CurrentPalette_33.get_or_init(|| unsafe { __static_init_CurrentPalette_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_33_get_mut() -> &'static mut [u8; 768] {
    let cell = CurrentPalette_33.get_or_init(|| unsafe { __static_init_CurrentPalette_33() });
    &mut (*(cell as *const CurrentPalette_33_SyncCell<[u8; 768]> as *mut CurrentPalette_33_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_34_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_34_SyncCell<T> {}
unsafe impl<T> Send for HidPage_34_SyncCell<T> {}

unsafe fn __static_init_HidPage_34() -> HidPage_34_SyncCell<GraphicBufferClass> {
    HidPage_34_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_34: std::sync::OnceLock<HidPage_34_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_34_get() -> &'static GraphicBufferClass {
    &HidPage_34.get_or_init(|| unsafe { __static_init_HidPage_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_34_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_34.get_or_init(|| unsafe { __static_init_HidPage_34() });
    &mut (*(cell as *const HidPage_34_SyncCell<GraphicBufferClass> as *mut HidPage_34_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_35_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_35_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_35_SyncCell<T> {}

unsafe fn __static_init_SeenPage_35() -> SeenPage_35_SyncCell<GraphicBufferClass> {
    SeenPage_35_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenPage_35: std::sync::OnceLock<SeenPage_35_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_35_get() -> &'static GraphicBufferClass {
    &SeenPage_35.get_or_init(|| unsafe { __static_init_SeenPage_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_35_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_35.get_or_init(|| unsafe { __static_init_SeenPage_35() });
    &mut (*(cell as *const SeenPage_35_SyncCell<GraphicBufferClass> as *mut SeenPage_35_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_36_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_36_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_36_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_36() -> VisiblePage_36_SyncCell<GraphicBufferClass> {
    VisiblePage_36_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_36: std::sync::OnceLock<VisiblePage_36_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_36_get() -> &'static GraphicBufferClass {
    &VisiblePage_36.get_or_init(|| unsafe { __static_init_VisiblePage_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_36_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_36.get_or_init(|| unsafe { __static_init_VisiblePage_36() });
    &mut (*(cell as *const VisiblePage_36_SyncCell<GraphicBufferClass> as *mut VisiblePage_36_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_37_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_37_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_37_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_37() -> HiddenPage_37_SyncCell<GraphicBufferClass> {
    HiddenPage_37_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_37: std::sync::OnceLock<HiddenPage_37_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_37_get() -> &'static GraphicBufferClass {
    &HiddenPage_37.get_or_init(|| unsafe { __static_init_HiddenPage_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_37_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_37.get_or_init(|| unsafe { __static_init_HiddenPage_37() });
    &mut (*(cell as *const HiddenPage_37_SyncCell<GraphicBufferClass> as *mut HiddenPage_37_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_38_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_38_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_38_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_38() -> SeenBuff_38_SyncCell<GraphicBufferClass> {
    SeenBuff_38_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_38: std::sync::OnceLock<SeenBuff_38_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_38_get() -> &'static GraphicBufferClass {
    &SeenBuff_38.get_or_init(|| unsafe { __static_init_SeenBuff_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_38_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_38.get_or_init(|| unsafe { __static_init_SeenBuff_38() });
    &mut (*(cell as *const SeenBuff_38_SyncCell<GraphicBufferClass> as *mut SeenBuff_38_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SysMemPage_39_SyncCell<T>(T);
impl<T> std::ops::Deref for SysMemPage_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SysMemPage_39_SyncCell<T> {}
unsafe impl<T> Send for SysMemPage_39_SyncCell<T> {}

unsafe fn __static_init_SysMemPage_39() -> SysMemPage_39_SyncCell<GraphicBufferClass> {
    SysMemPage_39_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SysMemPage_39: std::sync::OnceLock<SysMemPage_39_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_39_get() -> &'static GraphicBufferClass {
    &SysMemPage_39.get_or_init(|| unsafe { __static_init_SysMemPage_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_39_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SysMemPage_39.get_or_init(|| unsafe { __static_init_SysMemPage_39() });
    &mut (*(cell as *const SysMemPage_39_SyncCell<GraphicBufferClass> as *mut SysMemPage_39_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenHeight_40_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenHeight_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenHeight_40_SyncCell<T> {}
unsafe impl<T> Send for ScreenHeight_40_SyncCell<T> {}

unsafe fn __static_init_ScreenHeight_40() -> ScreenHeight_40_SyncCell<i32> {
    ScreenHeight_40_SyncCell(unsafe {  400 
    })
}

/// The static, initialised exactly once.
pub static ScreenHeight_40: std::sync::OnceLock<ScreenHeight_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_40_get() -> &'static i32 {
    &ScreenHeight_40.get_or_init(|| unsafe { __static_init_ScreenHeight_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_40_get_mut() -> &'static mut i32 {
    let cell = ScreenHeight_40.get_or_init(|| unsafe { __static_init_ScreenHeight_40() });
    &mut (*(cell as *const ScreenHeight_40_SyncCell<i32> as *mut ScreenHeight_40_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentCD_41_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentCD_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentCD_41_SyncCell<T> {}
unsafe impl<T> Send for CurrentCD_41_SyncCell<T> {}

unsafe fn __static_init_CurrentCD_41() -> CurrentCD_41_SyncCell<i32> {
    CurrentCD_41_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CurrentCD_41: std::sync::OnceLock<CurrentCD_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_41_get() -> &'static i32 {
    &CurrentCD_41.get_or_init(|| unsafe { __static_init_CurrentCD_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_41_get_mut() -> &'static mut i32 {
    let cell = CurrentCD_41.get_or_init(|| unsafe { __static_init_CurrentCD_41() });
    &mut (*(cell as *const CurrentCD_41_SyncCell<i32> as *mut CurrentCD_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBuffer_42_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBuffer_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBuffer_42_SyncCell<T> {}
unsafe impl<T> Send for TheaterBuffer_42_SyncCell<T> {}

unsafe fn __static_init_TheaterBuffer_42() -> TheaterBuffer_42_SyncCell<*mut Buffer> {
    TheaterBuffer_42_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterBuffer_42: std::sync::OnceLock<TheaterBuffer_42_SyncCell<*mut Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_42_get() -> &'static *mut Buffer {
    &TheaterBuffer_42.get_or_init(|| unsafe { __static_init_TheaterBuffer_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_42_get_mut() -> &'static mut *mut Buffer {
    let cell = TheaterBuffer_42.get_or_init(|| unsafe { __static_init_TheaterBuffer_42() });
    &mut (*(cell as *const TheaterBuffer_42_SyncCell<*mut Buffer> as *mut TheaterBuffer_42_SyncCell<*mut Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechBuffer_43_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechBuffer_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechBuffer_43_SyncCell<T> {}
unsafe impl<T> Send for SpeechBuffer_43_SyncCell<T> {}

unsafe fn __static_init_SpeechBuffer_43() -> SpeechBuffer_43_SyncCell<*mut c_void> {
    SpeechBuffer_43_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SpeechBuffer_43: std::sync::OnceLock<SpeechBuffer_43_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_43_get() -> &'static *mut c_void {
    &SpeechBuffer_43.get_or_init(|| unsafe { __static_init_SpeechBuffer_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_43_get_mut() -> &'static mut *mut c_void {
    let cell = SpeechBuffer_43.get_or_init(|| unsafe { __static_init_SpeechBuffer_43() });
    &mut (*(cell as *const SpeechBuffer_43_SyncCell<*mut c_void> as *mut SpeechBuffer_43_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechRecord_44_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechRecord_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechRecord_44_SyncCell<T> {}
unsafe impl<T> Send for SpeechRecord_44_SyncCell<T> {}

unsafe fn __static_init_SpeechRecord_44() -> SpeechRecord_44_SyncCell<[VoxType; 2]> {
    SpeechRecord_44_SyncCell(unsafe {  [0_i32; 2] 
    })
}

/// The static, initialised exactly once.
pub static SpeechRecord_44: std::sync::OnceLock<SpeechRecord_44_SyncCell<[VoxType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_44_get() -> &'static [VoxType; 2] {
    &SpeechRecord_44.get_or_init(|| unsafe { __static_init_SpeechRecord_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_44_get_mut() -> &'static mut [VoxType; 2] {
    let cell = SpeechRecord_44.get_or_init(|| unsafe { __static_init_SpeechRecord_44() });
    &mut (*(cell as *const SpeechRecord_44_SyncCell<[VoxType; 2]> as *mut SpeechRecord_44_SyncCell<[VoxType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TutorialText_45_SyncCell<T>(T);
impl<T> std::ops::Deref for TutorialText_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TutorialText_45_SyncCell<T> {}
unsafe impl<T> Send for TutorialText_45_SyncCell<T> {}

unsafe fn __static_init_TutorialText_45() -> TutorialText_45_SyncCell<[*const c_char; 225]> {
    TutorialText_45_SyncCell(unsafe {  [std::ptr::null(); 225] 
    })
}

/// The static, initialised exactly once.
pub static TutorialText_45: std::sync::OnceLock<TutorialText_45_SyncCell<[*const c_char; 225]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_45_get() -> &'static [*const c_char; 225] {
    &TutorialText_45.get_or_init(|| unsafe { __static_init_TutorialText_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_45_get_mut() -> &'static mut [*const c_char; 225] {
    let cell = TutorialText_45.get_or_init(|| unsafe { __static_init_TutorialText_45() });
    &mut (*(cell as *const TutorialText_45_SyncCell<[*const c_char; 225]> as *mut TutorialText_45_SyncCell<[*const c_char; 225]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemStrings_46_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemStrings_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemStrings_46_SyncCell<T> {}
unsafe impl<T> Send for SystemStrings_46_SyncCell<T> {}

unsafe fn __static_init_SystemStrings_46() -> SystemStrings_46_SyncCell<*const c_char> {
    SystemStrings_46_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static SystemStrings_46: std::sync::OnceLock<SystemStrings_46_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_46_get() -> &'static *const c_char {
    &SystemStrings_46.get_or_init(|| unsafe { __static_init_SystemStrings_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_46_get_mut() -> &'static mut *const c_char {
    let cell = SystemStrings_46.get_or_init(|| unsafe { __static_init_SystemStrings_46() });
    &mut (*(cell as *const SystemStrings_46_SyncCell<*const c_char> as *mut SystemStrings_46_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugStrings_47_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugStrings_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugStrings_47_SyncCell<T> {}
unsafe impl<T> Send for DebugStrings_47_SyncCell<T> {}

unsafe fn __static_init_DebugStrings_47() -> DebugStrings_47_SyncCell<*const c_char> {
    DebugStrings_47_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DebugStrings_47: std::sync::OnceLock<DebugStrings_47_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_47_get() -> &'static *const c_char {
    &DebugStrings_47.get_or_init(|| unsafe { __static_init_DebugStrings_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_47_get_mut() -> &'static mut *const c_char {
    let cell = DebugStrings_47.get_or_init(|| unsafe { __static_init_DebugStrings_47() });
    &mut (*(cell as *const DebugStrings_47_SyncCell<*const c_char> as *mut DebugStrings_47_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameOverride_48_SyncCell<T>(T);
impl<T> std::ops::Deref for NameOverride_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameOverride_48_SyncCell<T> {}
unsafe impl<T> Send for NameOverride_48_SyncCell<T> {}

unsafe fn __static_init_NameOverride_48() -> NameOverride_48_SyncCell<[*const c_char; 25]> {
    NameOverride_48_SyncCell(unsafe {  [std::ptr::null(); 25] 
    })
}

/// The static, initialised exactly once.
pub static NameOverride_48: std::sync::OnceLock<NameOverride_48_SyncCell<[*const c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_48_get() -> &'static [*const c_char; 25] {
    &NameOverride_48.get_or_init(|| unsafe { __static_init_NameOverride_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_48_get_mut() -> &'static mut [*const c_char; 25] {
    let cell = NameOverride_48.get_or_init(|| unsafe { __static_init_NameOverride_48() });
    &mut (*(cell as *const NameOverride_48_SyncCell<[*const c_char; 25]> as *mut NameOverride_48_SyncCell<[*const c_char; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameIDOverride_49_SyncCell<T>(T);
impl<T> std::ops::Deref for NameIDOverride_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameIDOverride_49_SyncCell<T> {}
unsafe impl<T> Send for NameIDOverride_49_SyncCell<T> {}

unsafe fn __static_init_NameIDOverride_49() -> NameIDOverride_49_SyncCell<[i32; 25]> {
    NameIDOverride_49_SyncCell(unsafe {  [0_i32; 25] 
    })
}

/// The static, initialised exactly once.
pub static NameIDOverride_49: std::sync::OnceLock<NameIDOverride_49_SyncCell<[i32; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_49_get() -> &'static [i32; 25] {
    &NameIDOverride_49.get_or_init(|| unsafe { __static_init_NameIDOverride_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_49_get_mut() -> &'static mut [i32; 25] {
    let cell = NameIDOverride_49.get_or_init(|| unsafe { __static_init_NameIDOverride_49() });
    &mut (*(cell as *const NameIDOverride_49_SyncCell<[i32; 25]> as *mut NameIDOverride_49_SyncCell<[i32; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RuleINI_51_SyncCell<T>(T);
impl<T> std::ops::Deref for RuleINI_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RuleINI_51_SyncCell<T> {}
unsafe impl<T> Send for RuleINI_51_SyncCell<T> {}

unsafe fn __static_init_RuleINI_51() -> RuleINI_51_SyncCell<INIClass> {
    RuleINI_51_SyncCell(unsafe { 
    {
        let mut __v: INIClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static RuleINI_51: std::sync::OnceLock<RuleINI_51_SyncCell<INIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_51_get() -> &'static INIClass {
    &RuleINI_51.get_or_init(|| unsafe { __static_init_RuleINI_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_51_get_mut() -> &'static mut INIClass {
    let cell = RuleINI_51.get_or_init(|| unsafe { __static_init_RuleINI_51() });
    &mut (*(cell as *const RuleINI_51_SyncCell<INIClass> as *mut RuleINI_51_SyncCell<INIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AftermathINI_52_SyncCell<T>(T);
impl<T> std::ops::Deref for AftermathINI_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AftermathINI_52_SyncCell<T> {}
unsafe impl<T> Send for AftermathINI_52_SyncCell<T> {}

unsafe fn __static_init_AftermathINI_52() -> AftermathINI_52_SyncCell<INIClass> {
    AftermathINI_52_SyncCell(unsafe { 
        {
            let mut __v: INIClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AftermathINI_52: std::sync::OnceLock<AftermathINI_52_SyncCell<INIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_52_get() -> &'static INIClass {
    &AftermathINI_52.get_or_init(|| unsafe { __static_init_AftermathINI_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_52_get_mut() -> &'static mut INIClass {
    let cell = AftermathINI_52.get_or_init(|| unsafe { __static_init_AftermathINI_52() });
    &mut (*(cell as *const AftermathINI_52_SyncCell<INIClass> as *mut AftermathINI_52_SyncCell<INIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FastKey_53_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_53_SyncCell<T> {}
unsafe impl<T> Send for FastKey_53_SyncCell<T> {}

unsafe fn __static_init_FastKey_53() -> FastKey_53_SyncCell<PKey> {
    FastKey_53_SyncCell(unsafe { 
    {
        let mut __v: PKey = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static FastKey_53: std::sync::OnceLock<FastKey_53_SyncCell<PKey>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_53_get() -> &'static PKey {
    &FastKey_53.get_or_init(|| unsafe { __static_init_FastKey_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_53_get_mut() -> &'static mut PKey {
    let cell = FastKey_53.get_or_init(|| unsafe { __static_init_FastKey_53() });
    &mut (*(cell as *const FastKey_53_SyncCell<PKey> as *mut FastKey_53_SyncCell<PKey>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SlowKey_54_SyncCell<T>(T);
impl<T> std::ops::Deref for SlowKey_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SlowKey_54_SyncCell<T> {}
unsafe impl<T> Send for SlowKey_54_SyncCell<T> {}

unsafe fn __static_init_SlowKey_54() -> SlowKey_54_SyncCell<PKey> {
    SlowKey_54_SyncCell(unsafe { 
    {
        let mut __v: PKey = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static SlowKey_54: std::sync::OnceLock<SlowKey_54_SyncCell<PKey>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SlowKey_54_get() -> &'static PKey {
    &SlowKey_54.get_or_init(|| unsafe { __static_init_SlowKey_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SlowKey_54_get_mut() -> &'static mut PKey {
    let cell = SlowKey_54.get_or_init(|| unsafe { __static_init_SlowKey_54() });
    &mut (*(cell as *const SlowKey_54_SyncCell<PKey> as *mut SlowKey_54_SyncCell<PKey>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainMix_60_SyncCell<T>(T);
impl<T> std::ops::Deref for MainMix_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainMix_60_SyncCell<T> {}
unsafe impl<T> Send for MainMix_60_SyncCell<T> {}

unsafe fn __static_init_MainMix_60() -> MainMix_60_SyncCell<*mut MixFileClass> {
    MainMix_60_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainMix_60: std::sync::OnceLock<MainMix_60_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainMix_60_get() -> &'static *mut MixFileClass {
    &MainMix_60.get_or_init(|| unsafe { __static_init_MainMix_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainMix_60_get_mut() -> &'static mut *mut MixFileClass {
    let cell = MainMix_60.get_or_init(|| unsafe { __static_init_MainMix_60() });
    &mut (*(cell as *const MainMix_60_SyncCell<*mut MixFileClass> as *mut MainMix_60_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConquerMix_61_SyncCell<T>(T);
impl<T> std::ops::Deref for ConquerMix_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConquerMix_61_SyncCell<T> {}
unsafe impl<T> Send for ConquerMix_61_SyncCell<T> {}

unsafe fn __static_init_ConquerMix_61() -> ConquerMix_61_SyncCell<*mut MixFileClass> {
    ConquerMix_61_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ConquerMix_61: std::sync::OnceLock<ConquerMix_61_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_61_get() -> &'static *mut MixFileClass {
    &ConquerMix_61.get_or_init(|| unsafe { __static_init_ConquerMix_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_61_get_mut() -> &'static mut *mut MixFileClass {
    let cell = ConquerMix_61.get_or_init(|| unsafe { __static_init_ConquerMix_61() });
    &mut (*(cell as *const ConquerMix_61_SyncCell<*mut MixFileClass> as *mut ConquerMix_61_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GeneralMix_62_SyncCell<T>(T);
impl<T> std::ops::Deref for GeneralMix_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GeneralMix_62_SyncCell<T> {}
unsafe impl<T> Send for GeneralMix_62_SyncCell<T> {}

unsafe fn __static_init_GeneralMix_62() -> GeneralMix_62_SyncCell<*mut MixFileClass> {
    GeneralMix_62_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GeneralMix_62: std::sync::OnceLock<GeneralMix_62_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_62_get() -> &'static *mut MixFileClass {
    &GeneralMix_62.get_or_init(|| unsafe { __static_init_GeneralMix_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_62_get_mut() -> &'static mut *mut MixFileClass {
    let cell = GeneralMix_62.get_or_init(|| unsafe { __static_init_GeneralMix_62() });
    &mut (*(cell as *const GeneralMix_62_SyncCell<*mut MixFileClass> as *mut GeneralMix_62_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoviesMix_63_SyncCell<T>(T);
impl<T> std::ops::Deref for MoviesMix_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoviesMix_63_SyncCell<T> {}
unsafe impl<T> Send for MoviesMix_63_SyncCell<T> {}

unsafe fn __static_init_MoviesMix_63() -> MoviesMix_63_SyncCell<*mut MixFileClass> {
    MoviesMix_63_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MoviesMix_63: std::sync::OnceLock<MoviesMix_63_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_63_get() -> &'static *mut MixFileClass {
    &MoviesMix_63.get_or_init(|| unsafe { __static_init_MoviesMix_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_63_get_mut() -> &'static mut *mut MixFileClass {
    let cell = MoviesMix_63.get_or_init(|| unsafe { __static_init_MoviesMix_63() });
    &mut (*(cell as *const MoviesMix_63_SyncCell<*mut MixFileClass> as *mut MoviesMix_63_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreMix_64_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreMix_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreMix_64_SyncCell<T> {}
unsafe impl<T> Send for ScoreMix_64_SyncCell<T> {}

unsafe fn __static_init_ScoreMix_64() -> ScoreMix_64_SyncCell<*mut MixFileClass> {
    ScoreMix_64_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ScoreMix_64: std::sync::OnceLock<ScoreMix_64_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_64_get() -> &'static *mut MixFileClass {
    &ScoreMix_64.get_or_init(|| unsafe { __static_init_ScoreMix_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_64_get_mut() -> &'static mut *mut MixFileClass {
    let cell = ScoreMix_64.get_or_init(|| unsafe { __static_init_ScoreMix_64() });
    &mut (*(cell as *const ScoreMix_64_SyncCell<*mut MixFileClass> as *mut ScoreMix_64_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_65_SyncCell<T> {}
unsafe impl<T> Send for Theme_65_SyncCell<T> {}

unsafe fn __static_init_Theme_65() -> Theme_65_SyncCell<ThemeClass> {
    Theme_65_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_65: std::sync::OnceLock<Theme_65_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_65_get() -> &'static ThemeClass {
    &Theme_65.get_or_init(|| unsafe { __static_init_Theme_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_65_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_65.get_or_init(|| unsafe { __static_init_Theme_65() });
    &mut (*(cell as *const Theme_65_SyncCell<ThemeClass> as *mut Theme_65_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_66_SyncCell<T> {}
unsafe impl<T> Send for Special_66_SyncCell<T> {}

unsafe fn __static_init_Special_66() -> Special_66_SyncCell<SpecialClass> {
    Special_66_SyncCell(unsafe { 
        {
            let mut __v: SpecialClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_66: std::sync::OnceLock<Special_66_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_66_get() -> &'static SpecialClass {
    &Special_66.get_or_init(|| unsafe { __static_init_Special_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_66_get_mut() -> &'static mut SpecialClass {
    let cell = Special_66.get_or_init(|| unsafe { __static_init_Special_66() });
    &mut (*(cell as *const Special_66_SyncCell<SpecialClass> as *mut Special_66_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_67_SyncCell<T> {}
unsafe impl<T> Send for Rule_67_SyncCell<T> {}

unsafe fn __static_init_Rule_67() -> Rule_67_SyncCell<RulesClass> {
    Rule_67_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_67: std::sync::OnceLock<Rule_67_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_67_get() -> &'static RulesClass {
    &Rule_67.get_or_init(|| unsafe { __static_init_Rule_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_67_get_mut() -> &'static mut RulesClass {
    let cell = Rule_67.get_or_init(|| unsafe { __static_init_Rule_67() });
    &mut (*(cell as *const Rule_67_SyncCell<RulesClass> as *mut Rule_67_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_68_SyncCell<T> {}
unsafe impl<T> Send for Options_68_SyncCell<T> {}

unsafe fn __static_init_Options_68() -> Options_68_SyncCell<GameOptionsClass> {
    Options_68_SyncCell(unsafe { 
        {
            let mut __v: GameOptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_68: std::sync::OnceLock<Options_68_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_68_get() -> &'static GameOptionsClass {
    &Options_68.get_or_init(|| unsafe { __static_init_Options_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_68_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_68.get_or_init(|| unsafe { __static_init_Options_68() });
    &mut (*(cell as *const Options_68_SyncCell<GameOptionsClass> as *mut Options_68_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIPAddress_69_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIPAddress_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIPAddress_69_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIPAddress_69_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIPAddress_69() -> PlanetWestwoodIPAddress_69_SyncCell<IPXAddressClass> {
    PlanetWestwoodIPAddress_69_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIPAddress_69: std::sync::OnceLock<PlanetWestwoodIPAddress_69_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_69_get() -> &'static IPXAddressClass {
    &PlanetWestwoodIPAddress_69.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_69_get_mut() -> &'static mut IPXAddressClass {
    let cell = PlanetWestwoodIPAddress_69.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_69() });
    &mut (*(cell as *const PlanetWestwoodIPAddress_69_SyncCell<IPXAddressClass> as *mut PlanetWestwoodIPAddress_69_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIsHost_70_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIsHost_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIsHost_70_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIsHost_70_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIsHost_70() -> PlanetWestwoodIsHost_70_SyncCell<bool> {
    PlanetWestwoodIsHost_70_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIsHost_70: std::sync::OnceLock<PlanetWestwoodIsHost_70_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_70_get() -> &'static bool {
    &PlanetWestwoodIsHost_70.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_70_get_mut() -> &'static mut bool {
    let cell = PlanetWestwoodIsHost_70.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_70() });
    &mut (*(cell as *const PlanetWestwoodIsHost_70_SyncCell<bool> as *mut PlanetWestwoodIsHost_70_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_71_SyncCell<T> {}
unsafe impl<T> Send for Session_71_SyncCell<T> {}

unsafe fn __static_init_Session_71() -> Session_71_SyncCell<SessionClass> {
    Session_71_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_71: std::sync::OnceLock<Session_71_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_71_get() -> &'static SessionClass {
    &Session_71.get_or_init(|| unsafe { __static_init_Session_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_71_get_mut() -> &'static mut SessionClass {
    let cell = Session_71.get_or_init(|| unsafe { __static_init_Session_71() });
    &mut (*(cell as *const Session_71_SyncCell<SessionClass> as *mut Session_71_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_72_SyncCell<T> {}
unsafe impl<T> Send for Scen_72_SyncCell<T> {}

unsafe fn __static_init_Scen_72() -> Scen_72_SyncCell<ScenarioClass> {
    Scen_72_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_72: std::sync::OnceLock<Scen_72_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_72_get() -> &'static ScenarioClass {
    &Scen_72.get_or_init(|| unsafe { __static_init_Scen_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_72_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_72.get_or_init(|| unsafe { __static_init_Scen_72() });
    &mut (*(cell as *const Scen_72_SyncCell<ScenarioClass> as *mut Scen_72_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_73_SyncCell<T> {}
unsafe impl<T> Send for Map_73_SyncCell<T> {}

unsafe fn __static_init_Map_73() -> Map_73_SyncCell<DisplayClass> {
    Map_73_SyncCell(unsafe { 
    {
        let mut __v: DisplayClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_73: std::sync::OnceLock<Map_73_SyncCell<DisplayClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_73_get() -> &'static DisplayClass {
    &Map_73.get_or_init(|| unsafe { __static_init_Map_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_73_get_mut() -> &'static mut DisplayClass {
    let cell = Map_73.get_or_init(|| unsafe { __static_init_Map_73() });
    &mut (*(cell as *const Map_73_SyncCell<DisplayClass> as *mut Map_73_SyncCell<DisplayClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_74_SyncCell<T> {}
unsafe impl<T> Send for Logic_74_SyncCell<T> {}

unsafe fn __static_init_Logic_74() -> Logic_74_SyncCell<LogicClass> {
    Logic_74_SyncCell(unsafe {  <LogicClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_74: std::sync::OnceLock<Logic_74_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_74_get() -> &'static LogicClass {
    &Logic_74.get_or_init(|| unsafe { __static_init_Logic_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_74_get_mut() -> &'static mut LogicClass {
    let cell = Logic_74.get_or_init(|| unsafe { __static_init_Logic_74() });
    &mut (*(cell as *const Logic_74_SyncCell<LogicClass> as *mut Logic_74_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoList_75_SyncCell<T>(T);
impl<T> std::ops::Deref for DoList_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoList_75_SyncCell<T> {}
unsafe impl<T> Send for DoList_75_SyncCell<T> {}

unsafe fn __static_init_DoList_75() -> DoList_75_SyncCell<DoListStub> {
    DoList_75_SyncCell(unsafe {  <DoListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static DoList_75: std::sync::OnceLock<DoList_75_SyncCell<DoListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoList_75_get() -> &'static DoListStub {
    &DoList_75.get_or_init(|| unsafe { __static_init_DoList_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoList_75_get_mut() -> &'static mut DoListStub {
    let cell = DoList_75.get_or_init(|| unsafe { __static_init_DoList_75() });
    &mut (*(cell as *const DoList_75_SyncCell<DoListStub> as *mut DoList_75_SyncCell<DoListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_76_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_76_SyncCell<T> {}
unsafe impl<T> Send for OutList_76_SyncCell<T> {}

unsafe fn __static_init_OutList_76() -> OutList_76_SyncCell<DoListStub> {
    OutList_76_SyncCell(unsafe {  <DoListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static OutList_76: std::sync::OnceLock<OutList_76_SyncCell<DoListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_76_get() -> &'static DoListStub {
    &OutList_76.get_or_init(|| unsafe { __static_init_OutList_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_76_get_mut() -> &'static mut DoListStub {
    let cell = OutList_76.get_or_init(|| unsafe { __static_init_OutList_76() });
    &mut (*(cell as *const OutList_76_SyncCell<DoListStub> as *mut OutList_76_SyncCell<DoListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_77_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_77_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_77_SyncCell<T> {}

unsafe fn __static_init_DDEServer_77() -> DDEServer_77_SyncCell<DDEClass> {
    DDEServer_77_SyncCell(unsafe {  <DDEClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static DDEServer_77: std::sync::OnceLock<DDEServer_77_SyncCell<DDEClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_77_get() -> &'static DDEClass {
    &DDEServer_77.get_or_init(|| unsafe { __static_init_DDEServer_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_77_get_mut() -> &'static mut DDEClass {
    let cell = DDEServer_77.get_or_init(|| unsafe { __static_init_DDEServer_77() });
    &mut (*(cell as *const DDEServer_77_SyncCell<DDEClass> as *mut DDEServer_77_SyncCell<DDEClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Winsock_78_SyncCell<T>(T);
impl<T> std::ops::Deref for Winsock_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Winsock_78_SyncCell<T> {}
unsafe impl<T> Send for Winsock_78_SyncCell<T> {}

unsafe fn __static_init_Winsock_78() -> Winsock_78_SyncCell<WinsockClass> {
    Winsock_78_SyncCell(unsafe {  <WinsockClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Winsock_78: std::sync::OnceLock<Winsock_78_SyncCell<WinsockClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Winsock_78_get() -> &'static WinsockClass {
    &Winsock_78.get_or_init(|| unsafe { __static_init_Winsock_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Winsock_78_get_mut() -> &'static mut WinsockClass {
    let cell = Winsock_78.get_or_init(|| unsafe { __static_init_Winsock_78() });
    &mut (*(cell as *const Winsock_78_SyncCell<WinsockClass> as *mut Winsock_78_SyncCell<WinsockClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_79_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_79_SyncCell<T> {}
unsafe impl<T> Send for Ipx_79_SyncCell<T> {}

unsafe fn __static_init_Ipx_79() -> Ipx_79_SyncCell<IpxClass> {
    Ipx_79_SyncCell(unsafe {  <IpxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Ipx_79: std::sync::OnceLock<Ipx_79_SyncCell<IpxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_79_get() -> &'static IpxClass {
    &Ipx_79.get_or_init(|| unsafe { __static_init_Ipx_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_79_get_mut() -> &'static mut IpxClass {
    let cell = Ipx_79.get_or_init(|| unsafe { __static_init_Ipx_79() });
    &mut (*(cell as *const Ipx_79_SyncCell<IpxClass> as *mut Ipx_79_SyncCell<IpxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Kbd_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Kbd_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Kbd_80_SyncCell<T> {}
unsafe impl<T> Send for Kbd_80_SyncCell<T> {}

unsafe fn __static_init_Kbd_80() -> Kbd_80_SyncCell<WWKeyboardClass> {
    Kbd_80_SyncCell(unsafe {  <WWKeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Kbd_80: std::sync::OnceLock<Kbd_80_SyncCell<WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Kbd_80_get() -> &'static WWKeyboardClass {
    &Kbd_80.get_or_init(|| unsafe { __static_init_Kbd_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Kbd_80_get_mut() -> &'static mut WWKeyboardClass {
    let cell = Kbd_80.get_or_init(|| unsafe { __static_init_Kbd_80() });
    &mut (*(cell as *const Kbd_80_SyncCell<WWKeyboardClass> as *mut Kbd_80_SyncCell<WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemePtr_81_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemePtr_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemePtr_81_SyncCell<T> {}
unsafe impl<T> Send for SchemePtr_81_SyncCell<T> {}

unsafe fn __static_init_SchemePtr_81() -> SchemePtr_81_SyncCell<*mut RemapControlType> {
    SchemePtr_81_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SchemePtr_81: std::sync::OnceLock<SchemePtr_81_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemePtr_81_get() -> &'static *mut RemapControlType {
    &SchemePtr_81.get_or_init(|| unsafe { __static_init_SchemePtr_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemePtr_81_get_mut() -> &'static mut *mut RemapControlType {
    let cell = SchemePtr_81.get_or_init(|| unsafe { __static_init_SchemePtr_81() });
    &mut (*(cell as *const SchemePtr_81_SyncCell<*mut RemapControlType> as *mut SchemePtr_81_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_82_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_82_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_82_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_82() -> ChronalVortex_82_SyncCell<ChronalVortexClass> {
    ChronalVortex_82_SyncCell(unsafe {  <ChronalVortexClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_82: std::sync::OnceLock<ChronalVortex_82_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_82_get() -> &'static ChronalVortexClass {
    &ChronalVortex_82.get_or_init(|| unsafe { __static_init_ChronalVortex_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_82_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_82.get_or_init(|| unsafe { __static_init_ChronalVortex_82() });
    &mut (*(cell as *const ChronalVortex_82_SyncCell<ChronalVortexClass> as *mut ChronalVortex_82_SyncCell<ChronalVortexClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypes_83_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypes_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypes_83_SyncCell<T> {}
unsafe impl<T> Send for HouseTypes_83_SyncCell<T> {}

unsafe fn __static_init_HouseTypes_83() -> HouseTypes_83_SyncCell<HeapStub> {
    HouseTypes_83_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static HouseTypes_83: std::sync::OnceLock<HouseTypes_83_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_83_get() -> &'static HeapStub {
    &HouseTypes_83.get_or_init(|| unsafe { __static_init_HouseTypes_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_83_get_mut() -> &'static mut HeapStub {
    let cell = HouseTypes_83.get_or_init(|| unsafe { __static_init_HouseTypes_83() });
    &mut (*(cell as *const HouseTypes_83_SyncCell<HeapStub> as *mut HouseTypes_83_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypes_84_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypes_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypes_84_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypes_84_SyncCell<T> {}

unsafe fn __static_init_BuildingTypes_84() -> BuildingTypes_84_SyncCell<HeapStub> {
    BuildingTypes_84_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BuildingTypes_84: std::sync::OnceLock<BuildingTypes_84_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_84_get() -> &'static HeapStub {
    &BuildingTypes_84.get_or_init(|| unsafe { __static_init_BuildingTypes_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_84_get_mut() -> &'static mut HeapStub {
    let cell = BuildingTypes_84.get_or_init(|| unsafe { __static_init_BuildingTypes_84() });
    &mut (*(cell as *const BuildingTypes_84_SyncCell<HeapStub> as *mut BuildingTypes_84_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypes_85_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypes_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypes_85_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypes_85_SyncCell<T> {}

unsafe fn __static_init_AircraftTypes_85() -> AircraftTypes_85_SyncCell<HeapStub> {
    AircraftTypes_85_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AircraftTypes_85: std::sync::OnceLock<AircraftTypes_85_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_85_get() -> &'static HeapStub {
    &AircraftTypes_85.get_or_init(|| unsafe { __static_init_AircraftTypes_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_85_get_mut() -> &'static mut HeapStub {
    let cell = AircraftTypes_85.get_or_init(|| unsafe { __static_init_AircraftTypes_85() });
    &mut (*(cell as *const AircraftTypes_85_SyncCell<HeapStub> as *mut AircraftTypes_85_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_86_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_86_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_86_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_86() -> InfantryTypes_86_SyncCell<HeapStub> {
    InfantryTypes_86_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_86: std::sync::OnceLock<InfantryTypes_86_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_86_get() -> &'static HeapStub {
    &InfantryTypes_86.get_or_init(|| unsafe { __static_init_InfantryTypes_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_86_get_mut() -> &'static mut HeapStub {
    let cell = InfantryTypes_86.get_or_init(|| unsafe { __static_init_InfantryTypes_86() });
    &mut (*(cell as *const InfantryTypes_86_SyncCell<HeapStub> as *mut InfantryTypes_86_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypes_87_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypes_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypes_87_SyncCell<T> {}
unsafe impl<T> Send for BulletTypes_87_SyncCell<T> {}

unsafe fn __static_init_BulletTypes_87() -> BulletTypes_87_SyncCell<HeapStub> {
    BulletTypes_87_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypes_87: std::sync::OnceLock<BulletTypes_87_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_87_get() -> &'static HeapStub {
    &BulletTypes_87.get_or_init(|| unsafe { __static_init_BulletTypes_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_87_get_mut() -> &'static mut HeapStub {
    let cell = BulletTypes_87.get_or_init(|| unsafe { __static_init_BulletTypes_87() });
    &mut (*(cell as *const BulletTypes_87_SyncCell<HeapStub> as *mut BulletTypes_87_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypes_88_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypes_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypes_88_SyncCell<T> {}
unsafe impl<T> Send for AnimTypes_88_SyncCell<T> {}

unsafe fn __static_init_AnimTypes_88() -> AnimTypes_88_SyncCell<HeapStub> {
    AnimTypes_88_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static AnimTypes_88: std::sync::OnceLock<AnimTypes_88_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_88_get() -> &'static HeapStub {
    &AnimTypes_88.get_or_init(|| unsafe { __static_init_AnimTypes_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_88_get_mut() -> &'static mut HeapStub {
    let cell = AnimTypes_88.get_or_init(|| unsafe { __static_init_AnimTypes_88() });
    &mut (*(cell as *const AnimTypes_88_SyncCell<HeapStub> as *mut AnimTypes_88_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypes_89_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypes_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypes_89_SyncCell<T> {}
unsafe impl<T> Send for UnitTypes_89_SyncCell<T> {}

unsafe fn __static_init_UnitTypes_89() -> UnitTypes_89_SyncCell<HeapStub> {
    UnitTypes_89_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static UnitTypes_89: std::sync::OnceLock<UnitTypes_89_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_89_get() -> &'static HeapStub {
    &UnitTypes_89.get_or_init(|| unsafe { __static_init_UnitTypes_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_89_get_mut() -> &'static mut HeapStub {
    let cell = UnitTypes_89.get_or_init(|| unsafe { __static_init_UnitTypes_89() });
    &mut (*(cell as *const UnitTypes_89_SyncCell<HeapStub> as *mut UnitTypes_89_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTypes_90_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTypes_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTypes_90_SyncCell<T> {}
unsafe impl<T> Send for VesselTypes_90_SyncCell<T> {}

unsafe fn __static_init_VesselTypes_90() -> VesselTypes_90_SyncCell<HeapStub> {
    VesselTypes_90_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselTypes_90: std::sync::OnceLock<VesselTypes_90_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_90_get() -> &'static HeapStub {
    &VesselTypes_90.get_or_init(|| unsafe { __static_init_VesselTypes_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_90_get_mut() -> &'static mut HeapStub {
    let cell = VesselTypes_90.get_or_init(|| unsafe { __static_init_VesselTypes_90() });
    &mut (*(cell as *const VesselTypes_90_SyncCell<HeapStub> as *mut VesselTypes_90_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypes_91_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypes_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypes_91_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypes_91_SyncCell<T> {}

unsafe fn __static_init_TemplateTypes_91() -> TemplateTypes_91_SyncCell<HeapStub> {
    TemplateTypes_91_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTypes_91: std::sync::OnceLock<TemplateTypes_91_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_91_get() -> &'static HeapStub {
    &TemplateTypes_91.get_or_init(|| unsafe { __static_init_TemplateTypes_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_91_get_mut() -> &'static mut HeapStub {
    let cell = TemplateTypes_91.get_or_init(|| unsafe { __static_init_TemplateTypes_91() });
    &mut (*(cell as *const TemplateTypes_91_SyncCell<HeapStub> as *mut TemplateTypes_91_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypes_92_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypes_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypes_92_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypes_92_SyncCell<T> {}

unsafe fn __static_init_TerrainTypes_92() -> TerrainTypes_92_SyncCell<HeapStub> {
    TerrainTypes_92_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypes_92: std::sync::OnceLock<TerrainTypes_92_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_92_get() -> &'static HeapStub {
    &TerrainTypes_92.get_or_init(|| unsafe { __static_init_TerrainTypes_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_92_get_mut() -> &'static mut HeapStub {
    let cell = TerrainTypes_92.get_or_init(|| unsafe { __static_init_TerrainTypes_92() });
    &mut (*(cell as *const TerrainTypes_92_SyncCell<HeapStub> as *mut TerrainTypes_92_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypes_93_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypes_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypes_93_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypes_93_SyncCell<T> {}

unsafe fn __static_init_OverlayTypes_93() -> OverlayTypes_93_SyncCell<HeapStub> {
    OverlayTypes_93_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypes_93: std::sync::OnceLock<OverlayTypes_93_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_93_get() -> &'static HeapStub {
    &OverlayTypes_93.get_or_init(|| unsafe { __static_init_OverlayTypes_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_93_get_mut() -> &'static mut HeapStub {
    let cell = OverlayTypes_93.get_or_init(|| unsafe { __static_init_OverlayTypes_93() });
    &mut (*(cell as *const OverlayTypes_93_SyncCell<HeapStub> as *mut OverlayTypes_93_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypes_94_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypes_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypes_94_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypes_94_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypes_94() -> SmudgeTypes_94_SyncCell<HeapStub> {
    SmudgeTypes_94_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypes_94: std::sync::OnceLock<SmudgeTypes_94_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_94_get() -> &'static HeapStub {
    &SmudgeTypes_94.get_or_init(|| unsafe { __static_init_SmudgeTypes_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_94_get_mut() -> &'static mut HeapStub {
    let cell = SmudgeTypes_94.get_or_init(|| unsafe { __static_init_SmudgeTypes_94() });
    &mut (*(cell as *const SmudgeTypes_94_SyncCell<HeapStub> as *mut SmudgeTypes_94_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_95_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_95_SyncCell<T> {}

unsafe fn __static_init_Aircraft_95() -> Aircraft_95_SyncCell<HeapStub> {
    Aircraft_95_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Aircraft_95: std::sync::OnceLock<Aircraft_95_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_95_get() -> &'static HeapStub {
    &Aircraft_95.get_or_init(|| unsafe { __static_init_Aircraft_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_95_get_mut() -> &'static mut HeapStub {
    let cell = Aircraft_95.get_or_init(|| unsafe { __static_init_Aircraft_95() });
    &mut (*(cell as *const Aircraft_95_SyncCell<HeapStub> as *mut Aircraft_95_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_96_SyncCell<T> {}
unsafe impl<T> Send for Anims_96_SyncCell<T> {}

unsafe fn __static_init_Anims_96() -> Anims_96_SyncCell<HeapStub> {
    Anims_96_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Anims_96: std::sync::OnceLock<Anims_96_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_96_get() -> &'static HeapStub {
    &Anims_96.get_or_init(|| unsafe { __static_init_Anims_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_96_get_mut() -> &'static mut HeapStub {
    let cell = Anims_96.get_or_init(|| unsafe { __static_init_Anims_96() });
    &mut (*(cell as *const Anims_96_SyncCell<HeapStub> as *mut Anims_96_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_97_SyncCell<T> {}
unsafe impl<T> Send for Buildings_97_SyncCell<T> {}

unsafe fn __static_init_Buildings_97() -> Buildings_97_SyncCell<HeapStub> {
    Buildings_97_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Buildings_97: std::sync::OnceLock<Buildings_97_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_97_get() -> &'static HeapStub {
    &Buildings_97.get_or_init(|| unsafe { __static_init_Buildings_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_97_get_mut() -> &'static mut HeapStub {
    let cell = Buildings_97.get_or_init(|| unsafe { __static_init_Buildings_97() });
    &mut (*(cell as *const Buildings_97_SyncCell<HeapStub> as *mut Buildings_97_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_98_SyncCell<T> {}
unsafe impl<T> Send for Bullets_98_SyncCell<T> {}

unsafe fn __static_init_Bullets_98() -> Bullets_98_SyncCell<HeapStub> {
    Bullets_98_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Bullets_98: std::sync::OnceLock<Bullets_98_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_98_get() -> &'static HeapStub {
    &Bullets_98.get_or_init(|| unsafe { __static_init_Bullets_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_98_get_mut() -> &'static mut HeapStub {
    let cell = Bullets_98.get_or_init(|| unsafe { __static_init_Bullets_98() });
    &mut (*(cell as *const Bullets_98_SyncCell<HeapStub> as *mut Bullets_98_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_99_SyncCell<T> {}
unsafe impl<T> Send for Factories_99_SyncCell<T> {}

unsafe fn __static_init_Factories_99() -> Factories_99_SyncCell<HeapStub> {
    Factories_99_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Factories_99: std::sync::OnceLock<Factories_99_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_99_get() -> &'static HeapStub {
    &Factories_99.get_or_init(|| unsafe { __static_init_Factories_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_99_get_mut() -> &'static mut HeapStub {
    let cell = Factories_99.get_or_init(|| unsafe { __static_init_Factories_99() });
    &mut (*(cell as *const Factories_99_SyncCell<HeapStub> as *mut Factories_99_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_100_SyncCell<T> {}
unsafe impl<T> Send for Houses_100_SyncCell<T> {}

unsafe fn __static_init_Houses_100() -> Houses_100_SyncCell<HeapStub> {
    Houses_100_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Houses_100: std::sync::OnceLock<Houses_100_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_100_get() -> &'static HeapStub {
    &Houses_100.get_or_init(|| unsafe { __static_init_Houses_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_100_get_mut() -> &'static mut HeapStub {
    let cell = Houses_100.get_or_init(|| unsafe { __static_init_Houses_100() });
    &mut (*(cell as *const Houses_100_SyncCell<HeapStub> as *mut Houses_100_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_101_SyncCell<T> {}
unsafe impl<T> Send for Infantry_101_SyncCell<T> {}

unsafe fn __static_init_Infantry_101() -> Infantry_101_SyncCell<HeapStub> {
    Infantry_101_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Infantry_101: std::sync::OnceLock<Infantry_101_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_101_get() -> &'static HeapStub {
    &Infantry_101.get_or_init(|| unsafe { __static_init_Infantry_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_101_get_mut() -> &'static mut HeapStub {
    let cell = Infantry_101.get_or_init(|| unsafe { __static_init_Infantry_101() });
    &mut (*(cell as *const Infantry_101_SyncCell<HeapStub> as *mut Infantry_101_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Overlays_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Overlays_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Overlays_102_SyncCell<T> {}
unsafe impl<T> Send for Overlays_102_SyncCell<T> {}

unsafe fn __static_init_Overlays_102() -> Overlays_102_SyncCell<HeapStub> {
    Overlays_102_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Overlays_102: std::sync::OnceLock<Overlays_102_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Overlays_102_get() -> &'static HeapStub {
    &Overlays_102.get_or_init(|| unsafe { __static_init_Overlays_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Overlays_102_get_mut() -> &'static mut HeapStub {
    let cell = Overlays_102.get_or_init(|| unsafe { __static_init_Overlays_102() });
    &mut (*(cell as *const Overlays_102_SyncCell<HeapStub> as *mut Overlays_102_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_103_SyncCell<T> {}
unsafe impl<T> Send for Smudges_103_SyncCell<T> {}

unsafe fn __static_init_Smudges_103() -> Smudges_103_SyncCell<HeapStub> {
    Smudges_103_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Smudges_103: std::sync::OnceLock<Smudges_103_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_103_get() -> &'static HeapStub {
    &Smudges_103.get_or_init(|| unsafe { __static_init_Smudges_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_103_get_mut() -> &'static mut HeapStub {
    let cell = Smudges_103.get_or_init(|| unsafe { __static_init_Smudges_103() });
    &mut (*(cell as *const Smudges_103_SyncCell<HeapStub> as *mut Smudges_103_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_104_SyncCell<T> {}
unsafe impl<T> Send for Teams_104_SyncCell<T> {}

unsafe fn __static_init_Teams_104() -> Teams_104_SyncCell<HeapStub> {
    Teams_104_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Teams_104: std::sync::OnceLock<Teams_104_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_104_get() -> &'static HeapStub {
    &Teams_104.get_or_init(|| unsafe { __static_init_Teams_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_104_get_mut() -> &'static mut HeapStub {
    let cell = Teams_104.get_or_init(|| unsafe { __static_init_Teams_104() });
    &mut (*(cell as *const Teams_104_SyncCell<HeapStub> as *mut Teams_104_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_105_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_105_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_105_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_105() -> TeamTypes_105_SyncCell<HeapStub> {
    TeamTypes_105_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static TeamTypes_105: std::sync::OnceLock<TeamTypes_105_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_105_get() -> &'static HeapStub {
    &TeamTypes_105.get_or_init(|| unsafe { __static_init_TeamTypes_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_105_get_mut() -> &'static mut HeapStub {
    let cell = TeamTypes_105.get_or_init(|| unsafe { __static_init_TeamTypes_105() });
    &mut (*(cell as *const TeamTypes_105_SyncCell<HeapStub> as *mut TeamTypes_105_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Templates_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Templates_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Templates_106_SyncCell<T> {}
unsafe impl<T> Send for Templates_106_SyncCell<T> {}

unsafe fn __static_init_Templates_106() -> Templates_106_SyncCell<HeapStub> {
    Templates_106_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Templates_106: std::sync::OnceLock<Templates_106_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Templates_106_get() -> &'static HeapStub {
    &Templates_106.get_or_init(|| unsafe { __static_init_Templates_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Templates_106_get_mut() -> &'static mut HeapStub {
    let cell = Templates_106.get_or_init(|| unsafe { __static_init_Templates_106() });
    &mut (*(cell as *const Templates_106_SyncCell<HeapStub> as *mut Templates_106_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Terrains_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Terrains_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Terrains_107_SyncCell<T> {}
unsafe impl<T> Send for Terrains_107_SyncCell<T> {}

unsafe fn __static_init_Terrains_107() -> Terrains_107_SyncCell<HeapStub> {
    Terrains_107_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Terrains_107: std::sync::OnceLock<Terrains_107_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Terrains_107_get() -> &'static HeapStub {
    &Terrains_107.get_or_init(|| unsafe { __static_init_Terrains_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Terrains_107_get_mut() -> &'static mut HeapStub {
    let cell = Terrains_107.get_or_init(|| unsafe { __static_init_Terrains_107() });
    &mut (*(cell as *const Terrains_107_SyncCell<HeapStub> as *mut Terrains_107_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_108_SyncCell<T> {}
unsafe impl<T> Send for Triggers_108_SyncCell<T> {}

unsafe fn __static_init_Triggers_108() -> Triggers_108_SyncCell<HeapStub> {
    Triggers_108_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Triggers_108: std::sync::OnceLock<Triggers_108_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_108_get() -> &'static HeapStub {
    &Triggers_108.get_or_init(|| unsafe { __static_init_Triggers_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_108_get_mut() -> &'static mut HeapStub {
    let cell = Triggers_108.get_or_init(|| unsafe { __static_init_Triggers_108() });
    &mut (*(cell as *const Triggers_108_SyncCell<HeapStub> as *mut Triggers_108_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTypes_109_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_109_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_109_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_109() -> TriggerTypes_109_SyncCell<HeapStub> {
    TriggerTypes_109_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_109: std::sync::OnceLock<TriggerTypes_109_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_109_get() -> &'static HeapStub {
    &TriggerTypes_109.get_or_init(|| unsafe { __static_init_TriggerTypes_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_109_get_mut() -> &'static mut HeapStub {
    let cell = TriggerTypes_109.get_or_init(|| unsafe { __static_init_TriggerTypes_109() });
    &mut (*(cell as *const TriggerTypes_109_SyncCell<HeapStub> as *mut TriggerTypes_109_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_110_SyncCell<T> {}
unsafe impl<T> Send for Vessels_110_SyncCell<T> {}

unsafe fn __static_init_Vessels_110() -> Vessels_110_SyncCell<HeapStub> {
    Vessels_110_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Vessels_110: std::sync::OnceLock<Vessels_110_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_110_get() -> &'static HeapStub {
    &Vessels_110.get_or_init(|| unsafe { __static_init_Vessels_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_110_get_mut() -> &'static mut HeapStub {
    let cell = Vessels_110.get_or_init(|| unsafe { __static_init_Vessels_110() });
    &mut (*(cell as *const Vessels_110_SyncCell<HeapStub> as *mut Vessels_110_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_111_SyncCell<T> {}
unsafe impl<T> Send for Units_111_SyncCell<T> {}

unsafe fn __static_init_Units_111() -> Units_111_SyncCell<HeapStub> {
    Units_111_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Units_111: std::sync::OnceLock<Units_111_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_111_get() -> &'static HeapStub {
    &Units_111.get_or_init(|| unsafe { __static_init_Units_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_111_get_mut() -> &'static mut HeapStub {
    let cell = Units_111.get_or_init(|| unsafe { __static_init_Units_111() });
    &mut (*(cell as *const Units_111_SyncCell<HeapStub> as *mut Units_111_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CryptRandom_112_SyncCell<T>(T);
impl<T> std::ops::Deref for CryptRandom_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CryptRandom_112_SyncCell<T> {}
unsafe impl<T> Send for CryptRandom_112_SyncCell<T> {}

unsafe fn __static_init_CryptRandom_112() -> CryptRandom_112_SyncCell<StubRandomClass> {
    CryptRandom_112_SyncCell(unsafe { 
        {
            let mut __v: StubRandomClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CryptRandom_112: std::sync::OnceLock<CryptRandom_112_SyncCell<StubRandomClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_112_get() -> &'static StubRandomClass {
    &CryptRandom_112.get_or_init(|| unsafe { __static_init_CryptRandom_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_112_get_mut() -> &'static mut StubRandomClass {
    let cell = CryptRandom_112.get_or_init(|| unsafe { __static_init_CryptRandom_112() });
    &mut (*(cell as *const CryptRandom_112_SyncCell<StubRandomClass> as *mut CryptRandom_112_SyncCell<StubRandomClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_129_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_129_SyncCell<T> {}
unsafe impl<T> Send for GameActive_129_SyncCell<T> {}

unsafe fn __static_init_GameActive_129() -> GameActive_129_SyncCell<bool> {
    GameActive_129_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_129: std::sync::OnceLock<GameActive_129_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_129_get() -> &'static bool {
    &GameActive_129.get_or_init(|| unsafe { __static_init_GameActive_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_129_get_mut() -> &'static mut bool {
    let cell = GameActive_129.get_or_init(|| unsafe { __static_init_GameActive_129() });
    &mut (*(cell as *const GameActive_129_SyncCell<bool> as *mut GameActive_129_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_130_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_130_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_130_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_130() -> Debug_Map_130_SyncCell<bool> {
    Debug_Map_130_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_130: std::sync::OnceLock<Debug_Map_130_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_130_get() -> &'static bool {
    &Debug_Map_130.get_or_init(|| unsafe { __static_init_Debug_Map_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_130_get_mut() -> &'static mut bool {
    let cell = Debug_Map_130.get_or_init(|| unsafe { __static_init_Debug_Map_130() });
    &mut (*(cell as *const Debug_Map_130_SyncCell<bool> as *mut Debug_Map_130_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_131_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_131_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_131_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_131() -> Debug_Unshroud_131_SyncCell<bool> {
    Debug_Unshroud_131_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_131: std::sync::OnceLock<Debug_Unshroud_131_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_131_get() -> &'static bool {
    &Debug_Unshroud_131.get_or_init(|| unsafe { __static_init_Debug_Unshroud_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_131_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_131.get_or_init(|| unsafe { __static_init_Debug_Unshroud_131() });
    &mut (*(cell as *const Debug_Unshroud_131_SyncCell<bool> as *mut Debug_Unshroud_131_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_132_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_132_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_132_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_132() -> Debug_Flag_132_SyncCell<bool> {
    Debug_Flag_132_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_132: std::sync::OnceLock<Debug_Flag_132_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_132_get() -> &'static bool {
    &Debug_Flag_132.get_or_init(|| unsafe { __static_init_Debug_Flag_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_132_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_132.get_or_init(|| unsafe { __static_init_Debug_Flag_132() });
    &mut (*(cell as *const Debug_Flag_132_SyncCell<bool> as *mut Debug_Flag_132_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Quiet_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Quiet_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Quiet_133_SyncCell<T> {}
unsafe impl<T> Send for Debug_Quiet_133_SyncCell<T> {}

unsafe fn __static_init_Debug_Quiet_133() -> Debug_Quiet_133_SyncCell<bool> {
    Debug_Quiet_133_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Quiet_133: std::sync::OnceLock<Debug_Quiet_133_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_133_get() -> &'static bool {
    &Debug_Quiet_133.get_or_init(|| unsafe { __static_init_Debug_Quiet_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_133_get_mut() -> &'static mut bool {
    let cell = Debug_Quiet_133.get_or_init(|| unsafe { __static_init_Debug_Quiet_133() });
    &mut (*(cell as *const Debug_Quiet_133_SyncCell<bool> as *mut Debug_Quiet_133_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Playtest_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Playtest_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Playtest_134_SyncCell<T> {}
unsafe impl<T> Send for Debug_Playtest_134_SyncCell<T> {}

unsafe fn __static_init_Debug_Playtest_134() -> Debug_Playtest_134_SyncCell<bool> {
    Debug_Playtest_134_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Playtest_134: std::sync::OnceLock<Debug_Playtest_134_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_134_get() -> &'static bool {
    &Debug_Playtest_134.get_or_init(|| unsafe { __static_init_Debug_Playtest_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_134_get_mut() -> &'static mut bool {
    let cell = Debug_Playtest_134.get_or_init(|| unsafe { __static_init_Debug_Playtest_134() });
    &mut (*(cell as *const Debug_Playtest_134_SyncCell<bool> as *mut Debug_Playtest_134_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_135_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_135_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_135_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_135() -> RunningAsDLL_135_SyncCell<bool> {
    RunningAsDLL_135_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_135: std::sync::OnceLock<RunningAsDLL_135_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_135_get() -> &'static bool {
    &RunningAsDLL_135.get_or_init(|| unsafe { __static_init_RunningAsDLL_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_135_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_135.get_or_init(|| unsafe { __static_init_RunningAsDLL_135() });
    &mut (*(cell as *const RunningAsDLL_135_SyncCell<bool> as *mut RunningAsDLL_135_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningFromEditor_136_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningFromEditor_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningFromEditor_136_SyncCell<T> {}
unsafe impl<T> Send for RunningFromEditor_136_SyncCell<T> {}

unsafe fn __static_init_RunningFromEditor_136() -> RunningFromEditor_136_SyncCell<bool> {
    RunningFromEditor_136_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningFromEditor_136: std::sync::OnceLock<RunningFromEditor_136_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_136_get() -> &'static bool {
    &RunningFromEditor_136.get_or_init(|| unsafe { __static_init_RunningFromEditor_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_136_get_mut() -> &'static mut bool {
    let cell = RunningFromEditor_136.get_or_init(|| unsafe { __static_init_RunningFromEditor_136() });
    &mut (*(cell as *const RunningFromEditor_136_SyncCell<bool> as *mut RunningFromEditor_136_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseInstalled_137_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseInstalled_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseInstalled_137_SyncCell<T> {}
unsafe impl<T> Send for MouseInstalled_137_SyncCell<T> {}

unsafe fn __static_init_MouseInstalled_137() -> MouseInstalled_137_SyncCell<bool> {
    MouseInstalled_137_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static MouseInstalled_137: std::sync::OnceLock<MouseInstalled_137_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_137_get() -> &'static bool {
    &MouseInstalled_137.get_or_init(|| unsafe { __static_init_MouseInstalled_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_137_get_mut() -> &'static mut bool {
    let cell = MouseInstalled_137.get_or_init(|| unsafe { __static_init_MouseInstalled_137() });
    &mut (*(cell as *const MouseInstalled_137_SyncCell<bool> as *mut MouseInstalled_137_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_138_SyncCell<T> {}
unsafe impl<T> Send for Frame_138_SyncCell<T> {}

unsafe fn __static_init_Frame_138() -> Frame_138_SyncCell<i32> {
    Frame_138_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_138: std::sync::OnceLock<Frame_138_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_138_get() -> &'static i32 {
    &Frame_138.get_or_init(|| unsafe { __static_init_Frame_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_138_get_mut() -> &'static mut i32 {
    let cell = Frame_138.get_or_init(|| unsafe { __static_init_Frame_138() });
    &mut (*(cell as *const Frame_138_SyncCell<i32> as *mut Frame_138_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerWins_139_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerWins_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerWins_139_SyncCell<T> {}
unsafe impl<T> Send for PlayerWins_139_SyncCell<T> {}

unsafe fn __static_init_PlayerWins_139() -> PlayerWins_139_SyncCell<bool> {
    PlayerWins_139_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerWins_139: std::sync::OnceLock<PlayerWins_139_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_139_get() -> &'static bool {
    &PlayerWins_139.get_or_init(|| unsafe { __static_init_PlayerWins_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_139_get_mut() -> &'static mut bool {
    let cell = PlayerWins_139.get_or_init(|| unsafe { __static_init_PlayerWins_139() });
    &mut (*(cell as *const PlayerWins_139_SyncCell<bool> as *mut PlayerWins_139_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerLoses_140_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerLoses_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerLoses_140_SyncCell<T> {}
unsafe impl<T> Send for PlayerLoses_140_SyncCell<T> {}

unsafe fn __static_init_PlayerLoses_140() -> PlayerLoses_140_SyncCell<bool> {
    PlayerLoses_140_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerLoses_140: std::sync::OnceLock<PlayerLoses_140_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_140_get() -> &'static bool {
    &PlayerLoses_140.get_or_init(|| unsafe { __static_init_PlayerLoses_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_140_get_mut() -> &'static mut bool {
    let cell = PlayerLoses_140.get_or_init(|| unsafe { __static_init_PlayerLoses_140() });
    &mut (*(cell as *const PlayerLoses_140_SyncCell<bool> as *mut PlayerLoses_140_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTanyaDead_141_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTanyaDead_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTanyaDead_141_SyncCell<T> {}
unsafe impl<T> Send for IsTanyaDead_141_SyncCell<T> {}

unsafe fn __static_init_IsTanyaDead_141() -> IsTanyaDead_141_SyncCell<bool> {
    IsTanyaDead_141_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTanyaDead_141: std::sync::OnceLock<IsTanyaDead_141_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_141_get() -> &'static bool {
    &IsTanyaDead_141.get_or_init(|| unsafe { __static_init_IsTanyaDead_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_141_get_mut() -> &'static mut bool {
    let cell = IsTanyaDead_141.get_or_init(|| unsafe { __static_init_IsTanyaDead_141() });
    &mut (*(cell as *const IsTanyaDead_141_SyncCell<bool> as *mut IsTanyaDead_141_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SaveTanya_142_SyncCell<T>(T);
impl<T> std::ops::Deref for SaveTanya_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SaveTanya_142_SyncCell<T> {}
unsafe impl<T> Send for SaveTanya_142_SyncCell<T> {}

unsafe fn __static_init_SaveTanya_142() -> SaveTanya_142_SyncCell<bool> {
    SaveTanya_142_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SaveTanya_142: std::sync::OnceLock<SaveTanya_142_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_142_get() -> &'static bool {
    &SaveTanya_142.get_or_init(|| unsafe { __static_init_SaveTanya_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_142_get_mut() -> &'static mut bool {
    let cell = SaveTanya_142.get_or_init(|| unsafe { __static_init_SaveTanya_142() });
    &mut (*(cell as *const SaveTanya_142_SyncCell<bool> as *mut SaveTanya_142_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_143_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_143_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_143_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_143() -> BuildLevel_143_SyncCell<i32> {
    BuildLevel_143_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_143: std::sync::OnceLock<BuildLevel_143_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_143_get() -> &'static i32 {
    &BuildLevel_143.get_or_init(|| unsafe { __static_init_BuildLevel_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_143_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_143.get_or_init(|| unsafe { __static_init_BuildLevel_143() });
    &mut (*(cell as *const BuildLevel_143_SyncCell<i32> as *mut BuildLevel_143_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_144_SyncCell<T> {}
unsafe impl<T> Send for Seed_144_SyncCell<T> {}

unsafe fn __static_init_Seed_144() -> Seed_144_SyncCell<i64> {
    Seed_144_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static Seed_144: std::sync::OnceLock<Seed_144_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_144_get() -> &'static i64 {
    &Seed_144.get_or_init(|| unsafe { __static_init_Seed_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_144_get_mut() -> &'static mut i64 {
    let cell = Seed_144.get_or_init(|| unsafe { __static_init_Seed_144() });
    &mut (*(cell as *const Seed_144_SyncCell<i64> as *mut Seed_144_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CustomSeed_145_SyncCell<T>(T);
impl<T> std::ops::Deref for CustomSeed_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CustomSeed_145_SyncCell<T> {}
unsafe impl<T> Send for CustomSeed_145_SyncCell<T> {}

unsafe fn __static_init_CustomSeed_145() -> CustomSeed_145_SyncCell<u16> {
    CustomSeed_145_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static CustomSeed_145: std::sync::OnceLock<CustomSeed_145_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_145_get() -> &'static u16 {
    &CustomSeed_145.get_or_init(|| unsafe { __static_init_CustomSeed_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_145_get_mut() -> &'static mut u16 {
    let cell = CustomSeed_145.get_or_init(|| unsafe { __static_init_CustomSeed_145() });
    &mut (*(cell as *const CustomSeed_145_SyncCell<u16> as *mut CustomSeed_145_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_146_SyncCell<T> {}
unsafe impl<T> Send for Whom_146_SyncCell<T> {}

unsafe fn __static_init_Whom_146() -> Whom_146_SyncCell<HousesType> {
    Whom_146_SyncCell(unsafe {  HousesType_HOUSE_GOOD 
    })
}

/// The static, initialised exactly once.
pub static Whom_146: std::sync::OnceLock<Whom_146_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_146_get() -> &'static HousesType {
    &Whom_146.get_or_init(|| unsafe { __static_init_Whom_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_146_get_mut() -> &'static mut HousesType {
    let cell = Whom_146.get_or_init(|| unsafe { __static_init_Whom_146() });
    &mut (*(cell as *const Whom_146_SyncCell<HousesType> as *mut Whom_146_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AntsEnabled_147_SyncCell<T>(T);
impl<T> std::ops::Deref for AntsEnabled_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AntsEnabled_147_SyncCell<T> {}
unsafe impl<T> Send for AntsEnabled_147_SyncCell<T> {}

unsafe fn __static_init_AntsEnabled_147() -> AntsEnabled_147_SyncCell<bool> {
    AntsEnabled_147_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static AntsEnabled_147: std::sync::OnceLock<AntsEnabled_147_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_147_get() -> &'static bool {
    &AntsEnabled_147.get_or_init(|| unsafe { __static_init_AntsEnabled_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_147_get_mut() -> &'static mut bool {
    let cell = AntsEnabled_147.get_or_init(|| unsafe { __static_init_AntsEnabled_147() });
    &mut (*(cell as *const AntsEnabled_147_SyncCell<bool> as *mut AntsEnabled_147_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewUnitsEnabled_148_SyncCell<T>(T);
impl<T> std::ops::Deref for NewUnitsEnabled_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewUnitsEnabled_148_SyncCell<T> {}
unsafe impl<T> Send for NewUnitsEnabled_148_SyncCell<T> {}

unsafe fn __static_init_NewUnitsEnabled_148() -> NewUnitsEnabled_148_SyncCell<bool> {
    NewUnitsEnabled_148_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NewUnitsEnabled_148: std::sync::OnceLock<NewUnitsEnabled_148_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_148_get() -> &'static bool {
    &NewUnitsEnabled_148.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_148_get_mut() -> &'static mut bool {
    let cell = NewUnitsEnabled_148.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_148() });
    &mut (*(cell as *const NewUnitsEnabled_148_SyncCell<bool> as *mut NewUnitsEnabled_148_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SecretUnitsEnabled_149_SyncCell<T>(T);
impl<T> std::ops::Deref for SecretUnitsEnabled_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SecretUnitsEnabled_149_SyncCell<T> {}
unsafe impl<T> Send for SecretUnitsEnabled_149_SyncCell<T> {}

unsafe fn __static_init_SecretUnitsEnabled_149() -> SecretUnitsEnabled_149_SyncCell<bool> {
    SecretUnitsEnabled_149_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SecretUnitsEnabled_149: std::sync::OnceLock<SecretUnitsEnabled_149_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_149_get() -> &'static bool {
    &SecretUnitsEnabled_149.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_149_get_mut() -> &'static mut bool {
    let cell = SecretUnitsEnabled_149.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_149() });
    &mut (*(cell as *const SecretUnitsEnabled_149_SyncCell<bool> as *mut SecretUnitsEnabled_149_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bAftermathMultiplayer_150_SyncCell<T>(T);
impl<T> std::ops::Deref for bAftermathMultiplayer_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bAftermathMultiplayer_150_SyncCell<T> {}
unsafe impl<T> Send for bAftermathMultiplayer_150_SyncCell<T> {}

unsafe fn __static_init_bAftermathMultiplayer_150() -> bAftermathMultiplayer_150_SyncCell<bool> {
    bAftermathMultiplayer_150_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static bAftermathMultiplayer_150: std::sync::OnceLock<bAftermathMultiplayer_150_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_150_get() -> &'static bool {
    &bAftermathMultiplayer_150.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_150_get_mut() -> &'static mut bool {
    let cell = bAftermathMultiplayer_150.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_150() });
    &mut (*(cell as *const bAftermathMultiplayer_150_SyncCell<bool> as *mut bAftermathMultiplayer_150_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_151_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_151_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_151_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_151() -> RequiredCD_151_SyncCell<i32> {
    RequiredCD_151_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_151: std::sync::OnceLock<RequiredCD_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_151_get() -> &'static i32 {
    &RequiredCD_151.get_or_init(|| unsafe { __static_init_RequiredCD_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_151_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_151.get_or_init(|| unsafe { __static_init_RequiredCD_151() });
    &mut (*(cell as *const RequiredCD_151_SyncCell<i32> as *mut RequiredCD_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoresPresent_152_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoresPresent_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoresPresent_152_SyncCell<T> {}
unsafe impl<T> Send for ScoresPresent_152_SyncCell<T> {}

unsafe fn __static_init_ScoresPresent_152() -> ScoresPresent_152_SyncCell<bool> {
    ScoresPresent_152_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScoresPresent_152: std::sync::OnceLock<ScoresPresent_152_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_152_get() -> &'static bool {
    &ScoresPresent_152.get_or_init(|| unsafe { __static_init_ScoresPresent_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_152_get_mut() -> &'static mut bool {
    let cell = ScoresPresent_152.get_or_init(|| unsafe { __static_init_ScoresPresent_152() });
    &mut (*(cell as *const ScoresPresent_152_SyncCell<bool> as *mut ScoresPresent_152_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SampleType_153_SyncCell<T>(T);
impl<T> std::ops::Deref for SampleType_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SampleType_153_SyncCell<T> {}
unsafe impl<T> Send for SampleType_153_SyncCell<T> {}

unsafe fn __static_init_SampleType_153() -> SampleType_153_SyncCell<i32> {
    SampleType_153_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SampleType_153: std::sync::OnceLock<SampleType_153_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SampleType_153_get() -> &'static i32 {
    &SampleType_153.get_or_init(|| unsafe { __static_init_SampleType_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SampleType_153_get_mut() -> &'static mut i32 {
    let cell = SampleType_153.get_or_init(|| unsafe { __static_init_SampleType_153() });
    &mut (*(cell as *const SampleType_153_SyncCell<i32> as *mut SampleType_153_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpawnedFromWChat_154_SyncCell<T>(T);
impl<T> std::ops::Deref for SpawnedFromWChat_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpawnedFromWChat_154_SyncCell<T> {}
unsafe impl<T> Send for SpawnedFromWChat_154_SyncCell<T> {}

unsafe fn __static_init_SpawnedFromWChat_154() -> SpawnedFromWChat_154_SyncCell<bool> {
    SpawnedFromWChat_154_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SpawnedFromWChat_154: std::sync::OnceLock<SpawnedFromWChat_154_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_154_get() -> &'static bool {
    &SpawnedFromWChat_154.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_154_get_mut() -> &'static mut bool {
    let cell = SpawnedFromWChat_154.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_154() });
    &mut (*(cell as *const SpawnedFromWChat_154_SyncCell<bool> as *mut SpawnedFromWChat_154_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Metal12FontPtr_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Metal12FontPtr_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Metal12FontPtr_155_SyncCell<T> {}
unsafe impl<T> Send for Metal12FontPtr_155_SyncCell<T> {}

unsafe fn __static_init_Metal12FontPtr_155() -> Metal12FontPtr_155_SyncCell<*const c_void> {
    Metal12FontPtr_155_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Metal12FontPtr_155: std::sync::OnceLock<Metal12FontPtr_155_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_155_get() -> &'static *const c_void {
    &Metal12FontPtr_155.get_or_init(|| unsafe { __static_init_Metal12FontPtr_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_155_get_mut() -> &'static mut *const c_void {
    let cell = Metal12FontPtr_155.get_or_init(|| unsafe { __static_init_Metal12FontPtr_155() });
    &mut (*(cell as *const Metal12FontPtr_155_SyncCell<*const c_void> as *mut Metal12FontPtr_155_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapFontPtr_156_SyncCell<T>(T);
impl<T> std::ops::Deref for MapFontPtr_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapFontPtr_156_SyncCell<T> {}
unsafe impl<T> Send for MapFontPtr_156_SyncCell<T> {}

unsafe fn __static_init_MapFontPtr_156() -> MapFontPtr_156_SyncCell<*const c_void> {
    MapFontPtr_156_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static MapFontPtr_156: std::sync::OnceLock<MapFontPtr_156_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_156_get() -> &'static *const c_void {
    &MapFontPtr_156.get_or_init(|| unsafe { __static_init_MapFontPtr_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_156_get_mut() -> &'static mut *const c_void {
    let cell = MapFontPtr_156.get_or_init(|| unsafe { __static_init_MapFontPtr_156() });
    &mut (*(cell as *const MapFontPtr_156_SyncCell<*const c_void> as *mut MapFontPtr_156_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font6Ptr_157_SyncCell<T>(T);
impl<T> std::ops::Deref for Font6Ptr_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font6Ptr_157_SyncCell<T> {}
unsafe impl<T> Send for Font6Ptr_157_SyncCell<T> {}

unsafe fn __static_init_Font6Ptr_157() -> Font6Ptr_157_SyncCell<*const c_void> {
    Font6Ptr_157_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font6Ptr_157: std::sync::OnceLock<Font6Ptr_157_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_157_get() -> &'static *const c_void {
    &Font6Ptr_157.get_or_init(|| unsafe { __static_init_Font6Ptr_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_157_get_mut() -> &'static mut *const c_void {
    let cell = Font6Ptr_157.get_or_init(|| unsafe { __static_init_Font6Ptr_157() });
    &mut (*(cell as *const Font6Ptr_157_SyncCell<*const c_void> as *mut Font6Ptr_157_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GradFont6Ptr_158_SyncCell<T>(T);
impl<T> std::ops::Deref for GradFont6Ptr_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GradFont6Ptr_158_SyncCell<T> {}
unsafe impl<T> Send for GradFont6Ptr_158_SyncCell<T> {}

unsafe fn __static_init_GradFont6Ptr_158() -> GradFont6Ptr_158_SyncCell<*const c_void> {
    GradFont6Ptr_158_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static GradFont6Ptr_158: std::sync::OnceLock<GradFont6Ptr_158_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_158_get() -> &'static *const c_void {
    &GradFont6Ptr_158.get_or_init(|| unsafe { __static_init_GradFont6Ptr_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_158_get_mut() -> &'static mut *const c_void {
    let cell = GradFont6Ptr_158.get_or_init(|| unsafe { __static_init_GradFont6Ptr_158() });
    &mut (*(cell as *const GradFont6Ptr_158_SyncCell<*const c_void> as *mut GradFont6Ptr_158_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorFont_159_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorFont_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorFont_159_SyncCell<T> {}
unsafe impl<T> Send for EditorFont_159_SyncCell<T> {}

unsafe fn __static_init_EditorFont_159() -> EditorFont_159_SyncCell<*const c_void> {
    EditorFont_159_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static EditorFont_159: std::sync::OnceLock<EditorFont_159_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_159_get() -> &'static *const c_void {
    &EditorFont_159.get_or_init(|| unsafe { __static_init_EditorFont_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_159_get_mut() -> &'static mut *const c_void {
    let cell = EditorFont_159.get_or_init(|| unsafe { __static_init_EditorFont_159() });
    &mut (*(cell as *const EditorFont_159_SyncCell<*const c_void> as *mut EditorFont_159_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font8Ptr_160_SyncCell<T>(T);
impl<T> std::ops::Deref for Font8Ptr_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font8Ptr_160_SyncCell<T> {}
unsafe impl<T> Send for Font8Ptr_160_SyncCell<T> {}

unsafe fn __static_init_Font8Ptr_160() -> Font8Ptr_160_SyncCell<*const c_void> {
    Font8Ptr_160_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font8Ptr_160: std::sync::OnceLock<Font8Ptr_160_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_160_get() -> &'static *const c_void {
    &Font8Ptr_160.get_or_init(|| unsafe { __static_init_Font8Ptr_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_160_get_mut() -> &'static mut *const c_void {
    let cell = Font8Ptr_160.get_or_init(|| unsafe { __static_init_Font8Ptr_160() });
    &mut (*(cell as *const Font8Ptr_160_SyncCell<*const c_void> as *mut Font8Ptr_160_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontPtr_161_SyncCell<T>(T);
impl<T> std::ops::Deref for FontPtr_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontPtr_161_SyncCell<T> {}
unsafe impl<T> Send for FontPtr_161_SyncCell<T> {}

unsafe fn __static_init_FontPtr_161() -> FontPtr_161_SyncCell<*mut c_char> {
    FontPtr_161_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FontPtr_161: std::sync::OnceLock<FontPtr_161_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_161_get() -> &'static *mut c_char {
    &FontPtr_161.get_or_init(|| unsafe { __static_init_FontPtr_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_161_get_mut() -> &'static mut *mut c_char {
    let cell = FontPtr_161.get_or_init(|| unsafe { __static_init_FontPtr_161() });
    &mut (*(cell as *const FontPtr_161_SyncCell<*mut c_char> as *mut FontPtr_161_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font3Ptr_162_SyncCell<T>(T);
impl<T> std::ops::Deref for Font3Ptr_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font3Ptr_162_SyncCell<T> {}
unsafe impl<T> Send for Font3Ptr_162_SyncCell<T> {}

unsafe fn __static_init_Font3Ptr_162() -> Font3Ptr_162_SyncCell<*const c_void> {
    Font3Ptr_162_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font3Ptr_162: std::sync::OnceLock<Font3Ptr_162_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_162_get() -> &'static *const c_void {
    &Font3Ptr_162.get_or_init(|| unsafe { __static_init_Font3Ptr_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_162_get_mut() -> &'static mut *const c_void {
    let cell = Font3Ptr_162.get_or_init(|| unsafe { __static_init_Font3Ptr_162() });
    &mut (*(cell as *const Font3Ptr_162_SyncCell<*const c_void> as *mut Font3Ptr_162_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreFontPtr_163_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreFontPtr_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreFontPtr_163_SyncCell<T> {}
unsafe impl<T> Send for ScoreFontPtr_163_SyncCell<T> {}

unsafe fn __static_init_ScoreFontPtr_163() -> ScoreFontPtr_163_SyncCell<*const c_void> {
    ScoreFontPtr_163_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ScoreFontPtr_163: std::sync::OnceLock<ScoreFontPtr_163_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_163_get() -> &'static *const c_void {
    &ScoreFontPtr_163.get_or_init(|| unsafe { __static_init_ScoreFontPtr_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_163_get_mut() -> &'static mut *const c_void {
    let cell = ScoreFontPtr_163.get_or_init(|| unsafe { __static_init_ScoreFontPtr_163() });
    &mut (*(cell as *const ScoreFontPtr_163_SyncCell<*const c_void> as *mut ScoreFontPtr_163_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontLEDPtr_164_SyncCell<T>(T);
impl<T> std::ops::Deref for FontLEDPtr_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontLEDPtr_164_SyncCell<T> {}
unsafe impl<T> Send for FontLEDPtr_164_SyncCell<T> {}

unsafe fn __static_init_FontLEDPtr_164() -> FontLEDPtr_164_SyncCell<*const c_void> {
    FontLEDPtr_164_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static FontLEDPtr_164: std::sync::OnceLock<FontLEDPtr_164_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_164_get() -> &'static *const c_void {
    &FontLEDPtr_164.get_or_init(|| unsafe { __static_init_FontLEDPtr_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_164_get_mut() -> &'static mut *const c_void {
    let cell = FontLEDPtr_164.get_or_init(|| unsafe { __static_init_FontLEDPtr_164() });
    &mut (*(cell as *const FontLEDPtr_164_SyncCell<*const c_void> as *mut FontLEDPtr_164_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VCRFontPtr_165_SyncCell<T>(T);
impl<T> std::ops::Deref for VCRFontPtr_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VCRFontPtr_165_SyncCell<T> {}
unsafe impl<T> Send for VCRFontPtr_165_SyncCell<T> {}

unsafe fn __static_init_VCRFontPtr_165() -> VCRFontPtr_165_SyncCell<*const c_void> {
    VCRFontPtr_165_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static VCRFontPtr_165: std::sync::OnceLock<VCRFontPtr_165_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_165_get() -> &'static *const c_void {
    &VCRFontPtr_165.get_or_init(|| unsafe { __static_init_VCRFontPtr_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_165_get_mut() -> &'static mut *const c_void {
    let cell = VCRFontPtr_165.get_or_init(|| unsafe { __static_init_VCRFontPtr_165() });
    &mut (*(cell as *const VCRFontPtr_165_SyncCell<*const c_void> as *mut VCRFontPtr_165_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeFontPtr_166_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeFontPtr_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeFontPtr_166_SyncCell<T> {}
unsafe impl<T> Send for TypeFontPtr_166_SyncCell<T> {}

unsafe fn __static_init_TypeFontPtr_166() -> TypeFontPtr_166_SyncCell<*const c_void> {
    TypeFontPtr_166_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TypeFontPtr_166: std::sync::OnceLock<TypeFontPtr_166_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_166_get() -> &'static *const c_void {
    &TypeFontPtr_166.get_or_init(|| unsafe { __static_init_TypeFontPtr_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_166_get_mut() -> &'static mut *const c_void {
    let cell = TypeFontPtr_166.get_or_init(|| unsafe { __static_init_TypeFontPtr_166() });
    &mut (*(cell as *const TypeFontPtr_166_SyncCell<*const c_void> as *mut TypeFontPtr_166_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_113_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_113_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_113_SyncCell<T> {}

unsafe fn __static_init_MainWindow_113() -> MainWindow_113_SyncCell<*mut c_void> {
    MainWindow_113_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainWindow_113: std::sync::OnceLock<MainWindow_113_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_113_get() -> &'static *mut c_void {
    &MainWindow_113.get_or_init(|| unsafe { __static_init_MainWindow_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_113_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_113.get_or_init(|| unsafe { __static_init_MainWindow_113() });
    &mut (*(cell as *const MainWindow_113_SyncCell<*mut c_void> as *mut MainWindow_113_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShowCommand_114_SyncCell<T>(T);
impl<T> std::ops::Deref for ShowCommand_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShowCommand_114_SyncCell<T> {}
unsafe impl<T> Send for ShowCommand_114_SyncCell<T> {}

unsafe fn __static_init_ShowCommand_114() -> ShowCommand_114_SyncCell<i32> {
    ShowCommand_114_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static ShowCommand_114: std::sync::OnceLock<ShowCommand_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_114_get() -> &'static i32 {
    &ShowCommand_114.get_or_init(|| unsafe { __static_init_ShowCommand_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_114_get_mut() -> &'static mut i32 {
    let cell = ShowCommand_114.get_or_init(|| unsafe { __static_init_ShowCommand_114() });
    &mut (*(cell as *const ShowCommand_114_SyncCell<i32> as *mut ShowCommand_114_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HKEY_LOCAL_MACHINE_115_SyncCell<T>(T);
impl<T> std::ops::Deref for HKEY_LOCAL_MACHINE_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HKEY_LOCAL_MACHINE_115_SyncCell<T> {}
unsafe impl<T> Send for HKEY_LOCAL_MACHINE_115_SyncCell<T> {}

unsafe fn __static_init_HKEY_LOCAL_MACHINE_115() -> HKEY_LOCAL_MACHINE_115_SyncCell<*mut c_void> {
    HKEY_LOCAL_MACHINE_115_SyncCell(unsafe {  (2147483650_i64 as *mut c_void) 
    })
}

/// The static, initialised exactly once.
pub static HKEY_LOCAL_MACHINE_115: std::sync::OnceLock<HKEY_LOCAL_MACHINE_115_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HKEY_LOCAL_MACHINE_115_get() -> &'static *mut c_void {
    &HKEY_LOCAL_MACHINE_115.get_or_init(|| unsafe { __static_init_HKEY_LOCAL_MACHINE_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HKEY_LOCAL_MACHINE_115_get_mut() -> &'static mut *mut c_void {
    let cell = HKEY_LOCAL_MACHINE_115.get_or_init(|| unsafe { __static_init_HKEY_LOCAL_MACHINE_115() });
    &mut (*(cell as *const HKEY_LOCAL_MACHINE_115_SyncCell<*mut c_void> as *mut HKEY_LOCAL_MACHINE_115_SyncCell<*mut c_void>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayCodes_56_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayCodes_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayCodes_56_SyncCell<T> {}
unsafe impl<T> Send for PlayCodes_56_SyncCell<T> {}

unsafe fn __static_init_PlayCodes_56() -> PlayCodes_56_SyncCell<[u32; 5]> {
    PlayCodes_56_SyncCell(unsafe { 
    [
        3766037869_u32,
        2416209615_u32,
        3287194150_u32,
        3979878776_u32,
        0_u32,
    ]

    })
}

/// The static, initialised exactly once.
pub static PlayCodes_56: std::sync::OnceLock<PlayCodes_56_SyncCell<[u32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_56_get() -> &'static [u32; 5] {
    &PlayCodes_56.get_or_init(|| unsafe { __static_init_PlayCodes_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_56_get_mut() -> &'static mut [u32; 5] {
    let cell = PlayCodes_56.get_or_init(|| unsafe { __static_init_PlayCodes_56() });
    &mut (*(cell as *const PlayCodes_56_SyncCell<[u32; 5]> as *mut PlayCodes_56_SyncCell<[u32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheatCodes_57_SyncCell<T>(T);
impl<T> std::ops::Deref for CheatCodes_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CheatCodes_57_SyncCell<T> {}
unsafe impl<T> Send for CheatCodes_57_SyncCell<T> {}

unsafe fn __static_init_CheatCodes_57() -> CheatCodes_57_SyncCell<[u32; 11]> {
    CheatCodes_57_SyncCell(unsafe { 
        [
            2699209555_u32,
            5449363_u32,
            2111830052_u32,
            750112513_u32,
            3048617265_u32,
            3752575546_u32,
            1387371042_u32,
            3195603084_u32,
            2987830910_u32,
            235385363_u32,
            0_u32,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static CheatCodes_57: std::sync::OnceLock<CheatCodes_57_SyncCell<[u32; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_57_get() -> &'static [u32; 11] {
    &CheatCodes_57.get_or_init(|| unsafe { __static_init_CheatCodes_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_57_get_mut() -> &'static mut [u32; 11] {
    let cell = CheatCodes_57.get_or_init(|| unsafe { __static_init_CheatCodes_57() });
    &mut (*(cell as *const CheatCodes_57_SyncCell<[u32; 11]> as *mut CheatCodes_57_SyncCell<[u32; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorCodes_58_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorCodes_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorCodes_58_SyncCell<T> {}
unsafe impl<T> Send for EditorCodes_58_SyncCell<T> {}

unsafe fn __static_init_EditorCodes_58() -> EditorCodes_58_SyncCell<[u32; 6]> {
    EditorCodes_58_SyncCell(unsafe { 
        [
            2730529574_u32,
            529812403_u32,
            3725006157_u32,
            235385363_u32,
            380727473_u32,
            0_u32,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static EditorCodes_58: std::sync::OnceLock<EditorCodes_58_SyncCell<[u32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_58_get() -> &'static [u32; 6] {
    &EditorCodes_58.get_or_init(|| unsafe { __static_init_EditorCodes_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_58_get_mut() -> &'static mut [u32; 6] {
    let cell = EditorCodes_58.get_or_init(|| unsafe { __static_init_EditorCodes_58() });
    &mut (*(cell as *const EditorCodes_58_SyncCell<[u32; 6]> as *mut EditorCodes_58_SyncCell<[u32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keys_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Keys_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keys_55_SyncCell<T> {}
unsafe impl<T> Send for Keys_55_SyncCell<T> {}

unsafe fn __static_init_Keys_55() -> Keys_55_SyncCell<[c_char; 73]> {
    Keys_55_SyncCell(unsafe { 
        std::mem::transmute(
            *b"[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static Keys_55: std::sync::OnceLock<Keys_55_SyncCell<[c_char; 73]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keys_55_get() -> &'static [c_char; 73] {
    &Keys_55.get_or_init(|| unsafe { __static_init_Keys_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keys_55_get_mut() -> &'static mut [c_char; 73] {
    let cell = Keys_55.get_or_init(|| unsafe { __static_init_Keys_55() });
    &mut (*(cell as *const Keys_55_SyncCell<[c_char; 73]> as *mut Keys_55_SyncCell<[c_char; 73]>)).0
}
pub unsafe fn WWMessageBox_224() -> *mut WWMessageBoxClass {
    return &mut (*box_225_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct box_225_SyncCell<T>(T);
impl<T> std::ops::Deref for box_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for box_225_SyncCell<T> {}
unsafe impl<T> Send for box_225_SyncCell<T> {}

unsafe fn __static_init_box_225() -> box_225_SyncCell<WWMessageBoxClass> {
    box_225_SyncCell(unsafe {  <WWMessageBoxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static box_225: std::sync::OnceLock<box_225_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn box_225_get() -> &'static WWMessageBoxClass {
    &box_225.get_or_init(|| unsafe { __static_init_box_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn box_225_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = box_225.get_or_init(|| unsafe { __static_init_box_225() });
    &mut (*(cell as *const box_225_SyncCell<WWMessageBoxClass> as *mut box_225_SyncCell<WWMessageBoxClass>)).0
}
pub unsafe fn GetSystemTime_226(mut t: *mut SYSTEMTIME) {
    if !(!(t).is_null()) {
        return;
    }
    (*t).wYear = 2020_u16;
    (*t).wMonth = 1_u16;
    (*t).wDayOfWeek = 4_u16;
    (*t).wDay = 2_u16;
    (*t).wHour = 3_u16;
    (*t).wMinute = 4_u16;
    (*t).wSecond = 5_u16;
    (*t).wMilliseconds = 6_u16;
}
pub unsafe fn SetForegroundWindow_227(mut hwnd: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn ShowWindow_228(mut hwnd: *mut c_void, mut cmd: i32) -> i32 {
    return 1;
}
pub unsafe fn ShowCursor_229(mut show: bool) -> i32 {
    return 1;
}
pub unsafe fn FindFirstFile_230(
    mut path: *const c_char,
    mut data: *mut WIN32_FIND_DATA,
) -> *mut c_void {
    return ((-1_i32 as i64) as *mut c_void);
}
pub unsafe fn FindNextFile_231(
    mut handle: *mut c_void,
    mut data: *mut WIN32_FIND_DATA,
) -> i32 {
    return 0;
}
pub unsafe fn FindClose_232(mut handle: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn RegOpenKeyEx_233(
    mut key: *mut c_void,
    mut subkey: *const c_char,
    mut options: u64,
    mut sam: u64,
    mut result: *mut *mut c_void,
) -> i64 {
    if !((*StubRecord_22_get_mut()).RegInstalled) {
        return 1_i64;
    }
    if !(result).is_null() {
        (*result) = (1_i64 as *mut c_void);
    }
    return 0_i64;
}
pub unsafe fn RegQueryValueEx_234(
    mut key: *mut c_void,
    mut name: *const c_char,
    mut reserved: *mut u64,
    mut type_: *mut u64,
    mut data: *mut u8,
    mut size: *mut u64,
) -> i64 {
    if !((*StubRecord_22_get_mut()).RegInstalled) {
        return 1_i64;
    }
    if ((!(data).is_null()) && (!(size).is_null()))
        && (((*size) as usize) >= (::std::mem::size_of::<u64>()))
    {
        (*(data as *mut u64)) =
            ((*StubRecord_22_get_mut()).RegValue as u64);
    }
    return 0_i64;
}
pub unsafe fn RegCloseKey_235(mut key: *mut c_void) -> i64 {
    return 0_i64;
}
pub unsafe fn Hide_Mouse_236() {}
pub unsafe fn Show_Mouse_237() {}
pub unsafe fn Call_Back_238() {}
pub unsafe fn Set_Logic_Page_239(mut page: i32) {}
pub unsafe fn Load_Title_Screen_240(
    mut name: *const c_char,
    mut page: *mut GraphicBufferClass,
    mut palette: *mut u8,
) {
}
pub unsafe fn Load_Picture_241(
    mut name: *const c_char,
    dest: *mut GraphicBufferClass,
    src: *mut GraphicBufferClass,
    mut palette: *mut PaletteClass,
    mut mode: i32,
) {
}
pub unsafe fn Fancy_Text_Print_242(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: i32,
) {
}
pub unsafe fn Set_Font_243(mut font: *const c_char) {}
pub unsafe fn Set_Shape_Buffer_244(mut buffer: *mut u8, mut size: i64) {}
pub unsafe fn Play_Movie_245(mut movie: VQType, mut theme: ThemeType, mut captions: bool) {
    (*StubRecord_22_get_mut())
        .PlayMovie
        .postfix_inc();
    (*StubRecord_22_get_mut()).LastMovie = (movie as i32);
    (*StubRecord_22_get_mut()).LastTheme = (theme as i32);
}
pub unsafe fn Main_Menu_246(mut timeout: i32) -> i32 {
    return (*StubRecord_22_get_mut()).MainMenuResult;
}
pub unsafe fn Force_CD_Available_247(mut cd: i32) -> bool {
    (*StubRecord_22_get_mut())
        .ForceCD
        .postfix_inc();
    return (((*StubRecord_22_get_mut()).ForceCDResult)
        != (0));
}
pub unsafe fn Is_Aftermath_Installed_248() -> bool {
    return (*StubRecord_22_get_mut()).AftermathInstalled;
}
pub unsafe fn Is_Counterstrike_Installed_249() -> bool {
    return (*StubRecord_22_get_mut()).CounterstrikeInstalled;
}
pub unsafe fn Expansion_Dialog_250(mut counterstrike: bool) -> bool {
    return (*StubRecord_22_get_mut()).ExpansionDialogResult;
}
pub unsafe fn Fetch_Difficulty_251() -> i32 {
    return (*StubRecord_22_get_mut()).DifficultyResult;
}
pub unsafe fn Fetch_Difficulty_252(mut after: bool) -> i32 {
    return (*StubRecord_22_get_mut()).DifficultyResult;
}
pub unsafe fn Choose_Side_253() {}
pub unsafe fn Start_Scenario_254(mut name: *const c_char) -> bool {
    return (*StubRecord_22_get_mut()).StartScenarioResult;
}
pub unsafe fn Select_MPlayer_Game_255() -> GameType {
    return GameType_GAME_NORMAL;
}
pub unsafe fn Init_Network_256() -> bool {
    return (*StubRecord_22_get_mut()).InitNetworkResult;
}
pub unsafe fn Remote_Connect_257() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Server_Remote_Connect_258() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Client_Remote_Connect_259() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Read_Game_Options_260(mut name: *const c_char) {}
pub unsafe fn Emergency_Exit_261(mut code: i32) {
    (*StubRecord_22_get_mut())
        .EmergencyExitCount
        .postfix_inc();
}
pub unsafe fn Prog_End_262(mut message: *const c_char, mut exitflag: bool) {
    (*StubRecord_22_get_mut())
        .ProgEndCount
        .postfix_inc();
}
pub unsafe fn Language_Name_263(mut name: *const c_char) -> *const c_char {
    return name;
}
pub unsafe fn Lepton_To_Pixel_264(mut lepton: i32) -> i32 {
    return lepton;
}
pub unsafe fn Get_Mouse_State_265() -> i32 {
    return 0;
}
pub unsafe fn Set_Mouse_Cursor_266(mut x: i32, mut y: i32, mut shape: *const c_void) {}
pub unsafe fn Extract_Shape_267(
    mut shapes: *const c_void,
    mut index: i32,
) -> *const c_void {
    return shapes;
}
pub unsafe fn WWDebugString_268(mut text: *const c_char) {}
pub unsafe fn Check_From_WChat_269(mut info: *mut c_char) {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame1_126_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame1_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame1_126_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame1_126_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame1_126() -> NewMaxAheadFrame1_126_SyncCell<i32> {
    NewMaxAheadFrame1_126_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame1_126: std::sync::OnceLock<NewMaxAheadFrame1_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_126_get() -> &'static i32 {
    &NewMaxAheadFrame1_126.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_126_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame1_126.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_126() });
    &mut (*(cell as *const NewMaxAheadFrame1_126_SyncCell<i32> as *mut NewMaxAheadFrame1_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame2_127_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame2_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame2_127_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame2_127_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame2_127() -> NewMaxAheadFrame2_127_SyncCell<i32> {
    NewMaxAheadFrame2_127_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame2_127: std::sync::OnceLock<NewMaxAheadFrame2_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_127_get() -> &'static i32 {
    &NewMaxAheadFrame2_127.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_127_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame2_127.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_127() });
    &mut (*(cell as *const NewMaxAheadFrame2_127_SyncCell<i32> as *mut NewMaxAheadFrame2_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Server_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Server_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Server_128_SyncCell<T> {}
unsafe impl<T> Send for Server_128_SyncCell<T> {}

unsafe fn __static_init_Server_128() -> Server_128_SyncCell<bool> {
    Server_128_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Server_128: std::sync::OnceLock<Server_128_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Server_128_get() -> &'static bool {
    &Server_128.get_or_init(|| unsafe { __static_init_Server_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Server_128_get_mut() -> &'static mut bool {
    let cell = Server_128.get_or_init(|| unsafe { __static_init_Server_128() });
    &mut (*(cell as *const Server_128_SyncCell<bool> as *mut Server_128_SyncCell<bool>)).0
}
pub unsafe fn Game_Registry_Key_270() -> *const c_char {
    return ((*szKey_271_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct szKey_271_SyncCell<T>(T);
impl<T> std::ops::Deref for szKey_271_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for szKey_271_SyncCell<T> {}
unsafe impl<T> Send for szKey_271_SyncCell<T> {}

unsafe fn __static_init_szKey_271() -> szKey_271_SyncCell<[c_char; 47]> {
    szKey_271_SyncCell(unsafe { 
        std::mem::transmute(*b"SOFTWARE\\Westwood\\Red Alert Windows 95 Edition\0")
    
    })
}

/// The static, initialised exactly once.
pub static szKey_271: std::sync::OnceLock<szKey_271_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn szKey_271_get() -> &'static [c_char; 47] {
    &szKey_271.get_or_init(|| unsafe { __static_init_szKey_271() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn szKey_271_get_mut() -> &'static mut [c_char; 47] {
    let cell = szKey_271.get_or_init(|| unsafe { __static_init_szKey_271() });
    &mut (*(cell as *const szKey_271_SyncCell<[c_char; 47]> as *mut szKey_271_SyncCell<[c_char; 47]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBuildPenalty_272_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBuildPenalty_272_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBuildPenalty_272_SyncCell<T> {}
unsafe impl<T> Send for UnitBuildPenalty_272_SyncCell<T> {}

unsafe fn __static_init_UnitBuildPenalty_272() -> UnitBuildPenalty_272_SyncCell<i32> {
    UnitBuildPenalty_272_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UnitBuildPenalty_272: std::sync::OnceLock<UnitBuildPenalty_272_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_272_get() -> &'static i32 {
    &UnitBuildPenalty_272.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_272() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_272_get_mut() -> &'static mut i32 {
    let cell = UnitBuildPenalty_272.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_272() });
    &mut (*(cell as *const UnitBuildPenalty_272_SyncCell<i32> as *mut UnitBuildPenalty_272_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandNumb_273_SyncCell<T>(T);
impl<T> std::ops::Deref for RandNumb_273_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandNumb_273_SyncCell<T> {}
unsafe impl<T> Send for RandNumb_273_SyncCell<T> {}

unsafe fn __static_init_RandNumb_273() -> RandNumb_273_SyncCell<i32> {
    RandNumb_273_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RandNumb_273: std::sync::OnceLock<RandNumb_273_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_273_get() -> &'static i32 {
    &RandNumb_273.get_or_init(|| unsafe { __static_init_RandNumb_273() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_273_get_mut() -> &'static mut i32 {
    let cell = RandNumb_273.get_or_init(|| unsafe { __static_init_RandNumb_273() });
    &mut (*(cell as *const RandNumb_273_SyncCell<i32> as *mut RandNumb_273_SyncCell<i32>)).0
}
pub unsafe fn operator_new_274(mut size: usize, mut flags: i32) -> *mut c_void {
    let mut p: *mut c_void = malloc_unsafe(size);
    if (!(p).is_null()) && (((flags) & (1)) != 0) {
        {
            let mut byte_0 = p as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return (p);
}
pub unsafe fn operator_new_arr_275(mut size: usize, mut flags: i32) -> *mut c_void {
    return (unsafe { operator_new_274(size, flags) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecordFile_168_SyncCell<T>(T);
impl<T> std::ops::Deref for RecordFile_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecordFile_168_SyncCell<T> {}
unsafe impl<T> Send for RecordFile_168_SyncCell<T> {}

unsafe fn __static_init_RecordFile_168() -> RecordFile_168_SyncCell<CCFileClass> {
    RecordFile_168_SyncCell(unsafe { 
        {
            let mut __v: CCFileClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static RecordFile_168: std::sync::OnceLock<RecordFile_168_SyncCell<CCFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecordFile_168_get() -> &'static CCFileClass {
    &RecordFile_168.get_or_init(|| unsafe { __static_init_RecordFile_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecordFile_168_get_mut() -> &'static mut CCFileClass {
    let cell = RecordFile_168.get_or_init(|| unsafe { __static_init_RecordFile_168() });
    &mut (*(cell as *const RecordFile_168_SyncCell<CCFileClass> as *mut RecordFile_168_SyncCell<CCFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_167_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_167_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_167_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_167() -> AllSurfaces_167_SyncCell<AllSurfacesStub> {
    AllSurfaces_167_SyncCell(unsafe { 
        {
            let mut __v: AllSurfacesStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_167: std::sync::OnceLock<AllSurfaces_167_SyncCell<AllSurfacesStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_167_get() -> &'static AllSurfacesStub {
    &AllSurfaces_167.get_or_init(|| unsafe { __static_init_AllSurfaces_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_167_get_mut() -> &'static mut AllSurfacesStub {
    let cell = AllSurfaces_167.get_or_init(|| unsafe { __static_init_AllSurfaces_167() });
    &mut (*(cell as *const AllSurfaces_167_SyncCell<AllSurfacesStub> as *mut AllSurfaces_167_SyncCell<AllSurfacesStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_169_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_169_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_169_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_169() -> ScenPlayer_169_SyncCell<ScenarioPlayerType> {
    ScenPlayer_169_SyncCell(unsafe {  ScenarioPlayerType_SCEN_PLAYER_NONE 
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_169: std::sync::OnceLock<ScenPlayer_169_SyncCell<ScenarioPlayerType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_169_get() -> &'static ScenarioPlayerType {
    &ScenPlayer_169.get_or_init(|| unsafe { __static_init_ScenPlayer_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_169_get_mut() -> &'static mut ScenarioPlayerType {
    let cell = ScenPlayer_169.get_or_init(|| unsafe { __static_init_ScenPlayer_169() });
    &mut (*(cell as *const ScenPlayer_169_SyncCell<ScenarioPlayerType> as *mut ScenPlayer_169_SyncCell<ScenarioPlayerType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenDir_170_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenDir_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenDir_170_SyncCell<T> {}
unsafe impl<T> Send for ScenDir_170_SyncCell<T> {}

unsafe fn __static_init_ScenDir_170() -> ScenDir_170_SyncCell<ScenarioDirType> {
    ScenDir_170_SyncCell(unsafe {  ScenarioDirType_SCEN_DIR_NONE 
    })
}

/// The static, initialised exactly once.
pub static ScenDir_170: std::sync::OnceLock<ScenDir_170_SyncCell<ScenarioDirType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_170_get() -> &'static ScenarioDirType {
    &ScenDir_170.get_or_init(|| unsafe { __static_init_ScenDir_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_170_get_mut() -> &'static mut ScenarioDirType {
    let cell = ScenDir_170.get_or_init(|| unsafe { __static_init_ScenDir_170() });
    &mut (*(cell as *const ScenDir_170_SyncCell<ScenarioDirType> as *mut ScenDir_170_SyncCell<ScenarioDirType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_171_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_171_SyncCell<T> {}
unsafe impl<T> Send for Scenario_171_SyncCell<T> {}

unsafe fn __static_init_Scenario_171() -> Scenario_171_SyncCell<u32> {
    Scenario_171_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Scenario_171: std::sync::OnceLock<Scenario_171_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_171_get() -> &'static u32 {
    &Scenario_171.get_or_init(|| unsafe { __static_init_Scenario_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_171_get_mut() -> &'static mut u32 {
    let cell = Scenario_171.get_or_init(|| unsafe { __static_init_Scenario_171() });
    &mut (*(cell as *const Scenario_171_SyncCell<u32> as *mut Scenario_171_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_172_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_172_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_172_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_172() -> ScenarioName_172_SyncCell<[c_char; 512]> {
    ScenarioName_172_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_172: std::sync::OnceLock<ScenarioName_172_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_172_get() -> &'static [c_char; 512] {
    &ScenarioName_172.get_or_init(|| unsafe { __static_init_ScenarioName_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_172_get_mut() -> &'static mut [c_char; 512] {
    let cell = ScenarioName_172.get_or_init(|| unsafe { __static_init_ScenarioName_172() });
    &mut (*(cell as *const ScenarioName_172_SyncCell<[c_char; 512]> as *mut ScenarioName_172_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_173_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_173_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_173_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_173() -> GameToPlay_173_SyncCell<GameType> {
    GameToPlay_173_SyncCell(unsafe {  GameType_GAME_NORMAL 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_173: std::sync::OnceLock<GameToPlay_173_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_173_get() -> &'static GameType {
    &GameToPlay_173.get_or_init(|| unsafe { __static_init_GameToPlay_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_173_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_173.get_or_init(|| unsafe { __static_init_GameToPlay_173() });
    &mut (*(cell as *const GameToPlay_173_SyncCell<GameType> as *mut GameToPlay_173_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModemGameToPlay_174_SyncCell<T>(T);
impl<T> std::ops::Deref for ModemGameToPlay_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModemGameToPlay_174_SyncCell<T> {}
unsafe impl<T> Send for ModemGameToPlay_174_SyncCell<T> {}

unsafe fn __static_init_ModemGameToPlay_174() -> ModemGameToPlay_174_SyncCell<ModemGameType> {
    ModemGameToPlay_174_SyncCell(unsafe {  ModemGameType_MODEM_NULL_HOST 
    })
}

/// The static, initialised exactly once.
pub static ModemGameToPlay_174: std::sync::OnceLock<ModemGameToPlay_174_SyncCell<ModemGameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModemGameToPlay_174_get() -> &'static ModemGameType {
    &ModemGameToPlay_174.get_or_init(|| unsafe { __static_init_ModemGameToPlay_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModemGameToPlay_174_get_mut() -> &'static mut ModemGameType {
    let cell = ModemGameToPlay_174.get_or_init(|| unsafe { __static_init_ModemGameToPlay_174() });
    &mut (*(cell as *const ModemGameToPlay_174_SyncCell<ModemGameType> as *mut ModemGameToPlay_174_SyncCell<ModemGameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CommProtocol_175_SyncCell<T>(T);
impl<T> std::ops::Deref for CommProtocol_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CommProtocol_175_SyncCell<T> {}
unsafe impl<T> Send for CommProtocol_175_SyncCell<T> {}

unsafe fn __static_init_CommProtocol_175() -> CommProtocol_175_SyncCell<CommProtocolType> {
    CommProtocol_175_SyncCell(unsafe {  CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP 
    })
}

/// The static, initialised exactly once.
pub static CommProtocol_175: std::sync::OnceLock<CommProtocol_175_SyncCell<CommProtocolType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CommProtocol_175_get() -> &'static CommProtocolType {
    &CommProtocol_175.get_or_init(|| unsafe { __static_init_CommProtocol_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CommProtocol_175_get_mut() -> &'static mut CommProtocolType {
    let cell = CommProtocol_175.get_or_init(|| unsafe { __static_init_CommProtocol_175() });
    &mut (*(cell as *const CommProtocol_175_SyncCell<CommProtocolType> as *mut CommProtocol_175_SyncCell<CommProtocolType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlaybackGame_176_SyncCell<T>(T);
impl<T> std::ops::Deref for PlaybackGame_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlaybackGame_176_SyncCell<T> {}
unsafe impl<T> Send for PlaybackGame_176_SyncCell<T> {}

unsafe fn __static_init_PlaybackGame_176() -> PlaybackGame_176_SyncCell<i32> {
    PlaybackGame_176_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static PlaybackGame_176: std::sync::OnceLock<PlaybackGame_176_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_176_get() -> &'static i32 {
    &PlaybackGame_176.get_or_init(|| unsafe { __static_init_PlaybackGame_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_176_get_mut() -> &'static mut i32 {
    let cell = PlaybackGame_176.get_or_init(|| unsafe { __static_init_PlaybackGame_176() });
    &mut (*(cell as *const PlaybackGame_176_SyncCell<i32> as *mut PlaybackGame_176_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecordGame_177_SyncCell<T>(T);
impl<T> std::ops::Deref for RecordGame_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecordGame_177_SyncCell<T> {}
unsafe impl<T> Send for RecordGame_177_SyncCell<T> {}

unsafe fn __static_init_RecordGame_177() -> RecordGame_177_SyncCell<i32> {
    RecordGame_177_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RecordGame_177: std::sync::OnceLock<RecordGame_177_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecordGame_177_get() -> &'static i32 {
    &RecordGame_177.get_or_init(|| unsafe { __static_init_RecordGame_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecordGame_177_get_mut() -> &'static mut i32 {
    let cell = RecordGame_177.get_or_init(|| unsafe { __static_init_RecordGame_177() });
    &mut (*(cell as *const RecordGame_177_SyncCell<i32> as *mut RecordGame_177_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowAttract_178_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowAttract_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowAttract_178_SyncCell<T> {}
unsafe impl<T> Send for AllowAttract_178_SyncCell<T> {}

unsafe fn __static_init_AllowAttract_178() -> AllowAttract_178_SyncCell<i32> {
    AllowAttract_178_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static AllowAttract_178: std::sync::OnceLock<AllowAttract_178_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowAttract_178_get() -> &'static i32 {
    &AllowAttract_178.get_or_init(|| unsafe { __static_init_AllowAttract_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowAttract_178_get_mut() -> &'static mut i32 {
    let cell = AllowAttract_178.get_or_init(|| unsafe { __static_init_AllowAttract_178() });
    &mut (*(cell as *const AllowAttract_178_SyncCell<i32> as *mut AllowAttract_178_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FrameSendRate_179_SyncCell<T>(T);
impl<T> std::ops::Deref for FrameSendRate_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FrameSendRate_179_SyncCell<T> {}
unsafe impl<T> Send for FrameSendRate_179_SyncCell<T> {}

unsafe fn __static_init_FrameSendRate_179() -> FrameSendRate_179_SyncCell<u64> {
    FrameSendRate_179_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static FrameSendRate_179: std::sync::OnceLock<FrameSendRate_179_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_179_get() -> &'static u64 {
    &FrameSendRate_179.get_or_init(|| unsafe { __static_init_FrameSendRate_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_179_get_mut() -> &'static mut u64 {
    let cell = FrameSendRate_179.get_or_init(|| unsafe { __static_init_FrameSendRate_179() });
    &mut (*(cell as *const FrameSendRate_179_SyncCell<u64> as *mut FrameSendRate_179_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMaxAhead_180_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMaxAhead_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMaxAhead_180_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMaxAhead_180_SyncCell<T> {}

unsafe fn __static_init_MPlayerMaxAhead_180() -> MPlayerMaxAhead_180_SyncCell<u64> {
    MPlayerMaxAhead_180_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMaxAhead_180: std::sync::OnceLock<MPlayerMaxAhead_180_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_180_get() -> &'static u64 {
    &MPlayerMaxAhead_180.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_180_get_mut() -> &'static mut u64 {
    let cell = MPlayerMaxAhead_180.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_180() });
    &mut (*(cell as *const MPlayerMaxAhead_180_SyncCell<u64> as *mut MPlayerMaxAhead_180_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VersionText_181_SyncCell<T>(T);
impl<T> std::ops::Deref for VersionText_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VersionText_181_SyncCell<T> {}
unsafe impl<T> Send for VersionText_181_SyncCell<T> {}

unsafe fn __static_init_VersionText_181() -> VersionText_181_SyncCell<[c_char; 16]> {
    VersionText_181_SyncCell(unsafe {  [(0 as c_char); 16] 
    })
}

/// The static, initialised exactly once.
pub static VersionText_181: std::sync::OnceLock<VersionText_181_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VersionText_181_get() -> &'static [c_char; 16] {
    &VersionText_181.get_or_init(|| unsafe { __static_init_VersionText_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VersionText_181_get_mut() -> &'static mut [c_char; 16] {
    let cell = VersionText_181.get_or_init(|| unsafe { __static_init_VersionText_181() });
    &mut (*(cell as *const VersionText_181_SyncCell<[c_char; 16]> as *mut VersionText_181_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Green12FontPtr_182_SyncCell<T>(T);
impl<T> std::ops::Deref for Green12FontPtr_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Green12FontPtr_182_SyncCell<T> {}
unsafe impl<T> Send for Green12FontPtr_182_SyncCell<T> {}

unsafe fn __static_init_Green12FontPtr_182() -> Green12FontPtr_182_SyncCell<*const c_void> {
    Green12FontPtr_182_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Green12FontPtr_182: std::sync::OnceLock<Green12FontPtr_182_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Green12FontPtr_182_get() -> &'static *const c_void {
    &Green12FontPtr_182.get_or_init(|| unsafe { __static_init_Green12FontPtr_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Green12FontPtr_182_get_mut() -> &'static mut *const c_void {
    let cell = Green12FontPtr_182.get_or_init(|| unsafe { __static_init_Green12FontPtr_182() });
    &mut (*(cell as *const Green12FontPtr_182_SyncCell<*const c_void> as *mut Green12FontPtr_182_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Green12GradFontPtr_183_SyncCell<T>(T);
impl<T> std::ops::Deref for Green12GradFontPtr_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Green12GradFontPtr_183_SyncCell<T> {}
unsafe impl<T> Send for Green12GradFontPtr_183_SyncCell<T> {}

unsafe fn __static_init_Green12GradFontPtr_183() -> Green12GradFontPtr_183_SyncCell<*const c_void> {
    Green12GradFontPtr_183_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Green12GradFontPtr_183: std::sync::OnceLock<Green12GradFontPtr_183_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Green12GradFontPtr_183_get() -> &'static *const c_void {
    &Green12GradFontPtr_183.get_or_init(|| unsafe { __static_init_Green12GradFontPtr_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Green12GradFontPtr_183_get_mut() -> &'static mut *const c_void {
    let cell = Green12GradFontPtr_183.get_or_init(|| unsafe { __static_init_Green12GradFontPtr_183() });
    &mut (*(cell as *const Green12GradFontPtr_183_SyncCell<*const c_void> as *mut Green12GradFontPtr_183_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerName_184_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerName_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerName_184_SyncCell<T> {}
unsafe impl<T> Send for MPlayerName_184_SyncCell<T> {}

unsafe fn __static_init_MPlayerName_184() -> MPlayerName_184_SyncCell<[c_char; 12]> {
    MPlayerName_184_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerName_184: std::sync::OnceLock<MPlayerName_184_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_184_get() -> &'static [c_char; 12] {
    &MPlayerName_184.get_or_init(|| unsafe { __static_init_MPlayerName_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_184_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerName_184.get_or_init(|| unsafe { __static_init_MPlayerName_184() });
    &mut (*(cell as *const MPlayerName_184_SyncCell<[c_char; 12]> as *mut MPlayerName_184_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGColors_185_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGColors_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGColors_185_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGColors_185_SyncCell<T> {}

unsafe fn __static_init_MPlayerGColors_185() -> MPlayerGColors_185_SyncCell<[i32; 6]> {
    MPlayerGColors_185_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGColors_185: std::sync::OnceLock<MPlayerGColors_185_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_185_get() -> &'static [i32; 6] {
    &MPlayerGColors_185.get_or_init(|| unsafe { __static_init_MPlayerGColors_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_185_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerGColors_185.get_or_init(|| unsafe { __static_init_MPlayerGColors_185() });
    &mut (*(cell as *const MPlayerGColors_185_SyncCell<[i32; 6]> as *mut MPlayerGColors_185_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTColors_186_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTColors_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTColors_186_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTColors_186_SyncCell<T> {}

unsafe fn __static_init_MPlayerTColors_186() -> MPlayerTColors_186_SyncCell<[i32; 6]> {
    MPlayerTColors_186_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTColors_186: std::sync::OnceLock<MPlayerTColors_186_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_186_get() -> &'static [i32; 6] {
    &MPlayerTColors_186.get_or_init(|| unsafe { __static_init_MPlayerTColors_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_186_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerTColors_186.get_or_init(|| unsafe { __static_init_MPlayerTColors_186() });
    &mut (*(cell as *const MPlayerTColors_186_SyncCell<[i32; 6]> as *mut MPlayerTColors_186_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_187_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_187_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_187_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_187() -> MPlayerMax_187_SyncCell<i32> {
    MPlayerMax_187_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_187: std::sync::OnceLock<MPlayerMax_187_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_187_get() -> &'static i32 {
    &MPlayerMax_187.get_or_init(|| unsafe { __static_init_MPlayerMax_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_187_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_187.get_or_init(|| unsafe { __static_init_MPlayerMax_187() });
    &mut (*(cell as *const MPlayerMax_187_SyncCell<i32> as *mut MPlayerMax_187_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerPrefColor_188_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerPrefColor_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerPrefColor_188_SyncCell<T> {}
unsafe impl<T> Send for MPlayerPrefColor_188_SyncCell<T> {}

unsafe fn __static_init_MPlayerPrefColor_188() -> MPlayerPrefColor_188_SyncCell<i32> {
    MPlayerPrefColor_188_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerPrefColor_188: std::sync::OnceLock<MPlayerPrefColor_188_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_188_get() -> &'static i32 {
    &MPlayerPrefColor_188.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_188() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_188_get_mut() -> &'static mut i32 {
    let cell = MPlayerPrefColor_188.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_188() });
    &mut (*(cell as *const MPlayerPrefColor_188_SyncCell<i32> as *mut MPlayerPrefColor_188_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerColorIdx_189_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerColorIdx_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerColorIdx_189_SyncCell<T> {}
unsafe impl<T> Send for MPlayerColorIdx_189_SyncCell<T> {}

unsafe fn __static_init_MPlayerColorIdx_189() -> MPlayerColorIdx_189_SyncCell<i32> {
    MPlayerColorIdx_189_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerColorIdx_189: std::sync::OnceLock<MPlayerColorIdx_189_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_189_get() -> &'static i32 {
    &MPlayerColorIdx_189.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_189_get_mut() -> &'static mut i32 {
    let cell = MPlayerColorIdx_189.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_189() });
    &mut (*(cell as *const MPlayerColorIdx_189_SyncCell<i32> as *mut MPlayerColorIdx_189_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouse_190_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouse_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouse_190_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouse_190_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouse_190() -> MPlayerHouse_190_SyncCell<HousesType> {
    MPlayerHouse_190_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouse_190: std::sync::OnceLock<MPlayerHouse_190_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_190_get() -> &'static HousesType {
    &MPlayerHouse_190.get_or_init(|| unsafe { __static_init_MPlayerHouse_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_190_get_mut() -> &'static mut HousesType {
    let cell = MPlayerHouse_190.get_or_init(|| unsafe { __static_init_MPlayerHouse_190() });
    &mut (*(cell as *const MPlayerHouse_190_SyncCell<HousesType> as *mut MPlayerHouse_190_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_191_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_191_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_191_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_191() -> MPlayerLocalID_191_SyncCell<u8> {
    MPlayerLocalID_191_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_191: std::sync::OnceLock<MPlayerLocalID_191_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_191_get() -> &'static u8 {
    &MPlayerLocalID_191.get_or_init(|| unsafe { __static_init_MPlayerLocalID_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_191_get_mut() -> &'static mut u8 {
    let cell = MPlayerLocalID_191.get_or_init(|| unsafe { __static_init_MPlayerLocalID_191() });
    &mut (*(cell as *const MPlayerLocalID_191_SyncCell<u8> as *mut MPlayerLocalID_191_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_192_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_192_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_192_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_192() -> MPlayerCount_192_SyncCell<i32> {
    MPlayerCount_192_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_192: std::sync::OnceLock<MPlayerCount_192_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_192_get() -> &'static i32 {
    &MPlayerCount_192.get_or_init(|| unsafe { __static_init_MPlayerCount_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_192_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_192.get_or_init(|| unsafe { __static_init_MPlayerCount_192() });
    &mut (*(cell as *const MPlayerCount_192_SyncCell<i32> as *mut MPlayerCount_192_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBases_193_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBases_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBases_193_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBases_193_SyncCell<T> {}

unsafe fn __static_init_MPlayerBases_193() -> MPlayerBases_193_SyncCell<i32> {
    MPlayerBases_193_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBases_193: std::sync::OnceLock<MPlayerBases_193_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_193_get() -> &'static i32 {
    &MPlayerBases_193.get_or_init(|| unsafe { __static_init_MPlayerBases_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_193_get_mut() -> &'static mut i32 {
    let cell = MPlayerBases_193.get_or_init(|| unsafe { __static_init_MPlayerBases_193() });
    &mut (*(cell as *const MPlayerBases_193_SyncCell<i32> as *mut MPlayerBases_193_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCredits_194_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCredits_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCredits_194_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCredits_194_SyncCell<T> {}

unsafe fn __static_init_MPlayerCredits_194() -> MPlayerCredits_194_SyncCell<i32> {
    MPlayerCredits_194_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCredits_194: std::sync::OnceLock<MPlayerCredits_194_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_194_get() -> &'static i32 {
    &MPlayerCredits_194.get_or_init(|| unsafe { __static_init_MPlayerCredits_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_194_get_mut() -> &'static mut i32 {
    let cell = MPlayerCredits_194.get_or_init(|| unsafe { __static_init_MPlayerCredits_194() });
    &mut (*(cell as *const MPlayerCredits_194_SyncCell<i32> as *mut MPlayerCredits_194_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTiberium_195_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTiberium_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTiberium_195_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTiberium_195_SyncCell<T> {}

unsafe fn __static_init_MPlayerTiberium_195() -> MPlayerTiberium_195_SyncCell<i32> {
    MPlayerTiberium_195_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTiberium_195: std::sync::OnceLock<MPlayerTiberium_195_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_195_get() -> &'static i32 {
    &MPlayerTiberium_195.get_or_init(|| unsafe { __static_init_MPlayerTiberium_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_195_get_mut() -> &'static mut i32 {
    let cell = MPlayerTiberium_195.get_or_init(|| unsafe { __static_init_MPlayerTiberium_195() });
    &mut (*(cell as *const MPlayerTiberium_195_SyncCell<i32> as *mut MPlayerTiberium_195_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGoodies_196_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGoodies_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGoodies_196_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGoodies_196_SyncCell<T> {}

unsafe fn __static_init_MPlayerGoodies_196() -> MPlayerGoodies_196_SyncCell<i32> {
    MPlayerGoodies_196_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGoodies_196: std::sync::OnceLock<MPlayerGoodies_196_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_196_get() -> &'static i32 {
    &MPlayerGoodies_196.get_or_init(|| unsafe { __static_init_MPlayerGoodies_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_196_get_mut() -> &'static mut i32 {
    let cell = MPlayerGoodies_196.get_or_init(|| unsafe { __static_init_MPlayerGoodies_196() });
    &mut (*(cell as *const MPlayerGoodies_196_SyncCell<i32> as *mut MPlayerGoodies_196_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGhosts_197_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGhosts_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGhosts_197_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGhosts_197_SyncCell<T> {}

unsafe fn __static_init_MPlayerGhosts_197() -> MPlayerGhosts_197_SyncCell<i32> {
    MPlayerGhosts_197_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGhosts_197: std::sync::OnceLock<MPlayerGhosts_197_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_197_get() -> &'static i32 {
    &MPlayerGhosts_197.get_or_init(|| unsafe { __static_init_MPlayerGhosts_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_197_get_mut() -> &'static mut i32 {
    let cell = MPlayerGhosts_197.get_or_init(|| unsafe { __static_init_MPlayerGhosts_197() });
    &mut (*(cell as *const MPlayerGhosts_197_SyncCell<i32> as *mut MPlayerGhosts_197_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerSolo_198_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerSolo_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerSolo_198_SyncCell<T> {}
unsafe impl<T> Send for MPlayerSolo_198_SyncCell<T> {}

unsafe fn __static_init_MPlayerSolo_198() -> MPlayerSolo_198_SyncCell<i32> {
    MPlayerSolo_198_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerSolo_198: std::sync::OnceLock<MPlayerSolo_198_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_198_get() -> &'static i32 {
    &MPlayerSolo_198.get_or_init(|| unsafe { __static_init_MPlayerSolo_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_198_get_mut() -> &'static mut i32 {
    let cell = MPlayerSolo_198.get_or_init(|| unsafe { __static_init_MPlayerSolo_198() });
    &mut (*(cell as *const MPlayerSolo_198_SyncCell<i32> as *mut MPlayerSolo_198_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerUnitCount_199_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerUnitCount_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerUnitCount_199_SyncCell<T> {}
unsafe impl<T> Send for MPlayerUnitCount_199_SyncCell<T> {}

unsafe fn __static_init_MPlayerUnitCount_199() -> MPlayerUnitCount_199_SyncCell<i32> {
    MPlayerUnitCount_199_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerUnitCount_199: std::sync::OnceLock<MPlayerUnitCount_199_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_199_get() -> &'static i32 {
    &MPlayerUnitCount_199.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_199_get_mut() -> &'static mut i32 {
    let cell = MPlayerUnitCount_199.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_199() });
    &mut (*(cell as *const MPlayerUnitCount_199_SyncCell<i32> as *mut MPlayerUnitCount_199_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMin_200_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMin_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMin_200_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMin_200_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMin_200() -> MPlayerCountMin_200_SyncCell<[i32; 2]> {
    MPlayerCountMin_200_SyncCell(unsafe {  [0_i32; 2] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMin_200: std::sync::OnceLock<MPlayerCountMin_200_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_200_get() -> &'static [i32; 2] {
    &MPlayerCountMin_200.get_or_init(|| unsafe { __static_init_MPlayerCountMin_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_200_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMin_200.get_or_init(|| unsafe { __static_init_MPlayerCountMin_200() });
    &mut (*(cell as *const MPlayerCountMin_200_SyncCell<[i32; 2]> as *mut MPlayerCountMin_200_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMax_201_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMax_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMax_201_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMax_201_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMax_201() -> MPlayerCountMax_201_SyncCell<[i32; 2]> {
    MPlayerCountMax_201_SyncCell(unsafe {  [0_i32; 2] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMax_201: std::sync::OnceLock<MPlayerCountMax_201_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_201_get() -> &'static [i32; 2] {
    &MPlayerCountMax_201.get_or_init(|| unsafe { __static_init_MPlayerCountMax_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_201_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMax_201.get_or_init(|| unsafe { __static_init_MPlayerCountMax_201() });
    &mut (*(cell as *const MPlayerCountMax_201_SyncCell<[i32; 2]> as *mut MPlayerCountMax_201_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerID_202_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerID_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerID_202_SyncCell<T> {}
unsafe impl<T> Send for MPlayerID_202_SyncCell<T> {}

unsafe fn __static_init_MPlayerID_202() -> MPlayerID_202_SyncCell<[u8; 6]> {
    MPlayerID_202_SyncCell(unsafe {  [0_u8; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerID_202: std::sync::OnceLock<MPlayerID_202_SyncCell<[u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_202_get() -> &'static [u8; 6] {
    &MPlayerID_202.get_or_init(|| unsafe { __static_init_MPlayerID_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_202_get_mut() -> &'static mut [u8; 6] {
    let cell = MPlayerID_202.get_or_init(|| unsafe { __static_init_MPlayerID_202() });
    &mut (*(cell as *const MPlayerID_202_SyncCell<[u8; 6]> as *mut MPlayerID_202_SyncCell<[u8; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouses_203_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouses_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouses_203_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouses_203_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouses_203() -> MPlayerHouses_203_SyncCell<[HousesType; 6]> {
    MPlayerHouses_203_SyncCell(unsafe {  [(0 as c_char); 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouses_203: std::sync::OnceLock<MPlayerHouses_203_SyncCell<[HousesType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_203_get() -> &'static [HousesType; 6] {
    &MPlayerHouses_203.get_or_init(|| unsafe { __static_init_MPlayerHouses_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_203_get_mut() -> &'static mut [HousesType; 6] {
    let cell = MPlayerHouses_203.get_or_init(|| unsafe { __static_init_MPlayerHouses_203() });
    &mut (*(cell as *const MPlayerHouses_203_SyncCell<[HousesType; 6]> as *mut MPlayerHouses_203_SyncCell<[HousesType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNames_204_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNames_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNames_204_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNames_204_SyncCell<T> {}

unsafe fn __static_init_MPlayerNames_204() -> MPlayerNames_204_SyncCell<[[c_char; 12]; 6]> {
    MPlayerNames_204_SyncCell(unsafe {  [[(0 as c_char); 12]; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNames_204: std::sync::OnceLock<MPlayerNames_204_SyncCell<[[c_char; 12]; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_204_get() -> &'static [[c_char; 12]; 6] {
    &MPlayerNames_204.get_or_init(|| unsafe { __static_init_MPlayerNames_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_204_get_mut() -> &'static mut [[c_char; 12]; 6] {
    let cell = MPlayerNames_204.get_or_init(|| unsafe { __static_init_MPlayerNames_204() });
    &mut (*(cell as *const MPlayerNames_204_SyncCell<[[c_char; 12]; 6]> as *mut MPlayerNames_204_SyncCell<[[c_char; 12]; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGameName_205_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGameName_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGameName_205_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGameName_205_SyncCell<T> {}

unsafe fn __static_init_MPlayerGameName_205() -> MPlayerGameName_205_SyncCell<[c_char; 12]> {
    MPlayerGameName_205_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGameName_205: std::sync::OnceLock<MPlayerGameName_205_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_205_get() -> &'static [c_char; 12] {
    &MPlayerGameName_205.get_or_init(|| unsafe { __static_init_MPlayerGameName_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_205_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerGameName_205.get_or_init(|| unsafe { __static_init_MPlayerGameName_205() });
    &mut (*(cell as *const MPlayerGameName_205_SyncCell<[c_char; 12]> as *mut MPlayerGameName_205_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBlitz_206_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBlitz_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBlitz_206_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBlitz_206_SyncCell<T> {}

unsafe fn __static_init_MPlayerBlitz_206() -> MPlayerBlitz_206_SyncCell<i32> {
    MPlayerBlitz_206_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBlitz_206: std::sync::OnceLock<MPlayerBlitz_206_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBlitz_206_get() -> &'static i32 {
    &MPlayerBlitz_206.get_or_init(|| unsafe { __static_init_MPlayerBlitz_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBlitz_206_get_mut() -> &'static mut i32 {
    let cell = MPlayerBlitz_206.get_or_init(|| unsafe { __static_init_MPlayerBlitz_206() });
    &mut (*(cell as *const MPlayerBlitz_206_SyncCell<i32> as *mut MPlayerBlitz_206_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerObiWan_207_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerObiWan_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerObiWan_207_SyncCell<T> {}
unsafe impl<T> Send for MPlayerObiWan_207_SyncCell<T> {}

unsafe fn __static_init_MPlayerObiWan_207() -> MPlayerObiWan_207_SyncCell<i32> {
    MPlayerObiWan_207_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerObiWan_207: std::sync::OnceLock<MPlayerObiWan_207_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerObiWan_207_get() -> &'static i32 {
    &MPlayerObiWan_207.get_or_init(|| unsafe { __static_init_MPlayerObiWan_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerObiWan_207_get_mut() -> &'static mut i32 {
    let cell = MPlayerObiWan_207.get_or_init(|| unsafe { __static_init_MPlayerObiWan_207() });
    &mut (*(cell as *const MPlayerObiWan_207_SyncCell<i32> as *mut MPlayerObiWan_207_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerScore_208_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerScore_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerScore_208_SyncCell<T> {}
unsafe impl<T> Send for MPlayerScore_208_SyncCell<T> {}

unsafe fn __static_init_MPlayerScore_208() -> MPlayerScore_208_SyncCell<[MPlayerScoreType; 8]> {
    MPlayerScore_208_SyncCell(unsafe {  [<MPlayerScoreType>::default(); 8] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerScore_208: std::sync::OnceLock<MPlayerScore_208_SyncCell<[MPlayerScoreType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScore_208_get() -> &'static [MPlayerScoreType; 8] {
    &MPlayerScore_208.get_or_init(|| unsafe { __static_init_MPlayerScore_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScore_208_get_mut() -> &'static mut [MPlayerScoreType; 8] {
    let cell = MPlayerScore_208.get_or_init(|| unsafe { __static_init_MPlayerScore_208() });
    &mut (*(cell as *const MPlayerScore_208_SyncCell<[MPlayerScoreType; 8]> as *mut MPlayerScore_208_SyncCell<[MPlayerScoreType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGamesPlayed_209_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGamesPlayed_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGamesPlayed_209_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGamesPlayed_209_SyncCell<T> {}

unsafe fn __static_init_MPlayerGamesPlayed_209() -> MPlayerGamesPlayed_209_SyncCell<i32> {
    MPlayerGamesPlayed_209_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGamesPlayed_209: std::sync::OnceLock<MPlayerGamesPlayed_209_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGamesPlayed_209_get() -> &'static i32 {
    &MPlayerGamesPlayed_209.get_or_init(|| unsafe { __static_init_MPlayerGamesPlayed_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGamesPlayed_209_get_mut() -> &'static mut i32 {
    let cell = MPlayerGamesPlayed_209.get_or_init(|| unsafe { __static_init_MPlayerGamesPlayed_209() });
    &mut (*(cell as *const MPlayerGamesPlayed_209_SyncCell<i32> as *mut MPlayerGamesPlayed_209_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNumScores_210_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNumScores_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNumScores_210_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNumScores_210_SyncCell<T> {}

unsafe fn __static_init_MPlayerNumScores_210() -> MPlayerNumScores_210_SyncCell<i32> {
    MPlayerNumScores_210_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNumScores_210: std::sync::OnceLock<MPlayerNumScores_210_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNumScores_210_get() -> &'static i32 {
    &MPlayerNumScores_210.get_or_init(|| unsafe { __static_init_MPlayerNumScores_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNumScores_210_get_mut() -> &'static mut i32 {
    let cell = MPlayerNumScores_210.get_or_init(|| unsafe { __static_init_MPlayerNumScores_210() });
    &mut (*(cell as *const MPlayerNumScores_210_SyncCell<i32> as *mut MPlayerNumScores_210_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerWinner_211_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerWinner_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerWinner_211_SyncCell<T> {}
unsafe impl<T> Send for MPlayerWinner_211_SyncCell<T> {}

unsafe fn __static_init_MPlayerWinner_211() -> MPlayerWinner_211_SyncCell<i32> {
    MPlayerWinner_211_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerWinner_211: std::sync::OnceLock<MPlayerWinner_211_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerWinner_211_get() -> &'static i32 {
    &MPlayerWinner_211.get_or_init(|| unsafe { __static_init_MPlayerWinner_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerWinner_211_get_mut() -> &'static mut i32 {
    let cell = MPlayerWinner_211.get_or_init(|| unsafe { __static_init_MPlayerWinner_211() });
    &mut (*(cell as *const MPlayerWinner_211_SyncCell<i32> as *mut MPlayerWinner_211_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCurGame_212_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCurGame_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCurGame_212_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCurGame_212_SyncCell<T> {}

unsafe fn __static_init_MPlayerCurGame_212() -> MPlayerCurGame_212_SyncCell<i32> {
    MPlayerCurGame_212_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCurGame_212: std::sync::OnceLock<MPlayerCurGame_212_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCurGame_212_get() -> &'static i32 {
    &MPlayerCurGame_212.get_or_init(|| unsafe { __static_init_MPlayerCurGame_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCurGame_212_get_mut() -> &'static mut i32 {
    let cell = MPlayerCurGame_212.get_or_init(|| unsafe { __static_init_MPlayerCurGame_212() });
    &mut (*(cell as *const MPlayerCurGame_212_SyncCell<i32> as *mut MPlayerCurGame_212_SyncCell<i32>)).0
}
pub unsafe fn StubMixRetrieve_276(mut name: *const c_char) -> *const c_void {
    let mut r: *const c_void = ((*pool_277_get_mut())
        [((*next_278_get_mut()) & (63)) as usize]
        .as_mut_ptr() as *const c_void);
    (*next_278_get_mut()).postfix_inc();
    return (r);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct pool_277_SyncCell<T>(T);
impl<T> std::ops::Deref for pool_277_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for pool_277_SyncCell<T> {}
unsafe impl<T> Send for pool_277_SyncCell<T> {}

unsafe fn __static_init_pool_277() -> pool_277_SyncCell<[[u8; 16]; 64]> {
    pool_277_SyncCell(unsafe {  [[0_u8; 16]; 64] 
    })
}

/// The static, initialised exactly once.
pub static pool_277: std::sync::OnceLock<pool_277_SyncCell<[[u8; 16]; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn pool_277_get() -> &'static [[u8; 16]; 64] {
    &pool_277.get_or_init(|| unsafe { __static_init_pool_277() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn pool_277_get_mut() -> &'static mut [[u8; 16]; 64] {
    let cell = pool_277.get_or_init(|| unsafe { __static_init_pool_277() });
    &mut (*(cell as *const pool_277_SyncCell<[[u8; 16]; 64]> as *mut pool_277_SyncCell<[[u8; 16]; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct next_278_SyncCell<T>(T);
impl<T> std::ops::Deref for next_278_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for next_278_SyncCell<T> {}
unsafe impl<T> Send for next_278_SyncCell<T> {}

unsafe fn __static_init_next_278() -> next_278_SyncCell<i32> {
    next_278_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static next_278: std::sync::OnceLock<next_278_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn next_278_get() -> &'static i32 {
    &next_278.get_or_init(|| unsafe { __static_init_next_278() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn next_278_get_mut() -> &'static mut i32 {
    let cell = next_278.get_or_init(|| unsafe { __static_init_next_278() });
    &mut (*(cell as *const next_278_SyncCell<i32> as *mut next_278_SyncCell<i32>)).0
}

pub unsafe fn CCDebugString_279(mut text: *const c_char) {}
pub unsafe fn Set_Palette_280(mut palette: *mut u8) {}
pub unsafe fn Fade_Palette_To_281(
    mut palette: *mut u8,
    mut fade: i32,
    mut callback: Option<
unsafe fn()>,
) {
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_282() {}
pub unsafe fn Clear_KeyBuffer_283() {}
pub unsafe fn Load_Uncompress_284(
    mut file: CCFileClass,
    uncomp_buff: *mut GraphicBufferClass,
    dest_buff: *mut GraphicBufferClass,
    mut reserved_data: *mut c_void,
) -> i64 {
    return ((0) as i64);
}
pub unsafe fn Load_Alloc_Data_285(mut file: CCFileClass) -> *mut c_void {
    return (malloc_unsafe(64_usize));
}
pub unsafe fn Load_Alloc_Data_286(mut file: RAMFileClass) -> *mut c_void {
    return (malloc_unsafe(64_usize));
}
pub unsafe fn Load_Alloc_Data_287(mut file: RawFileClass) -> *mut c_void {
    return (malloc_unsafe(64_usize));
}
pub unsafe fn Load_Alloc_Data_288(mut file: CDFileClass) -> *mut c_void {
    return (malloc_unsafe(64_usize));
}
pub unsafe fn Play_Movie_289(
    mut name: *const c_char,
    mut theme: ThemeType,
    mut captions: bool,
) {
    (*StubRecord_22_get_mut())
        .PlayMovie
        .postfix_inc();
}
pub unsafe fn Set_Scenario_Name_290(
    mut name: *mut c_char,
    mut scenario: u32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    if !(name).is_null() {
        (unsafe {
            let ___dest: *mut c_char =
                (*ScenarioName_172_get_mut()).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, (name).cast_const(), ___n)
        });
        (*ScenarioName_172_get_mut())
            [((::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
    }
}
pub unsafe fn Set_Logic_Page_291(page: *mut GraphicBufferClass) {}

pub unsafe fn Play_Movie_292(mut name: *const c_char) {
    (*StubRecord_22_get_mut())
        .PlayMovie
        .postfix_inc();
}
pub unsafe fn timeGetTime_293() -> u64 {
    return ((0) as u64);
}
pub unsafe fn Wait_Vert_Blank_294() {}
pub unsafe fn WWDOS_Shutdown_295() {}
pub unsafe fn Read_Scenario_Descriptions_296() {}
pub unsafe fn Read_MultiPlayer_Settings_297() {}
pub unsafe fn Fancy_Text_Print_298(
    mut fmt: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flags: i32,
    __args: Box<[VaArg]>,
) {
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_117_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_117_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_117_SyncCell<T> {}

unsafe fn __static_init_WWMouse_117() -> WWMouse_117_SyncCell<*mut WWMouseStub> {
    WWMouse_117_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WWMouse_117: std::sync::OnceLock<WWMouse_117_SyncCell<*mut WWMouseStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_117_get() -> &'static *mut WWMouseStub {
    &WWMouse_117.get_or_init(|| unsafe { __static_init_WWMouse_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_117_get_mut() -> &'static mut *mut WWMouseStub {
    let cell = WWMouse_117.get_or_init(|| unsafe { __static_init_WWMouse_117() });
    &mut (*(cell as *const WWMouse_117_SyncCell<*mut WWMouseStub> as *mut WWMouse_117_SyncCell<*mut WWMouseStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Waypoint_118_SyncCell<T>(T);
impl<T> std::ops::Deref for Waypoint_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Waypoint_118_SyncCell<T> {}
unsafe impl<T> Send for Waypoint_118_SyncCell<T> {}

unsafe fn __static_init_Waypoint_118() -> Waypoint_118_SyncCell<[i32; 256]> {
    Waypoint_118_SyncCell(unsafe {  [0_i32; 256] 
    })
}

/// The static, initialised exactly once.
pub static Waypoint_118: std::sync::OnceLock<Waypoint_118_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_118_get() -> &'static [i32; 256] {
    &Waypoint_118.get_or_init(|| unsafe { __static_init_Waypoint_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_118_get_mut() -> &'static mut [i32; 256] {
    let cell = Waypoint_118.get_or_init(|| unsafe { __static_init_Waypoint_118() });
    &mut (*(cell as *const Waypoint_118_SyncCell<[i32; 256]> as *mut Waypoint_118_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBuffer_119_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_119_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_119_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_119() -> _ShapeBuffer_119_SyncCell<*mut u8> {
    _ShapeBuffer_119_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_119: std::sync::OnceLock<_ShapeBuffer_119_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_119_get() -> &'static *mut u8 {
    &_ShapeBuffer_119.get_or_init(|| unsafe { __static_init__ShapeBuffer_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_119_get_mut() -> &'static mut *mut u8 {
    let cell = _ShapeBuffer_119.get_or_init(|| unsafe { __static_init__ShapeBuffer_119() });
    &mut (*(cell as *const _ShapeBuffer_119_SyncCell<*mut u8> as *mut _ShapeBuffer_119_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBufferSize_120_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBufferSize_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBufferSize_120_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBufferSize_120_SyncCell<T> {}

unsafe fn __static_init__ShapeBufferSize_120() -> _ShapeBufferSize_120_SyncCell<i32> {
    _ShapeBufferSize_120_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBufferSize_120: std::sync::OnceLock<_ShapeBufferSize_120_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_120_get() -> &'static i32 {
    &_ShapeBufferSize_120.get_or_init(|| unsafe { __static_init__ShapeBufferSize_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_120_get_mut() -> &'static mut i32 {
    let cell = _ShapeBufferSize_120.get_or_init(|| unsafe { __static_init__ShapeBufferSize_120() });
    &mut (*(cell as *const _ShapeBufferSize_120_SyncCell<i32> as *mut _ShapeBufferSize_120_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_121_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_121_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_121_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_121() -> ScenarioInit_121_SyncCell<i32> {
    ScenarioInit_121_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_121: std::sync::OnceLock<ScenarioInit_121_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_121_get() -> &'static i32 {
    &ScenarioInit_121.get_or_init(|| unsafe { __static_init_ScenarioInit_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_121_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_121.get_or_init(|| unsafe { __static_init_ScenarioInit_121() });
    &mut (*(cell as *const ScenarioInit_121_SyncCell<i32> as *mut ScenarioInit_121_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SuperRecord_122_SyncCell<T>(T);
impl<T> std::ops::Deref for SuperRecord_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SuperRecord_122_SyncCell<T> {}
unsafe impl<T> Send for SuperRecord_122_SyncCell<T> {}

unsafe fn __static_init_SuperRecord_122() -> SuperRecord_122_SyncCell<i32> {
    SuperRecord_122_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SuperRecord_122: std::sync::OnceLock<SuperRecord_122_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SuperRecord_122_get() -> &'static i32 {
    &SuperRecord_122.get_or_init(|| unsafe { __static_init_SuperRecord_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SuperRecord_122_get_mut() -> &'static mut i32 {
    let cell = SuperRecord_122.get_or_init(|| unsafe { __static_init_SuperRecord_122() });
    &mut (*(cell as *const SuperRecord_122_SyncCell<i32> as *mut SuperRecord_122_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetStealth_123_SyncCell<T>(T);
impl<T> std::ops::Deref for NetStealth_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetStealth_123_SyncCell<T> {}
unsafe impl<T> Send for NetStealth_123_SyncCell<T> {}

unsafe fn __static_init_NetStealth_123() -> NetStealth_123_SyncCell<bool> {
    NetStealth_123_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetStealth_123: std::sync::OnceLock<NetStealth_123_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_123_get() -> &'static bool {
    &NetStealth_123.get_or_init(|| unsafe { __static_init_NetStealth_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_123_get_mut() -> &'static mut bool {
    let cell = NetStealth_123.get_or_init(|| unsafe { __static_init_NetStealth_123() });
    &mut (*(cell as *const NetStealth_123_SyncCell<bool> as *mut NetStealth_123_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProcessTicks_124_SyncCell<T>(T);
impl<T> std::ops::Deref for ProcessTicks_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProcessTicks_124_SyncCell<T> {}
unsafe impl<T> Send for ProcessTicks_124_SyncCell<T> {}

unsafe fn __static_init_ProcessTicks_124() -> ProcessTicks_124_SyncCell<i32> {
    ProcessTicks_124_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ProcessTicks_124: std::sync::OnceLock<ProcessTicks_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProcessTicks_124_get() -> &'static i32 {
    &ProcessTicks_124.get_or_init(|| unsafe { __static_init_ProcessTicks_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProcessTicks_124_get_mut() -> &'static mut i32 {
    let cell = ProcessTicks_124.get_or_init(|| unsafe { __static_init_ProcessTicks_124() });
    &mut (*(cell as *const ProcessTicks_124_SyncCell<i32> as *mut ProcessTicks_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProcessFrames_125_SyncCell<T>(T);
impl<T> std::ops::Deref for ProcessFrames_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProcessFrames_125_SyncCell<T> {}
unsafe impl<T> Send for ProcessFrames_125_SyncCell<T> {}

unsafe fn __static_init_ProcessFrames_125() -> ProcessFrames_125_SyncCell<i32> {
    ProcessFrames_125_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ProcessFrames_125: std::sync::OnceLock<ProcessFrames_125_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProcessFrames_125_get() -> &'static i32 {
    &ProcessFrames_125.get_or_init(|| unsafe { __static_init_ProcessFrames_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProcessFrames_125_get_mut() -> &'static mut i32 {
    let cell = ProcessFrames_125.get_or_init(|| unsafe { __static_init_ProcessFrames_125() });
    &mut (*(cell as *const ProcessFrames_125_SyncCell<i32> as *mut ProcessFrames_125_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AreThingiesEnabled_116_SyncCell<T>(T);
impl<T> std::ops::Deref for AreThingiesEnabled_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AreThingiesEnabled_116_SyncCell<T> {}
unsafe impl<T> Send for AreThingiesEnabled_116_SyncCell<T> {}

unsafe fn __static_init_AreThingiesEnabled_116() -> AreThingiesEnabled_116_SyncCell<bool> {
    AreThingiesEnabled_116_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static AreThingiesEnabled_116: std::sync::OnceLock<AreThingiesEnabled_116_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_116_get() -> &'static bool {
    &AreThingiesEnabled_116.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_116_get_mut() -> &'static mut bool {
    let cell = AreThingiesEnabled_116.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_116() });
    &mut (*(cell as *const AreThingiesEnabled_116_SyncCell<bool> as *mut AreThingiesEnabled_116_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_213_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_213_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_213_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_213() -> GameInFocus_213_SyncCell<bool> {
    GameInFocus_213_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_213: std::sync::OnceLock<GameInFocus_213_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_213_get() -> &'static bool {
    &GameInFocus_213.get_or_init(|| unsafe { __static_init_GameInFocus_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_213_get_mut() -> &'static mut bool {
    let cell = GameInFocus_213.get_or_init(|| unsafe { __static_init_GameInFocus_213() });
    &mut (*(cell as *const GameInFocus_213_SyncCell<bool> as *mut GameInFocus_213_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BreakoutAllowed_214_SyncCell<T>(T);
impl<T> std::ops::Deref for BreakoutAllowed_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BreakoutAllowed_214_SyncCell<T> {}
unsafe impl<T> Send for BreakoutAllowed_214_SyncCell<T> {}

unsafe fn __static_init_BreakoutAllowed_214() -> BreakoutAllowed_214_SyncCell<bool> {
    BreakoutAllowed_214_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static BreakoutAllowed_214: std::sync::OnceLock<BreakoutAllowed_214_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_214_get() -> &'static bool {
    &BreakoutAllowed_214.get_or_init(|| unsafe { __static_init_BreakoutAllowed_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_214_get_mut() -> &'static mut bool {
    let cell = BreakoutAllowed_214.get_or_init(|| unsafe { __static_init_BreakoutAllowed_214() });
    &mut (*(cell as *const BreakoutAllowed_214_SyncCell<bool> as *mut BreakoutAllowed_214_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DesiredFrameRate_215_SyncCell<T>(T);
impl<T> std::ops::Deref for DesiredFrameRate_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DesiredFrameRate_215_SyncCell<T> {}
unsafe impl<T> Send for DesiredFrameRate_215_SyncCell<T> {}

unsafe fn __static_init_DesiredFrameRate_215() -> DesiredFrameRate_215_SyncCell<i32> {
    DesiredFrameRate_215_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DesiredFrameRate_215: std::sync::OnceLock<DesiredFrameRate_215_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DesiredFrameRate_215_get() -> &'static i32 {
    &DesiredFrameRate_215.get_or_init(|| unsafe { __static_init_DesiredFrameRate_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DesiredFrameRate_215_get_mut() -> &'static mut i32 {
    let cell = DesiredFrameRate_215.get_or_init(|| unsafe { __static_init_DesiredFrameRate_215() });
    &mut (*(cell as *const DesiredFrameRate_215_SyncCell<i32> as *mut DesiredFrameRate_215_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CarryOverMoney_216_SyncCell<T>(T);
impl<T> std::ops::Deref for CarryOverMoney_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CarryOverMoney_216_SyncCell<T> {}
unsafe impl<T> Send for CarryOverMoney_216_SyncCell<T> {}

unsafe fn __static_init_CarryOverMoney_216() -> CarryOverMoney_216_SyncCell<i32> {
    CarryOverMoney_216_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CarryOverMoney_216: std::sync::OnceLock<CarryOverMoney_216_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CarryOverMoney_216_get() -> &'static i32 {
    &CarryOverMoney_216.get_or_init(|| unsafe { __static_init_CarryOverMoney_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CarryOverMoney_216_get_mut() -> &'static mut i32 {
    let cell = CarryOverMoney_216.get_or_init(|| unsafe { __static_init_CarryOverMoney_216() });
    &mut (*(cell as *const CarryOverMoney_216_SyncCell<i32> as *mut CarryOverMoney_216_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsV107_217_SyncCell<T>(T);
impl<T> std::ops::Deref for IsV107_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsV107_217_SyncCell<T> {}
unsafe impl<T> Send for IsV107_217_SyncCell<T> {}

unsafe fn __static_init_IsV107_217() -> IsV107_217_SyncCell<bool> {
    IsV107_217_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsV107_217: std::sync::OnceLock<IsV107_217_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsV107_217_get() -> &'static bool {
    &IsV107_217.get_or_init(|| unsafe { __static_init_IsV107_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsV107_217_get_mut() -> &'static mut bool {
    let cell = IsV107_217.get_or_init(|| unsafe { __static_init_IsV107_217() });
    &mut (*(cell as *const IsV107_217_SyncCell<bool> as *mut IsV107_217_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsBridge_218_SyncCell<T>(T);
impl<T> std::ops::Deref for IsBridge_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsBridge_218_SyncCell<T> {}
unsafe impl<T> Send for IsBridge_218_SyncCell<T> {}

unsafe fn __static_init_IsBridge_218() -> IsBridge_218_SyncCell<i32> {
    IsBridge_218_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IsBridge_218: std::sync::OnceLock<IsBridge_218_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_218_get() -> &'static i32 {
    &IsBridge_218.get_or_init(|| unsafe { __static_init_IsBridge_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_218_get_mut() -> &'static mut i32 {
    let cell = IsBridge_218.get_or_init(|| unsafe { __static_init_IsBridge_218() });
    &mut (*(cell as *const IsBridge_218_SyncCell<i32> as *mut IsBridge_218_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetProtect_219_SyncCell<T>(T);
impl<T> std::ops::Deref for NetProtect_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetProtect_219_SyncCell<T> {}
unsafe impl<T> Send for NetProtect_219_SyncCell<T> {}

unsafe fn __static_init_NetProtect_219() -> NetProtect_219_SyncCell<bool> {
    NetProtect_219_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetProtect_219: std::sync::OnceLock<NetProtect_219_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetProtect_219_get() -> &'static bool {
    &NetProtect_219.get_or_init(|| unsafe { __static_init_NetProtect_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetProtect_219_get_mut() -> &'static mut bool {
    let cell = NetProtect_219.get_or_init(|| unsafe { __static_init_NetProtect_219() });
    &mut (*(cell as *const NetProtect_219_SyncCell<bool> as *mut NetProtect_219_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MMXAvailable_220_SyncCell<T>(T);
impl<T> std::ops::Deref for MMXAvailable_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MMXAvailable_220_SyncCell<T> {}
unsafe impl<T> Send for MMXAvailable_220_SyncCell<T> {}

unsafe fn __static_init_MMXAvailable_220() -> MMXAvailable_220_SyncCell<bool> {
    MMXAvailable_220_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static MMXAvailable_220: std::sync::OnceLock<MMXAvailable_220_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_220_get() -> &'static bool {
    &MMXAvailable_220.get_or_init(|| unsafe { __static_init_MMXAvailable_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_220_get_mut() -> &'static mut bool {
    let cell = MMXAvailable_220.get_or_init(|| unsafe { __static_init_MMXAvailable_220() });
    &mut (*(cell as *const MMXAvailable_220_SyncCell<bool> as *mut MMXAvailable_220_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BridgeNet_221_SyncCell<T>(T);
impl<T> std::ops::Deref for BridgeNet_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BridgeNet_221_SyncCell<T> {}
unsafe impl<T> Send for BridgeNet_221_SyncCell<T> {}

unsafe fn __static_init_BridgeNet_221() -> BridgeNet_221_SyncCell<IPXAddressClass> {
    BridgeNet_221_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BridgeNet_221: std::sync::OnceLock<BridgeNet_221_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_221_get() -> &'static IPXAddressClass {
    &BridgeNet_221.get_or_init(|| unsafe { __static_init_BridgeNet_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_221_get_mut() -> &'static mut IPXAddressClass {
    let cell = BridgeNet_221.get_or_init(|| unsafe { __static_init_BridgeNet_221() });
    &mut (*(cell as *const BridgeNet_221_SyncCell<IPXAddressClass> as *mut BridgeNet_221_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_222_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_222_SyncCell<T> {}
unsafe impl<T> Send for Messages_222_SyncCell<T> {}

unsafe fn __static_init_Messages_222() -> Messages_222_SyncCell<MessageListStub> {
    Messages_222_SyncCell(unsafe { 
        {
            let mut __v: MessageListStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Messages_222: std::sync::OnceLock<Messages_222_SyncCell<MessageListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_222_get() -> &'static MessageListStub {
    &Messages_222.get_or_init(|| unsafe { __static_init_Messages_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_222_get_mut() -> &'static mut MessageListStub {
    let cell = Messages_222.get_or_init(|| unsafe { __static_init_Messages_222() });
    &mut (*(cell as *const Messages_222_SyncCell<MessageListStub> as *mut Messages_222_SyncCell<MessageListStub>)).0
}
pub unsafe fn Key_Down_299(mut key: i32) -> bool {
    return (false);
}
pub unsafe fn LoadLibrary_300(mut name: *const c_char) -> *mut c_void {
    return std::ptr::null_mut();
}
pub unsafe fn Mono_Clear_Screen_301() {}
impl MonoClass {
pub unsafe fn Is_Enabled() -> bool {
        return (false);
    }
pub unsafe fn Enable() {}
}

pub unsafe fn GlobalMemoryStatus_302(mut status: *mut MEMORYSTATUS) {
    if !(status).is_null() {
        (*status).dwLength = (::std::mem::size_of::<MEMORYSTATUS>() as u64);
        (*status).dwMemoryLoad = 0_u64;
        (*status).dwTotalPhys = ((((64) * (1024)) * (1024)) as u64);
        (*status).dwAvailPhys = (*status).dwTotalPhys;
        (*status).dwTotalPageFile = 0_u64;
        (*status).dwAvailPageFile = 0_u64;
        (*status).dwTotalVirtual = 0_u64;
        (*status).dwAvailVirtual = 0_u64;
        (*status).dwAvailExtendedVirtual = 0_u64;
    }
}

pub unsafe fn Calculate_CRC_303(mut buffer: *mut c_void, mut len: i32) -> i32 {
    let mut crc: CRCEngine = std::mem::zeroed();
    CRCEngine::construct(&raw mut crc, 0);
    let mut p: *mut u8 = (buffer as *mut u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (unsafe {
                    CRCEngine::operator_call_3(
                        &raw mut crc,
                        ((*p.offset((i) as isize)) as c_char),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    return (unsafe { CRCEngine::operator_call_2(&raw const crc) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SimRandIndex_304_SyncCell<T>(T);
impl<T> std::ops::Deref for SimRandIndex_304_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SimRandIndex_304_SyncCell<T> {}
unsafe impl<T> Send for SimRandIndex_304_SyncCell<T> {}

unsafe fn __static_init_SimRandIndex_304() -> SimRandIndex_304_SyncCell<i32> {
    SimRandIndex_304_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SimRandIndex_304: std::sync::OnceLock<SimRandIndex_304_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SimRandIndex_304_get() -> &'static i32 {
    &SimRandIndex_304.get_or_init(|| unsafe { __static_init_SimRandIndex_304() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SimRandIndex_304_get_mut() -> &'static mut i32 {
    let cell = SimRandIndex_304.get_or_init(|| unsafe { __static_init_SimRandIndex_304() });
    &mut (*(cell as *const SimRandIndex_304_SyncCell<i32> as *mut SimRandIndex_304_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct hCCLibrary_305_SyncCell<T>(T);
impl<T> std::ops::Deref for hCCLibrary_305_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for hCCLibrary_305_SyncCell<T> {}
unsafe impl<T> Send for hCCLibrary_305_SyncCell<T> {}

unsafe fn __static_init_hCCLibrary_305() -> hCCLibrary_305_SyncCell<*mut c_void> {
    hCCLibrary_305_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static hCCLibrary_305: std::sync::OnceLock<hCCLibrary_305_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn hCCLibrary_305_get() -> &'static *mut c_void {
    &hCCLibrary_305.get_or_init(|| unsafe { __static_init_hCCLibrary_305() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn hCCLibrary_305_get_mut() -> &'static mut *mut c_void {
    let cell = hCCLibrary_305.get_or_init(|| unsafe { __static_init_hCCLibrary_305() });
    &mut (*(cell as *const hCCLibrary_305_SyncCell<*mut c_void> as *mut hCCLibrary_305_SyncCell<*mut c_void>)).0
}
pub unsafe fn Init_Game_306(mut _a0: i32, mut _a1: *mut *mut c_char) -> bool {
    let mut temp_mouse_shapes: *const c_void = std::ptr::null();
    (unsafe { CCDebugString_279(c"C&C95 - About to load reslib.dll\n".as_ptr()) });
    (*hCCLibrary_305_get_mut()) =
        (unsafe { LoadLibrary_300(c"reslib.dll".as_ptr()) });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Units.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Units_111_get_mut()),
            500,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Factories.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Factories_99_get_mut()),
            32,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Terrains.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Terrains_107_get_mut()),
            500,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Templates.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Templates_106_get_mut()),
            1,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Smudges.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Smudges_103_get_mut()),
            1,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Overlays.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Overlays_102_get_mut()),
            1,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Infantry.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Infantry_101_get_mut()),
            500,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Bullets.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Bullets_98_get_mut()),
            50,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Buildings.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Buildings_97_get_mut()),
            500,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Anims.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Anims_96_get_mut()),
            200,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Aircraft.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Aircraft_95_get_mut()),
            100,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Triggers.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Triggers_108_get_mut()),
            80,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter TeamTypes.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TeamTypes_105_get_mut()),
            60,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Teams.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Teams_104_get_mut()),
            60,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to enter Houses.Set_Heap\n".as_ptr()) });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Houses_100_get_mut()),
            ((HousesType_HOUSE_COUNT as i32) + (1)),
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to clear waypoints\n".as_ptr()) });
    {
        let mut byte_0 = ((*Waypoint_118_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 256]>() {
            *byte_0.offset(offset as isize) = 255 as u8;
        }
        ((*Waypoint_118_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to do various keyboard inits\n".as_ptr()) });
    (unsafe { Keyboard::Clear() });
    (unsafe {
        WWKeyboardClass::Clear(&raw mut (*Kbd_80_get_mut()))
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to call Set_Shape_Buffer\n".as_ptr()) });
    (unsafe {
        Set_Shape_Buffer_244(
            ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..131072_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }),
            131072_i64,
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to register CCLOCAL.MIX\n".as_ptr()) });
    let mut temp: i32 = (*RequiredCD_151_get_mut());
    (*RequiredCD_151_get_mut()) = -2_i32;
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"CCLOCAL.MIX".as_ptr());
        __p
    };
    (unsafe { MixFileClass::Cache(c"CCLOCAL.MIX".as_ptr()) });
    (unsafe { CCDebugString_279(c"C&C95 - About to register UPDATE.MIX\n".as_ptr()) });
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"UPDATE.MIX".as_ptr());
        __p
    };
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"UPDATA.MIX".as_ptr());
        __p
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to register UPDATEC.MIX\n".as_ptr()) });
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"UPDATEC.MIX".as_ptr());
        __p
    };
    (unsafe { MixFileClass::Cache(c"UPDATEC.MIX".as_ptr()) });
    (*RequiredCD_151_get_mut()) = temp;
    (unsafe { CCDebugString_279(c"C&C95 - About to load fonts\n".as_ptr()) });
    (*Green12FontPtr_182_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"12GREEN.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*Green12GradFontPtr_183_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"12GRNGRD.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*MapFontPtr_156_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"8FAT.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*Font8Ptr_160_get_mut()) =
        (unsafe { MixFileClass::Retrieve(c"8point.fnt".as_ptr()) });
    (*FontPtr_161_get_mut()) =
        ((*Font8Ptr_160_get_mut()) as *mut c_char);
    (unsafe {
        Set_Font_243((*FontPtr_161_get_mut()).cast_const())
    });
    (*Font3Ptr_162_get_mut()) =
        (unsafe { MixFileClass::Retrieve(c"3point.fnt".as_ptr()) });
    (*Font6Ptr_157_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"6POINT.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*ScoreFontPtr_163_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"12GRNGRD.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*FontLEDPtr_164_get_mut()) =
        (unsafe { MixFileClass::Retrieve(c"LED.FNT".as_ptr()) });
    (*VCRFontPtr_165_get_mut()) =
        (unsafe { MixFileClass::Retrieve(c"VCR.FNT".as_ptr()) });
    (*GradFont6Ptr_158_get_mut()) = (unsafe {
        Load_Alloc_Data_285({
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"GRAD6FNT.FNT".as_ptr());
            __v
        })
    })
    .cast_const();
    (*BlackPalette_29_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*GamePalette_30_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*OriginalPalette_31_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*WhitePalette_28_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    {
        let mut __tmp_0 = {
            ((*WhitePalette_28_get_mut())
                as *mut c_void)
        };
        let mut byte_0 = __tmp_0 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 63 as u8;
        }
        __tmp_0
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to set palette\n".as_ptr()) });
    {
        let mut __tmp_1 = {
            ((*BlackPalette_29_get_mut())
                as *mut c_void)
        };
        let mut byte_0 = __tmp_1 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 1 as u8;
        }
        __tmp_1
    };
    if !((*Special_66_get_mut()).IsFromInstall != 0) {
        (unsafe {
            Set_Palette_280((*BlackPalette_29_get_mut()))
        });
    }
    {
        let mut __tmp_2 = {
            ((*BlackPalette_29_get_mut())
                as *mut c_void)
        };
        let mut byte_0 = __tmp_2 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_2
    };
    if !((*Special_66_get_mut()).IsFromInstall != 0) {
        (unsafe {
            Set_Palette_280((*BlackPalette_29_get_mut()))
        });
        (unsafe { CCDebugString_279(c"C&C95 - About to clear visible page\n".as_ptr()) });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_36_get_mut()),
            )
        });
    }
    (unsafe { Set_Palette_280((*GamePalette_30_get_mut())) });
    (unsafe { CCDebugString_279(c"C&C95 - About to set the mouse shape\n".as_ptr()) });
    (unsafe { ShowCursor_229(false) });
    if (*MouseInstalled_137_get_mut()) {
        temp_mouse_shapes = (unsafe { MixFileClass::Retrieve(c"MOUSE.SHP".as_ptr()) });
        if !(temp_mouse_shapes).is_null() {
            (unsafe {
                Set_Mouse_Cursor_266(0, 0, (unsafe { Extract_Shape_267(temp_mouse_shapes, 0) }))
            });
            'loop_: while ((unsafe { Get_Mouse_State_265() }) > (1)) {
                (unsafe { Show_Mouse_237() });
            }
        }
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to enter wait for focus loop\n".as_ptr()) });
    let mut __do_while = true;
    'loop_: while __do_while || (!(*GameInFocus_213_get_mut()))
    {
        __do_while = false;
        (unsafe { CCDebugString_279(c"C&C95 - About to call Keyboard::Check\n".as_ptr()) });
        (unsafe { Keyboard::Check() });
    }
    (*AllSurfaces_167_get_mut()).SurfacesRestored = 0;
    (unsafe { CCDebugString_279(c"C&C95 - About to load the language file\n".as_ptr()) });
    if {
        let mut __tmp_3: RawFileClass = std::mem::zeroed();
        ((unsafe {
            RawFileClass::Is_Available(
                &mut (*{
                    RawFileClass::construct(
                        &raw mut __tmp_3,
                        (unsafe { Language_Name_263(c"CONQUER".as_ptr()) }),
                    );
                    &mut __tmp_3
                }),
            )
        }) != 0)
    } {
        (*SystemStrings_46_get_mut()) = ((unsafe {
            Load_Alloc_Data_287({
                let mut __v: RawFileClass = std::mem::zeroed();
                RawFileClass::construct(
                    &raw mut __v,
                    (unsafe { Language_Name_263(c"CONQUER".as_ptr()) }),
                );
                __v
            })
        })
            as *const c_char);
    } else {
        (*SystemStrings_46_get_mut()) = ((unsafe {
            MixFileClass::Retrieve((unsafe { Language_Name_263(c"CONQUER".as_ptr()) }))
        })
            as *const c_char);
    }
    let mut palfile: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut palfile, c"TEMPERAT.PAL".as_ptr());
    (unsafe {
        CCFileClass::Read(
            &raw mut palfile,
            ((*GamePalette_30_get_mut())
                as *mut c_void),
            768_i64,
        )
    });
    if !(*MouseInstalled_137_get_mut()) {
        let mut buffer: [c_char; 255] = [(0 as c_char); 255];
        (unsafe {
            Set_Palette_280((*GamePalette_30_get_mut()))
        });
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"Command & Conquer is unable to detect your mouse driver.".as_ptr(),
                Box::new([]),
            )
        });
        (unsafe {
            CCMessageBox::Process_1(
                &mut <CCMessageBox>::default(),
                (buffer.as_mut_ptr()).cast_const(),
                23,
            )
        });
        (unsafe { Prog_End_262(std::ptr::null(), true) });
        cpp2rust_exit(1);
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register addon mixfiles\n".as_ptr()) });
    let mut path: *const c_char = c".\\".as_ptr();
    let mut search_path: [c_char; 260] = [(0 as c_char); 260];
    let mut scan_path: [c_char; 260] = [(0 as c_char); 260];
    {
        let mut p: i32 = 0;
        'loop_: while ((p) < (100)) {
            'for_body: {
                (unsafe { cnc_strcpy(search_path.as_mut_ptr(), path) });
                if ((search_path[((cnc_strlen((search_path.as_mut_ptr()).cast_const()))
                    .wrapping_sub(1_usize))] as i32)
                    != (('\\' as c_char) as i32))
                {
                    (unsafe { cnc_strcat(search_path.as_mut_ptr(), c"\\".as_ptr()) });
                }
                (unsafe {
                    cnc_strcpy(
                        scan_path.as_mut_ptr(),
                        (search_path.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { cnc_strcat(scan_path.as_mut_ptr(), c"SC*.MIX".as_ptr()) });
                let mut find_data: WIN32_FIND_DATA = <WIN32_FIND_DATA>::default();
                {
                    let mut __tmp_4 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut c_void) };
                    let mut byte_0 = __tmp_4 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_4
                };
                let mut file_handle: *mut c_void = (unsafe {
                    FindFirstFile_230(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut c_void)) {
                    let mut __do_while = true;
                    'loop__2: while __do_while
                        || ((unsafe {
                            FindNextFile_231(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut c_char = cnc_strdup(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let mut __p: *mut MixFileClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MixFileClass::construct(__p, (ptr).cast_const());
                            __p
                        };
                        (unsafe { MixFileClass::Cache((ptr).cast_const()) });
                    }
                    (unsafe { FindClose_232(file_handle) });
                }
                {
                    let mut __tmp_5 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut c_void) };
                    let mut byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_5
                };
                (unsafe {
                    cnc_strcpy(
                        scan_path.as_mut_ptr(),
                        (search_path.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { cnc_strcat(scan_path.as_mut_ptr(), c"Ss*.MIX".as_ptr()) });
                file_handle = (unsafe {
                    FindFirstFile_230(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut c_void)) {
                    let mut __do_while = true;
                    'loop__3: while __do_while
                        || ((unsafe {
                            FindNextFile_231(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut c_char = cnc_strdup(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let mut __p: *mut MixFileClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MixFileClass::construct(__p, (ptr).cast_const());
                            __p
                        };
                        (unsafe { MixFileClass::Cache((ptr).cast_const()) });
                    }
                    (unsafe { FindClose_232(file_handle) });
                }
                path = (unsafe { CDFileClass::Get_Search_Path(p) });
                if (path).is_null() {
                    break 'loop_;
                }
            }
            p.postfix_inc();
        }
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register GENERAL.MIX\n".as_ptr()) });
    (unsafe {
        Force_CD_Available_247((*RequiredCD_151_get_mut()))
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to register CONQUER.MIX\n".as_ptr()) });
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"CONQUER.MIX".as_ptr());
        __p
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to register TRANSIT.MIX\n".as_ptr()) });
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"TRANSIT.MIX".as_ptr());
        __p
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to register GENERAL.MIX\n".as_ptr()) });
    if !(!(*GeneralMix_62_get_mut()).is_null()) {
        (*GeneralMix_62_get_mut()) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct(__p, c"GENERAL.MIX".as_ptr());
            __p
        };
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register MOVIES.MIX\n".as_ptr()) });
    if !(!(*MoviesMix_63_get_mut()).is_null()) {
        (*MoviesMix_63_get_mut()) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct(__p, c"MOVIES.MIX".as_ptr());
            __p
        };
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register SCORES.MIX\n".as_ptr()) });
    (*ScoresPresent_152_get_mut()) = false;
    (*ScoresPresent_152_get_mut()) = true;
    if !(!(*ScoreMix_64_get_mut()).is_null()) {
        (*ScoreMix_64_get_mut()) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct(__p, c"SCORES.MIX".as_ptr());
            __p
        };
        (unsafe { ThemeClass::Scan() });
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register SPEECH.MIX\n".as_ptr()) });
    if {
        let mut __tmp_6: CCFileClass = std::mem::zeroed();
        ((unsafe {
            CCFileClass::Is_Available(
                &mut (*{
                    CCFileClass::construct_1(&raw mut __tmp_6, c"SPEECH.MIX".as_ptr());
                    &mut __tmp_6
                }),
            )
        }) != 0)
    } {
        {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct(__p, c"SPEECH.MIX".as_ptr());
            __p
        };
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to register SOUNDS.MIX\n".as_ptr()) });
    {
        let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
        MixFileClass::construct(__p, c"SOUNDS.MIX".as_ptr());
        __p
    };
    (unsafe { CCDebugString_279(c"C&C95 - About to initialise the animation system\n".as_ptr()) });
    (unsafe { Anim_Init_310() });
    if (*SpawnedFromWChat_154_get_mut()) {
        (*Special_66_get_mut()).IsFromWChat = (true as u32);
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to play the intro movie\n".as_ptr()) });
    if (!((*Special_66_get_mut()).IsFromInstall != 0))
        && (!((*Special_66_get_mut()).IsFromWChat != 0))
    {
        (unsafe { Play_Intro_311(true) });
    }
    {
        let mut byte_0 = ((*CurrentPalette_33_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 1 as u8;
        }
        ((*CurrentPalette_33_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    if !((*Special_66_get_mut()).IsFromInstall != 0) {
        (unsafe {
            Load_Title_Screen_240(
                c"HTITLE.PCX".as_ptr(),
                (&raw mut (*HidPage_34_get_mut())
                    as *mut GraphicBufferClass),
                (*Palette_32_get_mut()),
            )
        });
        (unsafe { Blit_Hid_Page_To_Seen_Buff_282() });
    }
    (unsafe { Hide_Mouse_236() });
    (unsafe { Wait_Vert_Blank_294() });
    if !((*Special_66_get_mut()).IsFromInstall != 0) {
        (unsafe { Set_Palette_280((*Palette_32_get_mut())) });
        (unsafe { Blit_Hid_Page_To_Seen_Buff_282() });
        (unsafe { Show_Mouse_237() });
    }
    (unsafe { Call_Back_238() });
    (unsafe { MixFileClass::Cache(c"CONQUER.MIX".as_ptr()) });
    if ((*SampleType_153_get_mut()) != (0))
        && (!(*Debug_Quiet_133_get_mut()))
    {
        (unsafe { MixFileClass::Cache(c"SOUNDS.MIX".as_ptr()) });
        if ((*Special_66_get_mut()).IsJuvenile != 0) {
            {
                let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
                MixFileClass::construct(__p, c"ZOUNDS.MIX".as_ptr());
                __p
            };
            (unsafe { MixFileClass::Cache(c"ZOUNDS.MIX".as_ptr()) });
        }
    }
    (unsafe { Call_Back_238() });
    (unsafe { Mono_Clear_Screen_301() });
    (unsafe { Call_Back_238() });
    (unsafe {
        DisplayClass::One_Time(&raw mut (*Map_73_get_mut()))
    });
    (unsafe {
        LogicClass::One_Time(&raw mut (*Logic_74_get_mut()))
    });
    (unsafe {
        GameOptionsClass::One_Time(
            &raw mut (*Options_68_get_mut()),
        )
    });
    (unsafe { ObjectTypeClass::One_Time() });
    (unsafe { BuildingTypeClass::One_Time() });
    (unsafe { BulletTypeClass::One_Time() });
    (unsafe { HouseTypeClass::One_Time() });
    (unsafe { TemplateTypeClass::One_Time() });
    (unsafe { OverlayTypeClass::One_Time() });
    (unsafe { SmudgeTypeClass::One_Time() });
    (unsafe { TerrainTypeClass::One_Time() });
    (unsafe { UnitTypeClass::One_Time() });
    (unsafe { InfantryTypeClass::One_Time() });
    (unsafe { AnimTypeClass::One_Time() });
    (unsafe { AircraftTypeClass::One_Time() });
    (unsafe { HouseClass::One_Time() });
    (*SpeechBuffer_43_get_mut()) = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..50000_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p })
        as *mut c_void);
    (unsafe { Call_Back_238() });
    (unsafe {
        DisplayClass::Set_Default_Mouse(
            &raw mut (*Map_73_get_mut()),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    (unsafe { Show_Mouse_237() });
    'loop_: while ((unsafe { Get_Mouse_State_265() }) > (0)) {
        (unsafe { Show_Mouse_237() });
    }
    (unsafe { Call_Back_238() });
    (unsafe { Read_Scenario_Descriptions_296() });
    (*MPlayerGamesPlayed_209_get_mut()) = 0;
    (*MPlayerNumScores_210_get_mut()) = 0;
    (*MPlayerCurGame_212_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*MPlayerScore_208_get_mut())[(i) as usize]
                    .Name[(0) as usize] = ('\0' as c_char);
                (*MPlayerScore_208_get_mut())[(i) as usize]
                    .Wins = 0;
                {
                    let mut j: i32 = 0;
                    'loop__4: while ((j) < (4)) {
                        'for_body_2: {
                            (*MPlayerScore_208_get_mut())
                                [(i) as usize]
                                .Kills[(j) as usize] = -1_i32;
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    {
        let mut __tmp_7 = {
            ((*GamePalette_30_get_mut())
                as *mut c_void)
        };
        let mut __tmp_8 = {
            ((*Palette_32_get_mut()) as *const c_void)
        };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, 768_usize)
        }
        __tmp_7
    };
    {
        let mut __tmp_9 = {
            ((*OriginalPalette_31_get_mut())
                as *mut c_void)
        };
        let mut __tmp_10 = {
            ((*Palette_32_get_mut()) as *const c_void)
        };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, 768_usize)
        }
        __tmp_9
    };
    (unsafe {
        GameOptionsClass::Load_Settings(
            &raw mut (*Options_68_get_mut()),
        )
    });
    return (true);
}
pub unsafe fn Uninit_Game_312() {
    {
        let mut __p = (*Map_73_get_mut()).ShadowPage;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (*Map_73_get_mut()).ShadowPage = std::ptr::null_mut();
    (unsafe {
        DisplayClass::Free_Cells(&raw mut (*Map_73_get_mut()))
    });
    {
        let mut __p = (*SpeechBuffer_43_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                50000usize,
            )))
        }
    };
    (unsafe { CCFileClass::Clear_Search_Drives() });
    (unsafe { MixFileClass::Free_All() });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Units_111_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Factories_99_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Terrains_107_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Templates_106_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Smudges_103_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Overlays_102_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Infantry_101_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Bullets_98_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Buildings_97_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Anims_96_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Aircraft_95_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Triggers_108_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TeamTypes_105_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Teams_104_get_mut()),
            0,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Houses_100_get_mut()),
            0,
        )
    });
    {
        let mut __p = (*_ShapeBuffer_119_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    (unsafe { Set_Shape_Buffer_244(std::ptr::null_mut(), 0_i64) });
    {
        let mut __p = (*BlackPalette_29_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    {
        let mut __p = (*GamePalette_30_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    {
        let mut __p = (*OriginalPalette_31_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    {
        let mut __p = (*WhitePalette_28_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    (unsafe { WWDOS_Shutdown_295() });
    {
        let mut __p = (*Palette_32_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
}
pub unsafe fn Select_Game_315(mut fade: bool) -> bool {
    let mut gameloaded: bool = false;
    let mut selection: i32 = 0_i32;
    let mut process: bool = true;
    let mut display: bool = true;
    let mut count: CountDownTimerClass = std::mem::zeroed();
    let mut cd_index: i32 = 0_i32;
    let mut mem_info: MEMORYSTATUS = <MEMORYSTATUS>::default();
    mem_info.dwLength = (::std::mem::size_of::<MEMORYSTATUS>() as u64);
    (unsafe { GlobalMemoryStatus_302((&mut mem_info as *mut MEMORYSTATUS)) });
    (unsafe {
        DDEClass::Enable(&raw mut (*DDEServer_77_get_mut()))
    });
    if ((*Special_66_get_mut()).IsFromInstall != 0) {
        if ((mem_info.dwTotalPhys) < ((((12) * (1024)) * (1024)) as u64)) {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*VisiblePage_36_get_mut()),
                )
            });
            (unsafe { Play_Movie_289(c"INTRO2".as_ptr(), ThemeType_THEME_NONE, false) });
            (*BreakoutAllowed_214_get_mut()) = true;
            (unsafe {
                Fade_Palette_To_281(
                    (*BlackPalette_29_get_mut()),
                    ((60) / (4)),
                    Some(Call_Back_238),
                )
            });
            fade = true;
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*VisiblePage_36_get_mut()),
                )
            });
        } else {
            display = false;
            (unsafe { Show_Mouse_237() });
        }
    }
    (*GameActive_129_get_mut()) = true;
    (unsafe {
        DoListStub::Init(&raw mut (*DoList_75_get_mut()))
    });
    (unsafe {
        DoListStub::Init(&raw mut (*OutList_76_get_mut()))
    });
    (*Frame_138_get_mut()) = 0;
    (*PlayerWins_139_get_mut()) = false;
    (*PlayerLoses_140_get_mut()) = false;
    (*MPlayerObiWan_207_get_mut()) = (false as i32);
    (*Debug_Unshroud_131_get_mut()) = false;
    (unsafe {
        DisplayClass::Set_Cursor_Shape(
            &raw mut (*Map_73_get_mut()),
            0,
        )
    });
    (*Map_73_get_mut()).PendingObjectPtr = 0;
    (*Map_73_get_mut()).PendingObject = 0;
    (*Map_73_get_mut()).PendingHouse = HousesType_HOUSE_NONE;
    (*CommProtocol_175_get_mut()) =
        CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP;
    if !((*Special_66_get_mut()).IsFromWChat != 0) {
        (*FrameSendRate_179_get_mut()) = 3_u64;
    }
    (*ProcessTicks_124_get_mut()) = 0;
    (*ProcessFrames_125_get_mut()) = 0;
    (*DesiredFrameRate_215_get_mut()) = 30;
    (*NewMaxAheadFrame1_126_get_mut()) = 0;
    (*NewMaxAheadFrame2_127_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*MPlayerScore_208_get_mut())[(i) as usize]
                    .Kills[(*MPlayerCurGame_212_get_mut()) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        DisplayClass::Set_Default_Mouse(
            &raw mut (*Map_73_get_mut()),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    if (((*GameToPlay_173_get_mut()) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        selection = (anon_316_SEL_NONE as i32);
    } else {
        selection = (anon_316_SEL_MULTIPLAYER_GAME as i32);
    }
    if !(*Debug_Map_130_get_mut()) {
        (*ScenarioInit_121_get_mut()).postfix_inc();
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*Theme_65_get_mut()),
                ThemeType_THEME_MAP1,
            )
        });
        (*ScenarioInit_121_get_mut()).postfix_dec();
        if ((*PlaybackGame_176_get_mut()) != 0)
            && ((unsafe {
                CCFileClass::Is_Available(
                    &raw mut (*RecordFile_168_get_mut()),
                )
            }) != 0)
        {
            if ((unsafe {
                CCFileClass::Open(
                    &raw mut (*RecordFile_168_get_mut()),
                    1,
                )
            }) != 0)
            {
                (unsafe { Load_Recording_Values_317() });
                process = false;
                (unsafe {
                    ThemeClass::Fade_Out(
                        &raw mut (*Theme_65_get_mut()),
                    )
                });
            } else {
                (*PlaybackGame_176_get_mut()) = (false as i32);
            }
        }
        if (*SpawnedFromWChat_154_get_mut()) {
            (*Special_66_get_mut()).IsFromInstall =
                (false as u32);
            selection = (anon_316_SEL_INTERNET as i32);
            (unsafe {
                ThemeClass::Queue_Song(
                    &raw mut (*Theme_65_get_mut()),
                    ThemeType_THEME_NONE,
                )
            });
            (*GameToPlay_173_get_mut()) =
                GameType_GAME_INTERNET;
            display = false;
            (unsafe {
                Set_Logic_Page_291(
                    &mut (*SeenBuff_38_get_mut()),
                )
            });
        }
        'loop_: while process {
            if ((*AllSurfaces_167_get_mut()).SurfacesRestored
                != 0)
            {
                (*AllSurfaces_167_get_mut())
                    .SurfacesRestored = 0;
                display = true;
            }
            if display {
                (unsafe { Hide_Mouse_236() });
                (unsafe {
                    Load_Title_Screen_240(
                        c"HTITLE.PCX".as_ptr(),
                        (&raw mut (*HidPage_34_get_mut())
                            as *mut GraphicBufferClass),
                        (*Palette_32_get_mut()),
                    )
                });
                {
                    let mut __tmp_11 = {
                        ((*GamePalette_30_get_mut())
                            as *mut c_void)
                    };
                    let mut __tmp_12 = {
                        ((*Palette_32_get_mut())
                            as *const c_void)
                    };
                    if 768_usize != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, 768_usize)
                    }
                    __tmp_11
                };
                (unsafe { Blit_Hid_Page_To_Seen_Buff_282() });
                if fade {
                    (unsafe {
                        Fade_Palette_To_281(
                            (*Palette_32_get_mut()),
                            ((60) / (2)),
                            Some(Call_Back_238),
                        )
                    });
                    fade = false;
                }
                (unsafe {
                    Set_Logic_Page_291(
                        &mut (*SeenBuff_38_get_mut()),
                    )
                });
                (unsafe {
                    let _x: i32 = ((unsafe {
                        GraphicBufferClass::Get_Width(
                            &raw const (*SeenBuff_38_get_mut()),
                        )
                    }) - (1));
                    let _y: i32 = ((unsafe {
                        GraphicBufferClass::Get_Height(
                            &raw const (*SeenBuff_38_get_mut()),
                        )
                    }) - (10));
                    Fancy_Text_Print_298(
                        c"V.%d%s".as_ptr(),
                        _x,
                        _y,
                        13_u32,
                        0_u32,
                        (((1) | (64)) | (512)),
                        Box::new([
                            (unsafe { Version_Number_318() }).into(),
                            ((*VersionText_181_get_mut())
                                .as_mut_ptr())
                            .into(),
                        ]),
                    )
                });
                display = false;
                (unsafe { Show_Mouse_237() });
            } else {
                if (*RunningAsDLL_135_get_mut()) {
                    return true;
                }
            }
            if ((*Special_66_get_mut()).IsFromInstall != 0)
                && ((mem_info.dwTotalPhys) >= ((((12) * (1024)) * (1024)) as u64))
            {
                selection = (anon_316_SEL_START_NEW_GAME as i32);
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*Theme_65_get_mut()),
                        ThemeType_THEME_NONE,
                    )
                });
            }
            if ((*Special_66_get_mut()).IsFromWChat != 0)
                && (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*DDEServer_77_get_mut()),
                    )
                })
            {
                (unsafe { Check_From_WChat_269(std::ptr::null_mut()) });
                selection = (anon_316_SEL_MULTIPLAYER_GAME as i32);
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*Theme_65_get_mut()),
                        ThemeType_THEME_NONE,
                    )
                });
                (*GameToPlay_173_get_mut()) =
                    GameType_GAME_INTERNET;
            } else {
                if (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*DDEServer_77_get_mut()),
                    )
                }) {
                    (unsafe { Check_From_WChat_269(std::ptr::null_mut()) });
                    if ((*ScreenHeight_40_get_mut()) == (480))
                    {
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*VisiblePage_36_get_mut()),
                                0,
                                0,
                                639,
                                40,
                                0,
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*VisiblePage_36_get_mut()),
                                0,
                                440,
                                639,
                                479,
                                0,
                            )
                        });
                    }
                }
            }
            if ((selection) == (anon_316_SEL_NONE as i32)) {
                selection = (unsafe { Main_Menu_246(3600) });
            }
            (unsafe { Call_Back_238() });
            'switch: {
                match { selection } {
                    __v if __v == (anon_316_SEL_START_NEW_GAME as i32) => {
                        (*CarryOverMoney_216_get_mut()) = 0;
                        (*Scenario_171_get_mut()) = 1_u32;
                        (*BuildLevel_143_get_mut()) = 1;
                        (*ScenPlayer_169_get_mut()) =
                            ScenarioPlayerType_SCEN_PLAYER_GDI;
                        (*ScenDir_170_get_mut()) =
                            ScenarioDirType_SCEN_DIR_EAST;
                        (*Whom_146_get_mut()) =
                            HousesType_HOUSE_GOOD;
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_65_get_mut()),
                            )
                        });
                        (unsafe { Choose_Side_253() });
                        if ((*Special_66_get_mut()).IsJurassic
                            != 0)
                            && (*AreThingiesEnabled_116_get_mut())
                        {
                            (*ScenPlayer_169_get_mut()) =
                                ScenarioPlayerType_SCEN_PLAYER_JP;
                            (*ScenDir_170_get_mut()) =
                                ScenarioDirType_SCEN_DIR_EAST;
                        }
                        (*GameToPlay_173_get_mut()) =
                            GameType_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (anon_316_SEL_LOAD_MISSION as i32) => {
                        if {
                            let mut __tmp_13: LoadOptionsClass = std::mem::zeroed();
                            (unsafe {
                                LoadOptionsClass::Process(
                                    &mut (*{
                                        LoadOptionsClass::construct(
                                            &raw mut __tmp_13,
                                            LoadOptionsClass_LoadEnum_LOAD,
                                        );
                                        &mut __tmp_13
                                    }),
                                )
                            })
                        } {
                            (unsafe {
                                ThemeClass::Queue_Song(
                                    &raw mut (*Theme_65_get_mut()),
                                    ThemeType_THEME_AOI,
                                )
                            });
                            process = false;
                            gameloaded = true;
                        } else {
                            display = true;
                            selection = (anon_316_SEL_NONE as i32);
                        }
                        break 'switch;
                    }
                    __v if __v == (anon_316_SEL_MULTIPLAYER_GAME as i32) => {
                        'switch_2: {
                            match {
                                ((*GameToPlay_173_get_mut())
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_NORMAL as i32) => {
                                    (*GameToPlay_173_get_mut()) = (unsafe { Select_MPlayer_Game_255() });
                                    if (((*GameToPlay_173_get_mut()) as i32)
                                        == (GameType_GAME_NORMAL as i32))
                                    {
                                        display = true;
                                        selection = (anon_316_SEL_NONE as i32);
                                    }
                                    break 'switch_2;
                                }
                                __v if __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_MODEM as i32) =>
                                {
                                    break 'switch_2;
                                }
                                _ => {}
                            }
                        };
                        'switch_3: {
                            match {
                                ((*GameToPlay_173_get_mut())
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_MODEM as i32)
                                    || __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_INTERNET as i32) =>
                                {
                                    (unsafe {
                                        ThemeClass::Fade_Out(
                                            &raw mut (*Theme_65_get_mut()),
                                        )
                                    });
                                    (*ScenPlayer_169_get_mut()) = ScenarioPlayerType_SCEN_PLAYER_2PLAYER;
                                    (*ScenDir_170_get_mut()) =
                                        ScenarioDirType_SCEN_DIR_EAST;
                                    process = false;
                                    (*Options_68_get_mut())
                                        .ScoreVolume = 0;
                                    break 'switch_3;
                                }
                                __v if __v == (GameType_GAME_IPX as i32) => {
                                    if (unsafe { Init_Network_256() })
                                        && (unsafe { Remote_Connect_257() })
                                    {
                                        (*Options_68_get_mut())
                                        .ScoreVolume = 0;
                                        (*ScenPlayer_169_get_mut()) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
                                        (*ScenDir_170_get_mut()) = ScenarioDirType_SCEN_DIR_EAST;
                                        process = false;
                                        (unsafe {
                                            ThemeClass::Fade_Out(
                                                &raw mut (*Theme_65_get_mut()),
                                            )
                                        });
                                    } else {
                                        (*GameToPlay_173_get_mut()) = GameType_GAME_NORMAL;
                                        display = true;
                                        selection = (anon_316_SEL_NONE as i32);
                                    }
                                    break 'switch_3;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == (anon_316_SEL_INTRO as i32) => {
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_65_get_mut()),
                            )
                        });
                        (unsafe {
                            ThemeClass::Stop(
                                &raw mut (*Theme_65_get_mut()),
                            )
                        });
                        (unsafe { Call_Back_238() });
                        (unsafe { Force_CD_Available_247(-1_i32) });
                        (unsafe { Play_Intro_311(false) });
                        (unsafe { Hide_Mouse_236() });
                        if {
                            let mut __tmp_14: CCFileClass = std::mem::zeroed();
                            ((unsafe {
                                CCFileClass::Is_Available(
                                    &mut (*{
                                        CCFileClass::construct_1(
                                            &raw mut __tmp_14,
                                            c"TRAILER.VQA".as_ptr(),
                                        );
                                        &mut __tmp_14
                                    }),
                                )
                            }) != 0)
                        } {
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*VisiblePage_36_get_mut()),
                                )
                            });
                            if {
                                let mut __tmp_15: CCFileClass = std::mem::zeroed();
                                ((unsafe {
                                    CCFileClass::Is_Available(
                                        &mut (*{
                                            CCFileClass::construct_1(
                                                &raw mut __tmp_15,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            &mut __tmp_15
                                        }),
                                    )
                                }) != 0)
                            } {
                                (unsafe {
                                    let _uncomp_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    let _dest_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    Load_Uncompress_284(
                                        {
                                            let mut __v: CCFileClass = std::mem::zeroed();
                                            CCFileClass::construct_1(
                                                &raw mut __v,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            __v
                                        },
                                        _uncomp_buff,
                                        _dest_buff,
                                        ((*Palette_32_get_mut())
                                            as *mut c_void),
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Scale(
                                        &raw mut (*SysMemPage_39_get_mut()),
                                        &mut (*SeenBuff_38_get_mut()),
                                        0,
                                        0,
                                        0,
                                        0,
                                        320,
                                        199,
                                        640,
                                        398,
                                    )
                                });
                                (unsafe {
                                    Fade_Palette_To_281(
                                        (*Palette_32_get_mut()),
                                        ((60) / (4)),
                                        Some(Call_Back_238),
                                    )
                                });
                            }
                            (unsafe { Clear_KeyBuffer_283() });
                            (unsafe { CountDownTimerClass::Set_5(&raw mut count, ((60) * (3))) });
                            'loop__5: while (unsafe { CountDownTimerClass::Time(&raw mut count) }) {
                                (unsafe { Call_Back_238() });
                            }
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe { Play_Movie_292(c"TRAILER".as_ptr()) });
                        }
                        if {
                            let mut __tmp_16: CCFileClass = std::mem::zeroed();
                            ((unsafe {
                                CCFileClass::Is_Available(
                                    &mut (*{
                                        CCFileClass::construct_1(
                                            &raw mut __tmp_16,
                                            c"SIZZLE.VQA".as_ptr(),
                                        );
                                        &mut __tmp_16
                                    }),
                                )
                            }) != 0)
                        } {
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*VisiblePage_36_get_mut()),
                                )
                            });
                            if {
                                let mut __tmp_17: CCFileClass = std::mem::zeroed();
                                ((unsafe {
                                    CCFileClass::Is_Available(
                                        &mut (*{
                                            CCFileClass::construct_1(
                                                &raw mut __tmp_17,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            &mut __tmp_17
                                        }),
                                    )
                                }) != 0)
                            } {
                                (unsafe {
                                    let _uncomp_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    let _dest_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    Load_Uncompress_284(
                                        {
                                            let mut __v: CCFileClass = std::mem::zeroed();
                                            CCFileClass::construct_1(
                                                &raw mut __v,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            __v
                                        },
                                        _uncomp_buff,
                                        _dest_buff,
                                        ((*Palette_32_get_mut())
                                            as *mut c_void),
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Scale(
                                        &raw mut (*SysMemPage_39_get_mut()),
                                        &mut (*SeenBuff_38_get_mut()),
                                        0,
                                        0,
                                        0,
                                        0,
                                        320,
                                        199,
                                        640,
                                        398,
                                    )
                                });
                                (unsafe {
                                    Fade_Palette_To_281(
                                        (*Palette_32_get_mut()),
                                        ((60) / (4)),
                                        Some(Call_Back_238),
                                    )
                                });
                            }
                            (unsafe { Clear_KeyBuffer_283() });
                            (unsafe { CountDownTimerClass::Set_5(&raw mut count, ((60) * (3))) });
                            'loop__6: while (unsafe { CountDownTimerClass::Time(&raw mut count) }) {
                                (unsafe { Call_Back_238() });
                            }
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe { Play_Movie_292(c"SIZZLE".as_ptr()) });
                        }
                        if {
                            let mut __tmp_18: CCFileClass = std::mem::zeroed();
                            ((unsafe {
                                CCFileClass::Is_Available(
                                    &mut (*{
                                        CCFileClass::construct_1(
                                            &raw mut __tmp_18,
                                            c"SIZZLE2.VQA".as_ptr(),
                                        );
                                        &mut __tmp_18
                                    }),
                                )
                            }) != 0)
                        } {
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*VisiblePage_36_get_mut()),
                                )
                            });
                            if {
                                let mut __tmp_19: CCFileClass = std::mem::zeroed();
                                ((unsafe {
                                    CCFileClass::Is_Available(
                                        &mut (*{
                                            CCFileClass::construct_1(
                                                &raw mut __tmp_19,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            &mut __tmp_19
                                        }),
                                    )
                                }) != 0)
                            } {
                                (unsafe {
                                    let _uncomp_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    let _dest_buff: *mut GraphicBufferClass =
                                        &mut (*SysMemPage_39_get_mut());
                                    Load_Uncompress_284(
                                        {
                                            let mut __v: CCFileClass = std::mem::zeroed();
                                            CCFileClass::construct_1(
                                                &raw mut __v,
                                                c"ATTRACT2.CPS".as_ptr(),
                                            );
                                            __v
                                        },
                                        _uncomp_buff,
                                        _dest_buff,
                                        ((*Palette_32_get_mut())
                                            as *mut c_void),
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Scale(
                                        &raw mut (*SysMemPage_39_get_mut()),
                                        &mut (*SeenBuff_38_get_mut()),
                                        0,
                                        0,
                                        0,
                                        0,
                                        320,
                                        199,
                                        640,
                                        398,
                                    )
                                });
                                (unsafe {
                                    Fade_Palette_To_281(
                                        (*Palette_32_get_mut()),
                                        ((60) / (4)),
                                        Some(Call_Back_238),
                                    )
                                });
                            }
                            (unsafe { Clear_KeyBuffer_283() });
                            (unsafe { CountDownTimerClass::Set_5(&raw mut count, ((60) * (3))) });
                            'loop__7: while (unsafe { CountDownTimerClass::Time(&raw mut count) }) {
                                (unsafe { Call_Back_238() });
                            }
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*BlackPalette_29_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                            (unsafe { Play_Movie_292(c"SIZZLE2".as_ptr()) });
                        }
                        (unsafe {
                            Fade_Palette_To_281(
                                (*BlackPalette_29_get_mut()),
                                ((60) / (4)),
                                Some(Call_Back_238),
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*VisiblePage_36_get_mut()),
                            )
                        });
                        if {
                            let mut __tmp_20: CCFileClass = std::mem::zeroed();
                            ((unsafe {
                                CCFileClass::Is_Available(
                                    &mut (*{
                                        CCFileClass::construct_1(
                                            &raw mut __tmp_20,
                                            c"ATTRACT2.CPS".as_ptr(),
                                        );
                                        &mut __tmp_20
                                    }),
                                )
                            }) != 0)
                        } {
                            (unsafe {
                                let _uncomp_buff: *mut GraphicBufferClass =
                                    &mut (*SysMemPage_39_get_mut());
                                let _dest_buff: *mut GraphicBufferClass =
                                    &mut (*SysMemPage_39_get_mut());
                                Load_Uncompress_284(
                                    {
                                        let mut __v: CCFileClass = std::mem::zeroed();
                                        CCFileClass::construct_1(
                                            &raw mut __v,
                                            c"ATTRACT2.CPS".as_ptr(),
                                        );
                                        __v
                                    },
                                    _uncomp_buff,
                                    _dest_buff,
                                    ((*Palette_32_get_mut())
                                        as *mut c_void),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Scale(
                                    &raw mut (*SysMemPage_39_get_mut()),
                                    &mut (*SeenBuff_38_get_mut()),
                                    0,
                                    0,
                                    0,
                                    0,
                                    320,
                                    199,
                                    640,
                                    398,
                                )
                            });
                            (unsafe {
                                Fade_Palette_To_281(
                                    (*Palette_32_get_mut()),
                                    ((60) / (4)),
                                    Some(Call_Back_238),
                                )
                            });
                        }
                        (unsafe { Clear_KeyBuffer_283() });
                        (unsafe { CountDownTimerClass::Set_5(&raw mut count, ((60) * (3))) });
                        'loop__8: while (unsafe { CountDownTimerClass::Time(&raw mut count) }) {
                            (unsafe { Call_Back_238() });
                        }
                        (unsafe {
                            Fade_Palette_To_281(
                                (*BlackPalette_29_get_mut()),
                                ((60) / (4)),
                                Some(Call_Back_238),
                            )
                        });
                        (unsafe { Play_Movie_292(c"CC2TEASE".as_ptr()) });
                        (unsafe { Show_Mouse_237() });
                        (*ScenarioInit_121_get_mut())
                            .postfix_inc();
                        (unsafe {
                            ThemeClass::Play_Song(
                                &raw mut (*Theme_65_get_mut()),
                                ThemeType_THEME_MAP1,
                            )
                        });
                        (*ScenarioInit_121_get_mut())
                            .postfix_dec();
                        display = true;
                        fade = true;
                        selection = (anon_316_SEL_NONE as i32);
                        break 'switch;
                    }
                    __v if __v == (anon_316_SEL_EXIT as i32) => {
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_65_get_mut()),
                            )
                        });
                        (unsafe {
                            Fade_Palette_To_281(
                                (*BlackPalette_29_get_mut()),
                                ((60) / (2)),
                                None,
                            )
                        });
                        return (false);
                    }
                    __v if __v == (anon_316_SEL_FAME as i32) => {
                        break 'switch;
                    }
                    __v if __v == (anon_316_SEL_TIMEOUT as i32) => {
                        if ((*AllowAttract_178_get_mut()) != 0)
                            && ((unsafe {
                                CCFileClass::Is_Available(
                                    &raw mut (*RecordFile_168_get_mut()),
                                )
                            }) != 0)
                        {
                            (*PlaybackGame_176_get_mut()) =
                                (true as i32);
                            if ((unsafe {
                                CCFileClass::Open(
                                    &raw mut (*RecordFile_168_get_mut()),
                                    1,
                                )
                            }) != 0)
                            {
                                (unsafe { Load_Recording_Values_317() });
                                process = false;
                                (unsafe {
                                    ThemeClass::Fade_Out(
                                        &raw mut (*Theme_65_get_mut()),
                                    )
                                });
                            } else {
                                (*PlaybackGame_176_get_mut()) = (false as i32);
                                selection = (anon_316_SEL_NONE as i32);
                            }
                        } else {
                            selection = (anon_316_SEL_NONE as i32);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
    } else {
        (*Scenario_171_get_mut()) = 1_u32;
        if ((*Special_66_get_mut()).IsJurassic != 0)
            && (*AreThingiesEnabled_116_get_mut())
        {
            (*ScenPlayer_169_get_mut()) =
                ScenarioPlayerType_SCEN_PLAYER_JP;
            (*ScenDir_170_get_mut()) =
                ScenarioDirType_SCEN_DIR_EAST;
        }
    }
    (unsafe { CCDebugString_279(c"C&C95 - About to start game initialisation.\n".as_ptr()) });
    (unsafe {
        WWKeyboardClass::Clear(&raw mut (*Kbd_80_get_mut()))
    });
    (unsafe { srand_319(0_u32) });
    if (((*GameToPlay_173_get_mut()) as i32)
        == (GameType_GAME_NORMAL as i32))
        && (!((*PlaybackGame_176_get_mut()) != 0))
    {
        (unsafe { srand_319(((unsafe { timeGetTime_293() }) as u32)) });
        (*Seed_144_get_mut()) =
            ((unsafe { rand_320() }) as i64);
    }
    if (((*CustomSeed_145_get_mut()) as i32) != (0)) {
        (*Seed_144_get_mut()) =
            ((*CustomSeed_145_get_mut()) as i64);
    }
    if ((*RecordGame_177_get_mut()) != 0) {
        if ((unsafe {
            CCFileClass::Open(
                &raw mut (*RecordFile_168_get_mut()),
                2,
            )
        }) != 0)
        {
            (unsafe { Save_Recording_Values_321() });
        } else {
            (*RecordGame_177_get_mut()) = (false as i32);
        }
    }
    (unsafe { srand_319(((*Seed_144_get_mut()) as u32)) });
    (*RandNumb_273_get_mut()) =
        ((*Seed_144_get_mut()) as i32);
    (*SimRandIndex_304_get_mut()) = 0;
    if !(gameloaded) {
        if (*Debug_Map_130_get_mut()) {
            (unsafe {
                Set_Scenario_Name_290(
                    (*ScenarioName_172_get_mut()).as_mut_ptr(),
                    (*Scenario_171_get_mut()),
                    (*ScenPlayer_169_get_mut()),
                    (*ScenDir_170_get_mut()),
                    ScenarioVarType_SCEN_VAR_A,
                )
            });
        } else {
            (unsafe {
                Set_Scenario_Name_290(
                    (*ScenarioName_172_get_mut()).as_mut_ptr(),
                    (*Scenario_171_get_mut()),
                    (*ScenPlayer_169_get_mut()),
                    (*ScenDir_170_get_mut()),
                    ScenarioVarType_SCEN_VAR_NONE,
                )
            });
        }
        (unsafe { Hide_Mouse_236() });
        if ((selection) != (anon_316_SEL_START_NEW_GAME as i32)) {
            (unsafe {
                Fade_Palette_To_281(
                    (*BlackPalette_29_get_mut()),
                    ((60) / (4)),
                    Some(Call_Back_238),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_37_get_mut()),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*VisiblePage_36_get_mut()),
                )
            });
        }
        (unsafe { Show_Mouse_237() });
        (*Special_66_get_mut()).IsFromInstall = 0_u32;
        (unsafe { CCDebugString_279(c"C&C95 - Starting scenario.\n".as_ptr()) });
        if !(unsafe {
            Start_Scenario_254(
                ((*ScenarioName_172_get_mut()).as_mut_ptr())
                    .cast_const(),
            )
        }) {
            return (false);
        }
        (unsafe { CCDebugString_279(c"C&C95 - Scenario started OK.\n".as_ptr()) });
    }
    (unsafe { CCDebugString_279(c"C&C95 - Initialising message system.\n".as_ptr()) });
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw const (*SeenBuff_38_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    (unsafe {
        let _x: i32 = (*Map_73_get_mut()).TacPixelX;
        let _y: i32 = (*Map_73_get_mut()).TacPixelY;
        MessageListStub::Init_1(
            &raw mut (*Messages_222_get_mut()),
            _x,
            _y,
            6,
            120,
            (((6) * (factor)) + (1)),
        )
    });
    (unsafe { CCDebugString_279(c"C&C95 - About to call Call_Back.\n".as_ptr()) });
    (unsafe { Call_Back_238() });
    (unsafe { Hide_Mouse_236() });
    (unsafe { Hide_Mouse_236() });
    (unsafe { Hide_Mouse_236() });
    (unsafe { Hide_Mouse_236() });
    (unsafe {
        WWMouseStub::Erase_Mouse(
            &raw mut (*(*WWMouse_117_get_mut())),
            (&raw mut (*HidPage_34_get_mut())
                as *mut GraphicBufferClass),
            true,
        )
    });
    (unsafe {
        Fade_Palette_To_281(
            (*BlackPalette_29_get_mut()),
            ((60) / (4)),
            Some(Call_Back_238),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_37_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_36_get_mut()),
        )
    });
    (unsafe {
        Set_Logic_Page_291(&mut (*SeenBuff_38_get_mut()))
    });
    (unsafe {
        DisplayClass::Flag_To_Redraw(
            &raw mut (*Map_73_get_mut()),
        )
    });
    (unsafe { Call_Back_238() });
    (unsafe {
        DisplayClass::Render(&raw mut (*Map_73_get_mut()))
    });
    if (*Debug_Map_130_get_mut()) {
        'loop_: while ((unsafe { Get_Mouse_State_265() }) > (1)) {
            (unsafe { Show_Mouse_237() });
        }
    }
    return (true);
}
pub type anon_316 = i32;
pub const anon_316_SEL_TIMEOUT: anon_316 = -1;
pub const anon_316_SEL_START_NEW_GAME: anon_316 = 0;
pub const anon_316_SEL_INTERNET: anon_316 = 1;
pub const anon_316_SEL_LOAD_MISSION: anon_316 = 2;
pub const anon_316_SEL_MULTIPLAYER_GAME: anon_316 = 3;
pub const anon_316_SEL_INTRO: anon_316 = 4;
pub const anon_316_SEL_EXIT: anon_316 = 5;
pub const anon_316_SEL_FAME: anon_316 = 6;
pub const anon_316_SEL_NONE: anon_316 = 7;
pub unsafe fn Play_Intro_311(mut for_real: bool) {
    return;
    let mut playright: bool =
        (!(unsafe { Key_Down_299(4113) })) || (!(unsafe { Key_Down_299(4113) }));
    (unsafe { Keyboard::Clear() });
    if for_real {
        (unsafe { Hide_Mouse_236() });
        (unsafe { Play_Movie_289(c"LOGO".as_ptr(), ThemeType_THEME_NONE, false) });
        (unsafe { Show_Mouse_237() });
    } else {
        if !(*Debug_Flag_132_get_mut()) {
            (*_counter_322_get_mut()) = 0;
        } else {
            if playright {
                (*_counter_322_get_mut()).postfix_inc();
            }
            if ((*_counter_322_get_mut()) == (-1_i32)) {
                (*_counter_322_get_mut()) = 0;
            }
        }
        (unsafe { Hide_Mouse_236() });
        (unsafe {
            Play_Movie_289(
                ((*_names_323_get_mut())
                    [(*_counter_322_get_mut()) as usize])
                    .cast_const(),
                ThemeType_THEME_NONE,
                false,
            )
        });
        (unsafe { Show_Mouse_237() });
        if !(!((*_names_323_get_mut())
            [(*_counter_322_get_mut()) as usize])
            .is_null())
        {
            (*_counter_322_get_mut()) = -1_i32;
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _counter_322_SyncCell<T>(T);
impl<T> std::ops::Deref for _counter_322_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _counter_322_SyncCell<T> {}
unsafe impl<T> Send for _counter_322_SyncCell<T> {}

unsafe fn __static_init__counter_322() -> _counter_322_SyncCell<i32> {
    _counter_322_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static _counter_322: std::sync::OnceLock<_counter_322_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _counter_322_get() -> &'static i32 {
    &_counter_322.get_or_init(|| unsafe { __static_init__counter_322() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _counter_322_get_mut() -> &'static mut i32 {
    let cell = _counter_322.get_or_init(|| unsafe { __static_init__counter_322() });
    &mut (*(cell as *const _counter_322_SyncCell<i32> as *mut _counter_322_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _names_323_SyncCell<T>(T);
impl<T> std::ops::Deref for _names_323_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _names_323_SyncCell<T> {}
unsafe impl<T> Send for _names_323_SyncCell<T> {}

unsafe fn __static_init__names_323() -> _names_323_SyncCell<[*mut c_char; 102]> {
    _names_323_SyncCell(unsafe { 
        [
            (c"INTRO2".as_ptr()).cast_mut(),
            (c"GDIEND1".as_ptr()).cast_mut(),
            (c"GDIEND2".as_ptr()).cast_mut(),
            (c"GDIFINA".as_ptr()).cast_mut(),
            (c"GDIFINB".as_ptr()).cast_mut(),
            (c"AIRSTRK".as_ptr()).cast_mut(),
            (c"AKIRA".as_ptr()).cast_mut(),
            (c"BANNER".as_ptr()).cast_mut(),
            (c"BCANYON".as_ptr()).cast_mut(),
            (c"BKGROUND".as_ptr()).cast_mut(),
            (c"BOMBAWAY".as_ptr()).cast_mut(),
            (c"BOMBFLEE".as_ptr()).cast_mut(),
            (c"BURDET1".as_ptr()).cast_mut(),
            (c"BURDET2".as_ptr()).cast_mut(),
            (c"CC2TEASE".as_ptr()).cast_mut(),
            (c"CONSYARD".as_ptr()).cast_mut(),
            (c"DESFLEES".as_ptr()).cast_mut(),
            (c"DESKILL".as_ptr()).cast_mut(),
            (c"DESOLAT".as_ptr()).cast_mut(),
            (c"DESSWEEP".as_ptr()).cast_mut(),
            (c"FLAG".as_ptr()).cast_mut(),
            (c"FLYY".as_ptr()).cast_mut(),
            (c"FORESTKL".as_ptr()).cast_mut(),
            (c"GAMEOVER".as_ptr()).cast_mut(),
            (c"GDI1".as_ptr()).cast_mut(),
            (c"GDI10".as_ptr()).cast_mut(),
            (c"GDI11".as_ptr()).cast_mut(),
            (c"GDI12".as_ptr()).cast_mut(),
            (c"GDI13".as_ptr()).cast_mut(),
            (c"GDI14".as_ptr()).cast_mut(),
            (c"GDI15".as_ptr()).cast_mut(),
            (c"GDI2".as_ptr()).cast_mut(),
            (c"GDI3".as_ptr()).cast_mut(),
            (c"GDI3LOSE".as_ptr()).cast_mut(),
            (c"GDI4A".as_ptr()).cast_mut(),
            (c"GDI4B".as_ptr()).cast_mut(),
            (c"GDI5".as_ptr()).cast_mut(),
            (c"GDI6".as_ptr()).cast_mut(),
            (c"GDI7".as_ptr()).cast_mut(),
            (c"GDI8A".as_ptr()).cast_mut(),
            (c"GDI8B".as_ptr()).cast_mut(),
            (c"GDI9".as_ptr()).cast_mut(),
            (c"GDILOSE".as_ptr()).cast_mut(),
            (c"GUNBOAT".as_ptr()).cast_mut(),
            (c"HELLVALY".as_ptr()).cast_mut(),
            (c"INSITES".as_ptr()).cast_mut(),
            (c"KANEPRE".as_ptr()).cast_mut(),
            (c"LANDING".as_ptr()).cast_mut(),
            (c"LOGO".as_ptr()).cast_mut(),
            (c"NAPALM".as_ptr()).cast_mut(),
            (c"NITEJUMP".as_ptr()).cast_mut(),
            (c"NOD1".as_ptr()).cast_mut(),
            (c"NOD10A".as_ptr()).cast_mut(),
            (c"NOD10B".as_ptr()).cast_mut(),
            (c"NOD11".as_ptr()).cast_mut(),
            (c"NOD12".as_ptr()).cast_mut(),
            (c"NOD13".as_ptr()).cast_mut(),
            (c"NOD1PRE".as_ptr()).cast_mut(),
            (c"NOD2".as_ptr()).cast_mut(),
            (c"NOD3".as_ptr()).cast_mut(),
            (c"NOD4A".as_ptr()).cast_mut(),
            (c"NOD4B".as_ptr()).cast_mut(),
            (c"NOD5".as_ptr()).cast_mut(),
            (c"NOD6".as_ptr()).cast_mut(),
            (c"NOD7A".as_ptr()).cast_mut(),
            (c"NOD7B".as_ptr()).cast_mut(),
            (c"NOD8".as_ptr()).cast_mut(),
            (c"NOD9".as_ptr()).cast_mut(),
            (c"NODEND1".as_ptr()).cast_mut(),
            (c"NODEND2".as_ptr()).cast_mut(),
            (c"NODEND3".as_ptr()).cast_mut(),
            (c"NODEND4".as_ptr()).cast_mut(),
            (c"NODFINAL".as_ptr()).cast_mut(),
            (c"NODFLEES".as_ptr()).cast_mut(),
            (c"NODLOSE".as_ptr()).cast_mut(),
            (c"NODSWEEP".as_ptr()).cast_mut(),
            (c"NUKE".as_ptr()).cast_mut(),
            (c"OBEL".as_ptr()).cast_mut(),
            (c"PARATROP".as_ptr()).cast_mut(),
            (c"PINTLE".as_ptr()).cast_mut(),
            (c"PLANECRA".as_ptr()).cast_mut(),
            (c"PODIUM".as_ptr()).cast_mut(),
            (c"REFINT".as_ptr()).cast_mut(),
            (c"RETRO".as_ptr()).cast_mut(),
            (c"SABOTAGE".as_ptr()).cast_mut(),
            (c"SAMDIE".as_ptr()).cast_mut(),
            (c"SAMSITE".as_ptr()).cast_mut(),
            (c"SEIGE".as_ptr()).cast_mut(),
            (c"SETHPRE".as_ptr()).cast_mut(),
            (c"SPYCRASH".as_ptr()).cast_mut(),
            (c"STEALTH".as_ptr()).cast_mut(),
            (c"SUNDIAL".as_ptr()).cast_mut(),
            (c"TANKGO".as_ptr()).cast_mut(),
            (c"TANKKILL".as_ptr()).cast_mut(),
            (c"TBRINFO1".as_ptr()).cast_mut(),
            (c"TBRINFO2".as_ptr()).cast_mut(),
            (c"TBRINFO3".as_ptr()).cast_mut(),
            (c"TIBERFX".as_ptr()).cast_mut(),
            (c"TRTKIL_D".as_ptr()).cast_mut(),
            (c"TURTKILL".as_ptr()).cast_mut(),
            (c"VISOR".as_ptr()).cast_mut(),
            std::ptr::null_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _names_323: std::sync::OnceLock<_names_323_SyncCell<[*mut c_char; 102]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _names_323_get() -> &'static [*mut c_char; 102] {
    &_names_323.get_or_init(|| unsafe { __static_init__names_323() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _names_323_get_mut() -> &'static mut [*mut c_char; 102] {
    let cell = _names_323.get_or_init(|| unsafe { __static_init__names_323() });
    &mut (*(cell as *const _names_323_SyncCell<[*mut c_char; 102]> as *mut _names_323_SyncCell<[*mut c_char; 102]>)).0
}
pub unsafe fn Anim_Init_310() {}
pub unsafe fn Parse_Command_Line_324(mut argc: i32, mut argv: *mut *mut c_char) -> bool {
    (*Scenario_171_get_mut()) = 1_u32;
    (*ScenPlayer_169_get_mut()) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*ScenDir_170_get_mut()) = ScenarioDirType_SCEN_DIR_EAST;
    (*Whom_146_get_mut()) = HousesType_HOUSE_GOOD;
    (unsafe {
        SpecialClass::Init(&raw mut (*Special_66_get_mut()))
    });
    (*Debug_Map_130_get_mut()) = false;
    (*Debug_Unshroud_131_get_mut()) = false;
    {
        let mut index: i32 = 1;
        'loop_: while ((index) < (argc)) {
            'for_body: {
                let mut string: *mut c_char = std::ptr::null_mut();
                let mut code: i32 = 0;
                let mut arg_string: [c_char; 512] = [(0 as c_char); 512];
                let mut str_len: i32 =
                    ((cnc_strlen((*argv.offset((index) as isize)).cast_const())) as i32);
                let mut src: *mut c_char = (*argv.offset((index) as isize));
                let mut dest: *mut c_char = arg_string.as_mut_ptr();
                {
                    let mut i: i32 = 0;
                    'loop__9: while ((i) < (str_len)) {
                        'for_body_3: {
                            if (((*src) as i32) == (('\"' as c_char) as i32)) {
                                src.postfix_inc();
                            } else {
                                (*dest.postfix_inc()) = (*src.postfix_inc());
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (*dest.postfix_inc()) = (0 as c_char);
                string = arg_string.as_mut_ptr();
                (unsafe { strupr_1(string) });
                if ((((unsafe { stricmp_3(c"/?".as_ptr(), (string).cast_const()) }) == (0))
                    || ((unsafe { stricmp_3(c"-?".as_ptr(), (string).cast_const()) }) == (0)))
                    || ((unsafe { stricmp_3(c"-h".as_ptr(), (string).cast_const()) }) == (0)))
                    || ((unsafe { stricmp_3(c"/h".as_ptr(), (string).cast_const()) }) == (0))
                {
                    cnc_puts(c"Command & Conquer (c) 1995, 1996 Westwood Studios\r\nParameters:\r\n  -DESTNET  = Specify Network Number of destination system\r\n              (Syntax: DESTNETxx.xx.xx.xx)\r\n  -SOCKET   = Network Socket ID (0 - 16383)\n  -STEALTH  = Hide multiplayer names (\"Boss mode\")\r\n  -MESSAGES = Allow messages from outside this game.\r\n  -o        = Enable compatability with version 1.07.\r\n\r\n" .as_ptr() ) ;
                    return (false);
                }
                let mut processed: bool = true;
                'switch: {
                    match { (unsafe { Obfuscate_325((string).cast_const()) }) } {
                        __v if __v == (1508472270 as i32) => {
                            (*Special_66_get_mut()).IsEasy =
                                (true as u32);
                            (*Special_66_get_mut())
                                .IsDifficult = (false as u32);
                            break 'switch;
                        }
                        __v if __v == (-1392599789_i32) => {
                            (*Special_66_get_mut()).IsEasy =
                                (false as u32);
                            (*Special_66_get_mut())
                                .IsDifficult = (true as u32);
                            break 'switch;
                        }
                        __v if __v == (298452411 as i32) => {
                            (*Special_66_get_mut())
                                .IsJurassic = (true as u32);
                            (*AreThingiesEnabled_116_get_mut()) = true;
                            break 'switch;
                        }
                        __v if __v == (-648255326_i32) => {
                            (*Special_66_get_mut())
                                .IsFromInstall = (true as u32);
                            break 'switch;
                        }
                        _ => {
                            processed = false;
                            break 'switch;
                        }
                    }
                };
                if processed {
                    break 'for_body;
                }
                if ((unsafe { stricmp_3((string).cast_const(), c"-O".as_ptr()) }) == (0))
                    || ((unsafe { stricmp_3((string).cast_const(), c"-0".as_ptr()) }) == (0))
                {
                    (*IsV107_217_get_mut()) = true;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-CD".as_ptr())).is_null() {
                    (unsafe {
                        CCFileClass::Set_Search_Drives(
                            (&mut (*string.offset((3) as isize)) as *mut c_char).cast_const(),
                        )
                    });
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-DESTNET".as_ptr())).is_null() {
                    let mut net: [u8; 4] = <[u8; 4]>::default();
                    let mut node: [u8; 6] = <[u8; 6]>::default();
                    let mut i: i32 = 0;
                    let mut p: *mut c_char =
                        (unsafe { strtok_326(string.offset((8) as isize), c".".as_ptr()) });
                    'loop__10: while !(p).is_null() {
                        let mut x: i32 = 0_i32;
                        (unsafe {
                            sscanf_327(
                                (p).cast_const(),
                                c"%x".as_ptr(),
                                Box::new([(&mut x as *mut i32).into()]),
                            )
                        });
                        if ((i) < (4)) {
                            net[(i) as usize] = ((x as c_char) as u8);
                        } else {
                            node[((i) - (4)) as usize] = ((x as c_char) as u8);
                        }
                        i.postfix_inc();
                        p = (unsafe { strtok_326(std::ptr::null_mut(), c".".as_ptr()) });
                    }
                    if ((i) >= (4)) {
                        (*IsBridge_218_get_mut()) = 1;
                        {
                            let mut __tmp_21 = { (node.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_21 as *mut u8;
                            for offset in 0..6_usize {
                                *byte_0.offset(offset as isize) = 255 as u8;
                            }
                            __tmp_21
                        };
                        (*BridgeNet_221_get_mut()) = {
                            let mut __v: IPXAddressClass = std::mem::zeroed();
                            IPXAddressClass::construct_1(
                                &raw mut __v,
                                net.as_mut_ptr(),
                                node.as_mut_ptr(),
                            );
                            __v
                        };
                    }
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-SOCKET".as_ptr())).is_null() {
                    let mut socket: u16 = 0_u16;
                    socket = ((unsafe {
                        cnc_atoi(
                            (string.offset((cnc_strlen(c"SOCKET".as_ptr())) as isize))
                                .cast_const(),
                        )
                    }) as u16);
                    socket = ((socket as i32) + 16384) as u16;
                    if ((socket as i32) >= (16384)) && ((socket as i32) < (32768)) {
                        (unsafe {
                            IpxClass::Set_Socket(
                                &raw mut (*Ipx_79_get_mut()),
                                socket,
                            )
                        });
                    }
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-STEALTH".as_ptr())).is_null() {
                    (*NetStealth_123_get_mut()) = true;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-MESSAGES".as_ptr())).is_null() {
                    (*NetProtect_219_get_mut()) = false;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-ATTRACT".as_ptr())).is_null() {
                    (*AllowAttract_178_get_mut()) =
                        (true as i32);
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-480".as_ptr())).is_null() {
                    (*ScreenHeight_40_get_mut()) = 480;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-WCHAT".as_ptr())).is_null() {
                    (*SpawnedFromWChat_154_get_mut()) = true;
                }
                if !(cnc_strstr(string, c"-MMX".as_ptr())).is_null() {
                    (*MMXAvailable_220_get_mut()) = true;
                    break 'for_body;
                }
                if ((unsafe {
                    strnicmp_4(
                        (string).cast_const(),
                        c"-X".as_ptr(),
                        cnc_strlen(c"-O".as_ptr()),
                    )
                }) == (0))
                {
                    string = (string).wrapping_add(cnc_strlen(c"-X".as_ptr()) as usize);
                    'loop__11: while ((*string) != 0) {
                        let mut code: c_char = (*string.postfix_inc());
                        'switch: {
                            match {
                                {
                                    let mut __tmp_22 = { (code as i32) };
                                    if (0..=255).contains(&__tmp_22) {
                                        (__tmp_22 as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_22
                                    }
                                }
                            } {
                                __v if __v == (('Q' as c_char) as i32) => {
                                    (*Debug_Quiet_133_get_mut()) = true;
                                    break 'switch;
                                }
                                _ => {
                                    cnc_puts(c"Invalid option switch.\n".as_ptr());
                                    return (false);
                                }
                            }
                        };
                    }
                    if ((*Special_66_get_mut()).IsMonoEnabled
                        != 0)
                    {
                        (unsafe { MonoClass::Enable() });
                    }
                    break 'for_body;
                }
            }
            index.postfix_inc();
        }
    }
    return (true);
}
pub unsafe fn Version_Number_318() -> i32 {
    (unsafe {
        cnc_sprintf(
            (*VersionText_181_get_mut()).as_mut_ptr(),
            c".07".as_ptr(),
            Box::new([]),
        )
    });
    let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut file, c"VERSION.TXT".as_ptr());
    let mut version: [c_char; 16] = [(0 as c_char); 16];
    {
        let mut __tmp_23 = { (version.as_mut_ptr() as *mut c_void) };
        let mut byte_0 = __tmp_23 as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_23
    };
    if ((unsafe { RawFileClass::Is_Available(&raw mut file) }) != 0) {
        (unsafe {
            let _buffer: *mut c_void = (version.as_mut_ptr() as *mut c_void);
            let _size: i64 = (::std::mem::size_of::<[c_char; 16]>() as i64);
            RawFileClass::Read(&raw mut file, _buffer, _size)
        });
    }
    (unsafe {
        let ___dest: *mut c_char =
            (*VersionText_181_get_mut()).as_mut_ptr();
        let ___n: usize = (((::std::mem::size_of::<[c_char; 16]>() as u64).wrapping_sub(
            (cnc_strlen(
                ((*VersionText_181_get_mut()).as_mut_ptr())
                    .cast_const(),
            ) as u64),
        ))
        .wrapping_sub(1_u64) as usize);
        cnc_strncat(___dest, (version.as_mut_ptr()).cast_const(), ___n)
    });
    return (1);
}
pub unsafe fn Save_Recording_Values_321() {
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*GameToPlay_173_get_mut())
                as *mut GameType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<GameType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*ModemGameToPlay_174_get_mut())
                as *mut ModemGameType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<ModemGameType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void = ((&raw mut (*BuildLevel_143_get_mut()) as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((*MPlayerName_184_get_mut()).as_mut_ptr()
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<[c_char; 12]>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerPrefColor_188_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerColorIdx_189_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerHouse_190_get_mut())
                as *mut HousesType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerLocalID_191_get_mut())
                as *mut u8) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<u8>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerCount_192_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerBases_193_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerCredits_194_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerTiberium_195_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerGoodies_196_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerGhosts_197_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*MPlayerUnitCount_199_get_mut())
                as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((*MPlayerID_202_get_mut()).as_mut_ptr()
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<[u8; 6]>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((*MPlayerHouses_203_get_mut()).as_mut_ptr()
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<[HousesType; 6]>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Seed_144_get_mut()) as *mut i64)
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i64>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Scenario_171_get_mut()) as *mut u32)
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<u32>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*ScenPlayer_169_get_mut())
                as *mut ScenarioPlayerType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<ScenarioPlayerType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*ScenDir_170_get_mut())
                as *mut ScenarioDirType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<ScenarioDirType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Whom_146_get_mut())
                as *mut HousesType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            ((&raw mut (*Special_66_get_mut())
                as *mut SpecialClass) as *const c_void),
            (::std::mem::size_of::<SpecialClass>() as i64),
        )
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            ((&raw mut (*Options_68_get_mut())
                as *mut GameOptionsClass) as *const c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i64),
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*FrameSendRate_179_get_mut())
                as *mut u64) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<u64>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*CommProtocol_175_get_mut())
                as *mut CommProtocolType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<CommProtocolType>() as i64);
        CCFileClass::Write(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    if ((*SuperRecord_122_get_mut()) != 0) {
        (unsafe {
            CCFileClass::Close(
                &raw mut (*RecordFile_168_get_mut()),
            )
        });
    }
}
pub unsafe fn Load_Recording_Values_317() {
    (unsafe { Read_MultiPlayer_Settings_297() });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*GameToPlay_173_get_mut())
                as *mut GameType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<GameType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*ModemGameToPlay_174_get_mut())
                as *mut ModemGameType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<ModemGameType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void = ((&raw mut (*BuildLevel_143_get_mut()) as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((*MPlayerName_184_get_mut()).as_mut_ptr()
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<[c_char; 12]>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerPrefColor_188_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerColorIdx_189_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerHouse_190_get_mut())
                as *mut HousesType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerLocalID_191_get_mut())
                as *mut u8) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<u8>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerCount_192_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerBases_193_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerCredits_194_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerTiberium_195_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerGoodies_196_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerGhosts_197_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*MPlayerUnitCount_199_get_mut())
                as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((*MPlayerID_202_get_mut()).as_mut_ptr()
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<[u8; 6]>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((*MPlayerHouses_203_get_mut()).as_mut_ptr()
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<[HousesType; 6]>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Seed_144_get_mut()) as *mut i64)
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i64>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Scenario_171_get_mut()) as *mut u32)
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<u32>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*ScenPlayer_169_get_mut())
                as *mut ScenarioPlayerType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<ScenarioPlayerType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*ScenDir_170_get_mut())
                as *mut ScenarioDirType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<ScenarioDirType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Whom_146_get_mut())
                as *mut HousesType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            ((&raw mut (*Special_66_get_mut())
                as *mut SpecialClass) as *mut c_void),
            (::std::mem::size_of::<SpecialClass>() as i64),
        )
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            ((&raw mut (*Options_68_get_mut())
                as *mut GameOptionsClass) as *mut c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i64),
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*FrameSendRate_179_get_mut())
                as *mut u64) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<u64>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*CommProtocol_175_get_mut())
                as *mut CommProtocolType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<CommProtocolType>() as i64);
        CCFileClass::Read(
            &raw mut (*RecordFile_168_get_mut()),
            _buffer,
            _size,
        )
    });
}
pub unsafe fn Obfuscate_325(mut string: *const c_char) -> i32 {
    let mut buffer: [c_char; 1024] = [(0 as c_char); 1024];
    if !(!(string).is_null()) {
        return (0);
    }
    {
        let mut __tmp_24 = { (buffer.as_mut_ptr() as *mut c_void) };
        let mut byte_0 = __tmp_24 as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 1024]>() {
            *byte_0.offset(offset as isize) = ((b'\xa5' as c_char) as i32) as u8;
        }
        __tmp_24
    };
    (unsafe {
        let ___dest: *mut c_char = buffer.as_mut_ptr();
        let ___n: usize = ::std::mem::size_of::<[c_char; 1024]>();
        cnc_strncpy(___dest, string, ___n)
    });
    buffer[((::std::mem::size_of::<[c_char; 1024]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
    let mut length: i32 = ((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i32);
    (unsafe { strupr_1(buffer.as_mut_ptr()) });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            if !((unsafe { isgraph_330((buffer[(index) as usize] as i32)) }) != 0) {
                buffer[(index) as usize] =
                    (((('A' as c_char) as i32) + ((index) % (26))) as c_char);
            }
        }
        index.postfix_inc();
    }
    if ((length) < (16)) || (((length) & (3)) != 0) {
        let mut maxlen: i32 = 16;
        if ((((length) + (3)) & (252)) > (maxlen)) {
            maxlen = (((length) + (3)) & (252));
        }
        index = length;
        'loop_: while ((index) < (maxlen)) {
            'for_body: {
                buffer[(index) as usize] = (((('A' as c_char) as i32)
                    + ((((('?' as c_char) as i32)
                        ^ (buffer[((index) - (length)) as usize] as i32))
                        + (index))
                        % (26))) as c_char);
            }
            index.postfix_inc();
        }
        length = index;
        buffer[(length) as usize] = ('\0' as c_char);
    }
    let mut code: i32 =
        (unsafe { Calculate_CRC_303((buffer.as_mut_ptr() as *mut c_void), length) });
    let mut copy: i32 = code;
    (unsafe { strrev_2(buffer.as_mut_ptr()) });
    code ^= (unsafe { Calculate_CRC_303((buffer.as_mut_ptr() as *mut c_void), length) });
    code = ((code) ^ (copy));
    (unsafe { strrev_2(buffer.as_mut_ptr()) });
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            code ^= ((buffer[(index) as usize] as u8) as i32);
            let mut temp: u8 = (code as u8);
            buffer[(index) as usize] =
                ((buffer[(index) as usize] as i32) ^ (temp as i32)) as c_char;
            code >>= 8;
            code |= ((temp as i32) << (24));
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            buffer[(index) as usize] = ((buffer[(index) as usize] as i32)
                | ((*_addbits_332_get_mut())[((index
                    as usize)
                    .wrapping_rem(
                        (((::std::mem::size_of::<[u8; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<u8>() as usize)))
                            as usize),
                    ))] as i32)) as c_char;
            buffer[(index) as usize] = ((buffer[(index) as usize] as i32)
                & !((*_lossbits_331_get_mut())[((index
                    as usize)
                    .wrapping_rem(
                        (((::std::mem::size_of::<[u8; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<u8>() as usize)))
                            as usize),
                    ))] as i32)) as c_char;
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            let mut key1: i16 = (buffer[(index) as usize] as i16);
            let mut key2: i16 = (buffer[((index) + (1)) as usize] as i16);
            let mut key3: i16 = (buffer[((index) + (2)) as usize] as i16);
            let mut key4: i16 = (buffer[((index) + (3)) as usize] as i16);
            let mut val1: i16 = key1;
            let mut val2: i16 = key2;
            let mut val3: i16 = key3;
            let mut val4: i16 = key4;
            val1 = ((val1 as i32) * (key1 as i32)) as i16;
            val2 = ((val2 as i32) + (key2 as i32)) as i16;
            val3 = ((val3 as i32) + (key3 as i32)) as i16;
            val4 = ((val4 as i32) * (key4 as i32)) as i16;
            let mut s3: i16 = val3;
            val3 = ((val3 as i32) ^ (val1 as i32)) as i16;
            val3 = ((val3 as i32) * (key1 as i32)) as i16;
            let mut s2: i16 = val2;
            val2 = ((val2 as i32) ^ (val4 as i32)) as i16;
            val2 = ((val2 as i32) + (val3 as i32)) as i16;
            val2 = ((val2 as i32) * (key3 as i32)) as i16;
            val3 = ((val3 as i32) + (val2 as i32)) as i16;
            val1 = ((val1 as i32) ^ (val2 as i32)) as i16;
            val4 = ((val4 as i32) ^ (val3 as i32)) as i16;
            val2 = ((val2 as i32) ^ (s3 as i32)) as i16;
            val3 = ((val3 as i32) ^ (s2 as i32)) as i16;
            buffer[(index) as usize] = (val1 as c_char);
            buffer[((index) + (1)) as usize] = (val2 as c_char);
            buffer[((index) + (2)) as usize] = (val3 as c_char);
            buffer[((index) + (3)) as usize] = (val4 as c_char);
        }
        index += 4;
    }
    code = (unsafe { Calculate_CRC_303((buffer.as_mut_ptr() as *mut c_void), length) });
    return (code);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lossbits_331_SyncCell<T>(T);
impl<T> std::ops::Deref for _lossbits_331_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lossbits_331_SyncCell<T> {}
unsafe impl<T> Send for _lossbits_331_SyncCell<T> {}

unsafe fn __static_init__lossbits_331() -> _lossbits_331_SyncCell<[u8; 8]> {
    _lossbits_331_SyncCell(unsafe {  [0_u8, 8_u8, 0_u8, 32_u8, 0_u8, 4_u8, 16_u8, 0_u8] 
    })
}

/// The static, initialised exactly once.
pub static _lossbits_331: std::sync::OnceLock<_lossbits_331_SyncCell<[u8; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lossbits_331_get() -> &'static [u8; 8] {
    &_lossbits_331.get_or_init(|| unsafe { __static_init__lossbits_331() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lossbits_331_get_mut() -> &'static mut [u8; 8] {
    let cell = _lossbits_331.get_or_init(|| unsafe { __static_init__lossbits_331() });
    &mut (*(cell as *const _lossbits_331_SyncCell<[u8; 8]> as *mut _lossbits_331_SyncCell<[u8; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _addbits_332_SyncCell<T>(T);
impl<T> std::ops::Deref for _addbits_332_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _addbits_332_SyncCell<T> {}
unsafe impl<T> Send for _addbits_332_SyncCell<T> {}

unsafe fn __static_init__addbits_332() -> _addbits_332_SyncCell<[u8; 8]> {
    _addbits_332_SyncCell(unsafe {  [16_u8, 0_u8, 0_u8, 128_u8, 64_u8, 0_u8, 0_u8, 4_u8] 
    })
}

/// The static, initialised exactly once.
pub static _addbits_332: std::sync::OnceLock<_addbits_332_SyncCell<[u8; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _addbits_332_get() -> &'static [u8; 8] {
    &_addbits_332.get_or_init(|| unsafe { __static_init__addbits_332() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _addbits_332_get_mut() -> &'static mut [u8; 8] {
    let cell = _addbits_332.get_or_init(|| unsafe { __static_init__addbits_332() });
    &mut (*(cell as *const _addbits_332_SyncCell<[u8; 8]> as *mut _addbits_332_SyncCell<[u8; 8]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *STRUCT_COUNT_11_get();
    *AIRCRAFT_COUNT_12_get();
    *INFANTRY_COUNT_13_get();
    *BULLET_COUNT_14_get();
    *ANIM_COUNT_15_get();
    *UNIT_COUNT_16_get();
    *VESSEL_COUNT_17_get();
    *TEMPLATE_COUNT_18_get();
    *TERRAIN_COUNT_19_get();
    *OVERLAY_COUNT_20_get();
    *SMUDGE_COUNT_21_get();
    *StubRecord_22_get();
    *ColorRemaps_24_get();
    *GreyScheme_25_get();
    *MetalScheme_26_get();
    *CCPalette_27_get();
    *WhitePalette_28_get();
    *BlackPalette_29_get();
    *GamePalette_30_get();
    *OriginalPalette_31_get();
    *Palette_32_get();
    *CurrentPalette_33_get();
    *HidPage_34_get();
    *SeenPage_35_get();
    *VisiblePage_36_get();
    *HiddenPage_37_get();
    *SeenBuff_38_get();
    *SysMemPage_39_get();
    *ScreenHeight_40_get();
    *CurrentCD_41_get();
    *TheaterBuffer_42_get();
    *SpeechBuffer_43_get();
    *SpeechRecord_44_get();
    *TutorialText_45_get();
    *SystemStrings_46_get();
    *DebugStrings_47_get();
    *NameOverride_48_get();
    *NameIDOverride_49_get();
    *RuleINI_51_get();
    *AftermathINI_52_get();
    *FastKey_53_get();
    *SlowKey_54_get();
    *MainMix_60_get();
    *ConquerMix_61_get();
    *GeneralMix_62_get();
    *MoviesMix_63_get();
    *ScoreMix_64_get();
    *Theme_65_get();
    *Special_66_get();
    *Rule_67_get();
    *Options_68_get();
    *PlanetWestwoodIPAddress_69_get();
    *PlanetWestwoodIsHost_70_get();
    *Session_71_get();
    *Scen_72_get();
    *Map_73_get();
    *Logic_74_get();
    *DoList_75_get();
    *OutList_76_get();
    *DDEServer_77_get();
    *Winsock_78_get();
    *Ipx_79_get();
    *Kbd_80_get();
    *SchemePtr_81_get();
    *ChronalVortex_82_get();
    *HouseTypes_83_get();
    *BuildingTypes_84_get();
    *AircraftTypes_85_get();
    *InfantryTypes_86_get();
    *BulletTypes_87_get();
    *AnimTypes_88_get();
    *UnitTypes_89_get();
    *VesselTypes_90_get();
    *TemplateTypes_91_get();
    *TerrainTypes_92_get();
    *OverlayTypes_93_get();
    *SmudgeTypes_94_get();
    *Aircraft_95_get();
    *Anims_96_get();
    *Buildings_97_get();
    *Bullets_98_get();
    *Factories_99_get();
    *Houses_100_get();
    *Infantry_101_get();
    *Overlays_102_get();
    *Smudges_103_get();
    *Teams_104_get();
    *TeamTypes_105_get();
    *Templates_106_get();
    *Terrains_107_get();
    *Triggers_108_get();
    *TriggerTypes_109_get();
    *Vessels_110_get();
    *Units_111_get();
    *CryptRandom_112_get();
    *GameActive_129_get();
    *Debug_Map_130_get();
    *Debug_Unshroud_131_get();
    *Debug_Flag_132_get();
    *Debug_Quiet_133_get();
    *Debug_Playtest_134_get();
    *RunningAsDLL_135_get();
    *RunningFromEditor_136_get();
    *MouseInstalled_137_get();
    *Frame_138_get();
    *PlayerWins_139_get();
    *PlayerLoses_140_get();
    *IsTanyaDead_141_get();
    *SaveTanya_142_get();
    *BuildLevel_143_get();
    *Seed_144_get();
    *CustomSeed_145_get();
    *Whom_146_get();
    *AntsEnabled_147_get();
    *NewUnitsEnabled_148_get();
    *SecretUnitsEnabled_149_get();
    *bAftermathMultiplayer_150_get();
    *RequiredCD_151_get();
    *ScoresPresent_152_get();
    *SampleType_153_get();
    *SpawnedFromWChat_154_get();
    *Metal12FontPtr_155_get();
    *MapFontPtr_156_get();
    *Font6Ptr_157_get();
    *GradFont6Ptr_158_get();
    *EditorFont_159_get();
    *Font8Ptr_160_get();
    *FontPtr_161_get();
    *Font3Ptr_162_get();
    *ScoreFontPtr_163_get();
    *FontLEDPtr_164_get();
    *VCRFontPtr_165_get();
    *TypeFontPtr_166_get();
    *MainWindow_113_get();
    *ShowCommand_114_get();
    *HKEY_LOCAL_MACHINE_115_get();
    *PlayCodes_56_get();
    *CheatCodes_57_get();
    *EditorCodes_58_get();
    *Keys_55_get();
    *NewMaxAheadFrame1_126_get();
    *NewMaxAheadFrame2_127_get();
    *Server_128_get();
    *UnitBuildPenalty_272_get();
    *RandNumb_273_get();
    *RecordFile_168_get();
    *AllSurfaces_167_get();
    *ScenPlayer_169_get();
    *ScenDir_170_get();
    *Scenario_171_get();
    *ScenarioName_172_get();
    *GameToPlay_173_get();
    *ModemGameToPlay_174_get();
    *CommProtocol_175_get();
    *PlaybackGame_176_get();
    *RecordGame_177_get();
    *AllowAttract_178_get();
    *FrameSendRate_179_get();
    *MPlayerMaxAhead_180_get();
    *VersionText_181_get();
    *Green12FontPtr_182_get();
    *Green12GradFontPtr_183_get();
    *MPlayerName_184_get();
    *MPlayerGColors_185_get();
    *MPlayerTColors_186_get();
    *MPlayerMax_187_get();
    *MPlayerPrefColor_188_get();
    *MPlayerColorIdx_189_get();
    *MPlayerHouse_190_get();
    *MPlayerLocalID_191_get();
    *MPlayerCount_192_get();
    *MPlayerBases_193_get();
    *MPlayerCredits_194_get();
    *MPlayerTiberium_195_get();
    *MPlayerGoodies_196_get();
    *MPlayerGhosts_197_get();
    *MPlayerSolo_198_get();
    *MPlayerUnitCount_199_get();
    *MPlayerCountMin_200_get();
    *MPlayerCountMax_201_get();
    *MPlayerID_202_get();
    *MPlayerHouses_203_get();
    *MPlayerNames_204_get();
    *MPlayerGameName_205_get();
    *MPlayerBlitz_206_get();
    *MPlayerObiWan_207_get();
    *MPlayerScore_208_get();
    *MPlayerGamesPlayed_209_get();
    *MPlayerNumScores_210_get();
    *MPlayerWinner_211_get();
    *MPlayerCurGame_212_get();
    *WWMouse_117_get();
    *Waypoint_118_get();
    *_ShapeBuffer_119_get();
    *_ShapeBufferSize_120_get();
    *ScenarioInit_121_get();
    *SuperRecord_122_get();
    *NetStealth_123_get();
    *ProcessTicks_124_get();
    *ProcessFrames_125_get();
    *AreThingiesEnabled_116_get();
    *GameInFocus_213_get();
    *BreakoutAllowed_214_get();
    *DesiredFrameRate_215_get();
    *CarryOverMoney_216_get();
    *IsV107_217_get();
    *IsBridge_218_get();
    *NetProtect_219_get();
    *MMXAvailable_220_get();
    *BridgeNet_221_get();
    *Messages_222_get();
    *SimRandIndex_304_get();
    *hCCLibrary_305_get();
}
