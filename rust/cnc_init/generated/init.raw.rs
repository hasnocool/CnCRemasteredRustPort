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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Init_Lrotl_0(mut x: u32, mut n: i32) -> u32 {
    return (((x) << (n)) | ((x) >> ((32) - (n))));
}
pub unsafe fn strupr_1(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as libc::c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn strrev_2(mut s: *mut libc::c_char) -> *mut libc::c_char {
    let mut n: i32 = ((libc::strlen((s).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((n) / (2))) {
            'for_body: {
                let mut t: libc::c_char = (*s.offset((i) as isize));
                (*s.offset((i) as isize)) = (*s.offset((((n) - (1)) - (i)) as isize));
                (*s.offset((((n) - (1)) - (i)) as isize)) = t;
            }
            i.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn stricmp_3(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    return libc::strcasecmp(a, b);
}
pub unsafe fn strnicmp_4(
    mut a: *const libc::c_char,
    mut b: *const libc::c_char,
    mut n: usize,
) -> i32 {
    return (unsafe { strncasecmp_5(a, b, n) });
}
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
pub unsafe fn operator_inc_6(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub type PlayerColorType = libc::c_char;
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
pub unsafe fn operator_inc_7(p: *mut PlayerColorType) -> PlayerColorType {
    (*p) = ((((*p) as i32) + (1)) as PlayerColorType);
    return (*p);
}
pub unsafe fn operator_post_inc_8(p: *mut PlayerColorType, mut _a1: i32) -> PlayerColorType {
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
pub type ThemeType = libc::c_char;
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
pub static mut STRUCT_COUNT_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 87 });
pub static mut AIRCRAFT_COUNT_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 7 });
pub static mut INFANTRY_COUNT_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 26 });
pub static mut BULLET_COUNT_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 18 });
pub static mut ANIM_COUNT_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 89 });
pub static mut UNIT_COUNT_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 22 });
pub static mut VESSEL_COUNT_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 7 });
pub static mut TEMPLATE_COUNT_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 401 });
pub static mut TERRAIN_COUNT_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 35 });
pub static mut OVERLAY_COUNT_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 25 });
pub static mut SMUDGE_COUNT_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 15 });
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_23 {
    pub Composite: i32,
    pub Buffer: [libc::c_char; 4],
}
impl Default for anon_23 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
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
            return (((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32)
                + ((*this).StagingBuffer.Composite));
        }
        return ((*this).CRC);
    }
}
impl DefaultConstructibleUnsafe for CRCEngine {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CRCEngine::construct(this, 0);
        }
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = <CRCEngine>::zero_init();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PKey {
    pub Value: i32,
}
impl DefaultConstructibleUnsafe for PKey {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
    }
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = <PKey>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RemapTable).write([0_u8; 256]);
        (&raw mut (*this).FontRemap).write([0_u8; 32]);
        (&raw mut (*this).BrightColor).write(0);
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).Shadow).write(0);
        (&raw mut (*this).Background).write(0);
        (&raw mut (*this).Corners).write(0);
        (&raw mut (*this).Highlight).write(0);
        (&raw mut (*this).Bright).write(0);
        (&raw mut (*this).Underline).write(0);
        (&raw mut (*this).Bar).write(0);
        (&raw mut (*this).Box).write(0);
        {
            let mut __tmp_1 = { ((*this).RemapTable.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 256]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        {
            let mut __tmp_2 = { ((*this).FontRemap.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 32]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 768]);
        (&raw mut (*this).SetCount).write(0);
        (&raw mut (*this).LastFade).write(-1_i32);
        {
            let mut __tmp_3 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 768]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Pixels: [u8; 64000],
    pub ClearCount: i32,
    pub BlitCount: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut p: *mut ::libc::c_void) {
        (&raw mut (*this).Pixels).write([0_u8; 64000]);
        (&raw mut (*this).ClearCount).write(0);
        (&raw mut (*this).BlitCount).write(0);
        {
            let mut __tmp_4 = { ((*this).Pixels.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 64000]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCount.postfix_inc();
        {
            let mut __tmp_5 = { ((*this).Pixels.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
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
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pixels).write([0_u8; 64000]);
        (&raw mut (*this).ClearCount).write(0);
        (&raw mut (*this).BlitCount).write(0);
        {
            let mut __tmp_6 = { ((*this).Pixels.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 64000]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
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
#[cpp_from(i32, construct_1, value)]
pub struct Buffer {
    pub BufferSize: i32,
}
impl Buffer {
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferSize).write(size);
    }
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BufferSize).write(0);
    }
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            Buffer::construct_1(this, 0);
        }
    }
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                Buffer::construct_1(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CDFileClass {}
impl CDFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {}
}
impl DefaultConstructibleUnsafe for CDFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CDFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDFileClass = <CDFileClass>::zero_init();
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
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i32,
    pub Pos: i32,
    pub NameBuf: [libc::c_char; 260],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0);
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 260]);
        {
            let mut __tmp_7 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
        if !(filename).is_null() {
            {
                (unsafe {
                    let ___dest: *mut libc::c_char = (*this).NameBuf.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[libc::c_char; 260]>() as usize)
                        .wrapping_sub(1_usize);
                    strncpy_48(___dest, filename, ___n)
                });
                (*this).NameBuf[((::std::mem::size_of::<[libc::c_char; 260]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as libc::c_char)
            };
        } else {
            (*this).NameBuf[(0) as usize] = (0 as libc::c_char);
        }
    }
    pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return if (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegInstalled {
            1
        } else {
            0
        };
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Pos = 0;
        return 1;
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0)) {
            n = 0;
        }
        {
            let mut __tmp_8 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const ::libc::c_void)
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        if ((((*this).Pos) + (n)) > (::std::mem::size_of::<[u8; 8192]>() as i32)) {
            n = ((::std::mem::size_of::<[u8; 8192]>() as i32) - ((*this).Pos));
        }
        if ((n) < (0)) {
            n = 0;
        }
        {
            let mut __tmp_10 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *mut ::libc::c_void)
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
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return (*this).DataLen;
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0);
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 260]);
        {
            let mut __tmp_12 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
        (*this).NameBuf[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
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
)]
pub struct RAMFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i32,
    pub Pos: i32,
}
impl RAMFileClass {
    pub unsafe fn construct(this: *mut Self, mut data: *const ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0);
        (&raw mut (*this).Pos).write(0);
        {
            let mut __tmp_13 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_13 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_13
        };
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = if ((size) < (::std::mem::size_of::<[u8; 8192]>() as i32)) {
                size
            } else {
                (::std::mem::size_of::<[u8; 8192]>() as i32)
            };
            {
                let mut __tmp_14 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_15 = { (n as usize) };
                if __tmp_15 != 0 {
                    ::std::ptr::copy_nonoverlapping(data, __tmp_14, __tmp_15)
                }
                __tmp_14
            };
            (*this).DataLen = n;
        }
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0)) {
            n = 0;
        }
        {
            let mut __tmp_16 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const ::libc::c_void)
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
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return (*this).DataLen;
    }
}
impl Default for RAMFileClass {
    fn default() -> Self {
        unsafe { <RAMFileClass>::zero_init() }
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
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct RawFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i32,
    pub Pos: i32,
}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0);
        (&raw mut (*this).Pos).write(0);
        {
            let mut __tmp_18 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_18 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_18
        };
    }
    pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0)) {
            n = 0;
        }
        {
            let mut __tmp_19 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const ::libc::c_void)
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
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return (*this).DataLen;
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe { <RawFileClass>::zero_init() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut def: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut len: i32,
    ) -> bool {
        return false;
    }
    pub unsafe fn Get_PKey(this: *const Self, mut fast: bool) -> PKey {
        object_unsafe!(k, PKey);
        k.Value = if fast { 111 } else { 222 };
        return k;
    }
}
impl DefaultConstructibleUnsafe for INIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).LoadCount).write(0);
    }
}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = <INIClass>::zero_init();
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
)]
pub struct MFCD {
    pub NameBuf: [libc::c_char; 64],
}
impl MFCD {
    pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut key: *mut PKey,
    ) {
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 64]);
        if !(filename).is_null() {
            {
                (unsafe {
                    let ___dest: *mut libc::c_char = (*this).NameBuf.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[libc::c_char; 64]>() as usize)
                        .wrapping_sub(1_usize);
                    strncpy_48(___dest, filename, ___n)
                });
                (*this).NameBuf[((::std::mem::size_of::<[libc::c_char; 64]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as libc::c_char)
            };
        } else {
            (*this).NameBuf[(0) as usize] = (0 as libc::c_char);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .MFCDNews
            .postfix_inc();
    }
    pub unsafe fn Cache(mut filename: *const libc::c_char) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .MFCDCache
            .postfix_inc();
        return true;
    }
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const libc::c_char {
        let mut h: u32 = 0_u32;
        if !(filename).is_null() {
            {
                let mut p: *const libc::c_char = filename;
                'loop_: while ((*p) != 0) {
                    'for_body: {
                        h = ((h).wrapping_mul((31_u32 as u32))).wrapping_add((((*p) as u8) as u32));
                    }
                    p.postfix_inc();
                }
            }
        }
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut pool_57))
            .as_mut_ptr()
            .offset(((h).wrapping_rem((2048_u32 as u32))) as isize))
            as *const libc::c_char);
    }
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe { <MFCD>::zero_init() }
    }
}
static mut pool_57: std::cell::LazyCell<[u8; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 4096] });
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
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: ThemeType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .ThemeQueue
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastTheme = (theme as i32);
    }
    pub unsafe fn Fade_Out(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .ThemeFade
            .postfix_inc();
    }
    pub unsafe fn Scan() {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsShadowGrow).write(0_u32);
        (&raw mut (*this).IsSpeedBuild).write(0_u32);
        (&raw mut (*this).IsFromInstall).write(0_u32);
        (&raw mut (*this).IsCaptureTheFlag).write(0_u32);
        (&raw mut (*this).IsInert).write(0_u32);
        (&raw mut (*this).IsThreePoint).write(0_u32);
        (&raw mut (*this).IsTGrowth).write(0_u32);
        (&raw mut (*this).IsTSpread).write(0_u32);
        (&raw mut (*this).IsFromWChat).write(0_u32);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).VesselMax).write(0);
        (&raw mut (*this).UnitMax).write(0);
        (&raw mut (*this).FactoryMax).write(0);
        (&raw mut (*this).TerrainMax).write(0);
        (&raw mut (*this).TemplateMax).write(0);
        (&raw mut (*this).SmudgeMax).write(0);
        (&raw mut (*this).OverlayMax).write(0);
        (&raw mut (*this).InfantryMax).write(0);
        (&raw mut (*this).BulletMax).write(0);
        (&raw mut (*this).BuildingMax).write(0);
        (&raw mut (*this).AnimMax).write(0);
        (&raw mut (*this).AircraftMax).write(0);
        (&raw mut (*this).TriggerMax).write(0);
        (&raw mut (*this).TeamTypeMax).write(0);
        (&raw mut (*this).TeamMax).write(0);
        (&raw mut (*this).TrigTypeMax).write(0);
        (&raw mut (*this).ProcessCount).write(0);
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
pub struct GameOptionsClass {
    pub ScoreVolume: i32,
    pub MultiScoreVolume: i32,
    pub ScenarioIndex: i32,
}
impl GameOptionsClass {
    pub unsafe fn Load_Settings(this: *mut Self) {}
    pub unsafe fn One_Time(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ScoreVolume).write(0);
        (&raw mut (*this).MultiScoreVolume).write(0);
        (&raw mut (*this).ScenarioIndex).write(0);
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub Net: [u8; 4],
    pub Node: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).Net).write(<[u8; 4]>::default());
        (&raw mut (*this).Node).write(<[u8; 6]>::default());
        {
            let mut __tmp_21 = { ((*this).Net.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_22 = { (net as *const ::libc::c_void) };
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
            let mut __tmp_23 = { ((*this).Node.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_24 = { (node as *const ::libc::c_void) };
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
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Net).write(<[u8; 4]>::default());
        (&raw mut (*this).Node).write(<[u8; 6]>::default());
        {
            let mut __tmp_25 = { ((*this).Net.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_25 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_25
        };
        {
            let mut __tmp_26 = { ((*this).Node.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_26 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_26
        };
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for MessageListStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).InitCount).write(0);
        (&raw mut (*this).LastWidth).write(0);
    }
}
impl Default for MessageListStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListStub = <MessageListStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MPlayerScoreStub {
    pub Name: [libc::c_char; 32],
    pub Wins: i32,
    pub Kills: [i32; 4],
}
impl DefaultConstructibleUnsafe for MPlayerScoreStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Wins).write(0);
        (&raw mut (*this).Kills).write([0_i32; 4]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        {
            let mut __tmp_27 = { ((*this).Kills.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_27 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_27
        };
    }
}
impl Default for MPlayerScoreStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MPlayerScoreStub = <MPlayerScoreStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub OptionsFile: [libc::c_char; 260],
    pub BridgeNet: IPXAddressClass,
    pub RecordFile: CCFileClass,
    pub Messages: MessageListStub,
    pub ScenarioIsOfficial: bool,
}
impl SessionClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
    }
    pub unsafe fn Save(this: *mut Self, file: *mut CCFileClass) {
        let mut v: i32 = ((*this).Type as i32);
        (unsafe {
            let _buffer: *const ::libc::c_void = ((&mut v as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _buffer, _size)
        });
    }
    pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass) {
        let mut v: i32 = 0;
        (unsafe {
            let _buffer: *mut ::libc::c_void = ((&mut v as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (*this).Type = ((v) as GameType);
    }
    pub unsafe fn Create_Connections(this: *mut Self) {}
    pub unsafe fn Create_TEN_Connections(this: *mut Self) {}
    pub unsafe fn Create_MPATH_Connections(this: *mut Self) {}
    pub unsafe fn Read_MultiPlayer_Settings(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).GamesPlayed).write(0);
        (&raw mut (*this).NumScores).write(0);
        (&raw mut (*this).CurGame).write(0);
        (&raw mut (*this).Score).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: MPlayerScoreStub = <MPlayerScoreStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ObiWan).write(false);
        (&raw mut (*this).ProcessTicks).write(0);
        (&raw mut (*this).ProcessFrames).write(0);
        (&raw mut (*this).DesiredFrameRate).write(0);
        (&raw mut (*this).Play).write(false);
        (&raw mut (*this).Record).write(false);
        (&raw mut (*this).LoadGame).write(false);
        (&raw mut (*this).Attract).write(false);
        (&raw mut (*this).IsBridge).write(false);
        (&raw mut (*this).NetStealth).write(false);
        (&raw mut (*this).NetProtect).write(false);
        (&raw mut (*this).AllowSolo).write(0);
        (&raw mut (*this).ModemType).write(0);
        (&raw mut (*this).OptionsFile).write([(0 as libc::c_char); 260]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BridgeNet);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RecordFile);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Messages);
        (&raw mut (*this).ScenarioIsOfficial).write(false);
        (*this).OptionsFile[(0) as usize] = (0 as libc::c_char);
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
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Remaining).write(0);
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub MissionTimer: CountDownTimerClass,
    pub CDifficulty: DiffType,
    pub Difficulty: DiffType,
    pub CarryOverMoney: i32,
    pub ScenarioName: [libc::c_char; 32],
    pub Scenario: i32,
    pub RandomNumber: i32,
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(this: *mut Self, mut name: *const libc::c_char) {
        if !(name).is_null() {
            {
                (unsafe {
                    let ___dest: *mut libc::c_char = (*this).ScenarioName.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                        .wrapping_sub(1_usize);
                    strncpy_48(___dest, name, ___n)
                });
                (*this).ScenarioName[((::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as libc::c_char)
            };
        }
    }
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(TheaterType_THEATER_TEMPERATE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).MissionTimer);
        (&raw mut (*this).CDifficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).Difficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).CarryOverMoney).write(0);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).RandomNumber).write(0);
        (*this).ScenarioName[(0) as usize] = (0 as libc::c_char);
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
pub struct SidebarClass {
    pub ActivateCount: i32,
}
impl SidebarClass {
    pub unsafe fn Activate(this: *mut Self, mut on: i32) {
        (*this).ActivateCount.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActivateCount).write(0);
    }
}
impl Default for SidebarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass = <SidebarClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DisplayClass {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Render(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0);
        (&raw mut (*this).PendingObjectPtr).write(0);
        (&raw mut (*this).PendingObject).write(0);
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = <DisplayClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct DoListStub {}
impl DoListStub {
    pub unsafe fn Init(this: *mut Self) {}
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
pub struct DDEClass {}
impl DDEClass {
    pub unsafe fn Enable(this: *mut Self) {}
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DDEInfo;
    }
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DDEInfo = false;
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
    Default,
)]
pub struct WinsockClass {}
impl WinsockClass {
    pub unsafe fn Init(this: *mut Self) -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).WinsockInitResult;
    }
    pub unsafe fn Set_Host_Address(this: *mut Self, addr: *const IPXAddressClass) {}
    pub unsafe fn Start_Server(this: *mut Self) {}
    pub unsafe fn Start_Client(this: *mut Self) {}
    pub unsafe fn Read(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> bool {
        return false;
    }
    pub unsafe fn Close(this: *mut Self) {}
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
pub struct IpxClass {}
impl IpxClass {
    pub unsafe fn Set_Socket(this: *mut Self, mut socket: u16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .SetSocketCount
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastSocket =
            (socket as i32);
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
    Default,
)]
pub struct WWKeyboardClass {}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Check(this: *mut Self) {}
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
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemePtr_80)) = scheme;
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
    Default,
)]
pub struct ChronalVortexClass {}
impl ChronalVortexClass {
    pub unsafe fn Stop(this: *mut Self) {}
    pub unsafe fn Setup_Remap_Tables(this: *mut Self, mut theater: TheaterType) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub {
    pub HeapSize: i32,
    pub SetCount: i32,
    pub ClearCount: i32,
}
impl HeapStub {
    pub unsafe fn Set_Heap(this: *mut Self, mut size: i32) {
        (*this).HeapSize = size;
        (*this).SetCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .HeapSet
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastHeapSize = size;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .HeapClear
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for HeapStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HeapSize).write(0);
        (&raw mut (*this).SetCount).write(0);
        (&raw mut (*this).ClearCount).write(0);
    }
}
impl Default for HeapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub = <HeapStub>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftClass {}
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
pub struct AnimClass {}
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
pub struct BuildingClass {}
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
pub struct BulletClass {}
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
pub struct FactoryClass {}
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
pub struct HouseClass {}
impl HouseClass {
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct InfantryClass {}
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
pub struct OverlayClass {}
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
pub struct SmudgeClass {}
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
pub struct TeamClass {}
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
pub struct TeamTypeClass {}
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
pub struct TemplateClass {}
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
pub struct TerrainClass {}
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
pub struct TriggerClass {}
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
pub struct TriggerTypeClass {}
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
pub struct ObjectTypeClass {}
impl ObjectTypeClass {
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct HouseTypeClass {}
impl HouseTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct AnimTypeClass {}
impl AnimTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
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
    Default,
)]
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn Init_Heap() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .InitHeap
            .postfix_inc();
    }
    pub unsafe fn One_Time() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .OneTime
            .postfix_inc();
    }
}
pub type LoadOptionsClass_LoadEnum = u32;
pub const LoadOptionsClass_LoadEnum_LOAD: LoadOptionsClass_LoadEnum = 0;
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
#[cpp_from(LoadOptionsClass_LoadEnum, construct, value)]
pub struct LoadOptionsClass {}
impl LoadOptionsClass {
    pub unsafe fn construct(this: *mut Self, mut e: LoadOptionsClass_LoadEnum) {}
    pub unsafe fn Process(this: *mut Self) -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LoadOptionsResult;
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
    Default,
)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .MsgBox
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg1 = msg;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg2 = b1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg3 = b2;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MessageBoxResult;
    }
    pub unsafe fn Process_2(
        this: *mut Self,
        mut msg: *const libc::c_char,
        mut b1: i32,
        mut b2: i32,
        mut b3: i32,
        mut preserve: bool,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .MsgBox
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg1 =
            if !(msg).is_null() {
                ((libc::strlen(msg)) as i32)
            } else {
                0
            };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg2 = b1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg3 = b2;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MessageBoxResult;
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
    Default,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubRandomClass {
    pub ByteCount: i32,
    pub BitCount: i32,
    pub Accum: i32,
}
impl StubRandomClass {
    pub unsafe fn Seed_Byte(this: *mut Self, mut v: i32) {
        (*this).ByteCount.postfix_inc();
        (*this).Accum += v;
    }
    pub unsafe fn Seed_Bit(this: *mut Self, mut v: i32) {
        (*this).BitCount.postfix_inc();
        (*this).Accum += v;
    }
}
impl DefaultConstructibleUnsafe for StubRandomClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ByteCount).write(0);
        (&raw mut (*this).BitCount).write(0);
        (&raw mut (*this).Accum).write(0);
    }
}
impl Default for StubRandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StubRandomClass = <StubRandomClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct WIN32_FIND_DATA {
    pub cFileName: [libc::c_char; 260],
}
impl Default for WIN32_FIND_DATA {
    fn default() -> Self {
        unsafe {
            WIN32_FIND_DATA {
                cFileName: [(0 as libc::c_char); 260],
            }
        }
    }
}
pub static mut StubRecord_22: std::cell::LazyCell<InitStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <InitStubRecord>::default() });
pub unsafe fn Stub_ResetRecord_156() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MFCDNews = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MFCDCache = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ThemeQueue = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ThemeFade = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MsgBox = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).PlayMovie = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).HeapSet = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).HeapClear = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).CCPtrSet = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).InitHeap = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).OneTime = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ForceCD = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMovie = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastTheme = -999_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg1 = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg2 = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMsg3 = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastHeapSize = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).SetSocketCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastSocket = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).EmergencyExitCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ProgEndCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MessageBoxResult = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MainMenuResult = 6;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DifficultyResult = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ForceCDResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).AftermathInstalled = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).CounterstrikeInstalled = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).WinsockInitResult = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DDEInfo = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LoadOptionsResult = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).StartScenarioResult = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ExpansionDialogResult = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).InitNetworkResult = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RemoteConnectResult = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegInstalled = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegValue = 0_u32;
}
impl CRCEngine {
    pub unsafe fn operator_call_3(this: *mut Self, mut datum: libc::c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
}
impl CRCEngine {
    pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const ::libc::c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const libc::c_char = (buffer as *const libc::c_char);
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
                    (((unsafe { Init_Lrotl_0(((*this).CRC as u32), 1) }) as i32) + (composite));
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
pub static mut ColorRemaps_24: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut GreyScheme_25: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MetalScheme_26: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CCPalette_27: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut WhitePalette_28: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BlackPalette_29: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GamePalette_30: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OriginalPalette_31: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CurrentPalette_32: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut HidPage_33: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenPage_34: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut VisiblePage_35: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_36: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScreenHeight_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 400 });
pub static mut CurrentCD_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TheaterBuffer_40: std::cell::LazyCell<*mut Buffer> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SpeechBuffer_41: std::cell::LazyCell<[*mut ::libc::c_void; 2]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 2] });
pub static mut SpeechRecord_42: std::cell::LazyCell<[VoxType; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 2] });
pub static mut TutorialText_43: std::cell::LazyCell<[*const libc::c_char; 225]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 225] });
pub static mut SystemStrings_44: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DebugStrings_45: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut NameOverride_46: std::cell::LazyCell<[*const libc::c_char; 25]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 25] });
pub static mut NameIDOverride_47: std::cell::LazyCell<[i32; 25]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 25] });
pub static mut RuleINI_49: std::cell::LazyCell<INIClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: INIClass = <INIClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut AftermathINI_50: std::cell::LazyCell<INIClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: INIClass = <INIClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut FastKey_51: std::cell::LazyCell<PKey> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: PKey = <PKey>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut SlowKey_52: std::cell::LazyCell<PKey> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: PKey = <PKey>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut MainMix_58: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ConquerMix_59: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GeneralMix_60: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MoviesMix_61: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScoreMix_62: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Theme_63: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Special_64: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Rule_65: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Options_66: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PlanetWestwoodIPAddress_67: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PlanetWestwoodIsHost_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Session_69: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Scen_70: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Map_71: std::cell::LazyCell<DisplayClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: DisplayClass = <DisplayClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_72: std::cell::LazyCell<LogicClass> =
    std::cell::LazyCell::new(|| unsafe { <LogicClass>::default() });
