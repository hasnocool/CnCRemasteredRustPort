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
pub const ThemeType_THEME_BOG: ThemeType = 31;
pub const ThemeType_THEME_FLOAT_V2: ThemeType = 32;
pub const ThemeType_THEME_GLOOM: ThemeType = 33;
pub const ThemeType_THEME_GRNDWIRE: ThemeType = 34;
pub const ThemeType_THEME_RPT: ThemeType = 35;
pub const ThemeType_THEME_SEARCH: ThemeType = 36;
pub const ThemeType_THEME_TRACTION: ThemeType = 37;
pub const ThemeType_THEME_WASTELND: ThemeType = 38;
pub const ThemeType_THEME_COUNT: ThemeType = 39;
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
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub unsafe fn Set_Search_Drives(mut drives: *const c_char) -> i32 {
        return 0;
    }
pub unsafe fn Is_There_Search_Drives() -> bool {
        return false;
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
        return (((*pool_57_get_mut())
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
struct pool_57_SyncCell<T>(T);
impl<T> std::ops::Deref for pool_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for pool_57_SyncCell<T> {}
unsafe impl<T> Send for pool_57_SyncCell<T> {}

unsafe fn __static_init_pool_57() -> pool_57_SyncCell<[u8; 4096]> {
    pool_57_SyncCell(unsafe {  [0_u8; 4096] 
    })
}

/// The static, initialised exactly once.
pub static pool_57: std::sync::OnceLock<pool_57_SyncCell<[u8; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn pool_57_get() -> &'static [u8; 4096] {
    &pool_57.get_or_init(|| unsafe { __static_init_pool_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn pool_57_get_mut() -> &'static mut [u8; 4096] {
    let cell = pool_57.get_or_init(|| unsafe { __static_init_pool_57() });
    &mut (*(cell as *const pool_57_SyncCell<[u8; 4096]> as *mut pool_57_SyncCell<[u8; 4096]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
impl ThemeClass {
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
                                        (*this).IsFromWChat = 0_u32;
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
    pub unsafe fn Init(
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
    pub unsafe fn Set(this: *mut Self, mut ticks: i32, mut start: bool) {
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
    pub ActivateCount: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub PendingObjectPtr: i32,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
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
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*SchemePtr_80_get_mut()) = scheme;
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
pub unsafe fn Stub_ResetRecord_156() {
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

unsafe fn __static_init_CCPalette_27() -> CCPalette_27_SyncCell<PaletteClass> {
    CCPalette_27_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CCPalette_27: std::sync::OnceLock<CCPalette_27_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_27_get() -> &'static PaletteClass {
    &CCPalette_27.get_or_init(|| unsafe { __static_init_CCPalette_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_27_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_27.get_or_init(|| unsafe { __static_init_CCPalette_27() });
    &mut (*(cell as *const CCPalette_27_SyncCell<PaletteClass> as *mut CCPalette_27_SyncCell<PaletteClass>)).0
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

unsafe fn __static_init_WhitePalette_28() -> WhitePalette_28_SyncCell<PaletteClass> {
    WhitePalette_28_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_28: std::sync::OnceLock<WhitePalette_28_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_28_get() -> &'static PaletteClass {
    &WhitePalette_28.get_or_init(|| unsafe { __static_init_WhitePalette_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_28_get_mut() -> &'static mut PaletteClass {
    let cell = WhitePalette_28.get_or_init(|| unsafe { __static_init_WhitePalette_28() });
    &mut (*(cell as *const WhitePalette_28_SyncCell<PaletteClass> as *mut WhitePalette_28_SyncCell<PaletteClass>)).0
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

unsafe fn __static_init_BlackPalette_29() -> BlackPalette_29_SyncCell<PaletteClass> {
    BlackPalette_29_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_29: std::sync::OnceLock<BlackPalette_29_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_29_get() -> &'static PaletteClass {
    &BlackPalette_29.get_or_init(|| unsafe { __static_init_BlackPalette_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_29_get_mut() -> &'static mut PaletteClass {
    let cell = BlackPalette_29.get_or_init(|| unsafe { __static_init_BlackPalette_29() });
    &mut (*(cell as *const BlackPalette_29_SyncCell<PaletteClass> as *mut BlackPalette_29_SyncCell<PaletteClass>)).0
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

unsafe fn __static_init_GamePalette_30() -> GamePalette_30_SyncCell<PaletteClass> {
    GamePalette_30_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_30: std::sync::OnceLock<GamePalette_30_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_30_get() -> &'static PaletteClass {
    &GamePalette_30.get_or_init(|| unsafe { __static_init_GamePalette_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_30_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_30.get_or_init(|| unsafe { __static_init_GamePalette_30() });
    &mut (*(cell as *const GamePalette_30_SyncCell<PaletteClass> as *mut GamePalette_30_SyncCell<PaletteClass>)).0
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

unsafe fn __static_init_OriginalPalette_31() -> OriginalPalette_31_SyncCell<PaletteClass> {
    OriginalPalette_31_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_31: std::sync::OnceLock<OriginalPalette_31_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_31_get() -> &'static PaletteClass {
    &OriginalPalette_31.get_or_init(|| unsafe { __static_init_OriginalPalette_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_31_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_31.get_or_init(|| unsafe { __static_init_OriginalPalette_31() });
    &mut (*(cell as *const OriginalPalette_31_SyncCell<PaletteClass> as *mut OriginalPalette_31_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_32_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_32_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_32_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_32() -> CurrentPalette_32_SyncCell<[u8; 768]> {
    CurrentPalette_32_SyncCell(unsafe {  [0_u8; 768] 
    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_32: std::sync::OnceLock<CurrentPalette_32_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_32_get() -> &'static [u8; 768] {
    &CurrentPalette_32.get_or_init(|| unsafe { __static_init_CurrentPalette_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_32_get_mut() -> &'static mut [u8; 768] {
    let cell = CurrentPalette_32.get_or_init(|| unsafe { __static_init_CurrentPalette_32() });
    &mut (*(cell as *const CurrentPalette_32_SyncCell<[u8; 768]> as *mut CurrentPalette_32_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_33_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_33_SyncCell<T> {}
unsafe impl<T> Send for HidPage_33_SyncCell<T> {}

unsafe fn __static_init_HidPage_33() -> HidPage_33_SyncCell<GraphicBufferClass> {
    HidPage_33_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_33: std::sync::OnceLock<HidPage_33_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_33_get() -> &'static GraphicBufferClass {
    &HidPage_33.get_or_init(|| unsafe { __static_init_HidPage_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_33_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_33.get_or_init(|| unsafe { __static_init_HidPage_33() });
    &mut (*(cell as *const HidPage_33_SyncCell<GraphicBufferClass> as *mut HidPage_33_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_34_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_34_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_34_SyncCell<T> {}

unsafe fn __static_init_SeenPage_34() -> SeenPage_34_SyncCell<GraphicBufferClass> {
    SeenPage_34_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenPage_34: std::sync::OnceLock<SeenPage_34_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_34_get() -> &'static GraphicBufferClass {
    &SeenPage_34.get_or_init(|| unsafe { __static_init_SeenPage_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_34_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_34.get_or_init(|| unsafe { __static_init_SeenPage_34() });
    &mut (*(cell as *const SeenPage_34_SyncCell<GraphicBufferClass> as *mut SeenPage_34_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_35_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_35_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_35_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_35() -> VisiblePage_35_SyncCell<GraphicBufferClass> {
    VisiblePage_35_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_35: std::sync::OnceLock<VisiblePage_35_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_35_get() -> &'static GraphicBufferClass {
    &VisiblePage_35.get_or_init(|| unsafe { __static_init_VisiblePage_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_35_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_35.get_or_init(|| unsafe { __static_init_VisiblePage_35() });
    &mut (*(cell as *const VisiblePage_35_SyncCell<GraphicBufferClass> as *mut VisiblePage_35_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_36_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_36_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_36_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_36() -> HiddenPage_36_SyncCell<GraphicBufferClass> {
    HiddenPage_36_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_36: std::sync::OnceLock<HiddenPage_36_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_36_get() -> &'static GraphicBufferClass {
    &HiddenPage_36.get_or_init(|| unsafe { __static_init_HiddenPage_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_36_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_36.get_or_init(|| unsafe { __static_init_HiddenPage_36() });
    &mut (*(cell as *const HiddenPage_36_SyncCell<GraphicBufferClass> as *mut HiddenPage_36_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_37_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_37_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_37_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_37() -> SeenBuff_37_SyncCell<i32> {
    SeenBuff_37_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_37: std::sync::OnceLock<SeenBuff_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_37_get() -> &'static i32 {
    &SeenBuff_37.get_or_init(|| unsafe { __static_init_SeenBuff_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_37_get_mut() -> &'static mut i32 {
    let cell = SeenBuff_37.get_or_init(|| unsafe { __static_init_SeenBuff_37() });
    &mut (*(cell as *const SeenBuff_37_SyncCell<i32> as *mut SeenBuff_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenHeight_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenHeight_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenHeight_38_SyncCell<T> {}
unsafe impl<T> Send for ScreenHeight_38_SyncCell<T> {}

unsafe fn __static_init_ScreenHeight_38() -> ScreenHeight_38_SyncCell<i32> {
    ScreenHeight_38_SyncCell(unsafe {  400 
    })
}

/// The static, initialised exactly once.
pub static ScreenHeight_38: std::sync::OnceLock<ScreenHeight_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_38_get() -> &'static i32 {
    &ScreenHeight_38.get_or_init(|| unsafe { __static_init_ScreenHeight_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_38_get_mut() -> &'static mut i32 {
    let cell = ScreenHeight_38.get_or_init(|| unsafe { __static_init_ScreenHeight_38() });
    &mut (*(cell as *const ScreenHeight_38_SyncCell<i32> as *mut ScreenHeight_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentCD_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentCD_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentCD_39_SyncCell<T> {}
unsafe impl<T> Send for CurrentCD_39_SyncCell<T> {}

unsafe fn __static_init_CurrentCD_39() -> CurrentCD_39_SyncCell<i32> {
    CurrentCD_39_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CurrentCD_39: std::sync::OnceLock<CurrentCD_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_39_get() -> &'static i32 {
    &CurrentCD_39.get_or_init(|| unsafe { __static_init_CurrentCD_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_39_get_mut() -> &'static mut i32 {
    let cell = CurrentCD_39.get_or_init(|| unsafe { __static_init_CurrentCD_39() });
    &mut (*(cell as *const CurrentCD_39_SyncCell<i32> as *mut CurrentCD_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBuffer_40_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBuffer_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBuffer_40_SyncCell<T> {}
unsafe impl<T> Send for TheaterBuffer_40_SyncCell<T> {}

unsafe fn __static_init_TheaterBuffer_40() -> TheaterBuffer_40_SyncCell<*mut Buffer> {
    TheaterBuffer_40_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterBuffer_40: std::sync::OnceLock<TheaterBuffer_40_SyncCell<*mut Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_40_get() -> &'static *mut Buffer {
    &TheaterBuffer_40.get_or_init(|| unsafe { __static_init_TheaterBuffer_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_40_get_mut() -> &'static mut *mut Buffer {
    let cell = TheaterBuffer_40.get_or_init(|| unsafe { __static_init_TheaterBuffer_40() });
    &mut (*(cell as *const TheaterBuffer_40_SyncCell<*mut Buffer> as *mut TheaterBuffer_40_SyncCell<*mut Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechBuffer_41_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechBuffer_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechBuffer_41_SyncCell<T> {}
unsafe impl<T> Send for SpeechBuffer_41_SyncCell<T> {}

unsafe fn __static_init_SpeechBuffer_41() -> SpeechBuffer_41_SyncCell<[*mut c_void; 2]> {
    SpeechBuffer_41_SyncCell(unsafe {  [std::ptr::null_mut(); 2] 
    })
}

/// The static, initialised exactly once.
pub static SpeechBuffer_41: std::sync::OnceLock<SpeechBuffer_41_SyncCell<[*mut c_void; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_41_get() -> &'static [*mut c_void; 2] {
    &SpeechBuffer_41.get_or_init(|| unsafe { __static_init_SpeechBuffer_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_41_get_mut() -> &'static mut [*mut c_void; 2] {
    let cell = SpeechBuffer_41.get_or_init(|| unsafe { __static_init_SpeechBuffer_41() });
    &mut (*(cell as *const SpeechBuffer_41_SyncCell<[*mut c_void; 2]> as *mut SpeechBuffer_41_SyncCell<[*mut c_void; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechRecord_42_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechRecord_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechRecord_42_SyncCell<T> {}
unsafe impl<T> Send for SpeechRecord_42_SyncCell<T> {}

unsafe fn __static_init_SpeechRecord_42() -> SpeechRecord_42_SyncCell<[VoxType; 2]> {
    SpeechRecord_42_SyncCell(unsafe {  [0_i32; 2] 
    })
}

/// The static, initialised exactly once.
pub static SpeechRecord_42: std::sync::OnceLock<SpeechRecord_42_SyncCell<[VoxType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_42_get() -> &'static [VoxType; 2] {
    &SpeechRecord_42.get_or_init(|| unsafe { __static_init_SpeechRecord_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_42_get_mut() -> &'static mut [VoxType; 2] {
    let cell = SpeechRecord_42.get_or_init(|| unsafe { __static_init_SpeechRecord_42() });
    &mut (*(cell as *const SpeechRecord_42_SyncCell<[VoxType; 2]> as *mut SpeechRecord_42_SyncCell<[VoxType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TutorialText_43_SyncCell<T>(T);
impl<T> std::ops::Deref for TutorialText_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TutorialText_43_SyncCell<T> {}
unsafe impl<T> Send for TutorialText_43_SyncCell<T> {}

unsafe fn __static_init_TutorialText_43() -> TutorialText_43_SyncCell<[*const c_char; 225]> {
    TutorialText_43_SyncCell(unsafe {  [std::ptr::null(); 225] 
    })
}

/// The static, initialised exactly once.
pub static TutorialText_43: std::sync::OnceLock<TutorialText_43_SyncCell<[*const c_char; 225]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_43_get() -> &'static [*const c_char; 225] {
    &TutorialText_43.get_or_init(|| unsafe { __static_init_TutorialText_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_43_get_mut() -> &'static mut [*const c_char; 225] {
    let cell = TutorialText_43.get_or_init(|| unsafe { __static_init_TutorialText_43() });
    &mut (*(cell as *const TutorialText_43_SyncCell<[*const c_char; 225]> as *mut TutorialText_43_SyncCell<[*const c_char; 225]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemStrings_44_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemStrings_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemStrings_44_SyncCell<T> {}
unsafe impl<T> Send for SystemStrings_44_SyncCell<T> {}

unsafe fn __static_init_SystemStrings_44() -> SystemStrings_44_SyncCell<*const c_char> {
    SystemStrings_44_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static SystemStrings_44: std::sync::OnceLock<SystemStrings_44_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_44_get() -> &'static *const c_char {
    &SystemStrings_44.get_or_init(|| unsafe { __static_init_SystemStrings_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_44_get_mut() -> &'static mut *const c_char {
    let cell = SystemStrings_44.get_or_init(|| unsafe { __static_init_SystemStrings_44() });
    &mut (*(cell as *const SystemStrings_44_SyncCell<*const c_char> as *mut SystemStrings_44_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugStrings_45_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugStrings_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugStrings_45_SyncCell<T> {}
unsafe impl<T> Send for DebugStrings_45_SyncCell<T> {}

unsafe fn __static_init_DebugStrings_45() -> DebugStrings_45_SyncCell<*const c_char> {
    DebugStrings_45_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DebugStrings_45: std::sync::OnceLock<DebugStrings_45_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_45_get() -> &'static *const c_char {
    &DebugStrings_45.get_or_init(|| unsafe { __static_init_DebugStrings_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_45_get_mut() -> &'static mut *const c_char {
    let cell = DebugStrings_45.get_or_init(|| unsafe { __static_init_DebugStrings_45() });
    &mut (*(cell as *const DebugStrings_45_SyncCell<*const c_char> as *mut DebugStrings_45_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameOverride_46_SyncCell<T>(T);
impl<T> std::ops::Deref for NameOverride_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameOverride_46_SyncCell<T> {}
unsafe impl<T> Send for NameOverride_46_SyncCell<T> {}

unsafe fn __static_init_NameOverride_46() -> NameOverride_46_SyncCell<[*const c_char; 25]> {
    NameOverride_46_SyncCell(unsafe {  [std::ptr::null(); 25] 
    })
}

/// The static, initialised exactly once.
pub static NameOverride_46: std::sync::OnceLock<NameOverride_46_SyncCell<[*const c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_46_get() -> &'static [*const c_char; 25] {
    &NameOverride_46.get_or_init(|| unsafe { __static_init_NameOverride_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_46_get_mut() -> &'static mut [*const c_char; 25] {
    let cell = NameOverride_46.get_or_init(|| unsafe { __static_init_NameOverride_46() });
    &mut (*(cell as *const NameOverride_46_SyncCell<[*const c_char; 25]> as *mut NameOverride_46_SyncCell<[*const c_char; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameIDOverride_47_SyncCell<T>(T);
impl<T> std::ops::Deref for NameIDOverride_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameIDOverride_47_SyncCell<T> {}
unsafe impl<T> Send for NameIDOverride_47_SyncCell<T> {}

unsafe fn __static_init_NameIDOverride_47() -> NameIDOverride_47_SyncCell<[i32; 25]> {
    NameIDOverride_47_SyncCell(unsafe {  [0_i32; 25] 
    })
}

/// The static, initialised exactly once.
pub static NameIDOverride_47: std::sync::OnceLock<NameIDOverride_47_SyncCell<[i32; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_47_get() -> &'static [i32; 25] {
    &NameIDOverride_47.get_or_init(|| unsafe { __static_init_NameIDOverride_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_47_get_mut() -> &'static mut [i32; 25] {
    let cell = NameIDOverride_47.get_or_init(|| unsafe { __static_init_NameIDOverride_47() });
    &mut (*(cell as *const NameIDOverride_47_SyncCell<[i32; 25]> as *mut NameIDOverride_47_SyncCell<[i32; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RuleINI_49_SyncCell<T>(T);
impl<T> std::ops::Deref for RuleINI_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RuleINI_49_SyncCell<T> {}
unsafe impl<T> Send for RuleINI_49_SyncCell<T> {}

unsafe fn __static_init_RuleINI_49() -> RuleINI_49_SyncCell<INIClass> {
    RuleINI_49_SyncCell(unsafe { 
    {
        let mut __v: INIClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static RuleINI_49: std::sync::OnceLock<RuleINI_49_SyncCell<INIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_49_get() -> &'static INIClass {
    &RuleINI_49.get_or_init(|| unsafe { __static_init_RuleINI_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_49_get_mut() -> &'static mut INIClass {
    let cell = RuleINI_49.get_or_init(|| unsafe { __static_init_RuleINI_49() });
    &mut (*(cell as *const RuleINI_49_SyncCell<INIClass> as *mut RuleINI_49_SyncCell<INIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AftermathINI_50_SyncCell<T>(T);
impl<T> std::ops::Deref for AftermathINI_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AftermathINI_50_SyncCell<T> {}
unsafe impl<T> Send for AftermathINI_50_SyncCell<T> {}

unsafe fn __static_init_AftermathINI_50() -> AftermathINI_50_SyncCell<INIClass> {
    AftermathINI_50_SyncCell(unsafe { 
        {
            let mut __v: INIClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AftermathINI_50: std::sync::OnceLock<AftermathINI_50_SyncCell<INIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_50_get() -> &'static INIClass {
    &AftermathINI_50.get_or_init(|| unsafe { __static_init_AftermathINI_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_50_get_mut() -> &'static mut INIClass {
    let cell = AftermathINI_50.get_or_init(|| unsafe { __static_init_AftermathINI_50() });
    &mut (*(cell as *const AftermathINI_50_SyncCell<INIClass> as *mut AftermathINI_50_SyncCell<INIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FastKey_51_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_51_SyncCell<T> {}
unsafe impl<T> Send for FastKey_51_SyncCell<T> {}

unsafe fn __static_init_FastKey_51() -> FastKey_51_SyncCell<PKey> {
    FastKey_51_SyncCell(unsafe { 
    {
        let mut __v: PKey = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static FastKey_51: std::sync::OnceLock<FastKey_51_SyncCell<PKey>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_51_get() -> &'static PKey {
    &FastKey_51.get_or_init(|| unsafe { __static_init_FastKey_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_51_get_mut() -> &'static mut PKey {
    let cell = FastKey_51.get_or_init(|| unsafe { __static_init_FastKey_51() });
    &mut (*(cell as *const FastKey_51_SyncCell<PKey> as *mut FastKey_51_SyncCell<PKey>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SlowKey_52_SyncCell<T>(T);
impl<T> std::ops::Deref for SlowKey_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SlowKey_52_SyncCell<T> {}
unsafe impl<T> Send for SlowKey_52_SyncCell<T> {}

unsafe fn __static_init_SlowKey_52() -> SlowKey_52_SyncCell<PKey> {
    SlowKey_52_SyncCell(unsafe { 
    {
        let mut __v: PKey = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static SlowKey_52: std::sync::OnceLock<SlowKey_52_SyncCell<PKey>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SlowKey_52_get() -> &'static PKey {
    &SlowKey_52.get_or_init(|| unsafe { __static_init_SlowKey_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SlowKey_52_get_mut() -> &'static mut PKey {
    let cell = SlowKey_52.get_or_init(|| unsafe { __static_init_SlowKey_52() });
    &mut (*(cell as *const SlowKey_52_SyncCell<PKey> as *mut SlowKey_52_SyncCell<PKey>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainMix_58_SyncCell<T>(T);
impl<T> std::ops::Deref for MainMix_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainMix_58_SyncCell<T> {}
unsafe impl<T> Send for MainMix_58_SyncCell<T> {}

unsafe fn __static_init_MainMix_58() -> MainMix_58_SyncCell<*mut MFCD> {
    MainMix_58_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainMix_58: std::sync::OnceLock<MainMix_58_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainMix_58_get() -> &'static *mut MFCD {
    &MainMix_58.get_or_init(|| unsafe { __static_init_MainMix_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainMix_58_get_mut() -> &'static mut *mut MFCD {
    let cell = MainMix_58.get_or_init(|| unsafe { __static_init_MainMix_58() });
    &mut (*(cell as *const MainMix_58_SyncCell<*mut MFCD> as *mut MainMix_58_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConquerMix_59_SyncCell<T>(T);
impl<T> std::ops::Deref for ConquerMix_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConquerMix_59_SyncCell<T> {}
unsafe impl<T> Send for ConquerMix_59_SyncCell<T> {}

unsafe fn __static_init_ConquerMix_59() -> ConquerMix_59_SyncCell<*mut MFCD> {
    ConquerMix_59_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ConquerMix_59: std::sync::OnceLock<ConquerMix_59_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_59_get() -> &'static *mut MFCD {
    &ConquerMix_59.get_or_init(|| unsafe { __static_init_ConquerMix_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_59_get_mut() -> &'static mut *mut MFCD {
    let cell = ConquerMix_59.get_or_init(|| unsafe { __static_init_ConquerMix_59() });
    &mut (*(cell as *const ConquerMix_59_SyncCell<*mut MFCD> as *mut ConquerMix_59_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GeneralMix_60_SyncCell<T>(T);
impl<T> std::ops::Deref for GeneralMix_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GeneralMix_60_SyncCell<T> {}
unsafe impl<T> Send for GeneralMix_60_SyncCell<T> {}

unsafe fn __static_init_GeneralMix_60() -> GeneralMix_60_SyncCell<*mut MFCD> {
    GeneralMix_60_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GeneralMix_60: std::sync::OnceLock<GeneralMix_60_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_60_get() -> &'static *mut MFCD {
    &GeneralMix_60.get_or_init(|| unsafe { __static_init_GeneralMix_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_60_get_mut() -> &'static mut *mut MFCD {
    let cell = GeneralMix_60.get_or_init(|| unsafe { __static_init_GeneralMix_60() });
    &mut (*(cell as *const GeneralMix_60_SyncCell<*mut MFCD> as *mut GeneralMix_60_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoviesMix_61_SyncCell<T>(T);
impl<T> std::ops::Deref for MoviesMix_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoviesMix_61_SyncCell<T> {}
unsafe impl<T> Send for MoviesMix_61_SyncCell<T> {}

unsafe fn __static_init_MoviesMix_61() -> MoviesMix_61_SyncCell<*mut MFCD> {
    MoviesMix_61_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MoviesMix_61: std::sync::OnceLock<MoviesMix_61_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_61_get() -> &'static *mut MFCD {
    &MoviesMix_61.get_or_init(|| unsafe { __static_init_MoviesMix_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_61_get_mut() -> &'static mut *mut MFCD {
    let cell = MoviesMix_61.get_or_init(|| unsafe { __static_init_MoviesMix_61() });
    &mut (*(cell as *const MoviesMix_61_SyncCell<*mut MFCD> as *mut MoviesMix_61_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreMix_62_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreMix_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreMix_62_SyncCell<T> {}
unsafe impl<T> Send for ScoreMix_62_SyncCell<T> {}

unsafe fn __static_init_ScoreMix_62() -> ScoreMix_62_SyncCell<*mut MFCD> {
    ScoreMix_62_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ScoreMix_62: std::sync::OnceLock<ScoreMix_62_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_62_get() -> &'static *mut MFCD {
    &ScoreMix_62.get_or_init(|| unsafe { __static_init_ScoreMix_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_62_get_mut() -> &'static mut *mut MFCD {
    let cell = ScoreMix_62.get_or_init(|| unsafe { __static_init_ScoreMix_62() });
    &mut (*(cell as *const ScoreMix_62_SyncCell<*mut MFCD> as *mut ScoreMix_62_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_63_SyncCell<T> {}
unsafe impl<T> Send for Theme_63_SyncCell<T> {}

unsafe fn __static_init_Theme_63() -> Theme_63_SyncCell<ThemeClass> {
    Theme_63_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_63: std::sync::OnceLock<Theme_63_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_63_get() -> &'static ThemeClass {
    &Theme_63.get_or_init(|| unsafe { __static_init_Theme_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_63_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_63.get_or_init(|| unsafe { __static_init_Theme_63() });
    &mut (*(cell as *const Theme_63_SyncCell<ThemeClass> as *mut Theme_63_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_64_SyncCell<T> {}
unsafe impl<T> Send for Special_64_SyncCell<T> {}

unsafe fn __static_init_Special_64() -> Special_64_SyncCell<SpecialClass> {
    Special_64_SyncCell(unsafe { 
        {
            let mut __v: SpecialClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_64: std::sync::OnceLock<Special_64_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_64_get() -> &'static SpecialClass {
    &Special_64.get_or_init(|| unsafe { __static_init_Special_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_64_get_mut() -> &'static mut SpecialClass {
    let cell = Special_64.get_or_init(|| unsafe { __static_init_Special_64() });
    &mut (*(cell as *const Special_64_SyncCell<SpecialClass> as *mut Special_64_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_65_SyncCell<T> {}
unsafe impl<T> Send for Rule_65_SyncCell<T> {}

unsafe fn __static_init_Rule_65() -> Rule_65_SyncCell<RulesClass> {
    Rule_65_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_65: std::sync::OnceLock<Rule_65_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_65_get() -> &'static RulesClass {
    &Rule_65.get_or_init(|| unsafe { __static_init_Rule_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_65_get_mut() -> &'static mut RulesClass {
    let cell = Rule_65.get_or_init(|| unsafe { __static_init_Rule_65() });
    &mut (*(cell as *const Rule_65_SyncCell<RulesClass> as *mut Rule_65_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_66_SyncCell<T> {}
unsafe impl<T> Send for Options_66_SyncCell<T> {}

unsafe fn __static_init_Options_66() -> Options_66_SyncCell<GameOptionsClass> {
    Options_66_SyncCell(unsafe { 
        {
            let mut __v: GameOptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_66: std::sync::OnceLock<Options_66_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_66_get() -> &'static GameOptionsClass {
    &Options_66.get_or_init(|| unsafe { __static_init_Options_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_66_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_66.get_or_init(|| unsafe { __static_init_Options_66() });
    &mut (*(cell as *const Options_66_SyncCell<GameOptionsClass> as *mut Options_66_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIPAddress_67_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIPAddress_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIPAddress_67_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIPAddress_67_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIPAddress_67() -> PlanetWestwoodIPAddress_67_SyncCell<IPXAddressClass> {
    PlanetWestwoodIPAddress_67_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIPAddress_67: std::sync::OnceLock<PlanetWestwoodIPAddress_67_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_67_get() -> &'static IPXAddressClass {
    &PlanetWestwoodIPAddress_67.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_67_get_mut() -> &'static mut IPXAddressClass {
    let cell = PlanetWestwoodIPAddress_67.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_67() });
    &mut (*(cell as *const PlanetWestwoodIPAddress_67_SyncCell<IPXAddressClass> as *mut PlanetWestwoodIPAddress_67_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIsHost_68_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIsHost_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIsHost_68_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIsHost_68_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIsHost_68() -> PlanetWestwoodIsHost_68_SyncCell<bool> {
    PlanetWestwoodIsHost_68_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIsHost_68: std::sync::OnceLock<PlanetWestwoodIsHost_68_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_68_get() -> &'static bool {
    &PlanetWestwoodIsHost_68.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_68_get_mut() -> &'static mut bool {
    let cell = PlanetWestwoodIsHost_68.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_68() });
    &mut (*(cell as *const PlanetWestwoodIsHost_68_SyncCell<bool> as *mut PlanetWestwoodIsHost_68_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_69_SyncCell<T> {}
unsafe impl<T> Send for Session_69_SyncCell<T> {}

unsafe fn __static_init_Session_69() -> Session_69_SyncCell<SessionClass> {
    Session_69_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_69: std::sync::OnceLock<Session_69_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_69_get() -> &'static SessionClass {
    &Session_69.get_or_init(|| unsafe { __static_init_Session_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_69_get_mut() -> &'static mut SessionClass {
    let cell = Session_69.get_or_init(|| unsafe { __static_init_Session_69() });
    &mut (*(cell as *const Session_69_SyncCell<SessionClass> as *mut Session_69_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_70_SyncCell<T> {}
unsafe impl<T> Send for Scen_70_SyncCell<T> {}

unsafe fn __static_init_Scen_70() -> Scen_70_SyncCell<ScenarioClass> {
    Scen_70_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_70: std::sync::OnceLock<Scen_70_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_70_get() -> &'static ScenarioClass {
    &Scen_70.get_or_init(|| unsafe { __static_init_Scen_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_70_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_70.get_or_init(|| unsafe { __static_init_Scen_70() });
    &mut (*(cell as *const Scen_70_SyncCell<ScenarioClass> as *mut Scen_70_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_71_SyncCell<T> {}
unsafe impl<T> Send for Map_71_SyncCell<T> {}

unsafe fn __static_init_Map_71() -> Map_71_SyncCell<DisplayClass> {
    Map_71_SyncCell(unsafe { 
    {
        let mut __v: DisplayClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_71: std::sync::OnceLock<Map_71_SyncCell<DisplayClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_71_get() -> &'static DisplayClass {
    &Map_71.get_or_init(|| unsafe { __static_init_Map_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_71_get_mut() -> &'static mut DisplayClass {
    let cell = Map_71.get_or_init(|| unsafe { __static_init_Map_71() });
    &mut (*(cell as *const Map_71_SyncCell<DisplayClass> as *mut Map_71_SyncCell<DisplayClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_72_SyncCell<T> {}
unsafe impl<T> Send for Logic_72_SyncCell<T> {}

unsafe fn __static_init_Logic_72() -> Logic_72_SyncCell<LogicClass> {
    Logic_72_SyncCell(unsafe {  <LogicClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_72: std::sync::OnceLock<Logic_72_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_72_get() -> &'static LogicClass {
    &Logic_72.get_or_init(|| unsafe { __static_init_Logic_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_72_get_mut() -> &'static mut LogicClass {
    let cell = Logic_72.get_or_init(|| unsafe { __static_init_Logic_72() });
    &mut (*(cell as *const Logic_72_SyncCell<LogicClass> as *mut Logic_72_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoList_73_SyncCell<T>(T);
impl<T> std::ops::Deref for DoList_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoList_73_SyncCell<T> {}
unsafe impl<T> Send for DoList_73_SyncCell<T> {}

unsafe fn __static_init_DoList_73() -> DoList_73_SyncCell<DoListStub> {
    DoList_73_SyncCell(unsafe {  <DoListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static DoList_73: std::sync::OnceLock<DoList_73_SyncCell<DoListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoList_73_get() -> &'static DoListStub {
    &DoList_73.get_or_init(|| unsafe { __static_init_DoList_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoList_73_get_mut() -> &'static mut DoListStub {
    let cell = DoList_73.get_or_init(|| unsafe { __static_init_DoList_73() });
    &mut (*(cell as *const DoList_73_SyncCell<DoListStub> as *mut DoList_73_SyncCell<DoListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_74_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_74_SyncCell<T> {}
unsafe impl<T> Send for OutList_74_SyncCell<T> {}

unsafe fn __static_init_OutList_74() -> OutList_74_SyncCell<DoListStub> {
    OutList_74_SyncCell(unsafe {  <DoListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static OutList_74: std::sync::OnceLock<OutList_74_SyncCell<DoListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_74_get() -> &'static DoListStub {
    &OutList_74.get_or_init(|| unsafe { __static_init_OutList_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_74_get_mut() -> &'static mut DoListStub {
    let cell = OutList_74.get_or_init(|| unsafe { __static_init_OutList_74() });
    &mut (*(cell as *const OutList_74_SyncCell<DoListStub> as *mut OutList_74_SyncCell<DoListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_75_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_75_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_75_SyncCell<T> {}

unsafe fn __static_init_DDEServer_75() -> DDEServer_75_SyncCell<DDEClass> {
    DDEServer_75_SyncCell(unsafe {  <DDEClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static DDEServer_75: std::sync::OnceLock<DDEServer_75_SyncCell<DDEClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_75_get() -> &'static DDEClass {
    &DDEServer_75.get_or_init(|| unsafe { __static_init_DDEServer_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_75_get_mut() -> &'static mut DDEClass {
    let cell = DDEServer_75.get_or_init(|| unsafe { __static_init_DDEServer_75() });
    &mut (*(cell as *const DDEServer_75_SyncCell<DDEClass> as *mut DDEServer_75_SyncCell<DDEClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Winsock_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Winsock_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Winsock_76_SyncCell<T> {}
unsafe impl<T> Send for Winsock_76_SyncCell<T> {}

unsafe fn __static_init_Winsock_76() -> Winsock_76_SyncCell<WinsockClass> {
    Winsock_76_SyncCell(unsafe {  <WinsockClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Winsock_76: std::sync::OnceLock<Winsock_76_SyncCell<WinsockClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Winsock_76_get() -> &'static WinsockClass {
    &Winsock_76.get_or_init(|| unsafe { __static_init_Winsock_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Winsock_76_get_mut() -> &'static mut WinsockClass {
    let cell = Winsock_76.get_or_init(|| unsafe { __static_init_Winsock_76() });
    &mut (*(cell as *const Winsock_76_SyncCell<WinsockClass> as *mut Winsock_76_SyncCell<WinsockClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_77_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_77_SyncCell<T> {}
unsafe impl<T> Send for Ipx_77_SyncCell<T> {}

unsafe fn __static_init_Ipx_77() -> Ipx_77_SyncCell<IpxClass> {
    Ipx_77_SyncCell(unsafe {  <IpxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Ipx_77: std::sync::OnceLock<Ipx_77_SyncCell<IpxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_77_get() -> &'static IpxClass {
    &Ipx_77.get_or_init(|| unsafe { __static_init_Ipx_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_77_get_mut() -> &'static mut IpxClass {
    let cell = Ipx_77.get_or_init(|| unsafe { __static_init_Ipx_77() });
    &mut (*(cell as *const Ipx_77_SyncCell<IpxClass> as *mut Ipx_77_SyncCell<IpxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeyboard_78_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeyboard_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeyboard_78_SyncCell<T> {}
unsafe impl<T> Send for StubKeyboard_78_SyncCell<T> {}

unsafe fn __static_init_StubKeyboard_78() -> StubKeyboard_78_SyncCell<WWKeyboardClass> {
    StubKeyboard_78_SyncCell(unsafe {  <WWKeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static StubKeyboard_78: std::sync::OnceLock<StubKeyboard_78_SyncCell<WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeyboard_78_get() -> &'static WWKeyboardClass {
    &StubKeyboard_78.get_or_init(|| unsafe { __static_init_StubKeyboard_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeyboard_78_get_mut() -> &'static mut WWKeyboardClass {
    let cell = StubKeyboard_78.get_or_init(|| unsafe { __static_init_StubKeyboard_78() });
    &mut (*(cell as *const StubKeyboard_78_SyncCell<WWKeyboardClass> as *mut StubKeyboard_78_SyncCell<WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_79_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_79_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_79_SyncCell<T> {}

unsafe fn __static_init_Keyboard_79() -> Keyboard_79_SyncCell<*mut WWKeyboardClass> {
    Keyboard_79_SyncCell(unsafe { 
        (&raw mut (*StubKeyboard_78_get_mut())
            as *mut WWKeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_79: std::sync::OnceLock<Keyboard_79_SyncCell<*mut WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_79_get() -> &'static *mut WWKeyboardClass {
    &Keyboard_79.get_or_init(|| unsafe { __static_init_Keyboard_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_79_get_mut() -> &'static mut *mut WWKeyboardClass {
    let cell = Keyboard_79.get_or_init(|| unsafe { __static_init_Keyboard_79() });
    &mut (*(cell as *const Keyboard_79_SyncCell<*mut WWKeyboardClass> as *mut Keyboard_79_SyncCell<*mut WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemePtr_80_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemePtr_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemePtr_80_SyncCell<T> {}
unsafe impl<T> Send for SchemePtr_80_SyncCell<T> {}

unsafe fn __static_init_SchemePtr_80() -> SchemePtr_80_SyncCell<*mut RemapControlType> {
    SchemePtr_80_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SchemePtr_80: std::sync::OnceLock<SchemePtr_80_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemePtr_80_get() -> &'static *mut RemapControlType {
    &SchemePtr_80.get_or_init(|| unsafe { __static_init_SchemePtr_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemePtr_80_get_mut() -> &'static mut *mut RemapControlType {
    let cell = SchemePtr_80.get_or_init(|| unsafe { __static_init_SchemePtr_80() });
    &mut (*(cell as *const SchemePtr_80_SyncCell<*mut RemapControlType> as *mut SchemePtr_80_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_81_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_81_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_81_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_81() -> ChronalVortex_81_SyncCell<ChronalVortexClass> {
    ChronalVortex_81_SyncCell(unsafe {  <ChronalVortexClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_81: std::sync::OnceLock<ChronalVortex_81_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_81_get() -> &'static ChronalVortexClass {
    &ChronalVortex_81.get_or_init(|| unsafe { __static_init_ChronalVortex_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_81_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_81.get_or_init(|| unsafe { __static_init_ChronalVortex_81() });
    &mut (*(cell as *const ChronalVortex_81_SyncCell<ChronalVortexClass> as *mut ChronalVortex_81_SyncCell<ChronalVortexClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypes_82_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypes_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypes_82_SyncCell<T> {}
unsafe impl<T> Send for HouseTypes_82_SyncCell<T> {}

unsafe fn __static_init_HouseTypes_82() -> HouseTypes_82_SyncCell<HeapStub> {
    HouseTypes_82_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static HouseTypes_82: std::sync::OnceLock<HouseTypes_82_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_82_get() -> &'static HeapStub {
    &HouseTypes_82.get_or_init(|| unsafe { __static_init_HouseTypes_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_82_get_mut() -> &'static mut HeapStub {
    let cell = HouseTypes_82.get_or_init(|| unsafe { __static_init_HouseTypes_82() });
    &mut (*(cell as *const HouseTypes_82_SyncCell<HeapStub> as *mut HouseTypes_82_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypes_83_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypes_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypes_83_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypes_83_SyncCell<T> {}

unsafe fn __static_init_BuildingTypes_83() -> BuildingTypes_83_SyncCell<HeapStub> {
    BuildingTypes_83_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BuildingTypes_83: std::sync::OnceLock<BuildingTypes_83_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_83_get() -> &'static HeapStub {
    &BuildingTypes_83.get_or_init(|| unsafe { __static_init_BuildingTypes_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_83_get_mut() -> &'static mut HeapStub {
    let cell = BuildingTypes_83.get_or_init(|| unsafe { __static_init_BuildingTypes_83() });
    &mut (*(cell as *const BuildingTypes_83_SyncCell<HeapStub> as *mut BuildingTypes_83_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypes_84_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypes_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypes_84_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypes_84_SyncCell<T> {}

unsafe fn __static_init_AircraftTypes_84() -> AircraftTypes_84_SyncCell<HeapStub> {
    AircraftTypes_84_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AircraftTypes_84: std::sync::OnceLock<AircraftTypes_84_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_84_get() -> &'static HeapStub {
    &AircraftTypes_84.get_or_init(|| unsafe { __static_init_AircraftTypes_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_84_get_mut() -> &'static mut HeapStub {
    let cell = AircraftTypes_84.get_or_init(|| unsafe { __static_init_AircraftTypes_84() });
    &mut (*(cell as *const AircraftTypes_84_SyncCell<HeapStub> as *mut AircraftTypes_84_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_85_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_85_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_85_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_85() -> InfantryTypes_85_SyncCell<HeapStub> {
    InfantryTypes_85_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_85: std::sync::OnceLock<InfantryTypes_85_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_85_get() -> &'static HeapStub {
    &InfantryTypes_85.get_or_init(|| unsafe { __static_init_InfantryTypes_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_85_get_mut() -> &'static mut HeapStub {
    let cell = InfantryTypes_85.get_or_init(|| unsafe { __static_init_InfantryTypes_85() });
    &mut (*(cell as *const InfantryTypes_85_SyncCell<HeapStub> as *mut InfantryTypes_85_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypes_86_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypes_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypes_86_SyncCell<T> {}
unsafe impl<T> Send for BulletTypes_86_SyncCell<T> {}

unsafe fn __static_init_BulletTypes_86() -> BulletTypes_86_SyncCell<HeapStub> {
    BulletTypes_86_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypes_86: std::sync::OnceLock<BulletTypes_86_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_86_get() -> &'static HeapStub {
    &BulletTypes_86.get_or_init(|| unsafe { __static_init_BulletTypes_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_86_get_mut() -> &'static mut HeapStub {
    let cell = BulletTypes_86.get_or_init(|| unsafe { __static_init_BulletTypes_86() });
    &mut (*(cell as *const BulletTypes_86_SyncCell<HeapStub> as *mut BulletTypes_86_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypes_87_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypes_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypes_87_SyncCell<T> {}
unsafe impl<T> Send for AnimTypes_87_SyncCell<T> {}

unsafe fn __static_init_AnimTypes_87() -> AnimTypes_87_SyncCell<HeapStub> {
    AnimTypes_87_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static AnimTypes_87: std::sync::OnceLock<AnimTypes_87_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_87_get() -> &'static HeapStub {
    &AnimTypes_87.get_or_init(|| unsafe { __static_init_AnimTypes_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_87_get_mut() -> &'static mut HeapStub {
    let cell = AnimTypes_87.get_or_init(|| unsafe { __static_init_AnimTypes_87() });
    &mut (*(cell as *const AnimTypes_87_SyncCell<HeapStub> as *mut AnimTypes_87_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypes_88_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypes_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypes_88_SyncCell<T> {}
unsafe impl<T> Send for UnitTypes_88_SyncCell<T> {}

unsafe fn __static_init_UnitTypes_88() -> UnitTypes_88_SyncCell<HeapStub> {
    UnitTypes_88_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static UnitTypes_88: std::sync::OnceLock<UnitTypes_88_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_88_get() -> &'static HeapStub {
    &UnitTypes_88.get_or_init(|| unsafe { __static_init_UnitTypes_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_88_get_mut() -> &'static mut HeapStub {
    let cell = UnitTypes_88.get_or_init(|| unsafe { __static_init_UnitTypes_88() });
    &mut (*(cell as *const UnitTypes_88_SyncCell<HeapStub> as *mut UnitTypes_88_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTypes_89_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTypes_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTypes_89_SyncCell<T> {}
unsafe impl<T> Send for VesselTypes_89_SyncCell<T> {}

unsafe fn __static_init_VesselTypes_89() -> VesselTypes_89_SyncCell<HeapStub> {
    VesselTypes_89_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselTypes_89: std::sync::OnceLock<VesselTypes_89_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_89_get() -> &'static HeapStub {
    &VesselTypes_89.get_or_init(|| unsafe { __static_init_VesselTypes_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_89_get_mut() -> &'static mut HeapStub {
    let cell = VesselTypes_89.get_or_init(|| unsafe { __static_init_VesselTypes_89() });
    &mut (*(cell as *const VesselTypes_89_SyncCell<HeapStub> as *mut VesselTypes_89_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypes_90_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypes_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypes_90_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypes_90_SyncCell<T> {}

unsafe fn __static_init_TemplateTypes_90() -> TemplateTypes_90_SyncCell<HeapStub> {
    TemplateTypes_90_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTypes_90: std::sync::OnceLock<TemplateTypes_90_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_90_get() -> &'static HeapStub {
    &TemplateTypes_90.get_or_init(|| unsafe { __static_init_TemplateTypes_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_90_get_mut() -> &'static mut HeapStub {
    let cell = TemplateTypes_90.get_or_init(|| unsafe { __static_init_TemplateTypes_90() });
    &mut (*(cell as *const TemplateTypes_90_SyncCell<HeapStub> as *mut TemplateTypes_90_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypes_91_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypes_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypes_91_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypes_91_SyncCell<T> {}

unsafe fn __static_init_TerrainTypes_91() -> TerrainTypes_91_SyncCell<HeapStub> {
    TerrainTypes_91_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypes_91: std::sync::OnceLock<TerrainTypes_91_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_91_get() -> &'static HeapStub {
    &TerrainTypes_91.get_or_init(|| unsafe { __static_init_TerrainTypes_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_91_get_mut() -> &'static mut HeapStub {
    let cell = TerrainTypes_91.get_or_init(|| unsafe { __static_init_TerrainTypes_91() });
    &mut (*(cell as *const TerrainTypes_91_SyncCell<HeapStub> as *mut TerrainTypes_91_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypes_92_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypes_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypes_92_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypes_92_SyncCell<T> {}

unsafe fn __static_init_OverlayTypes_92() -> OverlayTypes_92_SyncCell<HeapStub> {
    OverlayTypes_92_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypes_92: std::sync::OnceLock<OverlayTypes_92_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_92_get() -> &'static HeapStub {
    &OverlayTypes_92.get_or_init(|| unsafe { __static_init_OverlayTypes_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_92_get_mut() -> &'static mut HeapStub {
    let cell = OverlayTypes_92.get_or_init(|| unsafe { __static_init_OverlayTypes_92() });
    &mut (*(cell as *const OverlayTypes_92_SyncCell<HeapStub> as *mut OverlayTypes_92_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypes_93_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypes_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypes_93_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypes_93_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypes_93() -> SmudgeTypes_93_SyncCell<HeapStub> {
    SmudgeTypes_93_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypes_93: std::sync::OnceLock<SmudgeTypes_93_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_93_get() -> &'static HeapStub {
    &SmudgeTypes_93.get_or_init(|| unsafe { __static_init_SmudgeTypes_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_93_get_mut() -> &'static mut HeapStub {
    let cell = SmudgeTypes_93.get_or_init(|| unsafe { __static_init_SmudgeTypes_93() });
    &mut (*(cell as *const SmudgeTypes_93_SyncCell<HeapStub> as *mut SmudgeTypes_93_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_94_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_94_SyncCell<T> {}

unsafe fn __static_init_Aircraft_94() -> Aircraft_94_SyncCell<HeapStub> {
    Aircraft_94_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Aircraft_94: std::sync::OnceLock<Aircraft_94_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_94_get() -> &'static HeapStub {
    &Aircraft_94.get_or_init(|| unsafe { __static_init_Aircraft_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_94_get_mut() -> &'static mut HeapStub {
    let cell = Aircraft_94.get_or_init(|| unsafe { __static_init_Aircraft_94() });
    &mut (*(cell as *const Aircraft_94_SyncCell<HeapStub> as *mut Aircraft_94_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_95_SyncCell<T> {}
unsafe impl<T> Send for Anims_95_SyncCell<T> {}

unsafe fn __static_init_Anims_95() -> Anims_95_SyncCell<HeapStub> {
    Anims_95_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Anims_95: std::sync::OnceLock<Anims_95_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_95_get() -> &'static HeapStub {
    &Anims_95.get_or_init(|| unsafe { __static_init_Anims_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_95_get_mut() -> &'static mut HeapStub {
    let cell = Anims_95.get_or_init(|| unsafe { __static_init_Anims_95() });
    &mut (*(cell as *const Anims_95_SyncCell<HeapStub> as *mut Anims_95_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_96_SyncCell<T> {}
unsafe impl<T> Send for Buildings_96_SyncCell<T> {}

unsafe fn __static_init_Buildings_96() -> Buildings_96_SyncCell<HeapStub> {
    Buildings_96_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Buildings_96: std::sync::OnceLock<Buildings_96_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_96_get() -> &'static HeapStub {
    &Buildings_96.get_or_init(|| unsafe { __static_init_Buildings_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_96_get_mut() -> &'static mut HeapStub {
    let cell = Buildings_96.get_or_init(|| unsafe { __static_init_Buildings_96() });
    &mut (*(cell as *const Buildings_96_SyncCell<HeapStub> as *mut Buildings_96_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_97_SyncCell<T> {}
unsafe impl<T> Send for Bullets_97_SyncCell<T> {}

unsafe fn __static_init_Bullets_97() -> Bullets_97_SyncCell<HeapStub> {
    Bullets_97_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Bullets_97: std::sync::OnceLock<Bullets_97_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_97_get() -> &'static HeapStub {
    &Bullets_97.get_or_init(|| unsafe { __static_init_Bullets_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_97_get_mut() -> &'static mut HeapStub {
    let cell = Bullets_97.get_or_init(|| unsafe { __static_init_Bullets_97() });
    &mut (*(cell as *const Bullets_97_SyncCell<HeapStub> as *mut Bullets_97_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_98_SyncCell<T> {}
unsafe impl<T> Send for Factories_98_SyncCell<T> {}

unsafe fn __static_init_Factories_98() -> Factories_98_SyncCell<HeapStub> {
    Factories_98_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Factories_98: std::sync::OnceLock<Factories_98_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_98_get() -> &'static HeapStub {
    &Factories_98.get_or_init(|| unsafe { __static_init_Factories_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_98_get_mut() -> &'static mut HeapStub {
    let cell = Factories_98.get_or_init(|| unsafe { __static_init_Factories_98() });
    &mut (*(cell as *const Factories_98_SyncCell<HeapStub> as *mut Factories_98_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_99_SyncCell<T> {}
unsafe impl<T> Send for Houses_99_SyncCell<T> {}

unsafe fn __static_init_Houses_99() -> Houses_99_SyncCell<HeapStub> {
    Houses_99_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Houses_99: std::sync::OnceLock<Houses_99_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_99_get() -> &'static HeapStub {
    &Houses_99.get_or_init(|| unsafe { __static_init_Houses_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_99_get_mut() -> &'static mut HeapStub {
    let cell = Houses_99.get_or_init(|| unsafe { __static_init_Houses_99() });
    &mut (*(cell as *const Houses_99_SyncCell<HeapStub> as *mut Houses_99_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_100_SyncCell<T> {}
unsafe impl<T> Send for Infantry_100_SyncCell<T> {}

unsafe fn __static_init_Infantry_100() -> Infantry_100_SyncCell<HeapStub> {
    Infantry_100_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Infantry_100: std::sync::OnceLock<Infantry_100_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_100_get() -> &'static HeapStub {
    &Infantry_100.get_or_init(|| unsafe { __static_init_Infantry_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_100_get_mut() -> &'static mut HeapStub {
    let cell = Infantry_100.get_or_init(|| unsafe { __static_init_Infantry_100() });
    &mut (*(cell as *const Infantry_100_SyncCell<HeapStub> as *mut Infantry_100_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Overlays_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Overlays_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Overlays_101_SyncCell<T> {}
unsafe impl<T> Send for Overlays_101_SyncCell<T> {}

unsafe fn __static_init_Overlays_101() -> Overlays_101_SyncCell<HeapStub> {
    Overlays_101_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Overlays_101: std::sync::OnceLock<Overlays_101_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Overlays_101_get() -> &'static HeapStub {
    &Overlays_101.get_or_init(|| unsafe { __static_init_Overlays_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Overlays_101_get_mut() -> &'static mut HeapStub {
    let cell = Overlays_101.get_or_init(|| unsafe { __static_init_Overlays_101() });
    &mut (*(cell as *const Overlays_101_SyncCell<HeapStub> as *mut Overlays_101_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_102_SyncCell<T> {}
unsafe impl<T> Send for Smudges_102_SyncCell<T> {}

unsafe fn __static_init_Smudges_102() -> Smudges_102_SyncCell<HeapStub> {
    Smudges_102_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Smudges_102: std::sync::OnceLock<Smudges_102_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_102_get() -> &'static HeapStub {
    &Smudges_102.get_or_init(|| unsafe { __static_init_Smudges_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_102_get_mut() -> &'static mut HeapStub {
    let cell = Smudges_102.get_or_init(|| unsafe { __static_init_Smudges_102() });
    &mut (*(cell as *const Smudges_102_SyncCell<HeapStub> as *mut Smudges_102_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_103_SyncCell<T> {}
unsafe impl<T> Send for Teams_103_SyncCell<T> {}

unsafe fn __static_init_Teams_103() -> Teams_103_SyncCell<HeapStub> {
    Teams_103_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Teams_103: std::sync::OnceLock<Teams_103_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_103_get() -> &'static HeapStub {
    &Teams_103.get_or_init(|| unsafe { __static_init_Teams_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_103_get_mut() -> &'static mut HeapStub {
    let cell = Teams_103.get_or_init(|| unsafe { __static_init_Teams_103() });
    &mut (*(cell as *const Teams_103_SyncCell<HeapStub> as *mut Teams_103_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_104_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_104_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_104_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_104() -> TeamTypes_104_SyncCell<HeapStub> {
    TeamTypes_104_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static TeamTypes_104: std::sync::OnceLock<TeamTypes_104_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_104_get() -> &'static HeapStub {
    &TeamTypes_104.get_or_init(|| unsafe { __static_init_TeamTypes_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_104_get_mut() -> &'static mut HeapStub {
    let cell = TeamTypes_104.get_or_init(|| unsafe { __static_init_TeamTypes_104() });
    &mut (*(cell as *const TeamTypes_104_SyncCell<HeapStub> as *mut TeamTypes_104_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Templates_105_SyncCell<T>(T);
impl<T> std::ops::Deref for Templates_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Templates_105_SyncCell<T> {}
unsafe impl<T> Send for Templates_105_SyncCell<T> {}

unsafe fn __static_init_Templates_105() -> Templates_105_SyncCell<HeapStub> {
    Templates_105_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Templates_105: std::sync::OnceLock<Templates_105_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Templates_105_get() -> &'static HeapStub {
    &Templates_105.get_or_init(|| unsafe { __static_init_Templates_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Templates_105_get_mut() -> &'static mut HeapStub {
    let cell = Templates_105.get_or_init(|| unsafe { __static_init_Templates_105() });
    &mut (*(cell as *const Templates_105_SyncCell<HeapStub> as *mut Templates_105_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Terrains_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Terrains_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Terrains_106_SyncCell<T> {}
unsafe impl<T> Send for Terrains_106_SyncCell<T> {}

unsafe fn __static_init_Terrains_106() -> Terrains_106_SyncCell<HeapStub> {
    Terrains_106_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Terrains_106: std::sync::OnceLock<Terrains_106_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Terrains_106_get() -> &'static HeapStub {
    &Terrains_106.get_or_init(|| unsafe { __static_init_Terrains_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Terrains_106_get_mut() -> &'static mut HeapStub {
    let cell = Terrains_106.get_or_init(|| unsafe { __static_init_Terrains_106() });
    &mut (*(cell as *const Terrains_106_SyncCell<HeapStub> as *mut Terrains_106_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_107_SyncCell<T> {}
unsafe impl<T> Send for Triggers_107_SyncCell<T> {}

unsafe fn __static_init_Triggers_107() -> Triggers_107_SyncCell<HeapStub> {
    Triggers_107_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Triggers_107: std::sync::OnceLock<Triggers_107_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_107_get() -> &'static HeapStub {
    &Triggers_107.get_or_init(|| unsafe { __static_init_Triggers_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_107_get_mut() -> &'static mut HeapStub {
    let cell = Triggers_107.get_or_init(|| unsafe { __static_init_Triggers_107() });
    &mut (*(cell as *const Triggers_107_SyncCell<HeapStub> as *mut Triggers_107_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTypes_108_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_108_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_108_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_108() -> TriggerTypes_108_SyncCell<HeapStub> {
    TriggerTypes_108_SyncCell(unsafe { 
        {
            let mut __v: HeapStub = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_108: std::sync::OnceLock<TriggerTypes_108_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_108_get() -> &'static HeapStub {
    &TriggerTypes_108.get_or_init(|| unsafe { __static_init_TriggerTypes_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_108_get_mut() -> &'static mut HeapStub {
    let cell = TriggerTypes_108.get_or_init(|| unsafe { __static_init_TriggerTypes_108() });
    &mut (*(cell as *const TriggerTypes_108_SyncCell<HeapStub> as *mut TriggerTypes_108_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_109_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_109_SyncCell<T> {}
unsafe impl<T> Send for Vessels_109_SyncCell<T> {}

unsafe fn __static_init_Vessels_109() -> Vessels_109_SyncCell<HeapStub> {
    Vessels_109_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Vessels_109: std::sync::OnceLock<Vessels_109_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_109_get() -> &'static HeapStub {
    &Vessels_109.get_or_init(|| unsafe { __static_init_Vessels_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_109_get_mut() -> &'static mut HeapStub {
    let cell = Vessels_109.get_or_init(|| unsafe { __static_init_Vessels_109() });
    &mut (*(cell as *const Vessels_109_SyncCell<HeapStub> as *mut Vessels_109_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_110_SyncCell<T> {}
unsafe impl<T> Send for Units_110_SyncCell<T> {}

unsafe fn __static_init_Units_110() -> Units_110_SyncCell<HeapStub> {
    Units_110_SyncCell(unsafe { 
    {
        let mut __v: HeapStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Units_110: std::sync::OnceLock<Units_110_SyncCell<HeapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_110_get() -> &'static HeapStub {
    &Units_110.get_or_init(|| unsafe { __static_init_Units_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_110_get_mut() -> &'static mut HeapStub {
    let cell = Units_110.get_or_init(|| unsafe { __static_init_Units_110() });
    &mut (*(cell as *const Units_110_SyncCell<HeapStub> as *mut Units_110_SyncCell<HeapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CryptRandom_111_SyncCell<T>(T);
impl<T> std::ops::Deref for CryptRandom_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CryptRandom_111_SyncCell<T> {}
unsafe impl<T> Send for CryptRandom_111_SyncCell<T> {}

unsafe fn __static_init_CryptRandom_111() -> CryptRandom_111_SyncCell<StubRandomClass> {
    CryptRandom_111_SyncCell(unsafe { 
        {
            let mut __v: StubRandomClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CryptRandom_111: std::sync::OnceLock<CryptRandom_111_SyncCell<StubRandomClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_111_get() -> &'static StubRandomClass {
    &CryptRandom_111.get_or_init(|| unsafe { __static_init_CryptRandom_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_111_get_mut() -> &'static mut StubRandomClass {
    let cell = CryptRandom_111.get_or_init(|| unsafe { __static_init_CryptRandom_111() });
    &mut (*(cell as *const CryptRandom_111_SyncCell<StubRandomClass> as *mut CryptRandom_111_SyncCell<StubRandomClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_118_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_118_SyncCell<T> {}
unsafe impl<T> Send for GameActive_118_SyncCell<T> {}

unsafe fn __static_init_GameActive_118() -> GameActive_118_SyncCell<bool> {
    GameActive_118_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_118: std::sync::OnceLock<GameActive_118_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_118_get() -> &'static bool {
    &GameActive_118.get_or_init(|| unsafe { __static_init_GameActive_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_118_get_mut() -> &'static mut bool {
    let cell = GameActive_118.get_or_init(|| unsafe { __static_init_GameActive_118() });
    &mut (*(cell as *const GameActive_118_SyncCell<bool> as *mut GameActive_118_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_119_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_119_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_119_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_119() -> Debug_Map_119_SyncCell<bool> {
    Debug_Map_119_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_119: std::sync::OnceLock<Debug_Map_119_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_119_get() -> &'static bool {
    &Debug_Map_119.get_or_init(|| unsafe { __static_init_Debug_Map_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_119_get_mut() -> &'static mut bool {
    let cell = Debug_Map_119.get_or_init(|| unsafe { __static_init_Debug_Map_119() });
    &mut (*(cell as *const Debug_Map_119_SyncCell<bool> as *mut Debug_Map_119_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_120_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_120_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_120_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_120() -> Debug_Unshroud_120_SyncCell<bool> {
    Debug_Unshroud_120_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_120: std::sync::OnceLock<Debug_Unshroud_120_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_120_get() -> &'static bool {
    &Debug_Unshroud_120.get_or_init(|| unsafe { __static_init_Debug_Unshroud_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_120_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_120.get_or_init(|| unsafe { __static_init_Debug_Unshroud_120() });
    &mut (*(cell as *const Debug_Unshroud_120_SyncCell<bool> as *mut Debug_Unshroud_120_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_121_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_121_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_121_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_121() -> Debug_Flag_121_SyncCell<bool> {
    Debug_Flag_121_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_121: std::sync::OnceLock<Debug_Flag_121_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_121_get() -> &'static bool {
    &Debug_Flag_121.get_or_init(|| unsafe { __static_init_Debug_Flag_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_121_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_121.get_or_init(|| unsafe { __static_init_Debug_Flag_121() });
    &mut (*(cell as *const Debug_Flag_121_SyncCell<bool> as *mut Debug_Flag_121_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Quiet_122_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Quiet_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Quiet_122_SyncCell<T> {}
unsafe impl<T> Send for Debug_Quiet_122_SyncCell<T> {}

unsafe fn __static_init_Debug_Quiet_122() -> Debug_Quiet_122_SyncCell<bool> {
    Debug_Quiet_122_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Quiet_122: std::sync::OnceLock<Debug_Quiet_122_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_122_get() -> &'static bool {
    &Debug_Quiet_122.get_or_init(|| unsafe { __static_init_Debug_Quiet_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_122_get_mut() -> &'static mut bool {
    let cell = Debug_Quiet_122.get_or_init(|| unsafe { __static_init_Debug_Quiet_122() });
    &mut (*(cell as *const Debug_Quiet_122_SyncCell<bool> as *mut Debug_Quiet_122_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Playtest_123_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Playtest_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Playtest_123_SyncCell<T> {}
unsafe impl<T> Send for Debug_Playtest_123_SyncCell<T> {}

unsafe fn __static_init_Debug_Playtest_123() -> Debug_Playtest_123_SyncCell<bool> {
    Debug_Playtest_123_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Playtest_123: std::sync::OnceLock<Debug_Playtest_123_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_123_get() -> &'static bool {
    &Debug_Playtest_123.get_or_init(|| unsafe { __static_init_Debug_Playtest_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_123_get_mut() -> &'static mut bool {
    let cell = Debug_Playtest_123.get_or_init(|| unsafe { __static_init_Debug_Playtest_123() });
    &mut (*(cell as *const Debug_Playtest_123_SyncCell<bool> as *mut Debug_Playtest_123_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_124_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_124_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_124_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_124() -> RunningAsDLL_124_SyncCell<bool> {
    RunningAsDLL_124_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_124: std::sync::OnceLock<RunningAsDLL_124_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_124_get() -> &'static bool {
    &RunningAsDLL_124.get_or_init(|| unsafe { __static_init_RunningAsDLL_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_124_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_124.get_or_init(|| unsafe { __static_init_RunningAsDLL_124() });
    &mut (*(cell as *const RunningAsDLL_124_SyncCell<bool> as *mut RunningAsDLL_124_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningFromEditor_125_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningFromEditor_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningFromEditor_125_SyncCell<T> {}
unsafe impl<T> Send for RunningFromEditor_125_SyncCell<T> {}

unsafe fn __static_init_RunningFromEditor_125() -> RunningFromEditor_125_SyncCell<bool> {
    RunningFromEditor_125_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningFromEditor_125: std::sync::OnceLock<RunningFromEditor_125_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_125_get() -> &'static bool {
    &RunningFromEditor_125.get_or_init(|| unsafe { __static_init_RunningFromEditor_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_125_get_mut() -> &'static mut bool {
    let cell = RunningFromEditor_125.get_or_init(|| unsafe { __static_init_RunningFromEditor_125() });
    &mut (*(cell as *const RunningFromEditor_125_SyncCell<bool> as *mut RunningFromEditor_125_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseInstalled_126_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseInstalled_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseInstalled_126_SyncCell<T> {}
unsafe impl<T> Send for MouseInstalled_126_SyncCell<T> {}

unsafe fn __static_init_MouseInstalled_126() -> MouseInstalled_126_SyncCell<bool> {
    MouseInstalled_126_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static MouseInstalled_126: std::sync::OnceLock<MouseInstalled_126_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_126_get() -> &'static bool {
    &MouseInstalled_126.get_or_init(|| unsafe { __static_init_MouseInstalled_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_126_get_mut() -> &'static mut bool {
    let cell = MouseInstalled_126.get_or_init(|| unsafe { __static_init_MouseInstalled_126() });
    &mut (*(cell as *const MouseInstalled_126_SyncCell<bool> as *mut MouseInstalled_126_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_127_SyncCell<T> {}
unsafe impl<T> Send for Frame_127_SyncCell<T> {}

unsafe fn __static_init_Frame_127() -> Frame_127_SyncCell<i32> {
    Frame_127_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_127: std::sync::OnceLock<Frame_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_127_get() -> &'static i32 {
    &Frame_127.get_or_init(|| unsafe { __static_init_Frame_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_127_get_mut() -> &'static mut i32 {
    let cell = Frame_127.get_or_init(|| unsafe { __static_init_Frame_127() });
    &mut (*(cell as *const Frame_127_SyncCell<i32> as *mut Frame_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerWins_128_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerWins_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerWins_128_SyncCell<T> {}
unsafe impl<T> Send for PlayerWins_128_SyncCell<T> {}

unsafe fn __static_init_PlayerWins_128() -> PlayerWins_128_SyncCell<bool> {
    PlayerWins_128_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerWins_128: std::sync::OnceLock<PlayerWins_128_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_128_get() -> &'static bool {
    &PlayerWins_128.get_or_init(|| unsafe { __static_init_PlayerWins_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_128_get_mut() -> &'static mut bool {
    let cell = PlayerWins_128.get_or_init(|| unsafe { __static_init_PlayerWins_128() });
    &mut (*(cell as *const PlayerWins_128_SyncCell<bool> as *mut PlayerWins_128_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerLoses_129_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerLoses_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerLoses_129_SyncCell<T> {}
unsafe impl<T> Send for PlayerLoses_129_SyncCell<T> {}

unsafe fn __static_init_PlayerLoses_129() -> PlayerLoses_129_SyncCell<bool> {
    PlayerLoses_129_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerLoses_129: std::sync::OnceLock<PlayerLoses_129_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_129_get() -> &'static bool {
    &PlayerLoses_129.get_or_init(|| unsafe { __static_init_PlayerLoses_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_129_get_mut() -> &'static mut bool {
    let cell = PlayerLoses_129.get_or_init(|| unsafe { __static_init_PlayerLoses_129() });
    &mut (*(cell as *const PlayerLoses_129_SyncCell<bool> as *mut PlayerLoses_129_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTanyaDead_130_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTanyaDead_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTanyaDead_130_SyncCell<T> {}
unsafe impl<T> Send for IsTanyaDead_130_SyncCell<T> {}

unsafe fn __static_init_IsTanyaDead_130() -> IsTanyaDead_130_SyncCell<bool> {
    IsTanyaDead_130_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTanyaDead_130: std::sync::OnceLock<IsTanyaDead_130_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_130_get() -> &'static bool {
    &IsTanyaDead_130.get_or_init(|| unsafe { __static_init_IsTanyaDead_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_130_get_mut() -> &'static mut bool {
    let cell = IsTanyaDead_130.get_or_init(|| unsafe { __static_init_IsTanyaDead_130() });
    &mut (*(cell as *const IsTanyaDead_130_SyncCell<bool> as *mut IsTanyaDead_130_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SaveTanya_131_SyncCell<T>(T);
impl<T> std::ops::Deref for SaveTanya_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SaveTanya_131_SyncCell<T> {}
unsafe impl<T> Send for SaveTanya_131_SyncCell<T> {}

unsafe fn __static_init_SaveTanya_131() -> SaveTanya_131_SyncCell<bool> {
    SaveTanya_131_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SaveTanya_131: std::sync::OnceLock<SaveTanya_131_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_131_get() -> &'static bool {
    &SaveTanya_131.get_or_init(|| unsafe { __static_init_SaveTanya_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_131_get_mut() -> &'static mut bool {
    let cell = SaveTanya_131.get_or_init(|| unsafe { __static_init_SaveTanya_131() });
    &mut (*(cell as *const SaveTanya_131_SyncCell<bool> as *mut SaveTanya_131_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_132_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_132_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_132_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_132() -> BuildLevel_132_SyncCell<i32> {
    BuildLevel_132_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_132: std::sync::OnceLock<BuildLevel_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_132_get() -> &'static i32 {
    &BuildLevel_132.get_or_init(|| unsafe { __static_init_BuildLevel_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_132_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_132.get_or_init(|| unsafe { __static_init_BuildLevel_132() });
    &mut (*(cell as *const BuildLevel_132_SyncCell<i32> as *mut BuildLevel_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_133_SyncCell<T> {}
unsafe impl<T> Send for Seed_133_SyncCell<T> {}

unsafe fn __static_init_Seed_133() -> Seed_133_SyncCell<i64> {
    Seed_133_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static Seed_133: std::sync::OnceLock<Seed_133_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_133_get() -> &'static i64 {
    &Seed_133.get_or_init(|| unsafe { __static_init_Seed_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_133_get_mut() -> &'static mut i64 {
    let cell = Seed_133.get_or_init(|| unsafe { __static_init_Seed_133() });
    &mut (*(cell as *const Seed_133_SyncCell<i64> as *mut Seed_133_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CustomSeed_134_SyncCell<T>(T);
impl<T> std::ops::Deref for CustomSeed_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CustomSeed_134_SyncCell<T> {}
unsafe impl<T> Send for CustomSeed_134_SyncCell<T> {}

unsafe fn __static_init_CustomSeed_134() -> CustomSeed_134_SyncCell<u16> {
    CustomSeed_134_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static CustomSeed_134: std::sync::OnceLock<CustomSeed_134_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_134_get() -> &'static u16 {
    &CustomSeed_134.get_or_init(|| unsafe { __static_init_CustomSeed_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_134_get_mut() -> &'static mut u16 {
    let cell = CustomSeed_134.get_or_init(|| unsafe { __static_init_CustomSeed_134() });
    &mut (*(cell as *const CustomSeed_134_SyncCell<u16> as *mut CustomSeed_134_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_135_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_135_SyncCell<T> {}
unsafe impl<T> Send for Whom_135_SyncCell<T> {}

unsafe fn __static_init_Whom_135() -> Whom_135_SyncCell<HousesType> {
    Whom_135_SyncCell(unsafe {  HousesType_HOUSE_GOOD 
    })
}

/// The static, initialised exactly once.
pub static Whom_135: std::sync::OnceLock<Whom_135_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_135_get() -> &'static HousesType {
    &Whom_135.get_or_init(|| unsafe { __static_init_Whom_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_135_get_mut() -> &'static mut HousesType {
    let cell = Whom_135.get_or_init(|| unsafe { __static_init_Whom_135() });
    &mut (*(cell as *const Whom_135_SyncCell<HousesType> as *mut Whom_135_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AntsEnabled_136_SyncCell<T>(T);
impl<T> std::ops::Deref for AntsEnabled_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AntsEnabled_136_SyncCell<T> {}
unsafe impl<T> Send for AntsEnabled_136_SyncCell<T> {}

unsafe fn __static_init_AntsEnabled_136() -> AntsEnabled_136_SyncCell<bool> {
    AntsEnabled_136_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static AntsEnabled_136: std::sync::OnceLock<AntsEnabled_136_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_136_get() -> &'static bool {
    &AntsEnabled_136.get_or_init(|| unsafe { __static_init_AntsEnabled_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_136_get_mut() -> &'static mut bool {
    let cell = AntsEnabled_136.get_or_init(|| unsafe { __static_init_AntsEnabled_136() });
    &mut (*(cell as *const AntsEnabled_136_SyncCell<bool> as *mut AntsEnabled_136_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewUnitsEnabled_137_SyncCell<T>(T);
impl<T> std::ops::Deref for NewUnitsEnabled_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewUnitsEnabled_137_SyncCell<T> {}
unsafe impl<T> Send for NewUnitsEnabled_137_SyncCell<T> {}

unsafe fn __static_init_NewUnitsEnabled_137() -> NewUnitsEnabled_137_SyncCell<bool> {
    NewUnitsEnabled_137_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NewUnitsEnabled_137: std::sync::OnceLock<NewUnitsEnabled_137_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_137_get() -> &'static bool {
    &NewUnitsEnabled_137.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_137_get_mut() -> &'static mut bool {
    let cell = NewUnitsEnabled_137.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_137() });
    &mut (*(cell as *const NewUnitsEnabled_137_SyncCell<bool> as *mut NewUnitsEnabled_137_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SecretUnitsEnabled_138_SyncCell<T>(T);
impl<T> std::ops::Deref for SecretUnitsEnabled_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SecretUnitsEnabled_138_SyncCell<T> {}
unsafe impl<T> Send for SecretUnitsEnabled_138_SyncCell<T> {}

unsafe fn __static_init_SecretUnitsEnabled_138() -> SecretUnitsEnabled_138_SyncCell<bool> {
    SecretUnitsEnabled_138_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SecretUnitsEnabled_138: std::sync::OnceLock<SecretUnitsEnabled_138_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_138_get() -> &'static bool {
    &SecretUnitsEnabled_138.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_138_get_mut() -> &'static mut bool {
    let cell = SecretUnitsEnabled_138.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_138() });
    &mut (*(cell as *const SecretUnitsEnabled_138_SyncCell<bool> as *mut SecretUnitsEnabled_138_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bAftermathMultiplayer_139_SyncCell<T>(T);
impl<T> std::ops::Deref for bAftermathMultiplayer_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bAftermathMultiplayer_139_SyncCell<T> {}
unsafe impl<T> Send for bAftermathMultiplayer_139_SyncCell<T> {}

unsafe fn __static_init_bAftermathMultiplayer_139() -> bAftermathMultiplayer_139_SyncCell<bool> {
    bAftermathMultiplayer_139_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static bAftermathMultiplayer_139: std::sync::OnceLock<bAftermathMultiplayer_139_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_139_get() -> &'static bool {
    &bAftermathMultiplayer_139.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_139_get_mut() -> &'static mut bool {
    let cell = bAftermathMultiplayer_139.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_139() });
    &mut (*(cell as *const bAftermathMultiplayer_139_SyncCell<bool> as *mut bAftermathMultiplayer_139_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_140_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_140_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_140_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_140() -> RequiredCD_140_SyncCell<i32> {
    RequiredCD_140_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_140: std::sync::OnceLock<RequiredCD_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_140_get() -> &'static i32 {
    &RequiredCD_140.get_or_init(|| unsafe { __static_init_RequiredCD_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_140_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_140.get_or_init(|| unsafe { __static_init_RequiredCD_140() });
    &mut (*(cell as *const RequiredCD_140_SyncCell<i32> as *mut RequiredCD_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoresPresent_141_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoresPresent_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoresPresent_141_SyncCell<T> {}
unsafe impl<T> Send for ScoresPresent_141_SyncCell<T> {}

unsafe fn __static_init_ScoresPresent_141() -> ScoresPresent_141_SyncCell<bool> {
    ScoresPresent_141_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScoresPresent_141: std::sync::OnceLock<ScoresPresent_141_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_141_get() -> &'static bool {
    &ScoresPresent_141.get_or_init(|| unsafe { __static_init_ScoresPresent_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_141_get_mut() -> &'static mut bool {
    let cell = ScoresPresent_141.get_or_init(|| unsafe { __static_init_ScoresPresent_141() });
    &mut (*(cell as *const ScoresPresent_141_SyncCell<bool> as *mut ScoresPresent_141_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SampleType_142_SyncCell<T>(T);
impl<T> std::ops::Deref for SampleType_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SampleType_142_SyncCell<T> {}
unsafe impl<T> Send for SampleType_142_SyncCell<T> {}

unsafe fn __static_init_SampleType_142() -> SampleType_142_SyncCell<i32> {
    SampleType_142_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SampleType_142: std::sync::OnceLock<SampleType_142_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SampleType_142_get() -> &'static i32 {
    &SampleType_142.get_or_init(|| unsafe { __static_init_SampleType_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SampleType_142_get_mut() -> &'static mut i32 {
    let cell = SampleType_142.get_or_init(|| unsafe { __static_init_SampleType_142() });
    &mut (*(cell as *const SampleType_142_SyncCell<i32> as *mut SampleType_142_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpawnedFromWChat_143_SyncCell<T>(T);
impl<T> std::ops::Deref for SpawnedFromWChat_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpawnedFromWChat_143_SyncCell<T> {}
unsafe impl<T> Send for SpawnedFromWChat_143_SyncCell<T> {}

unsafe fn __static_init_SpawnedFromWChat_143() -> SpawnedFromWChat_143_SyncCell<bool> {
    SpawnedFromWChat_143_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SpawnedFromWChat_143: std::sync::OnceLock<SpawnedFromWChat_143_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_143_get() -> &'static bool {
    &SpawnedFromWChat_143.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_143_get_mut() -> &'static mut bool {
    let cell = SpawnedFromWChat_143.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_143() });
    &mut (*(cell as *const SpawnedFromWChat_143_SyncCell<bool> as *mut SpawnedFromWChat_143_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Metal12FontPtr_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Metal12FontPtr_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Metal12FontPtr_144_SyncCell<T> {}
unsafe impl<T> Send for Metal12FontPtr_144_SyncCell<T> {}

unsafe fn __static_init_Metal12FontPtr_144() -> Metal12FontPtr_144_SyncCell<*const c_char> {
    Metal12FontPtr_144_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Metal12FontPtr_144: std::sync::OnceLock<Metal12FontPtr_144_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_144_get() -> &'static *const c_char {
    &Metal12FontPtr_144.get_or_init(|| unsafe { __static_init_Metal12FontPtr_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_144_get_mut() -> &'static mut *const c_char {
    let cell = Metal12FontPtr_144.get_or_init(|| unsafe { __static_init_Metal12FontPtr_144() });
    &mut (*(cell as *const Metal12FontPtr_144_SyncCell<*const c_char> as *mut Metal12FontPtr_144_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapFontPtr_145_SyncCell<T>(T);
impl<T> std::ops::Deref for MapFontPtr_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapFontPtr_145_SyncCell<T> {}
unsafe impl<T> Send for MapFontPtr_145_SyncCell<T> {}

unsafe fn __static_init_MapFontPtr_145() -> MapFontPtr_145_SyncCell<*const c_char> {
    MapFontPtr_145_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static MapFontPtr_145: std::sync::OnceLock<MapFontPtr_145_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_145_get() -> &'static *const c_char {
    &MapFontPtr_145.get_or_init(|| unsafe { __static_init_MapFontPtr_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_145_get_mut() -> &'static mut *const c_char {
    let cell = MapFontPtr_145.get_or_init(|| unsafe { __static_init_MapFontPtr_145() });
    &mut (*(cell as *const MapFontPtr_145_SyncCell<*const c_char> as *mut MapFontPtr_145_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font6Ptr_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Font6Ptr_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font6Ptr_146_SyncCell<T> {}
unsafe impl<T> Send for Font6Ptr_146_SyncCell<T> {}

unsafe fn __static_init_Font6Ptr_146() -> Font6Ptr_146_SyncCell<*const c_char> {
    Font6Ptr_146_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font6Ptr_146: std::sync::OnceLock<Font6Ptr_146_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_146_get() -> &'static *const c_char {
    &Font6Ptr_146.get_or_init(|| unsafe { __static_init_Font6Ptr_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_146_get_mut() -> &'static mut *const c_char {
    let cell = Font6Ptr_146.get_or_init(|| unsafe { __static_init_Font6Ptr_146() });
    &mut (*(cell as *const Font6Ptr_146_SyncCell<*const c_char> as *mut Font6Ptr_146_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GradFont6Ptr_147_SyncCell<T>(T);
impl<T> std::ops::Deref for GradFont6Ptr_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GradFont6Ptr_147_SyncCell<T> {}
unsafe impl<T> Send for GradFont6Ptr_147_SyncCell<T> {}

unsafe fn __static_init_GradFont6Ptr_147() -> GradFont6Ptr_147_SyncCell<*const c_char> {
    GradFont6Ptr_147_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static GradFont6Ptr_147: std::sync::OnceLock<GradFont6Ptr_147_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_147_get() -> &'static *const c_char {
    &GradFont6Ptr_147.get_or_init(|| unsafe { __static_init_GradFont6Ptr_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_147_get_mut() -> &'static mut *const c_char {
    let cell = GradFont6Ptr_147.get_or_init(|| unsafe { __static_init_GradFont6Ptr_147() });
    &mut (*(cell as *const GradFont6Ptr_147_SyncCell<*const c_char> as *mut GradFont6Ptr_147_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorFont_148_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorFont_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorFont_148_SyncCell<T> {}
unsafe impl<T> Send for EditorFont_148_SyncCell<T> {}

unsafe fn __static_init_EditorFont_148() -> EditorFont_148_SyncCell<*const c_char> {
    EditorFont_148_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static EditorFont_148: std::sync::OnceLock<EditorFont_148_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_148_get() -> &'static *const c_char {
    &EditorFont_148.get_or_init(|| unsafe { __static_init_EditorFont_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_148_get_mut() -> &'static mut *const c_char {
    let cell = EditorFont_148.get_or_init(|| unsafe { __static_init_EditorFont_148() });
    &mut (*(cell as *const EditorFont_148_SyncCell<*const c_char> as *mut EditorFont_148_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font8Ptr_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Font8Ptr_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font8Ptr_149_SyncCell<T> {}
unsafe impl<T> Send for Font8Ptr_149_SyncCell<T> {}

unsafe fn __static_init_Font8Ptr_149() -> Font8Ptr_149_SyncCell<*const c_char> {
    Font8Ptr_149_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font8Ptr_149: std::sync::OnceLock<Font8Ptr_149_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_149_get() -> &'static *const c_char {
    &Font8Ptr_149.get_or_init(|| unsafe { __static_init_Font8Ptr_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_149_get_mut() -> &'static mut *const c_char {
    let cell = Font8Ptr_149.get_or_init(|| unsafe { __static_init_Font8Ptr_149() });
    &mut (*(cell as *const Font8Ptr_149_SyncCell<*const c_char> as *mut Font8Ptr_149_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontPtr_150_SyncCell<T>(T);
impl<T> std::ops::Deref for FontPtr_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontPtr_150_SyncCell<T> {}
unsafe impl<T> Send for FontPtr_150_SyncCell<T> {}

unsafe fn __static_init_FontPtr_150() -> FontPtr_150_SyncCell<*mut c_char> {
    FontPtr_150_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FontPtr_150: std::sync::OnceLock<FontPtr_150_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_150_get() -> &'static *mut c_char {
    &FontPtr_150.get_or_init(|| unsafe { __static_init_FontPtr_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_150_get_mut() -> &'static mut *mut c_char {
    let cell = FontPtr_150.get_or_init(|| unsafe { __static_init_FontPtr_150() });
    &mut (*(cell as *const FontPtr_150_SyncCell<*mut c_char> as *mut FontPtr_150_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font3Ptr_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Font3Ptr_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font3Ptr_151_SyncCell<T> {}
unsafe impl<T> Send for Font3Ptr_151_SyncCell<T> {}

unsafe fn __static_init_Font3Ptr_151() -> Font3Ptr_151_SyncCell<*const c_char> {
    Font3Ptr_151_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font3Ptr_151: std::sync::OnceLock<Font3Ptr_151_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_151_get() -> &'static *const c_char {
    &Font3Ptr_151.get_or_init(|| unsafe { __static_init_Font3Ptr_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_151_get_mut() -> &'static mut *const c_char {
    let cell = Font3Ptr_151.get_or_init(|| unsafe { __static_init_Font3Ptr_151() });
    &mut (*(cell as *const Font3Ptr_151_SyncCell<*const c_char> as *mut Font3Ptr_151_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreFontPtr_152_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreFontPtr_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreFontPtr_152_SyncCell<T> {}
unsafe impl<T> Send for ScoreFontPtr_152_SyncCell<T> {}

unsafe fn __static_init_ScoreFontPtr_152() -> ScoreFontPtr_152_SyncCell<*const c_char> {
    ScoreFontPtr_152_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ScoreFontPtr_152: std::sync::OnceLock<ScoreFontPtr_152_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_152_get() -> &'static *const c_char {
    &ScoreFontPtr_152.get_or_init(|| unsafe { __static_init_ScoreFontPtr_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_152_get_mut() -> &'static mut *const c_char {
    let cell = ScoreFontPtr_152.get_or_init(|| unsafe { __static_init_ScoreFontPtr_152() });
    &mut (*(cell as *const ScoreFontPtr_152_SyncCell<*const c_char> as *mut ScoreFontPtr_152_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontLEDPtr_153_SyncCell<T>(T);
impl<T> std::ops::Deref for FontLEDPtr_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontLEDPtr_153_SyncCell<T> {}
unsafe impl<T> Send for FontLEDPtr_153_SyncCell<T> {}

unsafe fn __static_init_FontLEDPtr_153() -> FontLEDPtr_153_SyncCell<*const c_char> {
    FontLEDPtr_153_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static FontLEDPtr_153: std::sync::OnceLock<FontLEDPtr_153_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_153_get() -> &'static *const c_char {
    &FontLEDPtr_153.get_or_init(|| unsafe { __static_init_FontLEDPtr_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_153_get_mut() -> &'static mut *const c_char {
    let cell = FontLEDPtr_153.get_or_init(|| unsafe { __static_init_FontLEDPtr_153() });
    &mut (*(cell as *const FontLEDPtr_153_SyncCell<*const c_char> as *mut FontLEDPtr_153_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VCRFontPtr_154_SyncCell<T>(T);
impl<T> std::ops::Deref for VCRFontPtr_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VCRFontPtr_154_SyncCell<T> {}
unsafe impl<T> Send for VCRFontPtr_154_SyncCell<T> {}

unsafe fn __static_init_VCRFontPtr_154() -> VCRFontPtr_154_SyncCell<*const c_char> {
    VCRFontPtr_154_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static VCRFontPtr_154: std::sync::OnceLock<VCRFontPtr_154_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_154_get() -> &'static *const c_char {
    &VCRFontPtr_154.get_or_init(|| unsafe { __static_init_VCRFontPtr_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_154_get_mut() -> &'static mut *const c_char {
    let cell = VCRFontPtr_154.get_or_init(|| unsafe { __static_init_VCRFontPtr_154() });
    &mut (*(cell as *const VCRFontPtr_154_SyncCell<*const c_char> as *mut VCRFontPtr_154_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeFontPtr_155_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeFontPtr_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeFontPtr_155_SyncCell<T> {}
unsafe impl<T> Send for TypeFontPtr_155_SyncCell<T> {}

unsafe fn __static_init_TypeFontPtr_155() -> TypeFontPtr_155_SyncCell<*const c_char> {
    TypeFontPtr_155_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TypeFontPtr_155: std::sync::OnceLock<TypeFontPtr_155_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_155_get() -> &'static *const c_char {
    &TypeFontPtr_155.get_or_init(|| unsafe { __static_init_TypeFontPtr_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_155_get_mut() -> &'static mut *const c_char {
    let cell = TypeFontPtr_155.get_or_init(|| unsafe { __static_init_TypeFontPtr_155() });
    &mut (*(cell as *const TypeFontPtr_155_SyncCell<*const c_char> as *mut TypeFontPtr_155_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_112_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_112_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_112_SyncCell<T> {}

unsafe fn __static_init_MainWindow_112() -> MainWindow_112_SyncCell<*mut c_void> {
    MainWindow_112_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainWindow_112: std::sync::OnceLock<MainWindow_112_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_112_get() -> &'static *mut c_void {
    &MainWindow_112.get_or_init(|| unsafe { __static_init_MainWindow_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_112_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_112.get_or_init(|| unsafe { __static_init_MainWindow_112() });
    &mut (*(cell as *const MainWindow_112_SyncCell<*mut c_void> as *mut MainWindow_112_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShowCommand_113_SyncCell<T>(T);
impl<T> std::ops::Deref for ShowCommand_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShowCommand_113_SyncCell<T> {}
unsafe impl<T> Send for ShowCommand_113_SyncCell<T> {}

unsafe fn __static_init_ShowCommand_113() -> ShowCommand_113_SyncCell<i32> {
    ShowCommand_113_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static ShowCommand_113: std::sync::OnceLock<ShowCommand_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_113_get() -> &'static i32 {
    &ShowCommand_113.get_or_init(|| unsafe { __static_init_ShowCommand_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_113_get_mut() -> &'static mut i32 {
    let cell = ShowCommand_113.get_or_init(|| unsafe { __static_init_ShowCommand_113() });
    &mut (*(cell as *const ShowCommand_113_SyncCell<i32> as *mut ShowCommand_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HKEY_LOCAL_MACHINE_114_SyncCell<T>(T);
impl<T> std::ops::Deref for HKEY_LOCAL_MACHINE_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HKEY_LOCAL_MACHINE_114_SyncCell<T> {}
unsafe impl<T> Send for HKEY_LOCAL_MACHINE_114_SyncCell<T> {}

unsafe fn __static_init_HKEY_LOCAL_MACHINE_114() -> HKEY_LOCAL_MACHINE_114_SyncCell<*mut c_void> {
    HKEY_LOCAL_MACHINE_114_SyncCell(unsafe {  (2147483650_i64 as *mut c_void) 
    })
}

/// The static, initialised exactly once.
pub static HKEY_LOCAL_MACHINE_114: std::sync::OnceLock<HKEY_LOCAL_MACHINE_114_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HKEY_LOCAL_MACHINE_114_get() -> &'static *mut c_void {
    &HKEY_LOCAL_MACHINE_114.get_or_init(|| unsafe { __static_init_HKEY_LOCAL_MACHINE_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HKEY_LOCAL_MACHINE_114_get_mut() -> &'static mut *mut c_void {
    let cell = HKEY_LOCAL_MACHINE_114.get_or_init(|| unsafe { __static_init_HKEY_LOCAL_MACHINE_114() });
    &mut (*(cell as *const HKEY_LOCAL_MACHINE_114_SyncCell<*mut c_void> as *mut HKEY_LOCAL_MACHINE_114_SyncCell<*mut c_void>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayCodes_54_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayCodes_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayCodes_54_SyncCell<T> {}
unsafe impl<T> Send for PlayCodes_54_SyncCell<T> {}

unsafe fn __static_init_PlayCodes_54() -> PlayCodes_54_SyncCell<[u32; 5]> {
    PlayCodes_54_SyncCell(unsafe { 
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
pub static PlayCodes_54: std::sync::OnceLock<PlayCodes_54_SyncCell<[u32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_54_get() -> &'static [u32; 5] {
    &PlayCodes_54.get_or_init(|| unsafe { __static_init_PlayCodes_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_54_get_mut() -> &'static mut [u32; 5] {
    let cell = PlayCodes_54.get_or_init(|| unsafe { __static_init_PlayCodes_54() });
    &mut (*(cell as *const PlayCodes_54_SyncCell<[u32; 5]> as *mut PlayCodes_54_SyncCell<[u32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheatCodes_55_SyncCell<T>(T);
impl<T> std::ops::Deref for CheatCodes_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CheatCodes_55_SyncCell<T> {}
unsafe impl<T> Send for CheatCodes_55_SyncCell<T> {}

unsafe fn __static_init_CheatCodes_55() -> CheatCodes_55_SyncCell<[u32; 11]> {
    CheatCodes_55_SyncCell(unsafe { 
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
pub static CheatCodes_55: std::sync::OnceLock<CheatCodes_55_SyncCell<[u32; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_55_get() -> &'static [u32; 11] {
    &CheatCodes_55.get_or_init(|| unsafe { __static_init_CheatCodes_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_55_get_mut() -> &'static mut [u32; 11] {
    let cell = CheatCodes_55.get_or_init(|| unsafe { __static_init_CheatCodes_55() });
    &mut (*(cell as *const CheatCodes_55_SyncCell<[u32; 11]> as *mut CheatCodes_55_SyncCell<[u32; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorCodes_56_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorCodes_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorCodes_56_SyncCell<T> {}
unsafe impl<T> Send for EditorCodes_56_SyncCell<T> {}

unsafe fn __static_init_EditorCodes_56() -> EditorCodes_56_SyncCell<[u32; 6]> {
    EditorCodes_56_SyncCell(unsafe { 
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
pub static EditorCodes_56: std::sync::OnceLock<EditorCodes_56_SyncCell<[u32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_56_get() -> &'static [u32; 6] {
    &EditorCodes_56.get_or_init(|| unsafe { __static_init_EditorCodes_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_56_get_mut() -> &'static mut [u32; 6] {
    let cell = EditorCodes_56.get_or_init(|| unsafe { __static_init_EditorCodes_56() });
    &mut (*(cell as *const EditorCodes_56_SyncCell<[u32; 6]> as *mut EditorCodes_56_SyncCell<[u32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keys_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Keys_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keys_53_SyncCell<T> {}
unsafe impl<T> Send for Keys_53_SyncCell<T> {}

unsafe fn __static_init_Keys_53() -> Keys_53_SyncCell<[c_char; 73]> {
    Keys_53_SyncCell(unsafe { 
        std::mem::transmute(
            *b"[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static Keys_53: std::sync::OnceLock<Keys_53_SyncCell<[c_char; 73]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keys_53_get() -> &'static [c_char; 73] {
    &Keys_53.get_or_init(|| unsafe { __static_init_Keys_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keys_53_get_mut() -> &'static mut [c_char; 73] {
    let cell = Keys_53.get_or_init(|| unsafe { __static_init_Keys_53() });
    &mut (*(cell as *const Keys_53_SyncCell<[c_char; 73]> as *mut Keys_53_SyncCell<[c_char; 73]>)).0
}
pub unsafe fn WWMessageBox_157() -> *mut WWMessageBoxClass {
    return &mut (*box_158_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct box_158_SyncCell<T>(T);
impl<T> std::ops::Deref for box_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for box_158_SyncCell<T> {}
unsafe impl<T> Send for box_158_SyncCell<T> {}

unsafe fn __static_init_box_158() -> box_158_SyncCell<WWMessageBoxClass> {
    box_158_SyncCell(unsafe {  <WWMessageBoxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static box_158: std::sync::OnceLock<box_158_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn box_158_get() -> &'static WWMessageBoxClass {
    &box_158.get_or_init(|| unsafe { __static_init_box_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn box_158_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = box_158.get_or_init(|| unsafe { __static_init_box_158() });
    &mut (*(cell as *const box_158_SyncCell<WWMessageBoxClass> as *mut box_158_SyncCell<WWMessageBoxClass>)).0
}
pub unsafe fn GetSystemTime_159(mut t: *mut SYSTEMTIME) {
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
pub unsafe fn SetForegroundWindow_160(mut hwnd: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn ShowWindow_161(mut hwnd: *mut c_void, mut cmd: i32) -> i32 {
    return 1;
}
pub unsafe fn ShowCursor_162(mut show: bool) -> i32 {
    return 1;
}
pub unsafe fn FindFirstFile_163(
    mut path: *const c_char,
    mut data: *mut WIN32_FIND_DATA,
) -> *mut c_void {
    return ((-1_i32 as i64) as *mut c_void);
}
pub unsafe fn FindNextFile_164(
    mut handle: *mut c_void,
    mut data: *mut WIN32_FIND_DATA,
) -> i32 {
    return 0;
}
pub unsafe fn FindClose_165(mut handle: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn RegOpenKeyEx_166(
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
pub unsafe fn RegQueryValueEx_167(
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
pub unsafe fn RegCloseKey_168(mut key: *mut c_void) -> i64 {
    return 0_i64;
}
pub unsafe fn Hide_Mouse_169() {}
pub unsafe fn Show_Mouse_170() {}
pub unsafe fn Call_Back_171() {}
pub unsafe fn Set_Logic_Page_172(mut page: i32) {}
pub unsafe fn Load_Title_Screen_173(
    mut name: *const c_char,
    mut page: *mut GraphicBufferClass,
    mut palette: *mut u8,
) {
}
pub unsafe fn Load_Picture_174(
    mut name: *const c_char,
    dest: *mut GraphicBufferClass,
    src: *mut GraphicBufferClass,
    mut palette: *mut PaletteClass,
    mut mode: i32,
) {
}
pub unsafe fn Fancy_Text_Print_175(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: i32,
) {
}
pub unsafe fn Set_Font_176(mut font: *const c_char) {}
pub unsafe fn Set_Shape_Buffer_177(mut buffer: *mut u8, mut size: i64) {}
pub unsafe fn Play_Movie_178(mut movie: VQType, mut theme: ThemeType, mut captions: bool) {
    (*StubRecord_22_get_mut())
        .PlayMovie
        .postfix_inc();
    (*StubRecord_22_get_mut()).LastMovie = (movie as i32);
    (*StubRecord_22_get_mut()).LastTheme = (theme as i32);
}
pub unsafe fn Main_Menu_179(mut timeout: i32) -> i32 {
    return (*StubRecord_22_get_mut()).MainMenuResult;
}
pub unsafe fn Force_CD_Available_180(mut cd: i32) -> bool {
    (*StubRecord_22_get_mut())
        .ForceCD
        .postfix_inc();
    return (((*StubRecord_22_get_mut()).ForceCDResult)
        != (0));
}
pub unsafe fn Is_Aftermath_Installed_181() -> bool {
    return (*StubRecord_22_get_mut()).AftermathInstalled;
}
pub unsafe fn Is_Counterstrike_Installed_182() -> bool {
    return (*StubRecord_22_get_mut()).CounterstrikeInstalled;
}
pub unsafe fn Expansion_Dialog_183(mut counterstrike: bool) -> bool {
    return (*StubRecord_22_get_mut()).ExpansionDialogResult;
}
pub unsafe fn Fetch_Difficulty_184() -> i32 {
    return (*StubRecord_22_get_mut()).DifficultyResult;
}
pub unsafe fn Fetch_Difficulty_185(mut after: bool) -> i32 {
    return (*StubRecord_22_get_mut()).DifficultyResult;
}
pub unsafe fn Choose_Side_186() {}
pub unsafe fn Start_Scenario_187(mut name: *const c_char) -> bool {
    return (*StubRecord_22_get_mut()).StartScenarioResult;
}
pub unsafe fn Select_MPlayer_Game_188() -> GameType {
    return GameType_GAME_NORMAL;
}
pub unsafe fn Init_Network_189() -> bool {
    return (*StubRecord_22_get_mut()).InitNetworkResult;
}
pub unsafe fn Remote_Connect_190() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Server_Remote_Connect_191() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Client_Remote_Connect_192() -> bool {
    return (*StubRecord_22_get_mut()).RemoteConnectResult;
}
pub unsafe fn Read_Game_Options_193(mut name: *const c_char) {}
pub unsafe fn Emergency_Exit_194(mut code: i32) {
    (*StubRecord_22_get_mut())
        .EmergencyExitCount
        .postfix_inc();
}
pub unsafe fn Prog_End_195(mut message: *const c_char, mut exitflag: bool) {
    (*StubRecord_22_get_mut())
        .ProgEndCount
        .postfix_inc();
}
pub unsafe fn Language_Name_196(mut name: *const c_char) -> *const c_char {
    return name;
}
pub unsafe fn Lepton_To_Pixel_197(mut lepton: i32) -> i32 {
    return lepton;
}
pub unsafe fn Get_Mouse_State_198() -> i32 {
    return 0;
}
pub unsafe fn Set_Mouse_Cursor_199(mut x: i32, mut y: i32, mut shape: *const c_void) {}
pub unsafe fn Extract_Shape_200(
    mut shapes: *const c_void,
    mut index: i32,
) -> *const c_void {
    return shapes;
}
pub unsafe fn WWDebugString_201(mut text: *const c_char) {}
pub unsafe fn Check_From_WChat_202(mut info: *mut c_void) {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame1_115_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame1_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame1_115_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame1_115_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame1_115() -> NewMaxAheadFrame1_115_SyncCell<i32> {
    NewMaxAheadFrame1_115_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame1_115: std::sync::OnceLock<NewMaxAheadFrame1_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_115_get() -> &'static i32 {
    &NewMaxAheadFrame1_115.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_115_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame1_115.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_115() });
    &mut (*(cell as *const NewMaxAheadFrame1_115_SyncCell<i32> as *mut NewMaxAheadFrame1_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame2_116_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame2_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame2_116_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame2_116_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame2_116() -> NewMaxAheadFrame2_116_SyncCell<i32> {
    NewMaxAheadFrame2_116_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame2_116: std::sync::OnceLock<NewMaxAheadFrame2_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_116_get() -> &'static i32 {
    &NewMaxAheadFrame2_116.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_116_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame2_116.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_116() });
    &mut (*(cell as *const NewMaxAheadFrame2_116_SyncCell<i32> as *mut NewMaxAheadFrame2_116_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Server_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Server_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Server_117_SyncCell<T> {}
unsafe impl<T> Send for Server_117_SyncCell<T> {}

unsafe fn __static_init_Server_117() -> Server_117_SyncCell<bool> {
    Server_117_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Server_117: std::sync::OnceLock<Server_117_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Server_117_get() -> &'static bool {
    &Server_117.get_or_init(|| unsafe { __static_init_Server_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Server_117_get_mut() -> &'static mut bool {
    let cell = Server_117.get_or_init(|| unsafe { __static_init_Server_117() });
    &mut (*(cell as *const Server_117_SyncCell<bool> as *mut Server_117_SyncCell<bool>)).0
}
pub unsafe fn Game_Registry_Key_203() -> *const c_char {
    return ((*szKey_204_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct szKey_204_SyncCell<T>(T);
impl<T> std::ops::Deref for szKey_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for szKey_204_SyncCell<T> {}
unsafe impl<T> Send for szKey_204_SyncCell<T> {}

unsafe fn __static_init_szKey_204() -> szKey_204_SyncCell<[c_char; 47]> {
    szKey_204_SyncCell(unsafe { 
        std::mem::transmute(*b"SOFTWARE\\Westwood\\Red Alert Windows 95 Edition\0")
    
    })
}

/// The static, initialised exactly once.
pub static szKey_204: std::sync::OnceLock<szKey_204_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn szKey_204_get() -> &'static [c_char; 47] {
    &szKey_204.get_or_init(|| unsafe { __static_init_szKey_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn szKey_204_get_mut() -> &'static mut [c_char; 47] {
    let cell = szKey_204.get_or_init(|| unsafe { __static_init_szKey_204() });
    &mut (*(cell as *const szKey_204_SyncCell<[c_char; 47]> as *mut szKey_204_SyncCell<[c_char; 47]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBuildPenalty_205_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBuildPenalty_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBuildPenalty_205_SyncCell<T> {}
unsafe impl<T> Send for UnitBuildPenalty_205_SyncCell<T> {}

unsafe fn __static_init_UnitBuildPenalty_205() -> UnitBuildPenalty_205_SyncCell<i32> {
    UnitBuildPenalty_205_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UnitBuildPenalty_205: std::sync::OnceLock<UnitBuildPenalty_205_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_205_get() -> &'static i32 {
    &UnitBuildPenalty_205.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_205_get_mut() -> &'static mut i32 {
    let cell = UnitBuildPenalty_205.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_205() });
    &mut (*(cell as *const UnitBuildPenalty_205_SyncCell<i32> as *mut UnitBuildPenalty_205_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandNumb_206_SyncCell<T>(T);
impl<T> std::ops::Deref for RandNumb_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandNumb_206_SyncCell<T> {}
unsafe impl<T> Send for RandNumb_206_SyncCell<T> {}

unsafe fn __static_init_RandNumb_206() -> RandNumb_206_SyncCell<i32> {
    RandNumb_206_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RandNumb_206: std::sync::OnceLock<RandNumb_206_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_206_get() -> &'static i32 {
    &RandNumb_206.get_or_init(|| unsafe { __static_init_RandNumb_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_206_get_mut() -> &'static mut i32 {
    let cell = RandNumb_206.get_or_init(|| unsafe { __static_init_RandNumb_206() });
    &mut (*(cell as *const RandNumb_206_SyncCell<i32> as *mut RandNumb_206_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_207_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_207_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_207_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_207() -> HeapPtr_207_SyncCell<*mut c_void> {
    HeapPtr_207_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_207: std::sync::OnceLock<HeapPtr_207_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_207_get() -> &'static *mut c_void {
    &HeapPtr_207.get_or_init(|| unsafe { __static_init_HeapPtr_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_207_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_207.get_or_init(|| unsafe { __static_init_HeapPtr_207() });
    &mut (*(cell as *const HeapPtr_207_SyncCell<*mut c_void> as *mut HeapPtr_207_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AircraftClass_ {}
impl CCPtr_AircraftClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_207_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_208_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_208_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_208_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_208() -> HeapPtr_208_SyncCell<*mut c_void> {
    HeapPtr_208_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_208: std::sync::OnceLock<HeapPtr_208_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_208_get() -> &'static *mut c_void {
    &HeapPtr_208.get_or_init(|| unsafe { __static_init_HeapPtr_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_208_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_208.get_or_init(|| unsafe { __static_init_HeapPtr_208() });
    &mut (*(cell as *const HeapPtr_208_SyncCell<*mut c_void> as *mut HeapPtr_208_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AnimClass_ {}
impl CCPtr_AnimClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_208_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_209_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_209_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_209_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_209() -> HeapPtr_209_SyncCell<*mut c_void> {
    HeapPtr_209_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_209: std::sync::OnceLock<HeapPtr_209_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_209_get() -> &'static *mut c_void {
    &HeapPtr_209.get_or_init(|| unsafe { __static_init_HeapPtr_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_209_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_209.get_or_init(|| unsafe { __static_init_HeapPtr_209() });
    &mut (*(cell as *const HeapPtr_209_SyncCell<*mut c_void> as *mut HeapPtr_209_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_BuildingClass_ {}
impl CCPtr_BuildingClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_209_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_210_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_210_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_210_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_210() -> HeapPtr_210_SyncCell<*mut c_void> {
    HeapPtr_210_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_210: std::sync::OnceLock<HeapPtr_210_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_210_get() -> &'static *mut c_void {
    &HeapPtr_210.get_or_init(|| unsafe { __static_init_HeapPtr_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_210_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_210.get_or_init(|| unsafe { __static_init_HeapPtr_210() });
    &mut (*(cell as *const HeapPtr_210_SyncCell<*mut c_void> as *mut HeapPtr_210_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_BulletClass_ {}
impl CCPtr_BulletClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_210_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_211_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_211_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_211_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_211() -> HeapPtr_211_SyncCell<*mut c_void> {
    HeapPtr_211_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_211: std::sync::OnceLock<HeapPtr_211_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_211_get() -> &'static *mut c_void {
    &HeapPtr_211.get_or_init(|| unsafe { __static_init_HeapPtr_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_211_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_211.get_or_init(|| unsafe { __static_init_HeapPtr_211() });
    &mut (*(cell as *const HeapPtr_211_SyncCell<*mut c_void> as *mut HeapPtr_211_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_FactoryClass_ {}
impl CCPtr_FactoryClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_211_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_212_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_212_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_212_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_212() -> HeapPtr_212_SyncCell<*mut c_void> {
    HeapPtr_212_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_212: std::sync::OnceLock<HeapPtr_212_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_212_get() -> &'static *mut c_void {
    &HeapPtr_212.get_or_init(|| unsafe { __static_init_HeapPtr_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_212_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_212.get_or_init(|| unsafe { __static_init_HeapPtr_212() });
    &mut (*(cell as *const HeapPtr_212_SyncCell<*mut c_void> as *mut HeapPtr_212_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_HouseClass_ {}
impl CCPtr_HouseClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_212_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_213_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_213_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_213_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_213() -> HeapPtr_213_SyncCell<*mut c_void> {
    HeapPtr_213_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_213: std::sync::OnceLock<HeapPtr_213_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_213_get() -> &'static *mut c_void {
    &HeapPtr_213.get_or_init(|| unsafe { __static_init_HeapPtr_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_213_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_213.get_or_init(|| unsafe { __static_init_HeapPtr_213() });
    &mut (*(cell as *const HeapPtr_213_SyncCell<*mut c_void> as *mut HeapPtr_213_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_InfantryClass_ {}
impl CCPtr_InfantryClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_213_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_214_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_214_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_214_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_214() -> HeapPtr_214_SyncCell<*mut c_void> {
    HeapPtr_214_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_214: std::sync::OnceLock<HeapPtr_214_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_214_get() -> &'static *mut c_void {
    &HeapPtr_214.get_or_init(|| unsafe { __static_init_HeapPtr_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_214_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_214.get_or_init(|| unsafe { __static_init_HeapPtr_214() });
    &mut (*(cell as *const HeapPtr_214_SyncCell<*mut c_void> as *mut HeapPtr_214_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_OverlayClass_ {}
impl CCPtr_OverlayClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_214_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_215_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_215_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_215_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_215() -> HeapPtr_215_SyncCell<*mut c_void> {
    HeapPtr_215_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_215: std::sync::OnceLock<HeapPtr_215_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_215_get() -> &'static *mut c_void {
    &HeapPtr_215.get_or_init(|| unsafe { __static_init_HeapPtr_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_215_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_215.get_or_init(|| unsafe { __static_init_HeapPtr_215() });
    &mut (*(cell as *const HeapPtr_215_SyncCell<*mut c_void> as *mut HeapPtr_215_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_SmudgeClass_ {}
impl CCPtr_SmudgeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_215_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_216_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_216_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_216_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_216() -> HeapPtr_216_SyncCell<*mut c_void> {
    HeapPtr_216_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_216: std::sync::OnceLock<HeapPtr_216_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_216_get() -> &'static *mut c_void {
    &HeapPtr_216.get_or_init(|| unsafe { __static_init_HeapPtr_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_216_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_216.get_or_init(|| unsafe { __static_init_HeapPtr_216() });
    &mut (*(cell as *const HeapPtr_216_SyncCell<*mut c_void> as *mut HeapPtr_216_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamClass_ {}
impl CCPtr_TeamClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_216_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_217_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_217_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_217_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_217() -> HeapPtr_217_SyncCell<*mut c_void> {
    HeapPtr_217_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_217: std::sync::OnceLock<HeapPtr_217_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_217_get() -> &'static *mut c_void {
    &HeapPtr_217.get_or_init(|| unsafe { __static_init_HeapPtr_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_217_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_217.get_or_init(|| unsafe { __static_init_HeapPtr_217() });
    &mut (*(cell as *const HeapPtr_217_SyncCell<*mut c_void> as *mut HeapPtr_217_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamTypeClass_ {}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_217_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_218_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_218_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_218_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_218() -> HeapPtr_218_SyncCell<*mut c_void> {
    HeapPtr_218_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_218: std::sync::OnceLock<HeapPtr_218_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_218_get() -> &'static *mut c_void {
    &HeapPtr_218.get_or_init(|| unsafe { __static_init_HeapPtr_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_218_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_218.get_or_init(|| unsafe { __static_init_HeapPtr_218() });
    &mut (*(cell as *const HeapPtr_218_SyncCell<*mut c_void> as *mut HeapPtr_218_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TemplateClass_ {}
impl CCPtr_TemplateClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_218_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_219_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_219_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_219_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_219() -> HeapPtr_219_SyncCell<*mut c_void> {
    HeapPtr_219_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_219: std::sync::OnceLock<HeapPtr_219_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_219_get() -> &'static *mut c_void {
    &HeapPtr_219.get_or_init(|| unsafe { __static_init_HeapPtr_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_219_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_219.get_or_init(|| unsafe { __static_init_HeapPtr_219() });
    &mut (*(cell as *const HeapPtr_219_SyncCell<*mut c_void> as *mut HeapPtr_219_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TerrainClass_ {}
impl CCPtr_TerrainClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_219_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_220_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_220_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_220_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_220() -> HeapPtr_220_SyncCell<*mut c_void> {
    HeapPtr_220_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_220: std::sync::OnceLock<HeapPtr_220_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_220_get() -> &'static *mut c_void {
    &HeapPtr_220.get_or_init(|| unsafe { __static_init_HeapPtr_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_220_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_220.get_or_init(|| unsafe { __static_init_HeapPtr_220() });
    &mut (*(cell as *const HeapPtr_220_SyncCell<*mut c_void> as *mut HeapPtr_220_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerClass_ {}
impl CCPtr_TriggerClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_220_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_221_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_221_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_221_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_221() -> HeapPtr_221_SyncCell<*mut c_void> {
    HeapPtr_221_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_221: std::sync::OnceLock<HeapPtr_221_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_221_get() -> &'static *mut c_void {
    &HeapPtr_221.get_or_init(|| unsafe { __static_init_HeapPtr_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_221_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_221.get_or_init(|| unsafe { __static_init_HeapPtr_221() });
    &mut (*(cell as *const HeapPtr_221_SyncCell<*mut c_void> as *mut HeapPtr_221_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerTypeClass_ {}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_221_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_222_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_222_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_222_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_222() -> HeapPtr_222_SyncCell<*mut c_void> {
    HeapPtr_222_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_222: std::sync::OnceLock<HeapPtr_222_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_222_get() -> &'static *mut c_void {
    &HeapPtr_222.get_or_init(|| unsafe { __static_init_HeapPtr_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_222_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_222.get_or_init(|| unsafe { __static_init_HeapPtr_222() });
    &mut (*(cell as *const HeapPtr_222_SyncCell<*mut c_void> as *mut HeapPtr_222_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_HouseTypeClass_ {}
impl CCPtr_HouseTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_222_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_223_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_223_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_223_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_223() -> HeapPtr_223_SyncCell<*mut c_void> {
    HeapPtr_223_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_223: std::sync::OnceLock<HeapPtr_223_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_223_get() -> &'static *mut c_void {
    &HeapPtr_223.get_or_init(|| unsafe { __static_init_HeapPtr_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_223_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_223.get_or_init(|| unsafe { __static_init_HeapPtr_223() });
    &mut (*(cell as *const HeapPtr_223_SyncCell<*mut c_void> as *mut HeapPtr_223_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_BuildingTypeClass_ {}
impl CCPtr_BuildingTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_223_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_224_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_224_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_224_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_224() -> HeapPtr_224_SyncCell<*mut c_void> {
    HeapPtr_224_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_224: std::sync::OnceLock<HeapPtr_224_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_224_get() -> &'static *mut c_void {
    &HeapPtr_224.get_or_init(|| unsafe { __static_init_HeapPtr_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_224_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_224.get_or_init(|| unsafe { __static_init_HeapPtr_224() });
    &mut (*(cell as *const HeapPtr_224_SyncCell<*mut c_void> as *mut HeapPtr_224_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AircraftTypeClass_ {}
impl CCPtr_AircraftTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_224_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_225_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_225_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_225_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_225() -> HeapPtr_225_SyncCell<*mut c_void> {
    HeapPtr_225_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_225: std::sync::OnceLock<HeapPtr_225_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_225_get() -> &'static *mut c_void {
    &HeapPtr_225.get_or_init(|| unsafe { __static_init_HeapPtr_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_225_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_225.get_or_init(|| unsafe { __static_init_HeapPtr_225() });
    &mut (*(cell as *const HeapPtr_225_SyncCell<*mut c_void> as *mut HeapPtr_225_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_InfantryTypeClass_ {}
impl CCPtr_InfantryTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_225_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_226_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_226_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_226_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_226() -> HeapPtr_226_SyncCell<*mut c_void> {
    HeapPtr_226_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_226: std::sync::OnceLock<HeapPtr_226_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_226_get() -> &'static *mut c_void {
    &HeapPtr_226.get_or_init(|| unsafe { __static_init_HeapPtr_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_226_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_226.get_or_init(|| unsafe { __static_init_HeapPtr_226() });
    &mut (*(cell as *const HeapPtr_226_SyncCell<*mut c_void> as *mut HeapPtr_226_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_BulletTypeClass_ {}
impl CCPtr_BulletTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_226_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_227_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_227_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_227_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_227() -> HeapPtr_227_SyncCell<*mut c_void> {
    HeapPtr_227_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_227: std::sync::OnceLock<HeapPtr_227_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_227_get() -> &'static *mut c_void {
    &HeapPtr_227.get_or_init(|| unsafe { __static_init_HeapPtr_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_227_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_227.get_or_init(|| unsafe { __static_init_HeapPtr_227() });
    &mut (*(cell as *const HeapPtr_227_SyncCell<*mut c_void> as *mut HeapPtr_227_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AnimTypeClass_ {}
impl CCPtr_AnimTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_227_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_228_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_228_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_228_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_228() -> HeapPtr_228_SyncCell<*mut c_void> {
    HeapPtr_228_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_228: std::sync::OnceLock<HeapPtr_228_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_228_get() -> &'static *mut c_void {
    &HeapPtr_228.get_or_init(|| unsafe { __static_init_HeapPtr_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_228_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_228.get_or_init(|| unsafe { __static_init_HeapPtr_228() });
    &mut (*(cell as *const HeapPtr_228_SyncCell<*mut c_void> as *mut HeapPtr_228_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_UnitTypeClass_ {}
impl CCPtr_UnitTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_228_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_229_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_229_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_229_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_229() -> HeapPtr_229_SyncCell<*mut c_void> {
    HeapPtr_229_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_229: std::sync::OnceLock<HeapPtr_229_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_229_get() -> &'static *mut c_void {
    &HeapPtr_229.get_or_init(|| unsafe { __static_init_HeapPtr_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_229_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_229.get_or_init(|| unsafe { __static_init_HeapPtr_229() });
    &mut (*(cell as *const HeapPtr_229_SyncCell<*mut c_void> as *mut HeapPtr_229_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_VesselTypeClass_ {}
impl CCPtr_VesselTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_229_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_230_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_230_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_230_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_230() -> HeapPtr_230_SyncCell<*mut c_void> {
    HeapPtr_230_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_230: std::sync::OnceLock<HeapPtr_230_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_230_get() -> &'static *mut c_void {
    &HeapPtr_230.get_or_init(|| unsafe { __static_init_HeapPtr_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_230_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_230.get_or_init(|| unsafe { __static_init_HeapPtr_230() });
    &mut (*(cell as *const HeapPtr_230_SyncCell<*mut c_void> as *mut HeapPtr_230_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TemplateTypeClass_ {}
impl CCPtr_TemplateTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_230_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_231_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_231_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_231_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_231() -> HeapPtr_231_SyncCell<*mut c_void> {
    HeapPtr_231_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_231: std::sync::OnceLock<HeapPtr_231_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_231_get() -> &'static *mut c_void {
    &HeapPtr_231.get_or_init(|| unsafe { __static_init_HeapPtr_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_231_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_231.get_or_init(|| unsafe { __static_init_HeapPtr_231() });
    &mut (*(cell as *const HeapPtr_231_SyncCell<*mut c_void> as *mut HeapPtr_231_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TerrainTypeClass_ {}
impl CCPtr_TerrainTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_231_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_232_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_232_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_232_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_232() -> HeapPtr_232_SyncCell<*mut c_void> {
    HeapPtr_232_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_232: std::sync::OnceLock<HeapPtr_232_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_232_get() -> &'static *mut c_void {
    &HeapPtr_232.get_or_init(|| unsafe { __static_init_HeapPtr_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_232_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_232.get_or_init(|| unsafe { __static_init_HeapPtr_232() });
    &mut (*(cell as *const HeapPtr_232_SyncCell<*mut c_void> as *mut HeapPtr_232_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_OverlayTypeClass_ {}
impl CCPtr_OverlayTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_232_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HeapPtr_233_SyncCell<T>(T);
impl<T> std::ops::Deref for HeapPtr_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HeapPtr_233_SyncCell<T> {}
unsafe impl<T> Send for HeapPtr_233_SyncCell<T> {}

unsafe fn __static_init_HeapPtr_233() -> HeapPtr_233_SyncCell<*mut c_void> {
    HeapPtr_233_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HeapPtr_233: std::sync::OnceLock<HeapPtr_233_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_233_get() -> &'static *mut c_void {
    &HeapPtr_233.get_or_init(|| unsafe { __static_init_HeapPtr_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HeapPtr_233_get_mut() -> &'static mut *mut c_void {
    let cell = HeapPtr_233.get_or_init(|| unsafe { __static_init_HeapPtr_233() });
    &mut (*(cell as *const HeapPtr_233_SyncCell<*mut c_void> as *mut HeapPtr_233_SyncCell<*mut c_void>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_SmudgeTypeClass_ {}
impl CCPtr_SmudgeTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut c_void) {
        (*HeapPtr_233_get_mut()) = ptr;
        (*StubRecord_22_get_mut())
            .CCPtrSet
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarScheme_234_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarScheme_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarScheme_234_SyncCell<T> {}
unsafe impl<T> Send for SidebarScheme_234_SyncCell<T> {}

unsafe fn __static_init_SidebarScheme_234() -> SidebarScheme_234_SyncCell<RemapControlType> {
    SidebarScheme_234_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SidebarScheme_234: std::sync::OnceLock<SidebarScheme_234_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarScheme_234_get() -> &'static RemapControlType {
    &SidebarScheme_234.get_or_init(|| unsafe { __static_init_SidebarScheme_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarScheme_234_get_mut() -> &'static mut RemapControlType {
    let cell = SidebarScheme_234.get_or_init(|| unsafe { __static_init_SidebarScheme_234() });
    &mut (*(cell as *const SidebarScheme_234_SyncCell<RemapControlType> as *mut SidebarScheme_234_SyncCell<RemapControlType>)).0
}
pub unsafe fn Load_Prolog_Page_235() {
    (unsafe { Hide_Mouse_169() });
    (unsafe {
        Load_Title_Screen_173(
            c"PROLOG.PCX".as_ptr(),
            (&raw mut (*HidPage_33_get_mut())
                as *mut GraphicBufferClass),
            (unsafe {
                PaletteClass::Get_Data_2(
                    &raw mut (*CCPalette_27_get_mut()),
                )
            }),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*HidPage_33_get_mut()),
            &mut (*SeenPage_34_get_mut()),
        )
    });
    (unsafe {
        PaletteClass::Set_4(&raw mut (*CCPalette_27_get_mut()))
    });
    (unsafe { Show_Mouse_170() });
}
pub unsafe fn Init_Game_236(mut _a0: i32, mut _a1: *mut *mut c_char) -> bool {
    (unsafe { Init_Keys_237() });
    (unsafe { Bootstrap_238() });
    if !(*RunningFromEditor_125_get_mut()) {
        (unsafe { Init_Mouse_239() });
    }
    if ((*Special_64_get_mut()).IsFromInstall != 0) {
        (unsafe { Load_Prolog_Page_235() });
    }
    (unsafe { Init_Secondary_Mixfiles_240() });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*HouseTypes_82_get_mut()),
            (HousesType_HOUSE_COUNT as i32),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*BuildingTypes_83_get_mut()),
            (*STRUCT_COUNT_11_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*AircraftTypes_84_get_mut()),
            (*AIRCRAFT_COUNT_12_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*InfantryTypes_85_get_mut()),
            (*INFANTRY_COUNT_13_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*BulletTypes_86_get_mut()),
            (*BULLET_COUNT_14_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*AnimTypes_87_get_mut()),
            (*ANIM_COUNT_15_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*UnitTypes_88_get_mut()),
            (*UNIT_COUNT_16_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*VesselTypes_89_get_mut()),
            (*VESSEL_COUNT_17_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TemplateTypes_90_get_mut()),
            (*TEMPLATE_COUNT_18_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TerrainTypes_91_get_mut()),
            (*TERRAIN_COUNT_19_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*OverlayTypes_92_get_mut()),
            (*OVERLAY_COUNT_20_get_mut()),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*SmudgeTypes_93_get_mut()),
            (*SMUDGE_COUNT_21_get_mut()),
        )
    });
    (unsafe { HouseTypeClass::Init_Heap() });
    (unsafe { BuildingTypeClass::Init_Heap() });
    (unsafe { AircraftTypeClass::Init_Heap() });
    (unsafe { InfantryTypeClass::Init_Heap() });
    (unsafe { BulletTypeClass::Init_Heap() });
    (unsafe { AnimTypeClass::Init_Heap() });
    (unsafe { UnitTypeClass::Init_Heap() });
    (unsafe { VesselTypeClass::Init_Heap() });
    (unsafe { TemplateTypeClass::Init_Heap() });
    (unsafe { TerrainTypeClass::Init_Heap() });
    (unsafe { OverlayTypeClass::Init_Heap() });
    (unsafe { SmudgeTypeClass::Init_Heap() });
    (unsafe {
        CCPtr_AircraftClass_::Set_Heap(
            ((&raw mut (*Aircraft_94_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_AnimClass_::Set_Heap(
            ((&raw mut (*Anims_95_get_mut()) as *mut HeapStub)
                as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_BuildingClass_::Set_Heap(
            ((&raw mut (*Buildings_96_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_BulletClass_::Set_Heap(
            ((&raw mut (*Bullets_97_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_FactoryClass_::Set_Heap(
            ((&raw mut (*Factories_98_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_HouseClass_::Set_Heap(
            ((&raw mut (*Houses_99_get_mut()) as *mut HeapStub)
                as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_InfantryClass_::Set_Heap(
            ((&raw mut (*Infantry_100_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_OverlayClass_::Set_Heap(
            ((&raw mut (*Overlays_101_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_SmudgeClass_::Set_Heap(
            ((&raw mut (*Smudges_102_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TeamClass_::Set_Heap(
            ((&raw mut (*Teams_103_get_mut()) as *mut HeapStub)
                as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TeamTypeClass_::Set_Heap(
            ((&raw mut (*TeamTypes_104_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TemplateClass_::Set_Heap(
            ((&raw mut (*Templates_105_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TerrainClass_::Set_Heap(
            ((&raw mut (*Terrains_106_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TriggerClass_::Set_Heap(
            ((&raw mut (*Triggers_107_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TriggerTypeClass_::Set_Heap(
            ((&raw mut (*TriggerTypes_108_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_HouseTypeClass_::Set_Heap(
            ((&raw mut (*HouseTypes_82_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_BuildingTypeClass_::Set_Heap(
            ((&raw mut (*BuildingTypes_83_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_AircraftTypeClass_::Set_Heap(
            ((&raw mut (*AircraftTypes_84_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_InfantryTypeClass_::Set_Heap(
            ((&raw mut (*InfantryTypes_85_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_BulletTypeClass_::Set_Heap(
            ((&raw mut (*BulletTypes_86_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_AnimTypeClass_::Set_Heap(
            ((&raw mut (*AnimTypes_87_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_UnitTypeClass_::Set_Heap(
            ((&raw mut (*UnitTypes_88_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_VesselTypeClass_::Set_Heap(
            ((&raw mut (*VesselTypes_89_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TemplateTypeClass_::Set_Heap(
            ((&raw mut (*TemplateTypes_90_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_TerrainTypeClass_::Set_Heap(
            ((&raw mut (*TerrainTypes_91_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_OverlayTypeClass_::Set_Heap(
            ((&raw mut (*OverlayTypes_92_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    (unsafe {
        CCPtr_SmudgeTypeClass_::Set_Heap(
            ((&raw mut (*SmudgeTypes_93_get_mut())
                as *mut HeapStub) as *mut c_void),
        )
    });
    if (unsafe {
        INIClass::Load_3(
            &raw mut (*RuleINI_49_get_mut()),
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct_1(&raw mut __v, c"RULES.INI".as_ptr());
                __v
            },
            false,
        )
    }) {
        (unsafe {
            RulesClass::Process(
                &raw mut (*Rule_65_get_mut()),
                &mut (*RuleINI_49_get_mut()),
            )
        });
    }
    if (((unsafe { Is_Aftermath_Installed_181() }) as i32) == (true as i32)) {
        if (unsafe {
            INIClass::Load_3(
                &raw mut (*AftermathINI_50_get_mut()),
                {
                    let mut __v: CCFileClass = std::mem::zeroed();
                    CCFileClass::construct_1(&raw mut __v, c"AFTRMATH.INI".as_ptr());
                    __v
                },
                false,
            )
        }) {
            (unsafe {
                RulesClass::Process(
                    &raw mut (*Rule_65_get_mut()),
                    &mut (*AftermathINI_50_get_mut()),
                )
            });
        }
    }
    (*Session_69_get_mut()).MaxPlayers =
        (*Rule_65_get_mut()).MaxPlayers;
    (unsafe { Init_Heaps_241() });
    (unsafe { Anim_Init_242() });
    if (!((*Special_64_get_mut()).IsFromInstall != 0))
        && (!((*Special_64_get_mut()).IsFromWChat != 0))
    {
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_35_get_mut()),
            )
        });
        (unsafe { Play_Intro_243(false) });
        {
            let mut byte_0 = ((*CurrentPalette_32_get_mut())
                .as_mut_ptr() as *mut c_void) as *mut u8;
            for offset in 0..768_usize {
                *byte_0.offset(offset as isize) = 1 as u8;
            }
            ((*CurrentPalette_32_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*WhitePalette_28_get_mut()),
            )
        });
    } else {
        {
            let mut byte_0 = ((*CurrentPalette_32_get_mut())
                .as_mut_ptr() as *mut c_void) as *mut u8;
            for offset in 0..768_usize {
                *byte_0.offset(offset as isize) = 1 as u8;
            }
            ((*CurrentPalette_32_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
    }
    (unsafe { Init_Color_Remaps_244() });
    (unsafe { Set_Logic_Page_172((*SeenBuff_37_get_mut())) });
    if !((*Special_64_get_mut()).IsFromInstall != 0) {
        (unsafe { Load_Title_Page_245(true) });
        (unsafe { Hide_Mouse_169() });
        (unsafe {
            Fancy_Text_Print_175(
                511,
                ((160) * (2)),
                ((120) * (2)),
                (&mut (*ColorRemaps_24_get_mut())
                    [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                    as *mut RemapControlType),
                0,
                (((256) | (6)) | (32)),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe {
            PaletteClass::Set_5(
                &raw mut (*CCPalette_27_get_mut()),
                ((60) / (2)),
            )
        });
        (unsafe { Call_Back_171() });
    }
    (unsafe { Init_Bulk_Data_246() });
    (*Session_69_get_mut()).GamesPlayed = 0;
    (*Session_69_get_mut()).NumScores = 0;
    (*Session_69_get_mut()).CurGame = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Session_69_get_mut()).Score[(i) as usize]
                    .Name[(0) as usize] = ('\0' as c_char);
                (*Session_69_get_mut()).Score[(i) as usize]
                    .Wins = 0;
                {
                    let mut j: i32 = 0;
                    'loop__2: while ((j) < (4)) {
                        'for_body_2: {
                            (*Session_69_get_mut()).Score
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
    (*GamePalette_30_get_mut()) =
        (*CCPalette_27_get_mut());
    (*OriginalPalette_31_get_mut()) =
        (*CCPalette_27_get_mut());
    (unsafe {
        GameOptionsClass::Load_Settings(
            &raw mut (*Options_66_get_mut()),
        )
    });
    (unsafe {
        ChronalVortexClass::Stop(
            &raw mut (*ChronalVortex_81_get_mut()),
        )
    });
    (unsafe {
        ChronalVortexClass::Setup_Remap_Tables(
            &raw mut (*ChronalVortex_81_get_mut()),
            (*Scen_70_get_mut()).Theater,
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*const c_char; 25]>() as usize)
                .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
                as i32))
        {
            'for_body: {
                (*NameOverride_46_get_mut())
                    [(index) as usize] = std::ptr::null();
                (*NameIDOverride_47_get_mut())
                    [(index) as usize] = 0;
            }
            index.postfix_inc();
        }
    }
    return (true);
}
pub unsafe fn Select_Game_247(mut fade: bool) -> bool {
    let mut gameloaded: bool = false;
    let mut selection: i32 = 0_i32;
    let mut process: bool = true;
    let mut display: bool = true;
    let mut cdcheck: i32 = 0;
    let mut cs: bool = (unsafe { Is_Counterstrike_Installed_182() });
    (unsafe { Show_Mouse_170() });
    (*NewUnitsEnabled_137_get_mut()) = {
        (*SecretUnitsEnabled_138_get_mut()) = false;
        (*SecretUnitsEnabled_138_get_mut())
    };
    (unsafe {
        DDEClass::Enable(&raw mut (*DDEServer_75_get_mut()))
    });
    (*GameActive_118_get_mut()) = true;
    (unsafe {
        DoListStub::Init(&raw mut (*DoList_73_get_mut()))
    });
    (unsafe {
        DoListStub::Init(&raw mut (*OutList_74_get_mut()))
    });
    (*Frame_127_get_mut()) = 0;
    (unsafe {
        CountDownTimerClass::operator_assign_1(
            &raw mut (*Scen_70_get_mut()).MissionTimer,
            0,
        )
    });
    (unsafe {
        CountDownTimerClass::Stop(
            &raw mut (*Scen_70_get_mut()).MissionTimer,
        )
    });
    (*Scen_70_get_mut()).CDifficulty = DiffType_DIFF_NORMAL;
    (*Scen_70_get_mut()).Difficulty = DiffType_DIFF_NORMAL;
    (*PlayerWins_128_get_mut()) = false;
    (*PlayerLoses_129_get_mut()) = false;
    (*Session_69_get_mut()).ObiWan = false;
    (*Debug_Unshroud_120_get_mut()) = false;
    (unsafe {
        DisplayClass::Set_Cursor_Shape(
            &raw mut (*Map_71_get_mut()),
            0,
        )
    });
    (*Map_71_get_mut()).PendingObjectPtr = 0;
    (*Map_71_get_mut()).PendingObject = 0;
    (*Map_71_get_mut()).PendingHouse = HousesType_HOUSE_NONE;
    (*Session_69_get_mut()).ProcessTicks = 0;
    (*Session_69_get_mut()).ProcessFrames = 0;
    (*Session_69_get_mut()).DesiredFrameRate = 30;
    (*NewMaxAheadFrame1_115_get_mut()) = 0;
    (*NewMaxAheadFrame2_116_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*Session_69_get_mut()).Score[(i) as usize]
                    .Kills[((*Session_69_get_mut())
                .CurGame) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        DisplayClass::Set_Default_Mouse(
            &raw mut (*Map_71_get_mut()),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    if (((*Session_69_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        selection = (anon_248_SEL_NONE as i32);
    } else {
        selection = (anon_248_SEL_MULTIPLAYER_GAME as i32);
    }
    if !(*Debug_Map_119_get_mut()) {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*Theme_63_get_mut()),
                ThemeType_THEME_CRUS,
            )
        });
        if ((*Session_69_get_mut()).Play)
            && ((unsafe {
                CCFileClass::Is_Available(
                    &raw mut (*Session_69_get_mut())
                        .RecordFile,
                )
            }) != 0)
        {
            if ((unsafe {
                CCFileClass::Open(
                    &raw mut (*Session_69_get_mut())
                        .RecordFile,
                    1,
                )
            }) != 0)
            {
                (unsafe {
                    Load_Recording_Values_249(
                        &mut (*Session_69_get_mut())
                            .RecordFile,
                    )
                });
                process = false;
                (unsafe {
                    ThemeClass::Fade_Out(
                        &raw mut (*Theme_63_get_mut()),
                    )
                });
            } else {
                (*Session_69_get_mut()).Play = false;
            }
        }
        'loop_: while process {
            if display {
                (unsafe { Hide_Mouse_169() });
                (unsafe { Load_Title_Page_245(true) });
                (*GamePalette_30_get_mut()) =
                    (*CCPalette_27_get_mut());
                (unsafe {
                    GraphicBufferClass::Blit(
                        &raw mut (*HidPage_33_get_mut()),
                        &mut (*SeenPage_34_get_mut()),
                    )
                });
                (unsafe {
                    PaletteClass::Set_4(
                        &raw mut (*CCPalette_27_get_mut()),
                    )
                });
                (unsafe {
                    Set_Logic_Page_172(
                        (*SeenBuff_37_get_mut()),
                    )
                });
                display = false;
                (unsafe { Show_Mouse_170() });
            } else {
                if (*RunningAsDLL_124_get_mut()) {
                    return true;
                }
            }
            if ((*Special_64_get_mut()).IsFromInstall != 0) {
                selection = (anon_248_SEL_START_NEW_GAME as i32);
            }
            if ((*Special_64_get_mut()).IsFromWChat != 0)
                && (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*DDEServer_75_get_mut()),
                    )
                })
            {
                (unsafe { Check_From_WChat_202(std::ptr::null_mut()) });
                selection = (anon_248_SEL_MULTIPLAYER_GAME as i32);
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*Theme_63_get_mut()),
                        ThemeType_THEME_QUIET,
                    )
                });
                (*Session_69_get_mut()).Type =
                    GameType_GAME_INTERNET;
            } else {
                if (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*DDEServer_75_get_mut()),
                    )
                }) {
                    (unsafe { Check_From_WChat_202(std::ptr::null_mut()) });
                    if ((*ScreenHeight_38_get_mut()) == (480))
                    {
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*VisiblePage_35_get_mut()),
                                0,
                                0,
                                639,
                                40,
                                0,
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*VisiblePage_35_get_mut()),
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
            if ((selection) == (anon_248_SEL_NONE as i32)) {
                (*AntsEnabled_136_get_mut()) = false;
                selection = (unsafe { Main_Menu_179(3600) });
            }
            (unsafe { Call_Back_171() });
            'switch: {
                match { selection } {
                    __v if __v == (anon_248_SEL_NEW_SCENARIO_CS as i32)
                        || __v == (anon_248_SEL_NEW_SCENARIO_AM as i32) =>
                    {
                        (*Scen_70_get_mut()).CarryOverMoney =
                            0;
                        (*IsTanyaDead_130_get_mut()) = false;
                        (*SaveTanya_131_get_mut()) = false;
                        if ((selection) == (anon_248_SEL_NEW_SCENARIO_CS as i32)) {
                            if !(unsafe { Force_CD_Available_180(2) }) {
                                selection = (anon_248_SEL_NONE as i32);
                                break 'switch;
                            }
                            if !(unsafe { Expansion_Dialog_183(true) }) {
                                selection = (anon_248_SEL_NONE as i32);
                                break 'switch;
                            }
                        } else {
                            if !(unsafe { Force_CD_Available_180(3) }) {
                                selection = (anon_248_SEL_NONE as i32);
                                break 'switch;
                            }
                            if !(unsafe { Expansion_Dialog_183(false) }) {
                                selection = (anon_248_SEL_NONE as i32);
                                break 'switch;
                            }
                        }
                        'switch_2: {
                            match { (unsafe { Fetch_Difficulty_185(((cdcheck) >= (3))) }) } {
                                __v if __v == 0 => {
                                    (*Scen_70_get_mut())
                                        .CDifficulty = DiffType_DIFF_HARD;
                                    (*Scen_70_get_mut())
                                        .Difficulty = DiffType_DIFF_EASY;
                                    break 'switch_2;
                                }
                                __v if __v == 1 => {
                                    (*Scen_70_get_mut())
                                        .CDifficulty = DiffType_DIFF_HARD;
                                    (*Scen_70_get_mut())
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch_2;
                                }
                                __v if __v == 2 => {
                                    (*Scen_70_get_mut())
                                        .CDifficulty = DiffType_DIFF_NORMAL;
                                    (*Scen_70_get_mut())
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch_2;
                                }
                                __v if __v == 3 => {
                                    (*Scen_70_get_mut())
                                        .CDifficulty = DiffType_DIFF_EASY;
                                    (*Scen_70_get_mut())
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch_2;
                                }
                                __v if __v == 4 => {
                                    (*Scen_70_get_mut())
                                        .CDifficulty = DiffType_DIFF_EASY;
                                    (*Scen_70_get_mut())
                                        .Difficulty = DiffType_DIFF_HARD;
                                    break 'switch_2;
                                }
                                _ => {}
                            }
                        };
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_63_get_mut()),
                            )
                        });
                        (unsafe {
                            ThemeClass::Queue_Song(
                                &raw mut (*Theme_63_get_mut()),
                                ThemeType_THEME_FIRST,
                            )
                        });
                        (*Session_69_get_mut()).Type =
                            GameType_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_START_NEW_GAME as i32) => {
                        if ((*Special_64_get_mut())
                            .IsFromInstall
                            != 0)
                        {
                            (*Scen_70_get_mut()).CDifficulty =
                                DiffType_DIFF_NORMAL;
                            (*Scen_70_get_mut()).Difficulty =
                                DiffType_DIFF_NORMAL;
                        } else {
                            'switch_3: {
                                match { (unsafe { Fetch_Difficulty_184() }) } {
                                    __v if __v == 0 => {
                                        (*Scen_70_get_mut())
                                            .CDifficulty = DiffType_DIFF_HARD;
                                        (*Scen_70_get_mut())
                                            .Difficulty = DiffType_DIFF_EASY;
                                        break 'switch_3;
                                    }
                                    __v if __v == 1 => {
                                        (*Scen_70_get_mut())
                                            .CDifficulty = DiffType_DIFF_HARD;
                                        (*Scen_70_get_mut())
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch_3;
                                    }
                                    __v if __v == 2 => {
                                        (*Scen_70_get_mut())
                                            .CDifficulty = DiffType_DIFF_NORMAL;
                                        (*Scen_70_get_mut())
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch_3;
                                    }
                                    __v if __v == 3 => {
                                        (*Scen_70_get_mut())
                                            .CDifficulty = DiffType_DIFF_EASY;
                                        (*Scen_70_get_mut())
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch_3;
                                    }
                                    __v if __v == 4 => {
                                        (*Scen_70_get_mut())
                                            .CDifficulty = DiffType_DIFF_EASY;
                                        (*Scen_70_get_mut())
                                            .Difficulty = DiffType_DIFF_HARD;
                                        break 'switch_3;
                                    }
                                    _ => {}
                                }
                            };
                        }
                        (*Scen_70_get_mut()).CarryOverMoney =
                            0;
                        (*BuildLevel_132_get_mut()) = 10;
                        (*IsTanyaDead_130_get_mut()) = false;
                        (*SaveTanya_131_get_mut()) = false;
                        (*Whom_135_get_mut()) =
                            HousesType_HOUSE_GOOD;
                        if !((*Special_64_get_mut())
                            .IsFromInstall
                            != 0)
                        {
                            if (*AntsEnabled_136_get_mut()) {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*Scen_70_get_mut()),
                                        c"SCA01EA.INI".as_ptr(),
                                    )
                                });
                            } else {
                                'switch_4: {
                                    match {
                                        (unsafe {
                                            WWMessageBoxClass::Process_1(
                                                &raw mut (*(unsafe { WWMessageBox_157() })),
                                                483,
                                                473,
                                                19,
                                                474,
                                                false,
                                            )
                                        })
                                    } {
                                        __v if __v == 2 => {
                                            (unsafe {
                                                ScenarioClass::Set_Scenario_Name(
                                                    &raw mut (*Scen_70_get_mut()),
                                                    c"SCU01EA.INI".as_ptr(),
                                                )
                                            });
                                            break 'switch_4;
                                        }
                                        __v if __v == 0 => {
                                            (unsafe {
                                                ScenarioClass::Set_Scenario_Name(
                                                    &raw mut (*Scen_70_get_mut()),
                                                    c"SCG01EA.INI".as_ptr(),
                                                )
                                            });
                                            break 'switch_4;
                                        }
                                        _ => {
                                            selection = (anon_248_SEL_NONE as i32);
                                            continue 'loop_;
                                        }
                                    }
                                };
                            }
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*Theme_63_get_mut()),
                                )
                            });
                            (unsafe { Load_Title_Page_245(true) });
                        } else {
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*Theme_63_get_mut()),
                                )
                            });
                            (unsafe { Choose_Side_186() });
                            (unsafe { Hide_Mouse_169() });
                            if ((*CurrentCD_39_get_mut())
                                == (0))
                            {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*Scen_70_get_mut()),
                                        c"SCG01EA.INI".as_ptr(),
                                    )
                                });
                            } else {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*Scen_70_get_mut()),
                                        c"SCU01EA.INI".as_ptr(),
                                    )
                                });
                            }
                        }
                        (*Session_69_get_mut()).Type =
                            GameType_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_LOAD_MISSION as i32) => {
                        if {
                            let mut __tmp_0: LoadOptionsClass = std::mem::zeroed();
                            (unsafe {
                                LoadOptionsClass::Process(
                                    &mut (*{
                                        LoadOptionsClass::construct(
                                            &raw mut __tmp_0,
                                            LoadOptionsClass_LoadEnum_LOAD,
                                        );
                                        &mut __tmp_0
                                    }),
                                )
                            })
                        } {
                            (unsafe {
                                ThemeClass::Queue_Song(
                                    &raw mut (*Theme_63_get_mut()),
                                    ThemeType_THEME_FIRST,
                                )
                            });
                            process = false;
                            gameloaded = true;
                        } else {
                            display = true;
                            selection = (anon_248_SEL_NONE as i32);
                        }
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_MULTIPLAYER_GAME as i32) => {
                        'switch_5: {
                            match {
                                ((*Session_69_get_mut()).Type
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_NORMAL as i32) => {
                                    (*Session_69_get_mut())
                                        .Type = (unsafe { Select_MPlayer_Game_188() });
                                    if (((*Session_69_get_mut())
                                    .Type as i32)
                                        == (GameType_GAME_NORMAL as i32))
                                    {
                                        display = true;
                                        selection = (anon_248_SEL_NONE as i32);
                                    }
                                    break 'switch_5;
                                }
                                __v if __v == (GameType_GAME_SKIRMISH as i32) => {
                                    break 'switch_5;
                                }
                                __v if __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_MODEM as i32) =>
                                {
                                    break 'switch_5;
                                }
                                __v if __v == (GameType_GAME_INTERNET as i32) => {
                                    if ((*Special_64_get_mut())
                                    .IsFromWChat
                                        != 0)
                                    {
                                        (unsafe {
                                            SetForegroundWindow_160(
                                                (*MainWindow_112_get_mut()),
                                            )
                                        });
                                        (unsafe {
                                            ShowWindow_161(
                                                (*MainWindow_112_get_mut()),
                                                (*ShowCommand_113_get_mut()),
                                            )
                                        });
                                        (unsafe {
                                            WWDebugString_201(
                                                c"RA95 - About to initialise Winsock.\n".as_ptr(),
                                            )
                                        });
                                        if (unsafe {
                                            WinsockClass::Init(
                                                &raw mut (*Winsock_76_get_mut()),
                                            )
                                        }) {
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to read multiplayer settings.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            (unsafe {
                                                SessionClass::Read_MultiPlayer_Settings(
                                                    &raw mut (*Session_69_get_mut()),
                                                )
                                            });
                                            (*Server_117_get_mut()) = (*PlanetWestwoodIsHost_68_get_mut());
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to set addresses.\n".as_ptr(),
                                                )
                                            });
                                            (unsafe {
                                                WinsockClass::Set_Host_Address(
                                                    &raw mut (*Winsock_76_get_mut()),
                                                    &(*PlanetWestwoodIPAddress_67_get_mut()),
                                                )
                                            });
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Start_Server or Start_Client.\n" .as_ptr() , )
                                            });
                                            if (*Server_117_get_mut()) {
                                                (unsafe {
                                                    WinsockClass::Start_Server(
                                                        &raw mut (*Winsock_76_get_mut()),
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Start_Client(
                                                        &raw mut (*Winsock_76_get_mut()),
                                                    )
                                                });
                                            }
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to flush packet queue.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Allocating scrap memory.\n".as_ptr(),
                                                )
                                            });
                                            let mut temp_buffer: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..1024_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Creating timer class instance.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            let mut ptimer: CountDownTimerClass = std::mem::zeroed();
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Entering read loop.\n".as_ptr(),
                                                )
                                            });
                                            'loop__3: while (unsafe {
                                                WinsockClass::Read(
                                                    &raw mut (*Winsock_76_get_mut()),
                                                    (temp_buffer as *mut c_void),
                                                    1024,
                                                )
                                            }) {
                                                (unsafe {
                                                    WWDebugString_201(
                                                        c"RA95 - Discarding a packet.\n".as_ptr(),
                                                    )
                                                });
                                                (unsafe {
                                                    CountDownTimerClass::Set(
                                                        &raw mut ptimer,
                                                        30,
                                                        true,
                                                    )
                                                });
                                                'loop__4: while (unsafe {
                                                    CountDownTimerClass::Time(&raw mut ptimer)
                                                }) {}
                                                (unsafe {
                                                    WWDebugString_201 ( c"RA95 - Ready to check for more packets.\n" .as_ptr() , )
                                                });
                                            }
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to delete scrap memory.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            {
                                                let mut __p = temp_buffer;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        } else {
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Winsock failed to initialise.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            (*Session_69_get_mut())
                                            .Type = GameType_GAME_NORMAL;
                                            selection = (anon_248_SEL_EXIT as i32);
                                            (*Special_64_get_mut())
                                            .IsFromWChat = (false as u32);
                                            break 'switch_5;
                                        }
                                        (unsafe {
                                            WWDebugString_201(
                                                c"RA95 - About to call Init_Network.\n".as_ptr(),
                                            )
                                        });
                                        (unsafe { Init_Network_189() });
                                        if (unsafe {
                                            DDEClass::Get_MPlayer_Game_Info(
                                                &raw mut (*DDEServer_75_get_mut()),
                                            )
                                        }) {
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to call Read_Game_Options.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            (unsafe { Read_Game_Options_193(std::ptr::null()) });
                                        } else {
                                            (unsafe {
                                                Read_Game_Options_193(c"C&CSPAWN.INI".as_ptr())
                                            });
                                        }
                                        if (*PlanetWestwoodIsHost_68_get_mut()) {
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Server_Remote_Connect.\n" .as_ptr() , )
                                            });
                                            if (unsafe { Server_Remote_Connect_191() }) {
                                                (unsafe {
                                                    WWDebugString_201 ( c"RA95 - Server_Remote_Connect returned success.\n" .as_ptr() , )
                                                });
                                                break 'switch_5;
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Close(
                                                        &raw mut (*Winsock_76_get_mut()),
                                                    )
                                                });
                                                (*Session_69_get_mut())
                                                .Type = GameType_GAME_NORMAL;
                                                selection = (anon_248_SEL_NONE as i32);
                                                (unsafe {
                                                    DDEClass::Delete_MPlayer_Game_Info(
                                                        &raw mut (*DDEServer_75_get_mut()),
                                                    )
                                                });
                                                break 'switch_5;
                                            }
                                        } else {
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Client_Remote_Connect.\n" .as_ptr() , )
                                            });
                                            if (unsafe { Client_Remote_Connect_192() }) {
                                                (unsafe {
                                                    WWDebugString_201 ( c"RA95 - Client_Remote_Connect returned success.\n" .as_ptr() , )
                                                });
                                                break 'switch_5;
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Close(
                                                        &raw mut (*Winsock_76_get_mut()),
                                                    )
                                                });
                                                (*Session_69_get_mut())
                                                .Type = GameType_GAME_NORMAL;
                                                selection = (anon_248_SEL_NONE as i32);
                                                (unsafe {
                                                    DDEClass::Delete_MPlayer_Game_Info(
                                                        &raw mut (*DDEServer_75_get_mut()),
                                                    )
                                                });
                                                break 'switch_5;
                                            }
                                        }
                                    } else {
                                        (*Session_69_get_mut())
                                        .Type = (unsafe { Select_MPlayer_Game_188() });
                                        if (((*Session_69_get_mut())
                                        .Type as i32)
                                            == (GameType_GAME_NORMAL as i32))
                                        {
                                            display = true;
                                            selection = (anon_248_SEL_NONE as i32);
                                        }
                                    }
                                    break 'switch_5;
                                }
                                _ => {}
                            }
                        };
                        'switch_6: {
                            match {
                                ((*Session_69_get_mut()).Type
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_MODEM as i32)
                                    || __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_INTERNET as i32)
                                    || __v == (GameType_GAME_SKIRMISH as i32) =>
                                {
                                    (unsafe {
                                        ThemeClass::Fade_Out(
                                            &raw mut (*Theme_63_get_mut()),
                                        )
                                    });
                                    process = false;
                                    (*Options_66_get_mut())
                                        .ScoreVolume = (*Options_66_get_mut())
                                    .MultiScoreVolume;
                                    break 'switch_6;
                                }
                                __v if __v == (GameType_GAME_IPX as i32) => {
                                    (unsafe {
                                        WWDebugString_201(c"RA95 - Game type is IPX.\n".as_ptr())
                                    });
                                    (unsafe {
                                        WWDebugString_201(
                                            c"RA95 - About to call Init_Network.\n".as_ptr(),
                                        )
                                    });
                                    if ((((*Session_69_get_mut())
                                    .Type as i32)
                                        == (GameType_GAME_IPX as i32))
                                        && (unsafe { Init_Network_189() }))
                                        && (unsafe { Remote_Connect_190() })
                                    {
                                        (*Options_66_get_mut())
                                        .ScoreVolume = (*Options_66_get_mut())
                                        .MultiScoreVolume;
                                        process = false;
                                        (unsafe {
                                            ThemeClass::Fade_Out(
                                                &raw mut (*Theme_63_get_mut()),
                                            )
                                        });
                                    } else {
                                        (*Session_69_get_mut())
                                        .Type = GameType_GAME_NORMAL;
                                        display = true;
                                        selection = (anon_248_SEL_NONE as i32);
                                    }
                                    break 'switch_6;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_INTRO as i32) => {
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_63_get_mut()),
                            )
                        });
                        if (*Debug_Flag_121_get_mut()) {
                            (unsafe {
                                Play_Intro_243(
                                    (*Debug_Flag_121_get_mut()),
                                )
                            });
                        } else {
                            (unsafe { Hide_Mouse_169() });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*VisiblePage_35_get_mut()),
                                )
                            });
                            (unsafe { Show_Mouse_170() });
                            (unsafe {
                                Play_Movie_178(VQType_VQ_INTRO_MOVIE, ThemeType_THEME_NONE, true)
                            });
                            (unsafe {
                                WWKeyboardClass::Clear(
                                    &raw mut (*(*Keyboard_79_get_mut())),
                                )
                            });
                            (unsafe {
                                Play_Movie_178(VQType_VQ_SIZZLE, ThemeType_THEME_NONE, true)
                            });
                            (unsafe {
                                Play_Movie_178(VQType_VQ_SIZZLE2, ThemeType_THEME_NONE, true)
                            });
                        }
                        (unsafe {
                            ThemeClass::Queue_Song(
                                &raw mut (*Theme_63_get_mut()),
                                ThemeType_THEME_CRUS,
                            )
                        });
                        display = true;
                        fade = true;
                        selection = (anon_248_SEL_NONE as i32);
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_EXIT as i32) => {
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*Theme_63_get_mut()),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set_5(
                                &raw mut (*BlackPalette_29_get_mut()),
                                ((60) / (2)),
                            )
                        });
                        return (false);
                    }
                    __v if __v == (anon_248_SEL_FAME as i32) => {
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_TIMEOUT as i32) => {
                        if ((*Session_69_get_mut()).Attract)
                            && ((unsafe {
                                CCFileClass::Is_Available(
                                    &raw mut (*Session_69_get_mut())
                                    .RecordFile,
                                )
                            }) != 0)
                        {
                            (*Session_69_get_mut()).Play =
                                true;
                            if ((unsafe {
                                CCFileClass::Open(
                                    &raw mut (*Session_69_get_mut())
                                    .RecordFile,
                                    1,
                                )
                            }) != 0)
                            {
                                (unsafe {
                                    Load_Recording_Values_249(
                                        &mut (*Session_69_get_mut())
                                        .RecordFile,
                                    )
                                });
                                process = false;
                                (unsafe {
                                    ThemeClass::Fade_Out(
                                        &raw mut (*Theme_63_get_mut()),
                                    )
                                });
                            } else {
                                (*Session_69_get_mut()).Play =
                                    false;
                                selection = (anon_248_SEL_NONE as i32);
                            }
                        } else {
                            selection = (anon_248_SEL_NONE as i32);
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
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*Scen_70_get_mut()),
                c"SCG01EA.INI".as_ptr(),
            )
        });
    }
    (unsafe {
        WWKeyboardClass::Clear(
            &raw mut (*(*Keyboard_79_get_mut())),
        )
    });
    (unsafe { Init_Random_250() });
    if (*Session_69_get_mut()).Record {
        if ((unsafe {
            CCFileClass::Open(
                &raw mut (*Session_69_get_mut()).RecordFile,
                2,
            )
        }) != 0)
        {
            (unsafe {
                Save_Recording_Values_251(
                    &mut (*Session_69_get_mut()).RecordFile,
                )
            });
        } else {
            (*Session_69_get_mut()).Record = false;
        }
    }
    'switch: {
        match { ((*Session_69_get_mut()).Type as i32) } {
            __v if __v == (GameType_GAME_MODEM as i32)
                || __v == (GameType_GAME_NULL_MODEM as i32)
                || __v == (GameType_GAME_IPX as i32) =>
            {
                if !(*bAftermathMultiplayer_139_get_mut()) {
                    (*NewUnitsEnabled_137_get_mut()) = {
                        (*SecretUnitsEnabled_138_get_mut()) =
                            false;
                        (*SecretUnitsEnabled_138_get_mut())
                    };
                } else {
                    (*NewUnitsEnabled_137_get_mut()) = true;
                }
                break 'switch;
            }
            __v if __v == (GameType_GAME_INTERNET as i32) => {
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if (!(gameloaded)) && (!((*Session_69_get_mut()).LoadGame))
    {
        (unsafe { Hide_Mouse_169() });
        if ((selection) != (anon_248_SEL_START_NEW_GAME as i32)) {
            (unsafe {
                PaletteClass::Set_6(
                    &raw mut (*BlackPalette_29_get_mut()),
                    ((60) / (4)),
                    Some(Call_Back_171),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_36_get_mut()),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*VisiblePage_35_get_mut()),
                )
            });
        }
        (unsafe { Show_Mouse_170() });
        if !(unsafe {
            Start_Scenario_187(
                ((*Scen_70_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        }) {
            return (false);
        }
        if ((*Special_64_get_mut()).IsFromInstall != 0) {
            (unsafe { Show_Mouse_170() });
        }
        (*Special_64_get_mut()).IsFromInstall = (false as u32);
    }
    (unsafe {
        let _a: i32 = (*Map_71_get_mut()).TacPixelX;
        let _b: i32 = (*Map_71_get_mut()).TacPixelY;
        let _width: i32 = (unsafe {
            Lepton_To_Pixel_197(
                (*Map_71_get_mut()).TacLeptonWidth,
            )
        });
        MessageListStub::Init(
            &raw mut (*Session_69_get_mut()).Messages,
            _a,
            _b,
            6,
            ((120) - (14)),
            ((7) * (2)),
            -1_i32,
            -1_i32,
            0,
            20,
            ((120) - (14)),
            _width,
        )
    });
    if ((((*Session_69_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*Session_69_get_mut()).Type as i32)
            != (GameType_GAME_SKIRMISH as i32)))
        && (!((*Session_69_get_mut()).Play))
    {
        if (((*Session_69_get_mut()).Type as i32)
            == (GameType_GAME_TEN as i32))
        {
        } else if (((*Session_69_get_mut()).Type as i32)
            == (GameType_GAME_MPATH as i32))
        {
        } else {
            (unsafe {
                SessionClass::Create_Connections(
                    &raw mut (*Session_69_get_mut()),
                )
            });
        }
    }
    if (((*Session_69_get_mut()).Type as i32)
        != (GameType_GAME_INTERNET as i32))
    {
        (*UnitBuildPenalty_205_get_mut()) = 100;
    }
    (unsafe { Call_Back_171() });
    (unsafe { Hide_Mouse_169() });
    (unsafe {
        PaletteClass::Set_6(
            &raw mut (*BlackPalette_29_get_mut()),
            ((60) / (4)),
            Some(Call_Back_171),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_36_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_35_get_mut()),
        )
    });
    (unsafe { Show_Mouse_170() });
    (unsafe { Set_Logic_Page_172((*SeenBuff_37_get_mut())) });
    if !(*Debug_Map_119_get_mut()) {
        (unsafe {
            DisplayClass::Activate(
                &raw mut (*Map_71_get_mut()),
                1,
            )
        });
    }
    (unsafe {
        DisplayClass::Flag_To_Redraw(
            &raw mut (*Map_71_get_mut()),
        )
    });
    (unsafe { Call_Back_171() });
    (unsafe {
        DisplayClass::Render(&raw mut (*Map_71_get_mut()))
    });
    return (true);
}
pub type anon_248 = i32;
pub const anon_248_SEL_TIMEOUT: anon_248 = -1;
pub const anon_248_SEL_NEW_SCENARIO_CS: anon_248 = 0;
pub const anon_248_SEL_NEW_SCENARIO_AM: anon_248 = 1;
pub const anon_248_SEL_START_NEW_GAME: anon_248 = 2;
pub const anon_248_SEL_LOAD_MISSION: anon_248 = 3;
pub const anon_248_SEL_MULTIPLAYER_GAME: anon_248 = 4;
pub const anon_248_SEL_INTRO: anon_248 = 5;
pub const anon_248_SEL_EXIT: anon_248 = 6;
pub const anon_248_SEL_FAME: anon_248 = 7;
pub const anon_248_SEL_NONE: anon_248 = 8;
pub unsafe fn Play_Intro_243(mut sequenced: bool) {
    (unsafe {
        WWKeyboardClass::Clear(
            &raw mut (*(*Keyboard_79_get_mut())),
        )
    });
    if sequenced {
        if (((*_counter_252_get_mut()) as i32)
            <= (VQType_VQ_FIRST as i32))
        {
            (*_counter_252_get_mut()) = VQType_VQ_COUNT;
        }
        if (((*_counter_252_get_mut()) as i32)
            == (VQType_VQ_COUNT as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*_counter_252_get_mut());
                operator_post_dec_10(_v, 0)
            });
        }
        if (((*_counter_252_get_mut()) as i32)
            == (VQType_VQ_REDINTRO as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*_counter_252_get_mut());
                operator_post_dec_10(_v, 0)
            });
        }
        if (((*_counter_252_get_mut()) as i32)
            == (VQType_VQ_TITLE as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*_counter_252_get_mut());
                operator_post_dec_10(_v, 0)
            });
        }
        (unsafe { Hide_Mouse_169() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_35_get_mut()),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe {
            Play_Movie_178(
                (unsafe {
                    let _v: *mut VQType =
                        &mut (*_counter_252_get_mut());
                    operator_post_dec_10(_v, 0)
                }),
                ThemeType_THEME_NONE,
                false,
            )
        });
    } else {
        (unsafe { Hide_Mouse_169() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_35_get_mut()),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe { Play_Movie_178(VQType_VQ_REDINTRO, ThemeType_THEME_NONE, false) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _counter_252_SyncCell<T>(T);
impl<T> std::ops::Deref for _counter_252_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _counter_252_SyncCell<T> {}
unsafe impl<T> Send for _counter_252_SyncCell<T> {}

unsafe fn __static_init__counter_252() -> _counter_252_SyncCell<VQType> {
    _counter_252_SyncCell(unsafe {  VQType_VQ_FIRST 
    })
}

/// The static, initialised exactly once.
pub static _counter_252: std::sync::OnceLock<_counter_252_SyncCell<VQType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _counter_252_get() -> &'static VQType {
    &_counter_252.get_or_init(|| unsafe { __static_init__counter_252() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _counter_252_get_mut() -> &'static mut VQType {
    let cell = _counter_252.get_or_init(|| unsafe { __static_init__counter_252() });
    &mut (*(cell as *const _counter_252_SyncCell<VQType> as *mut _counter_252_SyncCell<VQType>)).0
}
pub unsafe fn Anim_Init_242() {}
pub unsafe fn Parse_Command_Line_253(mut argc: i32, mut argv: *mut *mut c_char) -> bool {
    (*Whom_135_get_mut()) = HousesType_HOUSE_GOOD;
    (unsafe {
        SpecialClass::Init(&raw mut (*Special_64_get_mut()))
    });
    (*Debug_Map_119_get_mut()) = false;
    (*Debug_Unshroud_120_get_mut()) = false;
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
                    'loop__5: while ((i) < (str_len)) {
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
                    cnc_puts(c"Red Alert (c) 1996, Westwood Studios\r\n".as_ptr());
                    return (false);
                }
                let mut processed: bool = true;
                let mut ob: i32 = (unsafe { Obfuscate_254((string).cast_const()) });
                let mut optr: *const i32 = ((&(*CheatCodes_55_get_mut())[(0) as usize] as *const u32)
                    as *const u32 as *const i32);
                'loop__6: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*Debug_Playtest_123_get_mut()) = true;
                        (*Debug_Flag_121_get_mut()) = true;
                        break;
                    }
                }
                optr = ((&(*PlayCodes_54_get_mut())
                    [(0) as usize] as *const u32) as *const u32
                    as *const i32);
                'loop__7: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*Debug_Playtest_123_get_mut()) = true;
                        (*Debug_Flag_121_get_mut()) = true;
                        break;
                    }
                }
                optr = ((&(*EditorCodes_56_get_mut())
                    [(0) as usize] as *const u32) as *const u32
                    as *const i32);
                'loop__8: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*Debug_Map_119_get_mut()) = true;
                        (*Debug_Unshroud_120_get_mut()) = true;
                        (*Debug_Flag_121_get_mut()) = true;
                        (*Debug_Playtest_123_get_mut()) = true;
                        break;
                    }
                }
                'switch: {
                    match { ob } {
                        __v if __v == (-648255326_i32) => {
                            (*Special_64_get_mut())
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
                        (unsafe { strtok_255(string.offset((8) as isize), c".".as_ptr()) });
                    'loop__9: while !(p).is_null() {
                        let mut x: i32 = 0_i32;
                        (unsafe {
                            sscanf_256(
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
                        p = (unsafe { strtok_255(std::ptr::null_mut(), c".".as_ptr()) });
                    }
                    if ((i) >= (4)) {
                        (*Session_69_get_mut()).IsBridge =
                            true;
                        {
                            let mut __tmp_1 = { (node.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_1 as *mut u8;
                            for offset in 0..6_usize {
                                *byte_0.offset(offset as isize) = 255 as u8;
                            }
                            __tmp_1
                        };
                        (*Session_69_get_mut()).BridgeNet = {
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
                                &raw mut (*Ipx_77_get_mut()),
                                socket,
                            )
                        });
                    }
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-STEALTH".as_ptr())).is_null() {
                    (*Session_69_get_mut()).NetStealth = true;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-MESSAGES".as_ptr())).is_null() {
                    (*Session_69_get_mut()).NetProtect = false;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-ATTRACT".as_ptr())).is_null() {
                    (*Session_69_get_mut()).Attract = true;
                    break 'for_body;
                }
                if !(cnc_strstr(string, c"-480".as_ptr())).is_null() {
                    (*ScreenHeight_38_get_mut()) = 480;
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
                    'loop__10: while ((*string) != 0) {
                        let mut code: c_char = (*string.postfix_inc());
                        'switch: {
                            match {
                                {
                                    let mut __tmp_2 = { (code as i32) };
                                    if (0..=255).contains(&__tmp_2) {
                                        (__tmp_2 as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_2
                                    }
                                }
                            } {
                                __v if __v == (('Q' as c_char) as i32) => {
                                    (*Debug_Quiet_122_get_mut()) = true;
                                    break 'switch;
                                }
                                _ => {
                                    cnc_puts(c"Invalid option switch.\n".as_ptr());
                                    return (false);
                                }
                            }
                        };
                    }
                    break 'for_body;
                }
            }
            index.postfix_inc();
        }
    }
    return (true);
}
pub unsafe fn Obfuscate_254(mut string: *const c_char) -> i32 {
    let mut buffer: [c_char; 1024] = [(0 as c_char); 1024];
    if !(!(string).is_null()) {
        return (0);
    }
    {
        let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut c_void) };
        let mut byte_0 = __tmp_3 as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 1024]>() {
            *byte_0.offset(offset as isize) = ((b'\xa5' as c_char) as i32) as u8;
        }
        __tmp_3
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
            if !((unsafe { isgraph_258((buffer[(index) as usize] as i32)) }) != 0) {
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
        (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut c_void), length) });
    let mut copy: i32 = code;
    (unsafe { strrev_2(buffer.as_mut_ptr()) });
    code ^= (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut c_void), length) });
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
                | ((*_addbits_261_get_mut())[((index
                    as usize)
                    .wrapping_rem(
                        (((::std::mem::size_of::<[u8; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<u8>() as usize)))
                            as usize),
                    ))] as i32)) as c_char;
            buffer[(index) as usize] = ((buffer[(index) as usize] as i32)
                & !((*_lossbits_260_get_mut())[((index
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
    code = (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut c_void), length) });
    return (code);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lossbits_260_SyncCell<T>(T);
impl<T> std::ops::Deref for _lossbits_260_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lossbits_260_SyncCell<T> {}
unsafe impl<T> Send for _lossbits_260_SyncCell<T> {}

unsafe fn __static_init__lossbits_260() -> _lossbits_260_SyncCell<[u8; 8]> {
    _lossbits_260_SyncCell(unsafe {  [0_u8, 8_u8, 0_u8, 32_u8, 0_u8, 4_u8, 16_u8, 0_u8] 
    })
}

/// The static, initialised exactly once.
pub static _lossbits_260: std::sync::OnceLock<_lossbits_260_SyncCell<[u8; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lossbits_260_get() -> &'static [u8; 8] {
    &_lossbits_260.get_or_init(|| unsafe { __static_init__lossbits_260() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lossbits_260_get_mut() -> &'static mut [u8; 8] {
    let cell = _lossbits_260.get_or_init(|| unsafe { __static_init__lossbits_260() });
    &mut (*(cell as *const _lossbits_260_SyncCell<[u8; 8]> as *mut _lossbits_260_SyncCell<[u8; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _addbits_261_SyncCell<T>(T);
impl<T> std::ops::Deref for _addbits_261_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _addbits_261_SyncCell<T> {}
unsafe impl<T> Send for _addbits_261_SyncCell<T> {}

unsafe fn __static_init__addbits_261() -> _addbits_261_SyncCell<[u8; 8]> {
    _addbits_261_SyncCell(unsafe {  [16_u8, 0_u8, 0_u8, 128_u8, 64_u8, 0_u8, 0_u8, 4_u8] 
    })
}

/// The static, initialised exactly once.
pub static _addbits_261: std::sync::OnceLock<_addbits_261_SyncCell<[u8; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _addbits_261_get() -> &'static [u8; 8] {
    &_addbits_261.get_or_init(|| unsafe { __static_init__addbits_261() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _addbits_261_get_mut() -> &'static mut [u8; 8] {
    let cell = _addbits_261.get_or_init(|| unsafe { __static_init__addbits_261() });
    &mut (*(cell as *const _addbits_261_SyncCell<[u8; 8]> as *mut _addbits_261_SyncCell<[u8; 8]>)).0
}
pub unsafe fn Calculate_CRC_259(mut buffer: *mut c_void, mut len: i32) -> i32 {
    return {
        let mut __tmp_4: CRCEngine = std::mem::zeroed();
        (unsafe {
            CRCEngine::operator_call_4(
                &mut (*{
                    CRCEngine::construct(&raw mut __tmp_4, 0);
                    &mut __tmp_4
                }),
                (buffer).cast_const(),
                len,
            )
        })
    };
}
pub unsafe fn Init_Random_250() {
    let mut t: SYSTEMTIME = <SYSTEMTIME>::default();
    (unsafe { GetSystemTime_159((&mut t as *mut SYSTEMTIME)) });
    (unsafe {
        StubRandomClass::Seed_Byte(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wMilliseconds as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wSecond as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wSecond as i32) >> (1)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wSecond as i32) >> (2)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wSecond as i32) >> (3)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wSecond as i32) >> (4)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wMinute as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wMinute as i32) >> (1)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wMinute as i32) >> (2)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wMinute as i32) >> (3)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            ((t.wMinute as i32) >> (4)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wHour as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wDay as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wDayOfWeek as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wMonth as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*CryptRandom_111_get_mut()),
            (t.wYear as i32),
        )
    });
    if ((*Session_69_get_mut()).LoadGame)
        || ((*Session_69_get_mut()).Play)
    {
        (*RandNumb_206_get_mut()) =
            ((*Seed_133_get_mut()) as i32);
        (*Scen_70_get_mut()).RandomNumber =
            (*Seed_133_get_mut());
        return;
    }
    if (((*Session_69_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        || ((((*Session_69_get_mut()).Type as i32)
            == (GameType_GAME_SKIRMISH as i32))
            && (!((*Session_69_get_mut()).Play)))
    {
        if (((*CustomSeed_134_get_mut()) as i32) != (0)) {
            (*Seed_133_get_mut()) =
                ((*CustomSeed_134_get_mut()) as i64);
        } else {
            (unsafe { srand_262(((cnc_time(std::ptr::null_mut())) as u32)) });
            (*Seed_133_get_mut()) =
                ((unsafe { rand_263() }) as i64);
        }
    }
    (*Scen_70_get_mut()).RandomNumber =
        (*Seed_133_get_mut());
    (*RandNumb_206_get_mut()) =
        ((*Seed_133_get_mut()) as i32);
}
pub unsafe fn Load_Title_Page_245(mut visible: bool) {
    (unsafe {
        Load_Title_Screen_173(
            c"TITLE.PCX".as_ptr(),
            (&raw mut (*HidPage_33_get_mut())
                as *mut GraphicBufferClass),
            (unsafe {
                PaletteClass::Get_Data_2(
                    &raw mut (*CCPalette_27_get_mut()),
                )
            }),
        )
    });
    if visible {
        (unsafe {
            GraphicBufferClass::Blit(
                &raw mut (*HidPage_33_get_mut()),
                &mut (*SeenPage_34_get_mut()),
            )
        });
    }
}
pub unsafe fn Init_Color_Remaps_244() {
    let mut temp_page: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut temp_page, 320, 200, std::ptr::null_mut());
    (unsafe { GraphicBufferClass::Clear(&raw mut temp_page) });
    (unsafe {
        let _dest: *mut GraphicBufferClass = &mut temp_page;
        let _src: *mut GraphicBufferClass = &mut temp_page;
        Load_Picture_174(
            c"PALETTE.CPS".as_ptr(),
            _dest,
            _src,
            std::ptr::null_mut(),
            0,
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut temp_page,
            &mut (*HidPage_33_get_mut()),
        )
    });
    {
        let mut pcolor: PlayerColorType = PlayerColorType_PCOLOR_FIRST;
        'loop_: while ((pcolor as i32) < (PlayerColorType_PCOLOR_COUNT as i32)) {
            'for_body: {
                let mut ptr: *mut u8 =
                    (*ColorRemaps_24_get_mut())
                        [(pcolor) as usize]
                        .RemapTable
                        .as_mut_ptr();
                {
                    let mut color: i32 = 0;
                    'loop__11: while ((color) < (256)) {
                        'for_body_4: {
                            (*ptr.offset((color) as isize)) = (color as u8);
                        }
                        color.postfix_inc();
                    }
                }
                let mut index: i32 = 0_i32;
                index = 0;
                'loop__12: while ((index) < (16)) {
                    'for_body_5: {
                        (*ptr.offset(
                            (unsafe {
                                GraphicBufferClass::Get_Pixel(
                                    &raw const (*HidPage_33_get_mut()),
                                    index,
                                    0,
                                )
                            }) as isize,
                        )) = ((unsafe {
                            GraphicBufferClass::Get_Pixel(
                                &raw const (*HidPage_33_get_mut()),
                                index,
                                (pcolor as i32),
                            )
                        }) as u8);
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop__13: while ((index) < (6)) {
                    'for_body_6: {
                        (*ColorRemaps_24_get_mut())
                            [(pcolor) as usize]
                            .FontRemap[((10) + (index)) as usize] = ((unsafe {
                            GraphicBufferClass::Get_Pixel(
                                &raw const (*HidPage_33_get_mut()),
                                ((2) + (index)),
                                (pcolor as i32),
                            )
                        })
                            as u8);
                    }
                    index.postfix_inc();
                }
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .BrightColor = 15;
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Color = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        4,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Shadow = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        10,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Background = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        9,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Corners = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        7,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Highlight = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        4,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Bright = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        0,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Underline = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        0,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Bar = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        6,
                        (pcolor as i32),
                    )
                });
                (*ColorRemaps_24_get_mut())
                    [(pcolor) as usize]
                    .Box = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        4,
                        (pcolor as i32),
                    )
                });
            }
            (unsafe {
                let _p: *mut PlayerColorType = &mut pcolor;
                operator_post_inc_8(_p, 0)
            });
        }
    }
    {
        let mut temp: RemapControlType = std::mem::zeroed();
        {
            let mut __tmp_5 = { ((&mut temp as *mut RemapControlType) as *mut c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*ColorRemaps_24_get_mut())
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *const c_void),
                    __tmp_5,
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            __tmp_5
        };
        {
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*ColorRemaps_24_get_mut())
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType) as *const c_void),
                    ((&mut (*ColorRemaps_24_get_mut())
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *mut c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*ColorRemaps_24_get_mut())
                [(PlayerColorType_PCOLOR_BLUE) as usize] as *mut RemapControlType)
                as *mut c_void)
        };
        {
            let mut __tmp_6 = { ((&mut temp as *mut RemapControlType) as *const c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_6,
                    ((&mut (*ColorRemaps_24_get_mut())
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType) as *mut c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*ColorRemaps_24_get_mut())
                [(PlayerColorType_PCOLOR_GREY) as usize] as *mut RemapControlType)
                as *mut c_void)
        };
    }
    {
        let mut color: i32 = 0;
        'loop_: while ((color) < (256)) {
            'for_body: {
                (*GreyScheme_25_get_mut()).RemapTable
                    [(color) as usize] = (color as u8);
            }
            color.postfix_inc();
        }
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (6)) {
            'for_body: {
                (*GreyScheme_25_get_mut()).FontRemap
                    [((10) + (index)) as usize] = (((unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        ((9) + (index)),
                        (PlayerColorType_PCOLOR_GREY as i32),
                    )
                }) & (255)) as u8);
            }
            index.postfix_inc();
        }
    }
    (*GreyScheme_25_get_mut()).BrightColor = ((unsafe {
        GraphicBufferClass::Get_Pixel(
            &raw const (*HidPage_33_get_mut()),
            3,
            (PlayerColorType_PCOLOR_GREY as i32),
        )
    }) & (255));
    (*GreyScheme_25_get_mut()).Color = ((unsafe {
        GraphicBufferClass::Get_Pixel(
            &raw const (*HidPage_33_get_mut()),
            7,
            (PlayerColorType_PCOLOR_GREY as i32),
        )
    }) & (255));
    (*GreyScheme_25_get_mut()).Shadow =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                15,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Background =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                14,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Corners =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                13,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Highlight =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                9,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Bright =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                5,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Underline =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                5,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Bar =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                11,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*GreyScheme_25_get_mut()).Box =
        ((*ColorRemaps_24_get_mut())
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*HidPage_33_get_mut()),
                11,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    {
        let mut byte_0 = ((&raw mut (*MetalScheme_26_get_mut())
            as *mut RemapControlType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 4 as u8;
        }
        ((&raw mut (*MetalScheme_26_get_mut())
            as *mut RemapControlType) as *mut c_void)
    };
    {
        let mut color_counter: i32 = 0;
        'loop_: while ((color_counter) < (16)) {
            'for_body: {
                (*MetalScheme_26_get_mut()).FontRemap
                    [(color_counter) as usize] = (color_counter as u8);
            }
            color_counter.postfix_inc();
        }
    }
    (*MetalScheme_26_get_mut()).FontRemap[(1) as usize] =
        128_u8;
    (*MetalScheme_26_get_mut()).FontRemap[(2) as usize] =
        12_u8;
    (*MetalScheme_26_get_mut()).FontRemap[(3) as usize] =
        13_u8;
    (*MetalScheme_26_get_mut()).FontRemap[(4) as usize] =
        14_u8;
    (*MetalScheme_26_get_mut()).Color = 128;
    (*MetalScheme_26_get_mut()).Background = 0;
    (*MetalScheme_26_get_mut()).Underline = 128;
    {
        let mut colr: i32 = 0;
        'loop_: while ((colr) < (16)) {
            'for_body: {
                (*ColorRemaps_24_get_mut())
                    [(PlayerColorType_PCOLOR_TYPE) as usize]
                    .FontRemap[(colr) as usize] = ((unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*HidPage_33_get_mut()),
                        colr,
                        (PlayerColorType_PCOLOR_TYPE as i32),
                    )
                }) as u8);
            }
            colr.postfix_inc();
        }
    }
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Shadow = 11;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Background = 10;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Corners = 10;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Highlight = 9;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Bright = 15;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Underline = 11;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Bar = 11;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Box = 10;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .BrightColor = 15;
    (*ColorRemaps_24_get_mut())
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Color = 9;
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&mut (*ColorRemaps_24_get_mut())
                [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                as *mut RemapControlType),
        )
    });
}
pub unsafe fn Init_Heaps_241() {
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Vessels_109_get_mut()),
            (*Rule_65_get_mut()).VesselMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Units_110_get_mut()),
            (*Rule_65_get_mut()).UnitMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Factories_98_get_mut()),
            (*Rule_65_get_mut()).FactoryMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Terrains_106_get_mut()),
            (*Rule_65_get_mut()).TerrainMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Templates_105_get_mut()),
            (*Rule_65_get_mut()).TemplateMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Smudges_102_get_mut()),
            (*Rule_65_get_mut()).SmudgeMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Overlays_101_get_mut()),
            (*Rule_65_get_mut()).OverlayMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Infantry_100_get_mut()),
            (*Rule_65_get_mut()).InfantryMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Bullets_97_get_mut()),
            (*Rule_65_get_mut()).BulletMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Buildings_96_get_mut()),
            (*Rule_65_get_mut()).BuildingMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Anims_95_get_mut()),
            (*Rule_65_get_mut()).AnimMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Aircraft_94_get_mut()),
            (*Rule_65_get_mut()).AircraftMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Triggers_107_get_mut()),
            (*Rule_65_get_mut()).TriggerMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TeamTypes_104_get_mut()),
            (*Rule_65_get_mut()).TeamTypeMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Teams_103_get_mut()),
            (*Rule_65_get_mut()).TeamMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*Houses_99_get_mut()),
            ((HousesType_HOUSE_COUNT as i32) + (1)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*TriggerTypes_108_get_mut()),
            (*Rule_65_get_mut()).TrigTypeMax,
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*mut c_void; 2]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut c_void>() as usize)))
                as i32))
        {
            'for_body: {
                (*SpeechBuffer_41_get_mut())
                    [(index) as usize] = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..50000_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
                (*SpeechRecord_42_get_mut())
                    [(index) as usize] = VoxType_VOX_NONE;
                assert!(
                    !(((*SpeechBuffer_41_get_mut())
                        [(index) as usize])
                        .is_null())
                );
            }
            index.postfix_inc();
        }
    }
    (*TheaterBuffer_40_get_mut()) = {
        let mut __p: *mut Buffer = Box::leak(Box::new(std::mem::zeroed()));
        Buffer::construct_1(__p, 1100000_i64);
        __p
    };
    assert!(!((*TheaterBuffer_40_get_mut()).is_null()));
}
pub unsafe fn Init_Expansion_Files_264() {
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
                    let mut __tmp_7 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut c_void) };
                    let mut byte_0 = __tmp_7 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_7
                };
                let mut file_handle: *mut c_void = (unsafe {
                    FindFirstFile_163(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut c_void)) {
                    let mut __do_while = true;
                    'loop__14: while __do_while
                        || ((unsafe {
                            FindNextFile_164(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut c_char = cnc_strdup(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                            MFCD::construct(
                                __p,
                                (ptr).cast_const(),
                                (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
                            );
                            __p
                        };
                    }
                    (unsafe { FindClose_165(file_handle) });
                }
                {
                    let mut __tmp_8 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut c_void) };
                    let mut byte_0 = __tmp_8 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_8
                };
                (unsafe {
                    cnc_strcpy(
                        scan_path.as_mut_ptr(),
                        (search_path.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { cnc_strcat(scan_path.as_mut_ptr(), c"Ss*.MIX".as_ptr()) });
                file_handle = (unsafe {
                    FindFirstFile_163(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut c_void)) {
                    let mut __do_while = true;
                    'loop__15: while __do_while
                        || ((unsafe {
                            FindNextFile_164(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut c_char = cnc_strdup(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                            MFCD::construct(
                                __p,
                                (ptr).cast_const(),
                                (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
                            );
                            __p
                        };
                    }
                    (unsafe { FindClose_165(file_handle) });
                }
                path = (unsafe { CDFileClass::Get_Search_Path(p) });
                if (path).is_null() {
                    break 'loop_;
                }
            }
            p.postfix_inc();
        }
    }
}
pub unsafe fn Init_One_Time_Systems_267() {
    (unsafe { Call_Back_171() });
    (unsafe {
        DisplayClass::One_Time(&raw mut (*Map_71_get_mut()))
    });
    (unsafe {
        LogicClass::One_Time(&raw mut (*Logic_72_get_mut()))
    });
    (unsafe {
        GameOptionsClass::One_Time(
            &raw mut (*Options_66_get_mut()),
        )
    });
    (unsafe {
        SessionClass::One_Time(
            &raw mut (*Session_69_get_mut()),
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
    (unsafe { VesselTypeClass::One_Time() });
    (unsafe { InfantryTypeClass::One_Time() });
    (unsafe { AnimTypeClass::One_Time() });
    (unsafe { AircraftTypeClass::One_Time() });
    (unsafe { HouseClass::One_Time() });
}
pub unsafe fn Init_Fonts_268() {
    (*Metal12FontPtr_144_get_mut()) =
        (unsafe { MFCD::Retrieve(c"12METFNT.FNT".as_ptr()) });
    (*MapFontPtr_145_get_mut()) =
        (unsafe { MFCD::Retrieve(c"HELP.FNT".as_ptr()) });
    (*Font6Ptr_146_get_mut()) =
        (unsafe { MFCD::Retrieve(c"6POINT.FNT".as_ptr()) });
    (*GradFont6Ptr_147_get_mut()) =
        (unsafe { MFCD::Retrieve(c"GRAD6FNT.FNT".as_ptr()) });
    (*EditorFont_148_get_mut()) =
        (unsafe { MFCD::Retrieve(c"EDITFNT.FNT".as_ptr()) });
    (*Font8Ptr_149_get_mut()) =
        (unsafe { MFCD::Retrieve(c"8POINT.FNT".as_ptr()) });
    (*FontPtr_150_get_mut()) =
        ((*Font8Ptr_149_get_mut()) as *mut c_char);
    (unsafe {
        Set_Font_176((*FontPtr_150_get_mut()).cast_const())
    });
    (*Font3Ptr_151_get_mut()) =
        (unsafe { MFCD::Retrieve(c"3POINT.FNT".as_ptr()) });
    (*ScoreFontPtr_152_get_mut()) =
        (unsafe { MFCD::Retrieve(c"SCOREFNT.FNT".as_ptr()) });
    (*FontLEDPtr_153_get_mut()) =
        (unsafe { MFCD::Retrieve(c"LED.FNT".as_ptr()) });
    (*VCRFontPtr_154_get_mut()) =
        (unsafe { MFCD::Retrieve(c"VCR.FNT".as_ptr()) });
    (*TypeFontPtr_155_get_mut()) =
        (unsafe { MFCD::Retrieve(c"8POINT.FNT".as_ptr()) });
}
pub unsafe fn Init_CDROM_Access_269() {
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_35_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HidPage_33_get_mut()),
        )
    });
    (unsafe { Determine_If_Using_DVD_270() });
    if !(unsafe { CCFileClass::Is_There_Search_Drives() }) {
        (unsafe { Force_CD_Available_180(-1_i32) });
        let mut error: i32 = 0_i32;
        let mut __do_while = true;
        'loop_: while __do_while || (error != 0) {
            __do_while = false;
            error = (unsafe { CCFileClass::Set_Search_Drives(c"?:\\".as_ptr()) });
            match error {
                __v if __v == 1 => {
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*VisiblePage_35_get_mut()),
                        )
                    });
                    (unsafe {
                        PaletteClass::Set_4(
                            &raw mut (*GamePalette_30_get_mut()),
                        )
                    });
                    (unsafe { Show_Mouse_170() });
                    (unsafe {
                        WWMessageBoxClass::Process_1(
                            &raw mut (*(unsafe { WWMessageBox_157() })),
                            339,
                            23,
                            0,
                            0,
                            false,
                        )
                    });
                    (unsafe { Prog_End_195(c"Init_CDROM_Access - CD_ERROR1".as_ptr(), true) });
                    (unsafe { Emergency_Exit_194(1) });
                }
                __v if __v == 2 => {
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*VisiblePage_35_get_mut()),
                        )
                    });
                    (unsafe {
                        PaletteClass::Set_4(
                            &raw mut (*GamePalette_30_get_mut()),
                        )
                    });
                    (unsafe { Show_Mouse_170() });
                    if ((unsafe {
                        WWMessageBoxClass::Process_1(
                            &raw mut (*(unsafe { WWMessageBox_157() })),
                            337,
                            23,
                            19,
                            0,
                            false,
                        )
                    }) == (1))
                    {
                        (unsafe { Prog_End_195(c"Init_CDROM_Access - CD_ERROR2".as_ptr(), true) });
                        (unsafe { Emergency_Exit_194(1) });
                    }
                    (unsafe { Hide_Mouse_169() });
                    break;
                }
                _ => {
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*VisiblePage_35_get_mut()),
                        )
                    });
                    (unsafe { Show_Mouse_170() });
                    if !(unsafe {
                        Force_CD_Available_180(
                            (*RequiredCD_140_get_mut()),
                        )
                    }) {
                        (unsafe {
                            Prog_End_195(
                                c"Init_CDROM_Access - Force_CD_Available failed".as_ptr(),
                                true,
                            )
                        });
                        (unsafe { Emergency_Exit_194(1) });
                    }
                    (unsafe { Hide_Mouse_169() });
                    break;
                }
            }
        }
        (*RequiredCD_140_get_mut()) = -1_i32;
    } else {
        (*RequiredCD_140_get_mut()) = -2_i32;
    }
}
pub unsafe fn Init_Bootstrap_Mixfiles_271() {
    let mut temp: i32 = (*RequiredCD_140_get_mut());
    (*RequiredCD_140_get_mut()) = -2_i32;
    let mut file2: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file2, c"EXPAND2.MIX".as_ptr());
    if ((unsafe { CCFileClass::Is_Available(&raw mut file2) }) != 0) {
        {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"EXPAND2.MIX".as_ptr(),
                (&raw mut (*FastKey_51_get_mut())
                    as *mut PKey),
            );
            __p
        };
        let mut ok: bool = (unsafe { MFCD::Cache(c"EXPAND2.MIX".as_ptr()) });
        assert!(ok);
    }
    let mut ok1: bool = false;
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"LORES1.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    ok1 = (unsafe { MFCD::Cache(c"LORES1.MIX".as_ptr()) });
    assert!(ok1);
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, c"EXPAND.MIX".as_ptr());
    if ((unsafe { CCFileClass::Is_Available(&raw mut file) }) != 0) {
        {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"EXPAND.MIX".as_ptr(),
                (&raw mut (*FastKey_51_get_mut())
                    as *mut PKey),
            );
            __p
        };
        let mut ok: bool = (unsafe { MFCD::Cache(c"EXPAND.MIX".as_ptr()) });
        assert!(ok);
    }
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"REDALERT.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"LOCAL.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    let mut ok: bool = (unsafe { MFCD::Cache(c"LOCAL.MIX".as_ptr()) });
    assert!(ok);
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"LORES.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    ok = (unsafe { MFCD::Cache(c"LORES.MIX".as_ptr()) });
    assert!(ok);
    (*RequiredCD_140_get_mut()) = temp;
}
pub unsafe fn Init_Secondary_Mixfiles_240() {
    (*MainMix_58_get_mut()) = {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"MAIN.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    assert!(!((*MainMix_58_get_mut()).is_null()));
    (*ConquerMix_59_get_mut()) = {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"CONQUER.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    if (*GeneralMix_60_get_mut()).is_null() {
        (*GeneralMix_60_get_mut()) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"GENERAL.MIX".as_ptr(),
                (&raw mut (*FastKey_51_get_mut())
                    as *mut PKey),
            );
            __p
        };
    }
    if {
        let mut __tmp_9: CCFileClass = std::mem::zeroed();
        ((unsafe {
            CCFileClass::Is_Available(
                &mut (*{
                    CCFileClass::construct_1(&raw mut __tmp_9, c"MOVIES1.MIX".as_ptr());
                    &mut __tmp_9
                }),
            )
        }) != 0)
    } {
        (*MoviesMix_61_get_mut()) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"MOVIES1.MIX".as_ptr(),
                (&raw mut (*FastKey_51_get_mut())
                    as *mut PKey),
            );
            __p
        };
    } else {
        (*MoviesMix_61_get_mut()) = {
            let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
            MFCD::construct(
                __p,
                c"MOVIES2.MIX".as_ptr(),
                (&raw mut (*FastKey_51_get_mut())
                    as *mut PKey),
            );
            __p
        };
    }
    assert!(!((*MoviesMix_61_get_mut()).is_null()));
    (*ScoresPresent_141_get_mut()) = true;
    (*ScoreMix_62_get_mut()) = {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"SCORES.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    (unsafe { ThemeClass::Scan() });
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"SPEECH.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"SOUNDS.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"RUSSIAN.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
    {
        let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
        MFCD::construct(
            __p,
            c"ALLIES.MIX".as_ptr(),
            (&raw mut (*FastKey_51_get_mut()) as *mut PKey),
        );
        __p
    };
}
pub unsafe fn Bootstrap_238() {
    (unsafe {
        PaletteClass::Set_4(
            &raw mut (*BlackPalette_29_get_mut()),
        )
    });
    if (unsafe { CCFileClass::Is_There_Search_Drives() }) {
        (*RequiredCD_140_get_mut()) = -2_i32;
    }
    (unsafe { Init_Bootstrap_Mixfiles_271() });
    (unsafe { Init_Fonts_268() });
    (unsafe {
        WWKeyboardClass::Clear(
            &raw mut (*(*Keyboard_79_get_mut())),
        )
    });
    (unsafe {
        Set_Shape_Buffer_177(
            ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..131072_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }),
            131072_i64,
        )
    });
    let mut strings: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut strings, c"CONQUER.ENG".as_ptr());
    if ((unsafe { RawFileClass::Is_Available(&raw mut strings) }) != 0) {
        (*SystemStrings_44_get_mut()) = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { RawFileClass::Size(&raw mut strings) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }))
        .cast_const();
        (unsafe {
            let _size: i64 = (unsafe { RawFileClass::Size(&raw mut strings) });
            RawFileClass::Read(
                &raw mut strings,
                ((*SystemStrings_44_get_mut())
                    as *mut c_void),
                _size,
            )
        });
    } else {
        (*SystemStrings_44_get_mut()) =
            (unsafe { MFCD::Retrieve((unsafe { Language_Name_196(c"CONQUER".as_ptr()) })) });
    }
    (*DebugStrings_45_get_mut()) =
        (unsafe { MFCD::Retrieve(c"DEBUG.ENG".as_ptr()) });
    (unsafe { Init_Expansion_Files_264() });
    (*SidebarScheme_234_get_mut()).Background = 12;
    (*SidebarScheme_234_get_mut()).Corners = 14;
    (*SidebarScheme_234_get_mut()).Shadow = 13;
    (*SidebarScheme_234_get_mut()).Highlight = 15;
    (*SidebarScheme_234_get_mut()).Color = 14;
    (*SidebarScheme_234_get_mut()).Bright = 15;
    (*SidebarScheme_234_get_mut()).BrightColor = 15;
    (*SidebarScheme_234_get_mut()).Box = 14;
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&raw mut (*SidebarScheme_234_get_mut())
                as *mut RemapControlType),
        )
    });
}
pub unsafe fn Init_Mouse_239() {
    (unsafe { ShowCursor_162(false) });
    if (*MouseInstalled_126_get_mut()) {
        let mut temp_mouse_shapes: *const c_void =
            ((unsafe { MFCD::Retrieve(c"MOUSE.SHP".as_ptr()) }) as *const c_void);
        if !(temp_mouse_shapes).is_null() {
            (unsafe {
                Set_Mouse_Cursor_199(0, 0, (unsafe { Extract_Shape_200(temp_mouse_shapes, 0) }))
            });
            'loop_: while ((unsafe { Get_Mouse_State_198() }) > (1)) {
                (unsafe { Show_Mouse_170() });
            }
        }
    } else {
        let mut buffer: [c_char; 255] = [(0 as c_char); 255];
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*GamePalette_30_get_mut()),
            )
        });
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*GamePalette_30_get_mut()),
            )
        });
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"Red Alert is unable to detect your mouse driver.".as_ptr(),
                Box::new([]),
            )
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_35_get_mut()),
            )
        });
        (unsafe {
            WWMessageBoxClass::Process_2(
                &raw mut (*(unsafe { WWMessageBox_157() })),
                (buffer.as_mut_ptr()).cast_const(),
                23,
                0,
                0,
                false,
            )
        });
        (unsafe { Prog_End_195(c"Init_Mouse".as_ptr(), true) });
        (unsafe { Emergency_Exit_194(1) });
    }
    (unsafe {
        DisplayClass::Set_Default_Mouse(
            &raw mut (*Map_71_get_mut()),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    (unsafe { Show_Mouse_170() });
    'loop_: while ((unsafe { Get_Mouse_State_198() }) > (1)) {
        (unsafe { Show_Mouse_170() });
    }
    (unsafe { Call_Back_171() });
    (unsafe { Hide_Mouse_169() });
}
pub unsafe fn Init_Bulk_Data_246() {
    (unsafe { MFCD::Cache(c"CONQUER.MIX".as_ptr()) });
    if ((*SampleType_142_get_mut()) != (0))
        && (!(*Debug_Quiet_122_get_mut()))
    {
        (unsafe { MFCD::Cache(c"SOUNDS.MIX".as_ptr()) });
        (unsafe { MFCD::Cache(c"RUSSIAN.MIX".as_ptr()) });
        (unsafe { MFCD::Cache(c"ALLIES.MIX".as_ptr()) });
    }
    (unsafe { Call_Back_171() });
    let mut ini: INIClass = std::mem::zeroed();
    (unsafe {
        INIClass::Load_2(&raw mut ini, {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"TUTORIAL.INI".as_ptr());
            __v
        })
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*const c_char; 225]>() as usize)
                .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
                as i32))
        {
            'for_body: {
                (*TutorialText_43_get_mut())
                    [(index) as usize] = std::ptr::null();
                let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                let mut num: [c_char; 10] = [(0 as c_char); 10];
                (unsafe {
                    cnc_sprintf(num.as_mut_ptr(), c"%d".as_ptr(), Box::new([(index).into()]))
                });
                if (unsafe {
                    let _buffer: *mut c_char = buffer.as_mut_ptr();
                    let _len: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                    INIClass::Get_String(
                        &raw mut ini,
                        c"Tutorial".as_ptr(),
                        (num.as_mut_ptr()).cast_const(),
                        c"".as_ptr(),
                        _buffer,
                        _len,
                    )
                }) {
                    (*TutorialText_43_get_mut())
                        [(index) as usize] =
                        (cnc_strdup((buffer.as_mut_ptr()).cast_const())).cast_const();
                }
            }
            index.postfix_inc();
        }
    }
    (unsafe { Init_One_Time_Systems_267() });
}
pub unsafe fn Init_Keys_237() {
    let mut file: RAMFileClass = std::mem::zeroed();
    RAMFileClass::construct(&raw mut file, 
            ((*Keys_53_get_mut()).as_ptr()
                as *mut c_void)
                .cast_const(),
            ((cnc_strlen((*Keys_53_get_mut()).as_ptr()))
                as i64)
        );
    let mut ini: INIClass = std::mem::zeroed();
    (unsafe { INIClass::Load_4(&raw mut ini, file) });
    (*FastKey_51_get_mut()) =
        (unsafe { INIClass::Get_PKey(&raw const ini, true) });
}
pub unsafe fn Save_Recording_Values_251(file: *mut CCFileClass) -> bool {
    (unsafe {
        SessionClass::Save(
            &raw mut (*Session_69_get_mut()),
            file,
        )
    });
    (unsafe {
        let _buffer: *const c_void = ((&raw mut (*BuildLevel_132_get_mut()) as *mut i32) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Debug_Unshroud_120_get_mut())
                as *mut bool) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<bool>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Seed_133_get_mut()) as *mut i64)
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i64>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&mut (*Scen_70_get_mut()).Scenario as *mut i32)
                as *const c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const c_void =
            ((*Scen_70_get_mut())
                .ScenarioName
                .as_mut_ptr() as *const c_void);
        let _size: i64 = (::std::mem::size_of::<[c_char; 32]>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const c_void =
            ((&raw mut (*Whom_135_get_mut())
                as *mut HousesType) as *const c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*file),
            ((&raw mut (*Special_64_get_mut())
                as *mut SpecialClass) as *const c_void),
            (::std::mem::size_of::<SpecialClass>() as i64),
        )
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*file),
            ((&raw mut (*Options_66_get_mut())
                as *mut GameOptionsClass) as *const c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i64),
        )
    });
    return (true);
}
pub unsafe fn Load_Recording_Values_249(file: *mut CCFileClass) -> bool {
    (unsafe {
        SessionClass::Load(
            &raw mut (*Session_69_get_mut()),
            file,
        )
    });
    (unsafe {
        let _buffer: *mut c_void = ((&raw mut (*BuildLevel_132_get_mut()) as *mut i32) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Debug_Unshroud_120_get_mut())
                as *mut bool) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<bool>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Seed_133_get_mut()) as *mut i64)
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i64>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&mut (*Scen_70_get_mut()).Scenario as *mut i32)
                as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<i32>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((*Scen_70_get_mut())
                .ScenarioName
                .as_mut_ptr() as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<[c_char; 32]>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&raw mut (*Whom_135_get_mut())
                as *mut HousesType) as *mut c_void);
        let _size: i64 = (::std::mem::size_of::<HousesType>() as i64);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*file),
            ((&raw mut (*Special_64_get_mut())
                as *mut SpecialClass) as *mut c_void),
            (::std::mem::size_of::<SpecialClass>() as i64),
        )
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*file),
            ((&raw mut (*Options_66_get_mut())
                as *mut GameOptionsClass) as *mut c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i64),
        )
    });
    return (true);
}
pub unsafe fn __PRO_273() {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bUsingDVD_274_SyncCell<T>(T);
impl<T> std::ops::Deref for bUsingDVD_274_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bUsingDVD_274_SyncCell<T> {}
unsafe impl<T> Send for bUsingDVD_274_SyncCell<T> {}

unsafe fn __static_init_bUsingDVD_274() -> bUsingDVD_274_SyncCell<bool> {
    bUsingDVD_274_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static bUsingDVD_274: std::sync::OnceLock<bUsingDVD_274_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bUsingDVD_274_get() -> &'static bool {
    &bUsingDVD_274.get_or_init(|| unsafe { __static_init_bUsingDVD_274() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bUsingDVD_274_get_mut() -> &'static mut bool {
    let cell = bUsingDVD_274.get_or_init(|| unsafe { __static_init_bUsingDVD_274() });
    &mut (*(cell as *const bUsingDVD_274_SyncCell<bool> as *mut bUsingDVD_274_SyncCell<bool>)).0
}
pub unsafe fn Is_DVD_Installed_275() -> bool {
    let mut bInstalled: bool = false;
    let mut hKey: *mut c_void = std::ptr::null_mut();
    if ((unsafe {
        RegOpenKeyEx_166(
            (*HKEY_LOCAL_MACHINE_114_get_mut()),
            (unsafe { Game_Registry_Key_203() }),
            0_u64,
            131097_u64,
            (&mut hKey as *mut *mut c_void),
        )
    }) != (0_i64))
    {
        return false;
    }
    let mut dwValue: u64 = 0_u64;
    let mut dwBufSize: u64 = (::std::mem::size_of::<u64>() as u64);
    if ((unsafe {
        RegQueryValueEx_167(
            hKey,
            c"DVD".as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            ((&mut dwValue as *mut u64) as *mut u8),
            (&mut dwBufSize as *mut u64),
        )
    }) != (0_i64))
    {
        bInstalled = false;
    } else {
        bInstalled = (dwValue != 0);
    }
    (unsafe { RegCloseKey_168(hKey) });
    return bInstalled;
}
pub unsafe fn Determine_If_Using_DVD_270() -> bool {
    if (unsafe { Is_DVD_Installed_275() }) {
        if (unsafe { Force_CD_Available_180(5) }) {
            (*bUsingDVD_274_get_mut()) = true;
        } else {
            (*bUsingDVD_274_get_mut()) = false;
        }
    } else {
        (*bUsingDVD_274_get_mut()) = false;
    }
    return (*bUsingDVD_274_get_mut());
}
pub unsafe fn Using_DVD_276() -> bool {
    return (*bUsingDVD_274_get_mut());
}
pub unsafe fn Free_Heaps_277() {
    (unsafe {
        HeapStub::Clear(&raw mut (*HouseTypes_82_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*BuildingTypes_83_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*AircraftTypes_84_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*InfantryTypes_85_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*BulletTypes_86_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*AnimTypes_87_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*UnitTypes_88_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*VesselTypes_89_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*TemplateTypes_90_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*TerrainTypes_91_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*OverlayTypes_92_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*SmudgeTypes_93_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Vessels_109_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Units_110_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Factories_98_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Terrains_106_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Templates_105_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Smudges_102_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Overlays_101_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Infantry_100_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Bullets_97_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Buildings_96_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Anims_95_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Aircraft_94_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Triggers_107_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*TeamTypes_104_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Teams_103_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*Houses_99_get_mut()))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*TriggerTypes_108_get_mut()))
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*mut c_void; 2]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut c_void>() as usize)))
                as i32))
        {
            'for_body: {
                if !((*SpeechBuffer_41_get_mut())
                    [(index) as usize])
                    .is_null()
                {
                    {
                        let mut __p = (*SpeechBuffer_41_get_mut())
                            [(index) as usize];
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                50000usize,
                            )))
                        }
                    };
                    (*SpeechBuffer_41_get_mut())
                        [(index) as usize] = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
    }
    if !(*TheaterBuffer_40_get_mut()).is_null() {
        {
            let mut __p = (*TheaterBuffer_40_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*TheaterBuffer_40_get_mut()) = std::ptr::null_mut();
    }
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
    *CurrentPalette_32_get();
    *HidPage_33_get();
    *SeenPage_34_get();
    *VisiblePage_35_get();
    *HiddenPage_36_get();
    *SeenBuff_37_get();
    *ScreenHeight_38_get();
    *CurrentCD_39_get();
    *TheaterBuffer_40_get();
    *SpeechBuffer_41_get();
    *SpeechRecord_42_get();
    *TutorialText_43_get();
    *SystemStrings_44_get();
    *DebugStrings_45_get();
    *NameOverride_46_get();
    *NameIDOverride_47_get();
    *RuleINI_49_get();
    *AftermathINI_50_get();
    *FastKey_51_get();
    *SlowKey_52_get();
    *MainMix_58_get();
    *ConquerMix_59_get();
    *GeneralMix_60_get();
    *MoviesMix_61_get();
    *ScoreMix_62_get();
    *Theme_63_get();
    *Special_64_get();
    *Rule_65_get();
    *Options_66_get();
    *PlanetWestwoodIPAddress_67_get();
    *PlanetWestwoodIsHost_68_get();
    *Session_69_get();
    *Scen_70_get();
    *Map_71_get();
    *Logic_72_get();
    *DoList_73_get();
    *OutList_74_get();
    *DDEServer_75_get();
    *Winsock_76_get();
    *Ipx_77_get();
    *StubKeyboard_78_get();
    *Keyboard_79_get();
    *SchemePtr_80_get();
    *ChronalVortex_81_get();
    *HouseTypes_82_get();
    *BuildingTypes_83_get();
    *AircraftTypes_84_get();
    *InfantryTypes_85_get();
    *BulletTypes_86_get();
    *AnimTypes_87_get();
    *UnitTypes_88_get();
    *VesselTypes_89_get();
    *TemplateTypes_90_get();
    *TerrainTypes_91_get();
    *OverlayTypes_92_get();
    *SmudgeTypes_93_get();
    *Aircraft_94_get();
    *Anims_95_get();
    *Buildings_96_get();
    *Bullets_97_get();
    *Factories_98_get();
    *Houses_99_get();
    *Infantry_100_get();
    *Overlays_101_get();
    *Smudges_102_get();
    *Teams_103_get();
    *TeamTypes_104_get();
    *Templates_105_get();
    *Terrains_106_get();
    *Triggers_107_get();
    *TriggerTypes_108_get();
    *Vessels_109_get();
    *Units_110_get();
    *CryptRandom_111_get();
    *GameActive_118_get();
    *Debug_Map_119_get();
    *Debug_Unshroud_120_get();
    *Debug_Flag_121_get();
    *Debug_Quiet_122_get();
    *Debug_Playtest_123_get();
    *RunningAsDLL_124_get();
    *RunningFromEditor_125_get();
    *MouseInstalled_126_get();
    *Frame_127_get();
    *PlayerWins_128_get();
    *PlayerLoses_129_get();
    *IsTanyaDead_130_get();
    *SaveTanya_131_get();
    *BuildLevel_132_get();
    *Seed_133_get();
    *CustomSeed_134_get();
    *Whom_135_get();
    *AntsEnabled_136_get();
    *NewUnitsEnabled_137_get();
    *SecretUnitsEnabled_138_get();
    *bAftermathMultiplayer_139_get();
    *RequiredCD_140_get();
    *ScoresPresent_141_get();
    *SampleType_142_get();
    *SpawnedFromWChat_143_get();
    *Metal12FontPtr_144_get();
    *MapFontPtr_145_get();
    *Font6Ptr_146_get();
    *GradFont6Ptr_147_get();
    *EditorFont_148_get();
    *Font8Ptr_149_get();
    *FontPtr_150_get();
    *Font3Ptr_151_get();
    *ScoreFontPtr_152_get();
    *FontLEDPtr_153_get();
    *VCRFontPtr_154_get();
    *TypeFontPtr_155_get();
    *MainWindow_112_get();
    *ShowCommand_113_get();
    *HKEY_LOCAL_MACHINE_114_get();
    *PlayCodes_54_get();
    *CheatCodes_55_get();
    *EditorCodes_56_get();
    *Keys_53_get();
    *NewMaxAheadFrame1_115_get();
    *NewMaxAheadFrame2_116_get();
    *Server_117_get();
    *UnitBuildPenalty_205_get();
    *RandNumb_206_get();
    *HeapPtr_207_get();
    *HeapPtr_208_get();
    *HeapPtr_209_get();
    *HeapPtr_210_get();
    *HeapPtr_211_get();
    *HeapPtr_212_get();
    *HeapPtr_213_get();
    *HeapPtr_214_get();
    *HeapPtr_215_get();
    *HeapPtr_216_get();
    *HeapPtr_217_get();
    *HeapPtr_218_get();
    *HeapPtr_219_get();
    *HeapPtr_220_get();
    *HeapPtr_221_get();
    *HeapPtr_222_get();
    *HeapPtr_223_get();
    *HeapPtr_224_get();
    *HeapPtr_225_get();
    *HeapPtr_226_get();
    *HeapPtr_227_get();
    *HeapPtr_228_get();
    *HeapPtr_229_get();
    *HeapPtr_230_get();
    *HeapPtr_231_get();
    *HeapPtr_232_get();
    *HeapPtr_233_get();
    *SidebarScheme_234_get();
    *bUsingDVD_274_get();
}