pub static mut DoList_73: std::cell::LazyCell<DoListStub> =
    std::cell::LazyCell::new(|| unsafe { <DoListStub>::default() });
pub static mut OutList_74: std::cell::LazyCell<DoListStub> =
    std::cell::LazyCell::new(|| unsafe { <DoListStub>::default() });
pub static mut DDEServer_75: std::cell::LazyCell<DDEClass> =
    std::cell::LazyCell::new(|| unsafe { <DDEClass>::default() });
pub static mut Winsock_76: std::cell::LazyCell<WinsockClass> =
    std::cell::LazyCell::new(|| unsafe { <WinsockClass>::default() });
pub static mut Ipx_77: std::cell::LazyCell<IpxClass> =
    std::cell::LazyCell::new(|| unsafe { <IpxClass>::default() });
pub static mut StubKeyboard_78: std::cell::LazyCell<WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <WWKeyboardClass>::default() });
pub static mut Keyboard_79: std::cell::LazyCell<*mut WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyboard_78))
            as *mut WWKeyboardClass)
    });
pub static mut SchemePtr_80: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ChronalVortex_81: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { <ChronalVortexClass>::default() });
pub static mut HouseTypes_82: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut BuildingTypes_83: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AircraftTypes_84: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut InfantryTypes_85: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BulletTypes_86: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AnimTypes_87: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut UnitTypes_88: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut VesselTypes_89: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TemplateTypes_90: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TerrainTypes_91: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OverlayTypes_92: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SmudgeTypes_93: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_94: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Anims_95: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Buildings_96: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Bullets_97: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Factories_98: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Houses_99: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Infantry_100: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Overlays_101: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Smudges_102: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Teams_103: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut TeamTypes_104: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Templates_105: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Terrains_106: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Triggers_107: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut TriggerTypes_108: std::cell::LazyCell<HeapStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub = <HeapStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Vessels_109: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Units_110: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HeapStub = <HeapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CryptRandom_111: std::cell::LazyCell<StubRandomClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: StubRandomClass = <StubRandomClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GameActive_118: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Map_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_120: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Flag_121: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Quiet_122: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Playtest_123: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningFromEditor_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MouseInstalled_126: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut Frame_127: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerWins_128: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerLoses_129: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut IsTanyaDead_130: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SaveTanya_131: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut BuildLevel_132: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Seed_133: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CustomSeed_134: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 0_u16 });
pub static mut Whom_135: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_GOOD });
pub static mut AntsEnabled_136: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NewUnitsEnabled_137: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SecretUnitsEnabled_138: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut bAftermathMultiplayer_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RequiredCD_140: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScoresPresent_141: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SampleType_142: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpawnedFromWChat_143: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Metal12FontPtr_144: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut MapFontPtr_145: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font6Ptr_146: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut GradFont6Ptr_147: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut EditorFont_148: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font8Ptr_149: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontPtr_150: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Font3Ptr_151: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ScoreFontPtr_152: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontLEDPtr_153: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut VCRFontPtr_154: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut TypeFontPtr_155: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut MainWindow_112: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ShowCommand_113: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut HKEY_LOCAL_MACHINE_114: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (2147483650_i64 as *mut ::libc::c_void) });
impl CDFileClass {
    pub unsafe fn Get_Search_Path(mut index: i32) -> *const libc::c_char {
        return std::ptr::null();
    }
}
impl CCFileClass {
    pub unsafe fn Set_Search_Drives(mut drives: *const libc::c_char) -> i32 {
        return 0;
    }
}
impl CCFileClass {
    pub unsafe fn Is_There_Search_Drives() -> bool {
        return false;
    }
}
pub static mut PlayCodes_54: std::cell::LazyCell<[u32; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        3766037869_u32,
        2416209615_u32,
        3287194150_u32,
        3979878776_u32,
        0_u32,
    ]
});
pub static mut CheatCodes_55: std::cell::LazyCell<[u32; 11]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut EditorCodes_56: std::cell::LazyCell<[u32; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            2730529574_u32,
            529812403_u32,
            3725006157_u32,
            235385363_u32,
            380727473_u32,
            0_u32,
        ]
    });
pub static mut Keys_53: std::cell::LazyCell<[libc::c_char; 73]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n\0",
        )
    });
pub unsafe fn WWMessageBox_157() -> *mut WWMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut box_158));
}
static mut box_158: std::cell::LazyCell<WWMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <WWMessageBoxClass>::default() });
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
pub unsafe fn SetForegroundWindow_160(mut hwnd: *mut ::libc::c_void) -> i32 {
    return 1;
}
pub unsafe fn ShowWindow_161(mut hwnd: *mut ::libc::c_void, mut cmd: i32) -> i32 {
    return 1;
}
pub unsafe fn ShowCursor_162(mut show: bool) -> i32 {
    return 1;
}
pub unsafe fn FindFirstFile_163(
    mut path: *const libc::c_char,
    mut data: *mut WIN32_FIND_DATA,
) -> *mut ::libc::c_void {
    return ((-1_i32 as i64) as *mut ::libc::c_void);
}
pub unsafe fn FindNextFile_164(
    mut handle: *mut ::libc::c_void,
    mut data: *mut WIN32_FIND_DATA,
) -> i32 {
    return 0;
}
pub unsafe fn FindClose_165(mut handle: *mut ::libc::c_void) -> i32 {
    return 1;
}
pub unsafe fn RegOpenKeyEx_166(
    mut key: *mut ::libc::c_void,
    mut subkey: *const libc::c_char,
    mut options: u32,
    mut sam: u32,
    mut result: *mut *mut ::libc::c_void,
) -> i32 {
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegInstalled) {
        return 1;
    }
    if !(result).is_null() {
        (*result) = (1_i64 as *mut ::libc::c_void);
    }
    return 0;
}
pub unsafe fn RegQueryValueEx_167(
    mut key: *mut ::libc::c_void,
    mut name: *const libc::c_char,
    mut reserved: *mut u32,
    mut type_: *mut u32,
    mut data: *mut u8,
    mut size: *mut u32,
) -> i32 {
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegInstalled) {
        return 1;
    }
    if ((!(data).is_null()) && (!(size).is_null()))
        && (((*size) as usize) >= (::std::mem::size_of::<u32>()))
    {
        (*(data as *mut u32)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RegValue;
    }
    return 0;
}
pub unsafe fn RegCloseKey_168(mut key: *mut ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Hide_Mouse_169() {}
pub unsafe fn Show_Mouse_170() {}
pub unsafe fn Call_Back_171() {}
pub unsafe fn Set_Logic_Page_172(mut page: i32) {}
pub unsafe fn Load_Title_Screen_173(
    mut name: *const libc::c_char,
    mut page: *mut GraphicBufferClass,
    mut palette: *mut u8,
) {
}
pub unsafe fn Load_Picture_174(
    mut name: *const libc::c_char,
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
pub unsafe fn Set_Font_176(mut font: *const libc::c_char) {}
pub unsafe fn Set_Shape_Buffer_177(mut buffer: *mut u8, mut size: i32) {}
pub unsafe fn Play_Movie_178(mut movie: VQType, mut theme: ThemeType, mut captions: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
        .PlayMovie
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastMovie = (movie as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).LastTheme = (theme as i32);
}
pub unsafe fn Main_Menu_179(mut timeout: i32) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).MainMenuResult;
}
pub unsafe fn Force_CD_Available_180(mut cd: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
        .ForceCD
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ForceCDResult)
        != (0));
}
pub unsafe fn Is_Aftermath_Installed_181() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).AftermathInstalled;
}
pub unsafe fn Is_Counterstrike_Installed_182() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).CounterstrikeInstalled;
}
pub unsafe fn Expansion_Dialog_183(mut counterstrike: bool) -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).ExpansionDialogResult;
}
pub unsafe fn Fetch_Difficulty_184() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DifficultyResult;
}
pub unsafe fn Fetch_Difficulty_185(mut after: bool) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).DifficultyResult;
}
pub unsafe fn Choose_Side_186() {}
pub unsafe fn Start_Scenario_187(mut name: *const libc::c_char) -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).StartScenarioResult;
}
pub unsafe fn Select_MPlayer_Game_188() -> GameType {
    return GameType_GAME_NORMAL;
}
pub unsafe fn Init_Network_189() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).InitNetworkResult;
}
pub unsafe fn Remote_Connect_190() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RemoteConnectResult;
}
pub unsafe fn Server_Remote_Connect_191() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RemoteConnectResult;
}
pub unsafe fn Client_Remote_Connect_192() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22)).RemoteConnectResult;
}
pub unsafe fn Read_Game_Options_193(mut name: *const libc::c_char) {}
pub unsafe fn Emergency_Exit_194(mut code: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
        .EmergencyExitCount
        .postfix_inc();
}
pub unsafe fn Prog_End_195(mut message: *const libc::c_char, mut exitflag: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
        .ProgEndCount
        .postfix_inc();
}
pub unsafe fn Language_Name_196(mut name: *const libc::c_char) -> *const libc::c_char {
    return name;
}
pub unsafe fn Lepton_To_Pixel_197(mut lepton: i32) -> i32 {
    return lepton;
}
pub unsafe fn Get_Mouse_State_198() -> i32 {
    return 0;
}
pub unsafe fn Set_Mouse_Cursor_199(mut x: i32, mut y: i32, mut shape: *const ::libc::c_void) {}
pub unsafe fn Extract_Shape_200(
    mut shapes: *const ::libc::c_void,
    mut index: i32,
) -> *const ::libc::c_void {
    return shapes;
}
pub unsafe fn WWDebugString_201(mut text: *const libc::c_char) {}
pub unsafe fn Check_From_WChat_202(mut info: *mut ::libc::c_void) {}
pub static mut NewMaxAheadFrame1_115: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut NewMaxAheadFrame2_116: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Server_117: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Game_Registry_Key_203() -> *const libc::c_char {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut szKey_204)).as_mut_ptr()).cast_const();
}
static mut szKey_204: std::cell::LazyCell<[libc::c_char; 47]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"SOFTWARE\\Westwood\\Red Alert Windows 95 Edition\0")
    });
pub static mut UnitBuildPenalty_205: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandNumb_206: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut HeapPtr_207: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_AircraftClass_ {}
impl CCPtr_AircraftClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_207)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_208: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_AnimClass_ {}
impl CCPtr_AnimClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_208)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_209: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_BuildingClass_ {}
impl CCPtr_BuildingClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_209)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_210: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_BulletClass_ {}
impl CCPtr_BulletClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_210)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_211: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_FactoryClass_ {}
impl CCPtr_FactoryClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_211)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_212: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_HouseClass_ {}
impl CCPtr_HouseClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_212)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_213: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_InfantryClass_ {}
impl CCPtr_InfantryClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_213)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_214: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_OverlayClass_ {}
impl CCPtr_OverlayClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_214)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_215: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_SmudgeClass_ {}
impl CCPtr_SmudgeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_215)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_216: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TeamClass_ {}
impl CCPtr_TeamClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_216)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_217: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TeamTypeClass_ {}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_217)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_218: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TemplateClass_ {}
impl CCPtr_TemplateClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_218)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_219: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TerrainClass_ {}
impl CCPtr_TerrainClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_219)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_220: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TriggerClass_ {}
impl CCPtr_TriggerClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_220)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_221: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TriggerTypeClass_ {}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_221)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_222: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_HouseTypeClass_ {}
impl CCPtr_HouseTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_222)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_223: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_BuildingTypeClass_ {}
impl CCPtr_BuildingTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_223)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_224: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_AircraftTypeClass_ {}
impl CCPtr_AircraftTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_224)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_225: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_InfantryTypeClass_ {}
impl CCPtr_InfantryTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_225)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_226: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_BulletTypeClass_ {}
impl CCPtr_BulletTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_226)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_227: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_AnimTypeClass_ {}
impl CCPtr_AnimTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_227)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_228: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_UnitTypeClass_ {}
impl CCPtr_UnitTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_228)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_229: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_VesselTypeClass_ {}
impl CCPtr_VesselTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_229)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_230: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TemplateTypeClass_ {}
impl CCPtr_TemplateTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_230)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_231: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_TerrainTypeClass_ {}
impl CCPtr_TerrainTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_231)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_232: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_OverlayTypeClass_ {}
impl CCPtr_OverlayTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_232)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut HeapPtr_233: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CCPtr_SmudgeTypeClass_ {}
impl CCPtr_SmudgeTypeClass_ {
    pub unsafe fn Set_Heap(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HeapPtr_233)) = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_22))
            .CCPtrSet
            .postfix_inc();
    }
}
pub static mut SidebarScheme_234: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Load_Prolog_Page_235() {
    (unsafe { Hide_Mouse_169() });
    (unsafe {
        Load_Title_Screen_173(
            c"PROLOG.PCX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33))
                as *mut GraphicBufferClass),
            (unsafe {
                PaletteClass::Get_Data_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27)),
                )
            }),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_34)),
        )
    });
    (unsafe {
        PaletteClass::Set_4(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27)))
    });
    (unsafe { Show_Mouse_170() });
}
pub unsafe fn Init_Game_236(mut _a0: i32, mut _a1: *mut *mut libc::c_char) -> bool {
    (unsafe { Init_Keys_237() });
    (unsafe { Bootstrap_238() });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningFromEditor_125)) {
        (unsafe { Init_Mouse_239() });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall != 0) {
        (unsafe { Load_Prolog_Page_235() });
    }
    (unsafe { Init_Secondary_Mixfiles_240() });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_82)),
            (HousesType_HOUSE_COUNT as i32),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_83)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut STRUCT_COUNT_11)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_84)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AIRCRAFT_COUNT_12)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_85)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INFANTRY_COUNT_13)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_86)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_COUNT_14)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_87)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_COUNT_15)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_88)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UNIT_COUNT_16)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VesselTypes_89)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut VESSEL_COUNT_17)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_90)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_COUNT_18)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_91)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TERRAIN_COUNT_19)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_92)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_COUNT_20)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_93)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_COUNT_21)),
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
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_94))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_AnimClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_95)) as *mut HeapStub)
                as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_BuildingClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_96))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_BulletClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_97))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_FactoryClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_98))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_HouseClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_99)) as *mut HeapStub)
                as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_InfantryClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_100))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_OverlayClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_101))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_SmudgeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_102))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TeamClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_103)) as *mut HeapStub)
                as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TeamTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_104))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TemplateClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_105))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TerrainClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_106))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TriggerClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_107))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TriggerTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_108))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_HouseTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_82))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_BuildingTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_83))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_AircraftTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_84))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_InfantryTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_85))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_BulletTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_86))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_AnimTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_87))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_UnitTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_88))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_VesselTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VesselTypes_89))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TemplateTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_90))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_TerrainTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_91))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_OverlayTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_92))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    (unsafe {
        CCPtr_SmudgeTypeClass_::Set_Heap(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_93))
                as *mut HeapStub) as *mut ::libc::c_void),
        )
    });
    if (unsafe {
        INIClass::Load_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_49)),
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                CCFileClass::construct_1(&raw mut __v, c"RULES.INI".as_ptr());
                __v
            },
            false,
        )
    }) {
        (unsafe {
            RulesClass::Process(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_49)),
            )
        });
    }
    if (((unsafe { Is_Aftermath_Installed_181() }) as i32) == (true as i32)) {
        if (unsafe {
            INIClass::Load_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AftermathINI_50)),
                {
                    let mut __v: CCFileClass = <CCFileClass>::zero_init();
                    CCFileClass::construct_1(&raw mut __v, c"AFTRMATH.INI".as_ptr());
                    __v
                },
                false,
            )
        }) {
            (unsafe {
                RulesClass::Process(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AftermathINI_50)),
                )
            });
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).MaxPlayers =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).MaxPlayers;
    (unsafe { Init_Heaps_241() });
    (unsafe { Anim_Init_242() });
    if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall != 0))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromWChat != 0))
    {
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
            )
        });
        (unsafe { Play_Intro_243(false) });
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_32))
                .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
            for offset in 0..768_usize {
                *byte_0.offset(offset as isize) = 1 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_32)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_28)),
            )
        });
    } else {
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_32))
                .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
            for offset in 0..768_usize {
                *byte_0.offset(offset as isize) = 1 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_32)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
    }
    (unsafe { Init_Color_Remaps_244() });
    (unsafe { Set_Logic_Page_172((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_37))) });
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall != 0) {
        (unsafe { Load_Title_Page_245(true) });
        (unsafe { Hide_Mouse_169() });
        (unsafe {
            Fancy_Text_Print_175(
                511,
                ((160) * (2)),
                ((120) * (2)),
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                    as *mut RemapControlType),
                0,
                (((256) | (6)) | (32)),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe {
            PaletteClass::Set_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27)),
                ((60) / (2)),
            )
        });
        (unsafe { Call_Back_171() });
    }
    (unsafe { Init_Bulk_Data_246() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).GamesPlayed = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).NumScores = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).CurGame = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Score[(i) as usize]
                    .Name[(0) as usize] = ('\0' as libc::c_char);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Score[(i) as usize]
                    .Wins = 0;
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (4)) {
                        'for_body: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Score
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_30)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_31)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27));
    (unsafe {
        GameOptionsClass::Load_Settings(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_66)),
        )
    });
    (unsafe {
        ChronalVortexClass::Stop(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_81)),
        )
    });
    (unsafe {
        ChronalVortexClass::Setup_Remap_Tables(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_81)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).Theater,
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*const libc::c_char; 25]>() as usize)
                .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
                as i32))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NameOverride_46))
                    [(index) as usize] = std::ptr::null();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NameIDOverride_47))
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_137)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SecretUnitsEnabled_138)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SecretUnitsEnabled_138))
    };
    (unsafe {
        DDEClass::Enable(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_75)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_118)) = true;
    (unsafe {
        DoListStub::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_73)))
    });
    (unsafe {
        DoListStub::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_74)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_127)) = 0;
    (unsafe {
        CountDownTimerClass::operator_assign_1(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).MissionTimer,
            0,
        )
    });
    (unsafe {
        CountDownTimerClass::Stop(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).MissionTimer,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).CDifficulty = DiffType_DIFF_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).Difficulty = DiffType_DIFF_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_128)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_129)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).ObiWan = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_120)) = false;
    (unsafe {
        DisplayClass::Set_Cursor_Shape(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)),
            0,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).PendingObjectPtr = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).PendingObject = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).PendingHouse = HousesType_HOUSE_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).ProcessTicks = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).ProcessFrames = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).DesiredFrameRate = 30;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_115)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_116)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Score[(i) as usize]
                    .Kills[((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut Session_69,
                ))
                .CurGame) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        DisplayClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        selection = (anon_248_SEL_NONE as i32);
    } else {
        selection = (anon_248_SEL_MULTIPLAYER_GAME as i32);
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_119)) {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                ThemeType_THEME_CRUS,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play)
            && ((unsafe {
                CCFileClass::Is_Available(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69))
                        .RecordFile,
                )
            }) != 0)
        {
            if ((unsafe {
                CCFileClass::Open(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69))
                        .RecordFile,
                    1,
                )
            }) != 0)
            {
                (unsafe {
                    Load_Recording_Values_249(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69))
                            .RecordFile,
                    )
                });
                process = false;
                (unsafe {
                    ThemeClass::Fade_Out(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                    )
                });
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play = false;
            }
        }
        'loop_: while process {
            if display {
                (unsafe { Hide_Mouse_169() });
                (unsafe { Load_Title_Page_245(true) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_30)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27));
                (unsafe {
                    GraphicBufferClass::Blit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_34)),
                    )
                });
                (unsafe {
                    PaletteClass::Set_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27)),
                    )
                });
                (unsafe {
                    Set_Logic_Page_172(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_37)),
                    )
                });
                display = false;
                (unsafe { Show_Mouse_170() });
            } else {
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_124)) {
                    return true;
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall != 0) {
                selection = (anon_248_SEL_START_NEW_GAME as i32);
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromWChat != 0)
                && (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_75)),
                    )
                })
            {
                (unsafe { Check_From_WChat_202(std::ptr::null_mut()) });
                selection = (anon_248_SEL_MULTIPLAYER_GAME as i32);
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                        ThemeType_THEME_QUIET,
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type =
                    GameType_GAME_INTERNET;
            } else {
                if (unsafe {
                    DDEClass::Get_MPlayer_Game_Info(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_75)),
                    )
                }) {
                    (unsafe { Check_From_WChat_202(std::ptr::null_mut()) });
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_38)) == (480))
                    {
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut VisiblePage_35,
                                )),
                                0,
                                0,
                                639,
                                40,
                                0,
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Fill_Rect(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut VisiblePage_35,
                                )),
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AntsEnabled_136)) = false;
                selection = (unsafe { Main_Menu_179(3600) });
            }
            (unsafe { Call_Back_171() });
            'switch: {
                match { selection } {
                    __v if __v == (anon_248_SEL_NEW_SCENARIO_CS as i32)
                        || __v == (anon_248_SEL_NEW_SCENARIO_AM as i32) =>
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).CarryOverMoney =
                            0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_130)) = false;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_131)) = false;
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
                        'switch: {
                            match { (unsafe { Fetch_Difficulty_185(((cdcheck) >= (3))) }) } {
                                __v if __v == 0 => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .CDifficulty = DiffType_DIFF_HARD;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .Difficulty = DiffType_DIFF_EASY;
                                    break 'switch;
                                }
                                __v if __v == 1 => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .CDifficulty = DiffType_DIFF_HARD;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch;
                                }
                                __v if __v == 2 => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .CDifficulty = DiffType_DIFF_NORMAL;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch;
                                }
                                __v if __v == 3 => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .CDifficulty = DiffType_DIFF_EASY;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .Difficulty = DiffType_DIFF_NORMAL;
                                    break 'switch;
                                }
                                __v if __v == 4 => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .CDifficulty = DiffType_DIFF_EASY;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                        .Difficulty = DiffType_DIFF_HARD;
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                            )
                        });
                        (unsafe {
                            ThemeClass::Queue_Song(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                                ThemeType_THEME_FIRST,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type =
                            GameType_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_START_NEW_GAME as i32) => {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64))
                            .IsFromInstall
                            != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).CDifficulty =
                                DiffType_DIFF_NORMAL;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).Difficulty =
                                DiffType_DIFF_NORMAL;
                        } else {
                            'switch: {
                                match { (unsafe { Fetch_Difficulty_184() }) } {
                                    __v if __v == 0 => {
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .CDifficulty = DiffType_DIFF_HARD;
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .Difficulty = DiffType_DIFF_EASY;
                                        break 'switch;
                                    }
                                    __v if __v == 1 => {
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .CDifficulty = DiffType_DIFF_HARD;
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch;
                                    }
                                    __v if __v == 2 => {
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .CDifficulty = DiffType_DIFF_NORMAL;
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch;
                                    }
                                    __v if __v == 3 => {
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .CDifficulty = DiffType_DIFF_EASY;
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .Difficulty = DiffType_DIFF_NORMAL;
                                        break 'switch;
                                    }
                                    __v if __v == 4 => {
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .CDifficulty = DiffType_DIFF_EASY;
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                                            .Difficulty = DiffType_DIFF_HARD;
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).CarryOverMoney =
                            0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_132)) = 10;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_130)) = false;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_131)) = false;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_135)) =
                            HousesType_HOUSE_GOOD;
                        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64))
                            .IsFromInstall
                            != 0)
                        {
                            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AntsEnabled_136)) {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Scen_70,
                                        )),
                                        c"SCA01EA.INI".as_ptr(),
                                    )
                                });
                            } else {
                                'switch: {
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
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Scen_70,
                                                    )),
                                                    c"SCU01EA.INI".as_ptr(),
                                                )
                                            });
                                            break 'switch;
                                        }
                                        __v if __v == 0 => {
                                            (unsafe {
                                                ScenarioClass::Set_Scenario_Name(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Scen_70,
                                                    )),
                                                    c"SCG01EA.INI".as_ptr(),
                                                )
                                            });
                                            break 'switch;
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_63,
                                    )),
                                )
                            });
                            (unsafe { Load_Title_Page_245(true) });
                        } else {
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_63,
                                    )),
                                )
                            });
                            (unsafe { Choose_Side_186() });
                            (unsafe { Hide_Mouse_169() });
                            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCD_39))
                                == (0))
                            {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Scen_70,
                                        )),
                                        c"SCG01EA.INI".as_ptr(),
                                    )
                                });
                            } else {
                                (unsafe {
                                    ScenarioClass::Set_Scenario_Name(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Scen_70,
                                        )),
                                        c"SCU01EA.INI".as_ptr(),
                                    )
                                });
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type =
                            GameType_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_LOAD_MISSION as i32) => {
                        if {
                            let mut __tmp_0: LoadOptionsClass = <LoadOptionsClass>::zero_init();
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_63,
                                    )),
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
                        'switch: {
                            match {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_NORMAL as i32) => {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69))
                                        .Type = (unsafe { Select_MPlayer_Game_188() });
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_69,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_NORMAL as i32))
                                    {
                                        display = true;
                                        selection = (anon_248_SEL_NONE as i32);
                                    }
                                    break 'switch;
                                }
                                __v if __v == (GameType_GAME_SKIRMISH as i32) => {
                                    break 'switch;
                                }
                                __v if __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_MODEM as i32) =>
                                {
                                    break 'switch;
                                }
                                __v if __v == (GameType_GAME_INTERNET as i32) => {
                                    if ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Special_64,
                                    ))
                                    .IsFromWChat
                                        != 0)
                                    {
                                        (unsafe {
                                            SetForegroundWindow_160(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut MainWindow_112,
                                                )),
                                            )
                                        });
                                        (unsafe {
                                            ShowWindow_161(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut MainWindow_112,
                                                )),
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ShowCommand_113,
                                                )),
                                            )
                                        });
                                        (unsafe {
                                            WWDebugString_201(
                                                c"RA95 - About to initialise Winsock.\n".as_ptr(),
                                            )
                                        });
                                        if (unsafe {
                                            WinsockClass::Init(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Winsock_76,
                                                )),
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
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Session_69,
                                                    )),
                                                )
                                            });
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Server_117,
                                            )) = (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlanetWestwoodIsHost_68,
                                            ));
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - About to set addresses.\n".as_ptr(),
                                                )
                                            });
                                            (unsafe {
                                                WinsockClass::Set_Host_Address(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Winsock_76,
                                                    )),
                                                    &(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlanetWestwoodIPAddress_67,
                                                    )),
                                                )
                                            });
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Start_Server or Start_Client.\n" .as_ptr() , )
                                            });
                                            if (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Server_117,
                                            )) {
                                                (unsafe {
                                                    WinsockClass::Start_Server(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Winsock_76,
                                                        )),
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Start_Client(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Winsock_76,
                                                        )),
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
                                            let mut temp_buffer: *mut libc::c_char = Box::leak(
                                                (0..1024_usize)
                                                    .map(|_| (0 as libc::c_char))
                                                    .collect::<Box<[libc::c_char]>>(),
                                            )
                                            .as_mut_ptr();
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Creating timer class instance.\n"
                                                        .as_ptr(),
                                                )
                                            });
                                            object_unsafe!(ptimer, CountDownTimerClass);
                                            (unsafe {
                                                WWDebugString_201(
                                                    c"RA95 - Entering read loop.\n".as_ptr(),
                                                )
                                            });
                                            'loop_: while (unsafe {
                                                WinsockClass::Read(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Winsock_76,
                                                    )),
                                                    (temp_buffer as *mut ::libc::c_void),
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
                                                'loop_: while (unsafe {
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
                                                let __p = temp_buffer;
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
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_69,
                                            ))
                                            .Type = GameType_GAME_NORMAL;
                                            selection = (anon_248_SEL_EXIT as i32);
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Special_64,
                                            ))
                                            .IsFromWChat = (false as u32);
                                            break 'switch;
                                        }
                                        (unsafe {
                                            WWDebugString_201(
                                                c"RA95 - About to call Init_Network.\n".as_ptr(),
                                            )
                                        });
                                        (unsafe { Init_Network_189() });
                                        if (unsafe {
                                            DDEClass::Get_MPlayer_Game_Info(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut DDEServer_75,
                                                )),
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
                                        if (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlanetWestwoodIsHost_68,
                                        )) {
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Server_Remote_Connect.\n" .as_ptr() , )
                                            });
                                            if (unsafe { Server_Remote_Connect_191() }) {
                                                (unsafe {
                                                    WWDebugString_201 ( c"RA95 - Server_Remote_Connect returned success.\n" .as_ptr() , )
                                                });
                                                break 'switch;
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Close(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Winsock_76,
                                                        )),
                                                    )
                                                });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Session_69,
                                                ))
                                                .Type = GameType_GAME_NORMAL;
                                                selection = (anon_248_SEL_NONE as i32);
                                                (unsafe {
                                                    DDEClass::Delete_MPlayer_Game_Info(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut DDEServer_75,
                                                        )),
                                                    )
                                                });
                                                break 'switch;
                                            }
                                        } else {
                                            (unsafe {
                                                WWDebugString_201 ( c"RA95 - About to call Client_Remote_Connect.\n" .as_ptr() , )
                                            });
                                            if (unsafe { Client_Remote_Connect_192() }) {
                                                (unsafe {
                                                    WWDebugString_201 ( c"RA95 - Client_Remote_Connect returned success.\n" .as_ptr() , )
                                                });
                                                break 'switch;
                                            } else {
                                                (unsafe {
                                                    WinsockClass::Close(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Winsock_76,
                                                        )),
                                                    )
                                                });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Session_69,
                                                ))
                                                .Type = GameType_GAME_NORMAL;
                                                selection = (anon_248_SEL_NONE as i32);
                                                (unsafe {
                                                    DDEClass::Delete_MPlayer_Game_Info(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut DDEServer_75,
                                                        )),
                                                    )
                                                });
                                                break 'switch;
                                            }
                                        }
                                    } else {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_69,
                                        ))
                                        .Type = (unsafe { Select_MPlayer_Game_188() });
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_69,
                                        ))
                                        .Type as i32)
                                            == (GameType_GAME_NORMAL as i32))
                                        {
                                            display = true;
                                            selection = (anon_248_SEL_NONE as i32);
                                        }
                                    }
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        'switch: {
                            match {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type
                                    as i32)
                            } {
                                __v if __v == (GameType_GAME_MODEM as i32)
                                    || __v == (GameType_GAME_NULL_MODEM as i32)
                                    || __v == (GameType_GAME_INTERNET as i32)
                                    || __v == (GameType_GAME_SKIRMISH as i32) =>
                                {
                                    (unsafe {
                                        ThemeClass::Fade_Out(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Theme_63,
                                            )),
                                        )
                                    });
                                    process = false;
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_66))
                                        .ScoreVolume = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_66,
                                    ))
                                    .MultiScoreVolume;
                                    break 'switch;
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
                                    if ((((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_69,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_IPX as i32))
                                        && (unsafe { Init_Network_189() }))
                                        && (unsafe { Remote_Connect_190() })
                                    {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_66,
                                        ))
                                        .ScoreVolume = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_66,
                                        ))
                                        .MultiScoreVolume;
                                        process = false;
                                        (unsafe {
                                            ThemeClass::Fade_Out(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Theme_63,
                                                )),
                                            )
                                        });
                                    } else {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_69,
                                        ))
                                        .Type = GameType_GAME_NORMAL;
                                        display = true;
                                        selection = (anon_248_SEL_NONE as i32);
                                    }
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_INTRO as i32) => {
                        (unsafe {
                            ThemeClass::Fade_Out(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                            )
                        });
                        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_121)) {
                            (unsafe {
                                Play_Intro_243(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Debug_Flag_121,
                                    )),
                                )
                            });
                        } else {
                            (unsafe { Hide_Mouse_169() });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut VisiblePage_35,
                                    )),
                                )
                            });
                            (unsafe { Show_Mouse_170() });
                            (unsafe {
                                Play_Movie_178(VQType_VQ_INTRO_MOVIE, ThemeType_THEME_NONE, true)
                            });
                            (unsafe {
                                WWKeyboardClass::Clear(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_79,
                                    ))),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_63)),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set_5(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut BlackPalette_29,
                                )),
                                ((60) / (2)),
                            )
                        });
                        return (false);
                    }
                    __v if __v == (anon_248_SEL_FAME as i32) => {
                        break 'switch;
                    }
                    __v if __v == (anon_248_SEL_TIMEOUT as i32) => {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Attract)
                            && ((unsafe {
                                CCFileClass::Is_Available(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_69,
                                    ))
                                    .RecordFile,
                                )
                            }) != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play =
                                true;
                            if ((unsafe {
                                CCFileClass::Open(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_69,
                                    ))
                                    .RecordFile,
                                    1,
                                )
                            }) != 0)
                            {
                                (unsafe {
                                    Load_Recording_Values_249(
                                        &mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_69,
                                        ))
                                        .RecordFile,
                                    )
                                });
                                process = false;
                                (unsafe {
                                    ThemeClass::Fade_Out(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Theme_63,
                                        )),
                                    )
                                });
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play =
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)),
                c"SCG01EA.INI".as_ptr(),
            )
        });
    }
    (unsafe {
        WWKeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_79))),
        )
    });
    (unsafe { Init_Random_250() });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Record {
        if ((unsafe {
            CCFileClass::Open(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).RecordFile,
                2,
            )
        }) != 0)
        {
            (unsafe {
                Save_Recording_Values_251(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).RecordFile,
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Record = false;
        }
    }
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32) } {
            __v if __v == (GameType_GAME_MODEM as i32)
                || __v == (GameType_GAME_NULL_MODEM as i32)
                || __v == (GameType_GAME_IPX as i32) =>
            {
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut bAftermathMultiplayer_139)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_137)) = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SecretUnitsEnabled_138)) =
                            false;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SecretUnitsEnabled_138))
                    };
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_137)) = true;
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
    if (!(gameloaded)) && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).LoadGame))
    {
        (unsafe { Hide_Mouse_169() });
        if ((selection) != (anon_248_SEL_START_NEW_GAME as i32)) {
            (unsafe {
                PaletteClass::Set_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_29)),
                    ((60) / (4)),
                    Some(Call_Back_171),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_36)),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
                )
            });
        }
        (unsafe { Show_Mouse_170() });
        if !(unsafe {
            Start_Scenario_187(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        }) {
            return (false);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall != 0) {
            (unsafe { Show_Mouse_170() });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)).IsFromInstall = (false as u32);
    }
    (unsafe {
        let _a: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).TacPixelX;
        let _b: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).TacPixelY;
        let _width: i32 = (unsafe {
            Lepton_To_Pixel_197(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)).TacLeptonWidth,
            )
        });
        MessageListStub::Init(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Messages,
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
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
            != (GameType_GAME_SKIRMISH as i32)))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
            == (GameType_GAME_TEN as i32))
        {
        } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
            == (GameType_GAME_MPATH as i32))
        {
        } else {
            (unsafe {
                SessionClass::Create_Connections(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)),
                )
            });
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
        != (GameType_GAME_INTERNET as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBuildPenalty_205)) = 100;
    }
    (unsafe { Call_Back_171() });
    (unsafe { Hide_Mouse_169() });
    (unsafe {
        PaletteClass::Set_6(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_29)),
            ((60) / (4)),
            Some(Call_Back_171),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_36)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
        )
    });
    (unsafe { Show_Mouse_170() });
    (unsafe { Set_Logic_Page_172((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_37))) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_119)) {
        (unsafe {
            SidebarClass::Activate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)),
                1,
            )
        });
    }
    (unsafe {
        DisplayClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)),
        )
    });
    (unsafe { Call_Back_171() });
    (unsafe {
        DisplayClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)))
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
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_79))),
        )
    });
    if sequenced {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252)) as i32)
            <= (VQType_VQ_FIRST as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252)) = VQType_VQ_COUNT;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252)) as i32)
            == (VQType_VQ_COUNT as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252));
                operator_post_dec_10(_v, 0)
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252)) as i32)
            == (VQType_VQ_REDINTRO as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252));
                operator_post_dec_10(_v, 0)
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252)) as i32)
            == (VQType_VQ_TITLE as i32))
        {
            (unsafe {
                let _v: *mut VQType =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252));
                operator_post_dec_10(_v, 0)
            });
        }
        (unsafe { Hide_Mouse_169() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe {
            Play_Movie_178(
                (unsafe {
                    let _v: *mut VQType =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_252));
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
            )
        });
        (unsafe { Show_Mouse_170() });
        (unsafe { Play_Movie_178(VQType_VQ_REDINTRO, ThemeType_THEME_NONE, false) });
    }
}
static mut _counter_252: std::cell::LazyCell<VQType> =
    std::cell::LazyCell::new(|| unsafe { VQType_VQ_FIRST });
pub unsafe fn Anim_Init_242() {}
pub unsafe fn Parse_Command_Line_253(mut argc: i32, mut argv: *mut *mut libc::c_char) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_135)) = HousesType_HOUSE_GOOD;
    (unsafe {
        SpecialClass::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_119)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_120)) = false;
    {
        let mut index: i32 = 1;
        'loop_: while ((index) < (argc)) {
            'for_body: {
                let mut string: *mut libc::c_char = std::ptr::null_mut();
                let mut code: i32 = 0;
                let mut arg_string: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                let mut str_len: i32 =
                    ((libc::strlen((*argv.offset((index) as isize)).cast_const())) as i32);
                let mut src: *mut libc::c_char = (*argv.offset((index) as isize));
                let mut dest: *mut libc::c_char = arg_string.as_mut_ptr();
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (str_len)) {
                        'for_body: {
                            if (((*src) as i32) == (('\"' as libc::c_char) as i32)) {
                                src.postfix_inc();
                            } else {
                                (*dest.postfix_inc()) = (*src.postfix_inc());
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (*dest.postfix_inc()) = (0 as libc::c_char);
                string = arg_string.as_mut_ptr();
                (unsafe { strupr_1(string) });
                if ((((unsafe { stricmp_3(c"/?".as_ptr(), (string).cast_const()) }) == (0))
                    || ((unsafe { stricmp_3(c"-?".as_ptr(), (string).cast_const()) }) == (0)))
                    || ((unsafe { stricmp_3(c"-h".as_ptr(), (string).cast_const()) }) == (0)))
                    || ((unsafe { stricmp_3(c"/h".as_ptr(), (string).cast_const()) }) == (0))
                {
                    libc::puts(c"Red Alert (c) 1996, Westwood Studios\r\n".as_ptr());
                    return (false);
                }
                let mut processed: bool = true;
                let mut ob: i32 = (unsafe { Obfuscate_254((string).cast_const()) });
                let mut optr: *const i32 = ((&(*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CheatCodes_55,
                ))[(0) as usize] as *const u32)
                    as *const u32 as *const i32);
                'loop_: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Playtest_123)) = true;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_121)) = true;
                        break;
                    }
                }
                optr = ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayCodes_54))
                    [(0) as usize] as *const u32) as *const u32
                    as *const i32);
                'loop_: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Playtest_123)) = true;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_121)) = true;
                        break;
                    }
                }
                optr = ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut EditorCodes_56))
                    [(0) as usize] as *const u32) as *const u32
                    as *const i32);
                'loop_: while ((*optr) != 0) {
                    if ((*optr.postfix_inc()) == (ob)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_119)) = true;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_120)) = true;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_121)) = true;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Playtest_123)) = true;
                        break;
                    }
                }
                'switch: {
                    match { ob } {
                        __v if __v == (-648255326_i32) => {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64))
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
                if !(libc::strstr(string, c"-CD".as_ptr())).is_null() {
                    (unsafe {
                        CCFileClass::Set_Search_Drives(
                            (&mut (*string.offset((3) as isize)) as *mut libc::c_char).cast_const(),
                        )
                    });
                    break 'for_body;
                }
                if !(libc::strstr(string, c"-DESTNET".as_ptr())).is_null() {
                    let mut net: [u8; 4] = <[u8; 4]>::default();
                    let mut node: [u8; 6] = <[u8; 6]>::default();
                    let mut i: i32 = 0;
                    let mut p: *mut libc::c_char =
                        (unsafe { strtok_255(string.offset((8) as isize), c".".as_ptr()) });
                    'loop_: while !(p).is_null() {
                        let mut x: i32 = 0_i32;
                        (unsafe {
                            sscanf_256(
                                (p).cast_const(),
                                c"%x".as_ptr(),
                                Box::new([(&mut x as *mut i32).into()]),
                            )
                        });
                        if ((i) < (4)) {
                            net[(i) as usize] = ((x as libc::c_char) as u8);
                        } else {
                            node[((i) - (4)) as usize] = ((x as libc::c_char) as u8);
                        }
                        i.postfix_inc();
                        p = (unsafe { strtok_255(std::ptr::null_mut(), c".".as_ptr()) });
                    }
                    if ((i) >= (4)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).IsBridge =
                            true;
                        {
                            let mut __tmp_1 = { (node.as_mut_ptr() as *mut ::libc::c_void) };
                            let byte_0 = __tmp_1 as *mut u8;
                            for offset in 0..6_usize {
                                *byte_0.offset(offset as isize) = 255 as u8;
                            }
                            __tmp_1
                        };
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).BridgeNet = {
                            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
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
                if !(libc::strstr(string, c"-SOCKET".as_ptr())).is_null() {
                    let mut socket: u16 = 0_u16;
                    socket = ((unsafe {
                        atoi_257(
                            (string.offset((libc::strlen(c"SOCKET".as_ptr())) as isize))
                                .cast_const(),
                        )
                    }) as u16);
                    socket = ((socket as i32) + 16384) as u16;
                    if ((socket as i32) >= (16384)) && ((socket as i32) < (32768)) {
                        (unsafe {
                            IpxClass::Set_Socket(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_77)),
                                socket,
                            )
                        });
                    }
                    break 'for_body;
                }
                if !(libc::strstr(string, c"-STEALTH".as_ptr())).is_null() {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).NetStealth = true;
                    break 'for_body;
                }
                if !(libc::strstr(string, c"-MESSAGES".as_ptr())).is_null() {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).NetProtect = false;
                    break 'for_body;
                }
                if !(libc::strstr(string, c"-ATTRACT".as_ptr())).is_null() {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Attract = true;
                    break 'for_body;
                }
                if !(libc::strstr(string, c"-480".as_ptr())).is_null() {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_38)) = 480;
                    break 'for_body;
                }
                if ((unsafe {
                    strnicmp_4(
                        (string).cast_const(),
                        c"-X".as_ptr(),
                        libc::strlen(c"-O".as_ptr()),
                    )
                }) == (0))
                {
                    string = (string).wrapping_add(libc::strlen(c"-X".as_ptr()) as usize);
                    'loop_: while ((*string) != 0) {
                        let mut code: libc::c_char = (*string.postfix_inc());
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
                                __v if __v == (('Q' as libc::c_char) as i32) => {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Debug_Quiet_122,
                                    )) = true;
                                    break 'switch;
                                }
                                _ => {
                                    libc::puts(c"Invalid option switch.\n".as_ptr());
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
pub unsafe fn Obfuscate_254(mut string: *const libc::c_char) -> i32 {
    let mut buffer: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    if !(!(string).is_null()) {
        return (0);
    }
    {
        let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 1024]>() {
            *byte_0.offset(offset as isize) = ((b'\xa5' as libc::c_char) as i32) as u8;
        }
        __tmp_3
    };
    (unsafe {
        let ___dest: *mut libc::c_char = buffer.as_mut_ptr();
        let ___n: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
        strncpy_48(___dest, string, ___n)
    });
    buffer[((::std::mem::size_of::<[libc::c_char; 1024]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    let mut length: i32 = ((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32);
    (unsafe { strupr_1(buffer.as_mut_ptr()) });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            if !((unsafe { isgraph_258((buffer[(index) as usize] as i32)) }) != 0) {
                buffer[(index) as usize] =
                    (((('A' as libc::c_char) as i32) + ((index) % (26))) as libc::c_char);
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
                buffer[(index) as usize] = (((('A' as libc::c_char) as i32)
                    + ((((('?' as libc::c_char) as i32)
                        ^ (buffer[((index) - (length)) as usize] as i32))
                        + (index))
                        % (26))) as libc::c_char);
            }
            index.postfix_inc();
        }
        length = index;
        buffer[(length) as usize] = ('\0' as libc::c_char);
    }
    let mut code: i32 =
        (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut ::libc::c_void), length) });
    let mut copy: i32 = code;
    (unsafe { strrev_2(buffer.as_mut_ptr()) });
    code ^= (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut ::libc::c_void), length) });
    code = ((code) ^ (copy));
    (unsafe { strrev_2(buffer.as_mut_ptr()) });
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            code ^= ((buffer[(index) as usize] as u8) as i32);
            let mut temp: u8 = (code as u8);
            buffer[(index) as usize] =
                ((buffer[(index) as usize] as i32) ^ (temp as i32)) as libc::c_char;
            code >>= 8;
            code |= ((temp as i32) << (24));
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index) < (length)) {
        'for_body: {
            buffer[(index) as usize] = ((buffer[(index) as usize] as i32)
                | ((*std::cell::LazyCell::force_mut(&mut *&raw mut _addbits_261))[((index
                    as usize)
                    .wrapping_rem(
                        (((::std::mem::size_of::<[u8; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<u8>() as usize)))
                            as usize),
                    ))] as i32)) as libc::c_char;
            buffer[(index) as usize] = ((buffer[(index) as usize] as i32)
                & !((*std::cell::LazyCell::force_mut(&mut *&raw mut _lossbits_260))[((index
                    as usize)
                    .wrapping_rem(
                        (((::std::mem::size_of::<[u8; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<u8>() as usize)))
                            as usize),
                    ))] as i32)) as libc::c_char;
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
            buffer[(index) as usize] = (val1 as libc::c_char);
            buffer[((index) + (1)) as usize] = (val2 as libc::c_char);
            buffer[((index) + (2)) as usize] = (val3 as libc::c_char);
            buffer[((index) + (3)) as usize] = (val4 as libc::c_char);
        }
        index += 4;
    }
    code = (unsafe { Calculate_CRC_259((buffer.as_mut_ptr() as *mut ::libc::c_void), length) });
    return (code);
}
static mut _lossbits_260: std::cell::LazyCell<[u8; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8, 8_u8, 0_u8, 32_u8, 0_u8, 4_u8, 16_u8, 0_u8] });
static mut _addbits_261: std::cell::LazyCell<[u8; 8]> =
    std::cell::LazyCell::new(|| unsafe { [16_u8, 0_u8, 0_u8, 128_u8, 64_u8, 0_u8, 0_u8, 4_u8] });
pub unsafe fn Calculate_CRC_259(mut buffer: *mut ::libc::c_void, mut len: i32) -> i32 {
    return {
        let mut __tmp_4: CRCEngine = <CRCEngine>::zero_init();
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wMilliseconds as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wSecond as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wSecond as i32) >> (1)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wSecond as i32) >> (2)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wSecond as i32) >> (3)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wSecond as i32) >> (4)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wMinute as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wMinute as i32) >> (1)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wMinute as i32) >> (2)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wMinute as i32) >> (3)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            ((t.wMinute as i32) >> (4)),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wHour as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wDay as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wDayOfWeek as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wMonth as i32),
        )
    });
    (unsafe {
        StubRandomClass::Seed_Bit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_111)),
            (t.wYear as i32),
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).LoadGame)
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RandNumb_206)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).RandomNumber =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133));
        return;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Type as i32)
            == (GameType_GAME_SKIRMISH as i32))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)).Play)))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CustomSeed_134)) as i32) != (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CustomSeed_134)) as i32);
        } else {
            (unsafe { srand_262(((libc::time(std::ptr::null_mut())) as u32)) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133)) = (unsafe { rand_263() });
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).RandomNumber =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandNumb_206)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133));
}
pub unsafe fn Load_Title_Page_245(mut visible: bool) {
    (unsafe {
        Load_Title_Screen_173(
            c"TITLE.PCX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33))
                as *mut GraphicBufferClass),
            (unsafe {
                PaletteClass::Get_Data_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_27)),
                )
            }),
        )
    });
    if visible {
        (unsafe {
            GraphicBufferClass::Blit(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_34)),
            )
        });
    }
}
pub unsafe fn Init_Color_Remaps_244() {
    object_unsafe!(
        temp_page,
        GraphicBufferClass::construct_1(320, 200, std::ptr::null_mut())
    );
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
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
        )
    });
    {
        let mut pcolor: PlayerColorType = PlayerColorType_PCOLOR_FIRST;
        'loop_: while ((pcolor as i32) < (PlayerColorType_PCOLOR_COUNT as i32)) {
            'for_body: {
                let mut ptr: *mut u8 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                        [(pcolor) as usize]
                        .RemapTable
                        .as_mut_ptr();
                {
                    let mut color: i32 = 0;
                    'loop_: while ((color) < (256)) {
                        'for_body: {
                            (*ptr.offset((color) as isize)) = (color as u8);
                        }
                        color.postfix_inc();
                    }
                }
                let mut index: i32 = 0_i32;
                index = 0;
                'loop_: while ((index) < (16)) {
                    'for_body: {
                        (*ptr.offset(
                            (unsafe {
                                GraphicBufferClass::Get_Pixel(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_33,
                                    )),
                                    index,
                                    0,
                                )
                            }) as isize,
                        )) = ((unsafe {
                            GraphicBufferClass::Get_Pixel(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_33,
                                )),
                                index,
                                (pcolor as i32),
                            )
                        }) as u8);
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index) < (6)) {
                    'for_body: {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                            [(pcolor) as usize]
                            .FontRemap[((10) + (index)) as usize] = ((unsafe {
                            GraphicBufferClass::Get_Pixel(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_33,
                                )),
                                ((2) + (index)),
                                (pcolor as i32),
                            )
                        })
                            as u8);
                    }
                    index.postfix_inc();
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .BrightColor = 15;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Color = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        4,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Shadow = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        10,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Background = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        9,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Corners = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        7,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Highlight = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        4,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Bright = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        0,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Underline = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        0,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Bar = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        6,
                        (pcolor as i32),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(pcolor) as usize]
                    .Box = (unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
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
        object_unsafe!(temp, RemapControlType);
        {
            let mut __tmp_5 = { ((&mut temp as *mut RemapControlType) as *mut ::libc::c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *const ::libc::c_void),
                    __tmp_5,
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            __tmp_5
        };
        {
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType) as *const ::libc::c_void),
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *mut ::libc::c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                [(PlayerColorType_PCOLOR_BLUE) as usize] as *mut RemapControlType)
                as *mut ::libc::c_void)
        };
        {
            let mut __tmp_6 = { ((&mut temp as *mut RemapControlType) as *const ::libc::c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_6,
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType) as *mut ::libc::c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                [(PlayerColorType_PCOLOR_GREY) as usize] as *mut RemapControlType)
                as *mut ::libc::c_void)
        };
    }
    {
        let mut color: i32 = 0;
        'loop_: while ((color) < (256)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).RemapTable
                    [(color) as usize] = (color as u8);
            }
            color.postfix_inc();
        }
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (6)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).FontRemap
                    [((10) + (index)) as usize] = (((unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        ((9) + (index)),
                        (PlayerColorType_PCOLOR_GREY as i32),
                    )
                }) & (255)) as u8);
            }
            index.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).BrightColor = ((unsafe {
        GraphicBufferClass::Get_Pixel(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
            3,
            (PlayerColorType_PCOLOR_GREY as i32),
        )
    }) & (255));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Color = ((unsafe {
        GraphicBufferClass::Get_Pixel(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
            7,
            (PlayerColorType_PCOLOR_GREY as i32),
        )
    }) & (255));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Shadow =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                15,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Background =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                14,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Corners =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                13,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Highlight =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                9,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Bright =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                5,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Underline =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                5,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Bar =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                11,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_25)).Box =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
            [(PlayerColorType_PCOLOR_GREY) as usize]
            .RemapTable[((unsafe {
            GraphicBufferClass::Get_Pixel(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                11,
                (PlayerColorType_PCOLOR_GREY as i32),
            )
        }) & (255)) as usize] as i32);
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26))
            as *mut RemapControlType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 4 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26))
            as *mut RemapControlType) as *mut ::libc::c_void)
    };
    {
        let mut color_counter: i32 = 0;
        'loop_: while ((color_counter) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).FontRemap
                    [(color_counter) as usize] = (color_counter as u8);
            }
            color_counter.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).FontRemap[(1) as usize] =
        128_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).FontRemap[(2) as usize] =
        12_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).FontRemap[(3) as usize] =
        13_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).FontRemap[(4) as usize] =
        14_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).Color = 128;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).Background = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_26)).Underline = 128;
    {
        let mut colr: i32 = 0;
        'loop_: while ((colr) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                    [(PlayerColorType_PCOLOR_TYPE) as usize]
                    .FontRemap[(colr) as usize] = ((unsafe {
                    GraphicBufferClass::Get_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
                        colr,
                        (PlayerColorType_PCOLOR_TYPE as i32),
                    )
                }) as u8);
            }
            colr.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Shadow = 11;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Background = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Corners = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Highlight = 9;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Bright = 15;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Underline = 11;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Bar = 11;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Box = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .BrightColor = 15;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
        [(PlayerColorType_PCOLOR_TYPE) as usize]
        .Color = 9;
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_24))
                [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                as *mut RemapControlType),
        )
    });
}
pub unsafe fn Init_Heaps_241() {
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_109)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).VesselMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_110)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).UnitMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_98)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).FactoryMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_106)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TerrainMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_105)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TemplateMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_102)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).SmudgeMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_101)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).OverlayMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_100)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).InfantryMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_97)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).BulletMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_96)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).BuildingMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_95)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).AnimMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_94)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).AircraftMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_107)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TriggerMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_104)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TeamTypeMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_103)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TeamMax,
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_99)),
            ((HousesType_HOUSE_COUNT as i32) + (1)),
        )
    });
    (unsafe {
        HeapStub::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_108)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_65)).TrigTypeMax,
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*mut ::libc::c_void; 2]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut ::libc::c_void>() as usize)))
                as i32))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_41))
                    [(index) as usize] = (Box::leak(
                    (0..50000_usize)
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                ) as *mut ::libc::c_void);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechRecord_42))
                    [(index) as usize] = VoxType_VOX_NONE;
                assert!(
                    !(((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_41))
                        [(index) as usize])
                        .is_null())
                );
            }
            index.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_40)) = {
        let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
        Buffer::construct_1(__p, 1100000_i32);
        __p
    };
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_40)).is_null()));
}
pub unsafe fn Init_Expansion_Files_264() {
    let mut path: *const libc::c_char = c".\\".as_ptr();
    let mut search_path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    let mut scan_path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    {
        let mut p: i32 = 0;
        'loop_: while ((p) < (100)) {
            'for_body: {
                (unsafe { strcpy_265(search_path.as_mut_ptr(), path) });
                if ((search_path[((libc::strlen((search_path.as_mut_ptr()).cast_const()))
                    .wrapping_sub(1_usize))] as i32)
                    != (('\\' as libc::c_char) as i32))
                {
                    (unsafe { strcat_266(search_path.as_mut_ptr(), c"\\".as_ptr()) });
                }
                (unsafe {
                    strcpy_265(
                        scan_path.as_mut_ptr(),
                        (search_path.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { strcat_266(scan_path.as_mut_ptr(), c"SC*.MIX".as_ptr()) });
                let mut find_data: WIN32_FIND_DATA = <WIN32_FIND_DATA>::default();
                {
                    let mut __tmp_7 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut ::libc::c_void) };
                    let byte_0 = __tmp_7 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_7
                };
                let mut file_handle: *mut ::libc::c_void = (unsafe {
                    FindFirstFile_163(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut ::libc::c_void)) {
                    let mut __do_while = true;
                    'loop_: while __do_while
                        || ((unsafe {
                            FindNextFile_164(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut libc::c_char = libcc2rs::strdup_unsafe(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
                            MFCD::construct(
                                __p,
                                (ptr).cast_const(),
                                (&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FastKey_51,
                                )) as *mut PKey),
                            );
                            __p
                        };
                    }
                    (unsafe { FindClose_165(file_handle) });
                }
                {
                    let mut __tmp_8 =
                        { ((&mut find_data as *mut WIN32_FIND_DATA) as *mut ::libc::c_void) };
                    let byte_0 = __tmp_8 as *mut u8;
                    for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_8
                };
                (unsafe {
                    strcpy_265(
                        scan_path.as_mut_ptr(),
                        (search_path.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { strcat_266(scan_path.as_mut_ptr(), c"Ss*.MIX".as_ptr()) });
                file_handle = (unsafe {
                    FindFirstFile_163(
                        (scan_path.as_mut_ptr()).cast_const(),
                        (&mut find_data as *mut WIN32_FIND_DATA),
                    )
                });
                if ((file_handle) != ((-1_i32 as i64) as *mut ::libc::c_void)) {
                    let mut __do_while = true;
                    'loop_: while __do_while
                        || ((unsafe {
                            FindNextFile_164(file_handle, (&mut find_data as *mut WIN32_FIND_DATA))
                        }) != 0)
                    {
                        __do_while = false;
                        let mut ptr: *mut libc::c_char = libcc2rs::strdup_unsafe(
                            (find_data.cFileName.as_mut_ptr()).cast_const(),
                        );
                        {
                            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
                            MFCD::construct(
                                __p,
                                (ptr).cast_const(),
                                (&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FastKey_51,
                                )) as *mut PKey),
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
        DisplayClass::One_Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)))
    });
    (unsafe {
        LogicClass::One_Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_72)))
    });
    (unsafe {
        GameOptionsClass::One_Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_66)),
        )
    });
    (unsafe {
        SessionClass::One_Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)),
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Metal12FontPtr_144)) =
        (unsafe { MFCD::Retrieve(c"12METFNT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapFontPtr_145)) =
        (unsafe { MFCD::Retrieve(c"HELP.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Font6Ptr_146)) =
        (unsafe { MFCD::Retrieve(c"6POINT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_147)) =
        (unsafe { MFCD::Retrieve(c"GRAD6FNT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorFont_148)) =
        (unsafe { MFCD::Retrieve(c"EDITFNT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Font8Ptr_149)) =
        (unsafe { MFCD::Retrieve(c"8POINT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_150)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Font8Ptr_149)) as *mut libc::c_char);
    (unsafe {
        Set_Font_176((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_150)).cast_const())
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Font3Ptr_151)) =
        (unsafe { MFCD::Retrieve(c"3POINT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_152)) =
        (unsafe { MFCD::Retrieve(c"SCOREFNT.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontLEDPtr_153)) =
        (unsafe { MFCD::Retrieve(c"LED.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VCRFontPtr_154)) =
        (unsafe { MFCD::Retrieve(c"VCR.FNT".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeFontPtr_155)) =
        (unsafe { MFCD::Retrieve(c"8POINT.FNT".as_ptr()) });
}
pub unsafe fn Init_CDROM_Access_269() {
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_33)),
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
            switch!(match error {
                __v if __v == 1 => {
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut VisiblePage_35,
                            )),
                        )
                    });
                    (unsafe {
                        PaletteClass::Set_4(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut GamePalette_30,
                            )),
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
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut VisiblePage_35,
                            )),
                        )
                    });
                    (unsafe {
                        PaletteClass::Set_4(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut GamePalette_30,
                            )),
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
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut VisiblePage_35,
                            )),
                        )
                    });
                    (unsafe { Show_Mouse_170() });
                    if !(unsafe {
                        Force_CD_Available_180(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)),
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
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)) = -1_i32;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)) = -2_i32;
    }
}
pub unsafe fn Init_Bootstrap_Mixfiles_271() {
    let mut temp: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)) = -2_i32;
    object_unsafe!(file2, CCFileClass::construct_1(c"EXPAND2.MIX".as_ptr()));
    if ((unsafe { CCFileClass::Is_Available(&raw mut file2) }) != 0) {
        {
            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
            MFCD::construct(
                __p,
                c"EXPAND2.MIX".as_ptr(),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51))
                    as *mut PKey),
            );
            __p
        };
        let mut ok: bool = (unsafe { MFCD::Cache(c"EXPAND2.MIX".as_ptr()) });
        assert!(ok);
    }
    let mut ok1: bool = false;
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"LORES1.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    ok1 = (unsafe { MFCD::Cache(c"LORES1.MIX".as_ptr()) });
    assert!(ok1);
    object_unsafe!(file, CCFileClass::construct_1(c"EXPAND.MIX".as_ptr()));
    if ((unsafe { CCFileClass::Is_Available(&raw mut file) }) != 0) {
        {
            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
            MFCD::construct(
                __p,
                c"EXPAND.MIX".as_ptr(),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51))
                    as *mut PKey),
            );
            __p
        };
        let mut ok: bool = (unsafe { MFCD::Cache(c"EXPAND.MIX".as_ptr()) });
        assert!(ok);
    }
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"REDALERT.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"LOCAL.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    let mut ok: bool = (unsafe { MFCD::Cache(c"LOCAL.MIX".as_ptr()) });
    assert!(ok);
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"LORES.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    ok = (unsafe { MFCD::Cache(c"LORES.MIX".as_ptr()) });
    assert!(ok);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)) = temp;
}
pub unsafe fn Init_Secondary_Mixfiles_240() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_58)) = {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"MAIN.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut MainMix_58)).is_null()));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ConquerMix_59)) = {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"CONQUER.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_60)).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_60)) = {
            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
            MFCD::construct(
                __p,
                c"GENERAL.MIX".as_ptr(),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51))
                    as *mut PKey),
            );
            __p
        };
    }
    if {
        let mut __tmp_9: CCFileClass = <CCFileClass>::zero_init();
        ((unsafe {
            CCFileClass::Is_Available(
                &mut (*{
                    CCFileClass::construct_1(&raw mut __tmp_9, c"MOVIES1.MIX".as_ptr());
                    &mut __tmp_9
                }),
            )
        }) != 0)
    } {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_61)) = {
            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
            MFCD::construct(
                __p,
                c"MOVIES1.MIX".as_ptr(),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51))
                    as *mut PKey),
            );
            __p
        };
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_61)) = {
            let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
            MFCD::construct(
                __p,
                c"MOVIES2.MIX".as_ptr(),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51))
                    as *mut PKey),
            );
            __p
        };
    }
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_61)).is_null()));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoresPresent_141)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_62)) = {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"SCORES.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    (unsafe { ThemeClass::Scan() });
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"SPEECH.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"SOUNDS.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"RUSSIAN.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
    {
        let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
        MFCD::construct(
            __p,
            c"ALLIES.MIX".as_ptr(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) as *mut PKey),
        );
        __p
    };
}
pub unsafe fn Bootstrap_238() {
    (unsafe {
        PaletteClass::Set_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_29)),
        )
    });
    if (unsafe { CCFileClass::Is_There_Search_Drives() }) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_140)) = -2_i32;
    }
    (unsafe { Init_Bootstrap_Mixfiles_271() });
    (unsafe { Init_Fonts_268() });
    (unsafe {
        WWKeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_79))),
        )
    });
    (unsafe {
        Set_Shape_Buffer_177(
            Box::leak((0..131072_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr(),
            131072_i32,
        )
    });
    object_unsafe!(strings, RawFileClass(c"CONQUER.ENG".as_ptr()));
    if ((unsafe { RawFileClass::Is_Available(&raw mut strings) }) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SystemStrings_44)) = (Box::leak(
            (0..((unsafe { RawFileClass::Size(&raw mut strings) }) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        ))
        .cast_const();
        (unsafe {
            let _size: i32 = (unsafe { RawFileClass::Size(&raw mut strings) });
            RawFileClass::Read(
                &raw mut strings,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SystemStrings_44))
                    as *mut ::libc::c_void),
                _size,
            )
        });
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SystemStrings_44)) =
            (unsafe { MFCD::Retrieve((unsafe { Language_Name_196(c"CONQUER".as_ptr()) })) });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugStrings_45)) =
        (unsafe { MFCD::Retrieve(c"DEBUG.ENG".as_ptr()) });
    (unsafe { Init_Expansion_Files_264() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Background = 12;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Corners = 14;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Shadow = 13;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Highlight = 15;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Color = 14;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Bright = 15;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).BrightColor = 15;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234)).Box = 14;
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarScheme_234))
                as *mut RemapControlType),
        )
    });
}
pub unsafe fn Init_Mouse_239() {
    (unsafe { ShowCursor_162(false) });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseInstalled_126)) {
        let mut temp_mouse_shapes: *const ::libc::c_void =
            ((unsafe { MFCD::Retrieve(c"MOUSE.SHP".as_ptr()) }) as *const ::libc::c_void);
        if !(temp_mouse_shapes).is_null() {
            (unsafe {
                Set_Mouse_Cursor_199(0, 0, (unsafe { Extract_Shape_200(temp_mouse_shapes, 0) }))
            });
            'loop_: while ((unsafe { Get_Mouse_State_198() }) > (1)) {
                (unsafe { Show_Mouse_170() });
            }
        }
    } else {
        let mut buffer: [libc::c_char; 255] = [(0 as libc::c_char); 255];
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_30)),
            )
        });
        (unsafe {
            PaletteClass::Set_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_30)),
            )
        });
        (unsafe {
            sprintf_272(
                buffer.as_mut_ptr(),
                c"Red Alert is unable to detect your mouse driver.".as_ptr(),
                Box::new([]),
            )
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_35)),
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_71)),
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
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_142)) != (0))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_122)))
    {
        (unsafe { MFCD::Cache(c"SOUNDS.MIX".as_ptr()) });
        (unsafe { MFCD::Cache(c"RUSSIAN.MIX".as_ptr()) });
        (unsafe { MFCD::Cache(c"ALLIES.MIX".as_ptr()) });
    }
    (unsafe { Call_Back_171() });
    object_unsafe!(ini, INIClass);
    (unsafe {
        INIClass::Load_2(&raw mut ini, {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct_1(&raw mut __v, c"TUTORIAL.INI".as_ptr());
            __v
        })
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*const libc::c_char; 225]>() as usize)
                .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
                as i32))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TutorialText_43))
                    [(index) as usize] = std::ptr::null();
                let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                let mut num: [libc::c_char; 10] = [(0 as libc::c_char); 10];
                (unsafe {
                    sprintf_272(num.as_mut_ptr(), c"%d".as_ptr(), Box::new([(index).into()]))
                });
                if (unsafe {
                    let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                    let _len: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                    INIClass::Get_String(
                        &raw mut ini,
                        c"Tutorial".as_ptr(),
                        (num.as_mut_ptr()).cast_const(),
                        c"".as_ptr(),
                        _buffer,
                        _len,
                    )
                }) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TutorialText_43))
                        [(index) as usize] =
                        (libcc2rs::strdup_unsafe((buffer.as_mut_ptr()).cast_const())).cast_const();
                }
            }
            index.postfix_inc();
        }
    }
    (unsafe { Init_One_Time_Systems_267() });
}
pub unsafe fn Init_Keys_237() {
    object_unsafe!(
        file,
        RAMFileClass(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Keys_53)).as_ptr()
                as *mut ::libc::c_void)
                .cast_const(),
            ((libc::strlen((*std::cell::LazyCell::force_mut(&mut *&raw mut Keys_53)).as_ptr()))
                as i32)
        )
    );
    object_unsafe!(ini, INIClass);
    (unsafe { INIClass::Load_4(&raw mut ini, file) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_51)) =
        (unsafe { INIClass::Get_PKey(&raw const ini, true) });
}
pub unsafe fn Save_Recording_Values_251(file: *mut CCFileClass) -> bool {
    (unsafe {
        SessionClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)),
            file,
        )
    });
    (unsafe {
        let _buffer: *const ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut BuildLevel_132,
        )) as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_120))
                as *mut bool) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133)) as *mut i32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).Scenario as *mut i32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                .ScenarioName
                .as_mut_ptr() as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_135))
                as *mut HousesType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        CCFileClass::Write(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64))
                as *mut SpecialClass) as *const ::libc::c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        CCFileClass::Write(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_66))
                as *mut GameOptionsClass) as *const ::libc::c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn Load_Recording_Values_249(file: *mut CCFileClass) -> bool {
    (unsafe {
        SessionClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_69)),
            file,
        )
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut BuildLevel_132,
        )) as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_120))
                as *mut bool) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_133)) as *mut i32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70)).Scenario as *mut i32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_70))
                .ScenarioName
                .as_mut_ptr() as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_135))
                as *mut HousesType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        CCFileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_64))
                as *mut SpecialClass) as *mut ::libc::c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        CCFileClass::Read(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_66))
                as *mut GameOptionsClass) as *mut ::libc::c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn __PRO_273() {}
pub static mut bUsingDVD_274: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Is_DVD_Installed_275() -> bool {
    let mut bInstalled: bool = false;
    let mut hKey: *mut ::libc::c_void = std::ptr::null_mut();
    if (((unsafe {
        RegOpenKeyEx_166(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HKEY_LOCAL_MACHINE_114)),
            (unsafe { Game_Registry_Key_203() }),
            0_u32,
            131097_u32,
            (&mut hKey as *mut *mut ::libc::c_void),
        )
    }) as i64)
        != (0_i64))
    {
        return false;
    }
    let mut dwValue: u32 = 0_u32;
    let mut dwBufSize: u32 = (::std::mem::size_of::<u32>() as u32);
    if (((unsafe {
        RegQueryValueEx_167(
            hKey,
            c"DVD".as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            ((&mut dwValue as *mut u32) as *mut u8),
            (&mut dwBufSize as *mut u32),
        )
    }) as i64)
        != (0_i64))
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut bUsingDVD_274)) = true;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut bUsingDVD_274)) = false;
        }
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut bUsingDVD_274)) = false;
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut bUsingDVD_274));
}
pub unsafe fn Using_DVD_276() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut bUsingDVD_274));
}
pub unsafe fn Free_Heaps_277() {
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_82)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_83)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_84)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_85)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_86)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_87)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_88)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VesselTypes_89)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_90)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_91)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_92)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_93)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_109)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_110)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_98)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_106)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_105)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_102)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_101)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_100)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_97)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_96)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_95)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_94)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_107)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_104)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_103)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_99)))
    });
    (unsafe {
        HeapStub::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_108)))
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[*mut ::libc::c_void; 2]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut ::libc::c_void>() as usize)))
                as i32))
        {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_41))
                    [(index) as usize])
                    .is_null()
                {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_41))
                            [(index) as usize];
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<()>(),
                            )))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_41))
                        [(index) as usize] = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_40)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_40));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_40)) = std::ptr::null_mut();
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const STRUCT_COUNT_11);
    std::cell::LazyCell::force(&*&raw const AIRCRAFT_COUNT_12);
    std::cell::LazyCell::force(&*&raw const INFANTRY_COUNT_13);
    std::cell::LazyCell::force(&*&raw const BULLET_COUNT_14);
    std::cell::LazyCell::force(&*&raw const ANIM_COUNT_15);
    std::cell::LazyCell::force(&*&raw const UNIT_COUNT_16);
    std::cell::LazyCell::force(&*&raw const VESSEL_COUNT_17);
    std::cell::LazyCell::force(&*&raw const TEMPLATE_COUNT_18);
    std::cell::LazyCell::force(&*&raw const TERRAIN_COUNT_19);
    std::cell::LazyCell::force(&*&raw const OVERLAY_COUNT_20);
    std::cell::LazyCell::force(&*&raw const SMUDGE_COUNT_21);
    std::cell::LazyCell::force(&*&raw const StubRecord_22);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_24);
    std::cell::LazyCell::force(&*&raw const GreyScheme_25);
    std::cell::LazyCell::force(&*&raw const MetalScheme_26);
    std::cell::LazyCell::force(&*&raw const CCPalette_27);
    std::cell::LazyCell::force(&*&raw const WhitePalette_28);
    std::cell::LazyCell::force(&*&raw const BlackPalette_29);
    std::cell::LazyCell::force(&*&raw const GamePalette_30);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_31);
    std::cell::LazyCell::force(&*&raw const CurrentPalette_32);
    std::cell::LazyCell::force(&*&raw const HidPage_33);
    std::cell::LazyCell::force(&*&raw const SeenPage_34);
    std::cell::LazyCell::force(&*&raw const VisiblePage_35);
    std::cell::LazyCell::force(&*&raw const HiddenPage_36);
    std::cell::LazyCell::force(&*&raw const SeenBuff_37);
    std::cell::LazyCell::force(&*&raw const ScreenHeight_38);
    std::cell::LazyCell::force(&*&raw const CurrentCD_39);
    std::cell::LazyCell::force(&*&raw const TheaterBuffer_40);
    std::cell::LazyCell::force(&*&raw const SpeechBuffer_41);
    std::cell::LazyCell::force(&*&raw const SpeechRecord_42);
    std::cell::LazyCell::force(&*&raw const TutorialText_43);
    std::cell::LazyCell::force(&*&raw const SystemStrings_44);
    std::cell::LazyCell::force(&*&raw const DebugStrings_45);
    std::cell::LazyCell::force(&*&raw const NameOverride_46);
    std::cell::LazyCell::force(&*&raw const NameIDOverride_47);
    std::cell::LazyCell::force(&*&raw const RuleINI_49);
    std::cell::LazyCell::force(&*&raw const AftermathINI_50);
    std::cell::LazyCell::force(&*&raw const FastKey_51);
    std::cell::LazyCell::force(&*&raw const SlowKey_52);
    std::cell::LazyCell::force(&*&raw const MainMix_58);
    std::cell::LazyCell::force(&*&raw const ConquerMix_59);
    std::cell::LazyCell::force(&*&raw const GeneralMix_60);
    std::cell::LazyCell::force(&*&raw const MoviesMix_61);
    std::cell::LazyCell::force(&*&raw const ScoreMix_62);
    std::cell::LazyCell::force(&*&raw const Theme_63);
    std::cell::LazyCell::force(&*&raw const Special_64);
    std::cell::LazyCell::force(&*&raw const Rule_65);
    std::cell::LazyCell::force(&*&raw const Options_66);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIPAddress_67);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIsHost_68);
    std::cell::LazyCell::force(&*&raw const Session_69);
    std::cell::LazyCell::force(&*&raw const Scen_70);
    std::cell::LazyCell::force(&*&raw const Map_71);
    std::cell::LazyCell::force(&*&raw const Logic_72);
    std::cell::LazyCell::force(&*&raw const DoList_73);
    std::cell::LazyCell::force(&*&raw const OutList_74);
    std::cell::LazyCell::force(&*&raw const DDEServer_75);
    std::cell::LazyCell::force(&*&raw const Winsock_76);
    std::cell::LazyCell::force(&*&raw const Ipx_77);
    std::cell::LazyCell::force(&*&raw const StubKeyboard_78);
    std::cell::LazyCell::force(&*&raw const Keyboard_79);
    std::cell::LazyCell::force(&*&raw const SchemePtr_80);
    std::cell::LazyCell::force(&*&raw const ChronalVortex_81);
    std::cell::LazyCell::force(&*&raw const HouseTypes_82);
    std::cell::LazyCell::force(&*&raw const BuildingTypes_83);
    std::cell::LazyCell::force(&*&raw const AircraftTypes_84);
    std::cell::LazyCell::force(&*&raw const InfantryTypes_85);
    std::cell::LazyCell::force(&*&raw const BulletTypes_86);
    std::cell::LazyCell::force(&*&raw const AnimTypes_87);
    std::cell::LazyCell::force(&*&raw const UnitTypes_88);
    std::cell::LazyCell::force(&*&raw const VesselTypes_89);
    std::cell::LazyCell::force(&*&raw const TemplateTypes_90);
    std::cell::LazyCell::force(&*&raw const TerrainTypes_91);
    std::cell::LazyCell::force(&*&raw const OverlayTypes_92);
    std::cell::LazyCell::force(&*&raw const SmudgeTypes_93);
    std::cell::LazyCell::force(&*&raw const Aircraft_94);
    std::cell::LazyCell::force(&*&raw const Anims_95);
    std::cell::LazyCell::force(&*&raw const Buildings_96);
    std::cell::LazyCell::force(&*&raw const Bullets_97);
    std::cell::LazyCell::force(&*&raw const Factories_98);
    std::cell::LazyCell::force(&*&raw const Houses_99);
    std::cell::LazyCell::force(&*&raw const Infantry_100);
    std::cell::LazyCell::force(&*&raw const Overlays_101);
    std::cell::LazyCell::force(&*&raw const Smudges_102);
    std::cell::LazyCell::force(&*&raw const Teams_103);
    std::cell::LazyCell::force(&*&raw const TeamTypes_104);
    std::cell::LazyCell::force(&*&raw const Templates_105);
    std::cell::LazyCell::force(&*&raw const Terrains_106);
    std::cell::LazyCell::force(&*&raw const Triggers_107);
    std::cell::LazyCell::force(&*&raw const TriggerTypes_108);
    std::cell::LazyCell::force(&*&raw const Vessels_109);
    std::cell::LazyCell::force(&*&raw const Units_110);
    std::cell::LazyCell::force(&*&raw const CryptRandom_111);
    std::cell::LazyCell::force(&*&raw const GameActive_118);
    std::cell::LazyCell::force(&*&raw const Debug_Map_119);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_120);
    std::cell::LazyCell::force(&*&raw const Debug_Flag_121);
    std::cell::LazyCell::force(&*&raw const Debug_Quiet_122);
    std::cell::LazyCell::force(&*&raw const Debug_Playtest_123);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_124);
    std::cell::LazyCell::force(&*&raw const RunningFromEditor_125);
    std::cell::LazyCell::force(&*&raw const MouseInstalled_126);
    std::cell::LazyCell::force(&*&raw const Frame_127);
    std::cell::LazyCell::force(&*&raw const PlayerWins_128);
    std::cell::LazyCell::force(&*&raw const PlayerLoses_129);
    std::cell::LazyCell::force(&*&raw const IsTanyaDead_130);
    std::cell::LazyCell::force(&*&raw const SaveTanya_131);
    std::cell::LazyCell::force(&*&raw const BuildLevel_132);
    std::cell::LazyCell::force(&*&raw const Seed_133);
    std::cell::LazyCell::force(&*&raw const CustomSeed_134);
    std::cell::LazyCell::force(&*&raw const Whom_135);
    std::cell::LazyCell::force(&*&raw const AntsEnabled_136);
    std::cell::LazyCell::force(&*&raw const NewUnitsEnabled_137);
    std::cell::LazyCell::force(&*&raw const SecretUnitsEnabled_138);
    std::cell::LazyCell::force(&*&raw const bAftermathMultiplayer_139);
    std::cell::LazyCell::force(&*&raw const RequiredCD_140);
    std::cell::LazyCell::force(&*&raw const ScoresPresent_141);
    std::cell::LazyCell::force(&*&raw const SampleType_142);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_143);
    std::cell::LazyCell::force(&*&raw const Metal12FontPtr_144);
    std::cell::LazyCell::force(&*&raw const MapFontPtr_145);
    std::cell::LazyCell::force(&*&raw const Font6Ptr_146);
    std::cell::LazyCell::force(&*&raw const GradFont6Ptr_147);
    std::cell::LazyCell::force(&*&raw const EditorFont_148);
    std::cell::LazyCell::force(&*&raw const Font8Ptr_149);
    std::cell::LazyCell::force(&*&raw const FontPtr_150);
    std::cell::LazyCell::force(&*&raw const Font3Ptr_151);
    std::cell::LazyCell::force(&*&raw const ScoreFontPtr_152);
    std::cell::LazyCell::force(&*&raw const FontLEDPtr_153);
    std::cell::LazyCell::force(&*&raw const VCRFontPtr_154);
    std::cell::LazyCell::force(&*&raw const TypeFontPtr_155);
    std::cell::LazyCell::force(&*&raw const MainWindow_112);
    std::cell::LazyCell::force(&*&raw const ShowCommand_113);
    std::cell::LazyCell::force(&*&raw const HKEY_LOCAL_MACHINE_114);
    std::cell::LazyCell::force(&*&raw const PlayCodes_54);
    std::cell::LazyCell::force(&*&raw const CheatCodes_55);
    std::cell::LazyCell::force(&*&raw const EditorCodes_56);
    std::cell::LazyCell::force(&*&raw const Keys_53);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame1_115);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame2_116);
    std::cell::LazyCell::force(&*&raw const Server_117);
    std::cell::LazyCell::force(&*&raw const UnitBuildPenalty_205);
    std::cell::LazyCell::force(&*&raw const RandNumb_206);
    std::cell::LazyCell::force(&*&raw const HeapPtr_207);
    std::cell::LazyCell::force(&*&raw const HeapPtr_208);
    std::cell::LazyCell::force(&*&raw const HeapPtr_209);
    std::cell::LazyCell::force(&*&raw const HeapPtr_210);
    std::cell::LazyCell::force(&*&raw const HeapPtr_211);
    std::cell::LazyCell::force(&*&raw const HeapPtr_212);
    std::cell::LazyCell::force(&*&raw const HeapPtr_213);
    std::cell::LazyCell::force(&*&raw const HeapPtr_214);
    std::cell::LazyCell::force(&*&raw const HeapPtr_215);
    std::cell::LazyCell::force(&*&raw const HeapPtr_216);
    std::cell::LazyCell::force(&*&raw const HeapPtr_217);
    std::cell::LazyCell::force(&*&raw const HeapPtr_218);
    std::cell::LazyCell::force(&*&raw const HeapPtr_219);
    std::cell::LazyCell::force(&*&raw const HeapPtr_220);
    std::cell::LazyCell::force(&*&raw const HeapPtr_221);
    std::cell::LazyCell::force(&*&raw const HeapPtr_222);
    std::cell::LazyCell::force(&*&raw const HeapPtr_223);
    std::cell::LazyCell::force(&*&raw const HeapPtr_224);
    std::cell::LazyCell::force(&*&raw const HeapPtr_225);
    std::cell::LazyCell::force(&*&raw const HeapPtr_226);
    std::cell::LazyCell::force(&*&raw const HeapPtr_227);
    std::cell::LazyCell::force(&*&raw const HeapPtr_228);
    std::cell::LazyCell::force(&*&raw const HeapPtr_229);
    std::cell::LazyCell::force(&*&raw const HeapPtr_230);
    std::cell::LazyCell::force(&*&raw const HeapPtr_231);
    std::cell::LazyCell::force(&*&raw const HeapPtr_232);
    std::cell::LazyCell::force(&*&raw const HeapPtr_233);
    std::cell::LazyCell::force(&*&raw const SidebarScheme_234);
    std::cell::LazyCell::force(&*&raw const bUsingDVD_274);
}
