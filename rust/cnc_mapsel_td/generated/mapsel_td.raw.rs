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
pub type HousesType = i32;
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
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type ThemeType = i32;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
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
pub const ThemeType_THEME_PROWL: ThemeType = 26;
pub const ThemeType_THEME_PRP: ThemeType = 27;
pub const ThemeType_THEME_ROUT: ThemeType = 28;
pub const ThemeType_THEME_HEART: ThemeType = 29;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 30;
pub const ThemeType_THEME_TROUBLE: ThemeType = 31;
pub const ThemeType_THEME_WARFARE: ThemeType = 32;
pub const ThemeType_THEME_BFEARED: ThemeType = 33;
pub const ThemeType_THEME_IAM: ThemeType = 34;
pub const ThemeType_THEME_WIN1: ThemeType = 35;
pub const ThemeType_THEME_MAP1: ThemeType = 36;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 37;
pub const ThemeType_THEME_COUNT: ThemeType = 38;
pub const ThemeType_THEME_LAST: ThemeType = 33;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type WSAOpenType = u32;
pub const WSAOpenType_WSA_OPEN_FROM_MEM: WSAOpenType = 0;
pub const WSAOpenType_WSA_OPEN_TO_PAGE: WSAOpenType = 2;
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub type CNC_MapselTD_EventCode = u32;
pub const CNC_MapselTD_EventCode_EV_NewBuffer: CNC_MapselTD_EventCode = 1;
pub const CNC_MapselTD_EventCode_EV_DeleteBuffer: CNC_MapselTD_EventCode = 2;
pub const CNC_MapselTD_EventCode_EV_Clear: CNC_MapselTD_EventCode = 3;
pub const CNC_MapselTD_EventCode_EV_FillRect: CNC_MapselTD_EventCode = 4;
pub const CNC_MapselTD_EventCode_EV_Blit: CNC_MapselTD_EventCode = 5;
pub const CNC_MapselTD_EventCode_EV_BlitWhole: CNC_MapselTD_EventCode = 6;
pub const CNC_MapselTD_EventCode_EV_PutPixel: CNC_MapselTD_EventCode = 7;
pub const CNC_MapselTD_EventCode_EV_SetFont: CNC_MapselTD_EventCode = 8;
pub const CNC_MapselTD_EventCode_EV_SetFontPalette: CNC_MapselTD_EventCode = 9;
pub const CNC_MapselTD_EventCode_EV_SetPalette: CNC_MapselTD_EventCode = 10;
pub const CNC_MapselTD_EventCode_EV_FadePalette: CNC_MapselTD_EventCode = 11;
pub const CNC_MapselTD_EventCode_EV_IncreaseLum: CNC_MapselTD_EventCode = 12;
pub const CNC_MapselTD_EventCode_EV_ReadInterpPal: CNC_MapselTD_EventCode = 13;
pub const CNC_MapselTD_EventCode_EV_WriteInterpPal: CNC_MapselTD_EventCode = 14;
pub const CNC_MapselTD_EventCode_EV_Interp2X: CNC_MapselTD_EventCode = 15;
pub const CNC_MapselTD_EventCode_EV_PlaySample: CNC_MapselTD_EventCode = 16;
pub const CNC_MapselTD_EventCode_EV_OpenAnim: CNC_MapselTD_EventCode = 17;
pub const CNC_MapselTD_EventCode_EV_AnimateFrame: CNC_MapselTD_EventCode = 18;
pub const CNC_MapselTD_EventCode_EV_CloseAnim: CNC_MapselTD_EventCode = 19;
pub const CNC_MapselTD_EventCode_EV_Retrieve: CNC_MapselTD_EventCode = 20;
pub const CNC_MapselTD_EventCode_EV_QueueSong: CNC_MapselTD_EventCode = 21;
pub const CNC_MapselTD_EventCode_EV_NormalizeSound: CNC_MapselTD_EventCode = 22;
pub const CNC_MapselTD_EventCode_EV_KeyboardClear: CNC_MapselTD_EventCode = 23;
pub const CNC_MapselTD_EventCode_EV_AllocScore: CNC_MapselTD_EventCode = 24;
pub const CNC_MapselTD_EventCode_EV_AllocMulti: CNC_MapselTD_EventCode = 25;
pub const CNC_MapselTD_EventCode_EV_LoadUncompress: CNC_MapselTD_EventCode = 26;
pub const CNC_MapselTD_EventCode_EV_CCDrawShape: CNC_MapselTD_EventCode = 27;
pub const CNC_MapselTD_EventCode_EV_SetLogicPage: CNC_MapselTD_EventCode = 28;
pub const CNC_MapselTD_EventCode_EV_FileRead: CNC_MapselTD_EventCode = 29;
pub const CNC_MapselTD_EventCode_EV_EraseMouse: CNC_MapselTD_EventCode = 30;
pub const CNC_MapselTD_EventCode_EV_BlitListClear: CNC_MapselTD_EventCode = 31;
pub const CNC_MapselTD_EventCode_EV_HideMouse: CNC_MapselTD_EventCode = 32;
pub const CNC_MapselTD_EventCode_EV_ShowMouse: CNC_MapselTD_EventCode = 33;
pub const CNC_MapselTD_EventCode_EV_WaitVertBlank: CNC_MapselTD_EventCode = 34;
pub const CNC_MapselTD_EventCode_EV_StopSpeaking: CNC_MapselTD_EventCode = 35;
pub const CNC_MapselTD_EventCode_EV_IsSpeaking: CNC_MapselTD_EventCode = 36;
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
pub struct CNC_MapselTD_Event {
    pub Code: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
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
pub struct CNC_MapselTD_Record {
    pub MouseStateCalls: i32,
    pub Overflow: i32,
    pub DelayCalls: i32,
    pub DelayTotal: i32,
    pub CallbackCalls: i32,
    pub KeyboardClears: i32,
    pub KeyboardChecks: i32,
    pub KeyboardGets: i32,
    pub EventsCount: i32,
    pub Events: [CNC_MapselTD_Event; 8192],
}
impl Default for CNC_MapselTD_Record {
    fn default() -> Self {
        unsafe {
            CNC_MapselTD_Record {
                MouseStateCalls: 0_i32,
                Overflow: 0_i32,
                DelayCalls: 0_i32,
                DelayTotal: 0_i32,
                CallbackCalls: 0_i32,
                KeyboardClears: 0_i32,
                KeyboardChecks: 0_i32,
                KeyboardGets: 0_i32,
                EventsCount: 0_i32,
                Events: [<CNC_MapselTD_Event>::default(); 8192],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
}
impl GraphicViewPortClass {}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct GraphicBufferClass {}
impl GraphicBufferClass {}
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
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
}
impl CCFileClass {}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe { <CCFileClass>::zero_init() }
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
pub struct MixFileClass {}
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
pub struct KeyboardClass {}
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
pub struct MouseClass {}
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
pub struct OptionsClass {}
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
pub struct BlitListClass {}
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
pub struct CDTimerClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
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
pub struct ScorePrintClass {
    pub Kind: i32,
    pub TextId: i32,
    pub Text: [libc::c_char; 64],
    pub X: i32,
    pub Y: i32,
    pub Pal: *const libc::c_char,
}
impl ScorePrintClass {}
impl Default for ScorePrintClass {
    fn default() -> Self {
        unsafe { <ScorePrintClass>::zero_init() }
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
pub struct MultiStagePrintClass {
    pub Text: [libc::c_char; 64],
    pub X: i32,
    pub Y: i32,
    pub Pal: *const libc::c_char,
}
impl MultiStagePrintClass {}
impl Default for MultiStagePrintClass {
    fn default() -> Self {
        unsafe { <MultiStagePrintClass>::zero_init() }
    }
}
pub static mut CountryRemap_23: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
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
pub struct countrylist {
    pub Choices: [i32; 2],
    pub Start: [i32; 2],
    pub ContAnim: [i32; 2],
    pub CountryColor: [[i32; 3]; 2],
    pub CountryShape: [[i32; 3]; 2],
    pub CountryDir: [[ScenarioDirType; 3]; 2],
    pub CountryVariant: [[ScenarioVarType; 3]; 2],
}
pub static mut CountryArray_24: std::cell::LazyCell<[countrylist; 27]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            countrylist {
                Choices: [0_i32; 2],
                Start: [0; 2],
                ContAnim: [0; 2],
                CountryColor: std::array::from_fn::<_, 2, _>(|_| Default::default()),
                CountryShape: std::array::from_fn::<_, 2, _>(|_| Default::default()),
                CountryDir: std::array::from_fn::<_, 2, _>(|_| Default::default()),
                CountryVariant: std::array::from_fn::<_, 2, _>(|_| Default::default()),
            },
            countrylist {
                Choices: [1, 1],
                Start: [0, 0],
                ContAnim: [3, 3],
                CountryColor: [[149, 0, 0], [149, 0, 0]],
                CountryShape: [[17, 0, 0], [17, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [16, 16],
                ContAnim: [19, 19],
                CountryColor: [[128, 0, 0], [128, 0, 0]],
                CountryShape: [[0, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [3, 3],
                Start: [32, 32],
                ContAnim: [35, 35],
                CountryColor: [[129, 130, 131], [129, 130, 131]],
                CountryShape: [[3, 3, 1], [3, 3, 1]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_WEST,
                        ScenarioDirType_SCEN_DIR_WEST,
                        ScenarioDirType_SCEN_DIR_EAST,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_A,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 2],
                Start: [48, 64],
                ContAnim: [51, 67],
                CountryColor: [[132, 133, 0], [134, 135, 0]],
                CountryShape: [[4, 4, 0], [2, 2, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_WEST,
                        ScenarioDirType_SCEN_DIR_WEST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 2],
                Start: [99, 99],
                ContAnim: [102, 102],
                CountryColor: [[136, 137, 0], [136, 137, 0]],
                CountryShape: [[7, 7, 0], [7, 7, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 2],
                Start: [80, 83],
                ContAnim: [86, 86],
                CountryColor: [[136, 137, 0], [136, 137, 0]],
                CountryShape: [[7, 7, 0], [7, 7, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 2],
                Start: [115, 0],
                ContAnim: [118, 0],
                CountryColor: [[139, 138, 0], [139, 138, 0]],
                CountryShape: [[6, 8, 0], [6, 8, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [131, 0],
                ContAnim: [134, 0],
                CountryColor: [[140, 0, 0], [140, 0, 0]],
                CountryShape: [[9, 0, 0], [9, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [147, 0],
                ContAnim: [150, 0],
                CountryColor: [[141, 142, 0], [0, 0, 0]],
                CountryShape: [[10, 13, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [163, 0],
                ContAnim: [166, 0],
                CountryColor: [[143, 0, 0], [0, 0, 0]],
                CountryShape: [[16, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [179, 0],
                ContAnim: [182, 0],
                CountryColor: [[144, 145, 0], [0, 0, 0]],
                CountryShape: [[14, 15, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [195, 0],
                ContAnim: [198, 0],
                CountryColor: [[146, 147, 0], [0, 0, 0]],
                CountryShape: [[12, 12, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [211, 0],
                ContAnim: [214, 0],
                CountryColor: [[147, 0, 0], [0, 0, 0]],
                CountryShape: [[12, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [3, 1],
                Start: [0, 0],
                ContAnim: [3, 0],
                CountryColor: [[129, 130, 131], [0, 0, 0]],
                CountryShape: [[0, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_C,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [0, 0],
                ContAnim: [3, 0],
                CountryColor: [[128, 129, 0], [0, 0, 0]],
                CountryShape: [[4, 4, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [16, 0],
                ContAnim: [19, 0],
                CountryColor: [[130, 131, 0], [0, 0, 0]],
                CountryShape: [[6, 6, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [32, 0],
                ContAnim: [35, 0],
                CountryColor: [[132, 133, 0], [0, 0, 0]],
                CountryShape: [[5, 5, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [48, 0],
                ContAnim: [51, 0],
                CountryColor: [[134, 0, 0], [0, 0, 0]],
                CountryShape: [[0, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [3, 1],
                Start: [64, 0],
                ContAnim: [67, 0],
                CountryColor: [[135, 136, 137], [0, 0, 0]],
                CountryShape: [[1, 2, 3], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_C,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [3, 1],
                Start: [80, 0],
                ContAnim: [83, 0],
                CountryColor: [[138, 139, 140], [0, 0, 0]],
                CountryShape: [[9, 7, 8], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_C,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [96, 0],
                ContAnim: [99, 0],
                CountryColor: [[141, 142, 0], [0, 0, 0]],
                CountryShape: [[10, 10, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [112, 0],
                ContAnim: [115, 0],
                CountryColor: [[160, 0, 0], [0, 0, 0]],
                CountryShape: [[4, 4, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [128, 0],
                ContAnim: [131, 0],
                CountryColor: [[143, 144, 0], [0, 0, 0]],
                CountryShape: [[11, 15, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [2, 1],
                Start: [144, 0],
                ContAnim: [147, 0],
                CountryColor: [[145, 146, 0], [0, 0, 0]],
                CountryShape: [[12, 16, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [1, 1],
                Start: [160, 0],
                ContAnim: [163, 0],
                CountryColor: [[147, 0, 0], [0, 0, 0]],
                CountryShape: [[13, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
            countrylist {
                Choices: [3, 1],
                Start: [0, 0],
                ContAnim: [3, 0],
                CountryColor: [[129, 130, 131], [0, 0, 0]],
                CountryShape: [[14, 0, 0], [0, 0, 0]],
                CountryDir: [
                    [
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                        ScenarioDirType_SCEN_DIR_EAST,
                    ],
                    [
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                        ScenarioDirType_SCEN_DIR_NONE,
                    ],
                ],
                CountryVariant: [
                    [
                        ScenarioVarType_SCEN_VAR_A,
                        ScenarioVarType_SCEN_VAR_B,
                        ScenarioVarType_SCEN_VAR_C,
                    ],
                    [
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                        ScenarioVarType_SCEN_VAR_NONE,
                    ],
                ],
            },
        ]
    });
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
pub struct gdistats {
    pub nameindex: i32,
    pub pop: i32,
    pub area: i32,
    pub capital: i32,
    pub govt: i32,
    pub gdp: i32,
    pub conflict: i32,
    pub military: i32,
}
pub static mut GDIStats_25: std::cell::LazyCell<[gdistats; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            gdistats {
                nameindex: 0,
                pop: 338,
                area: 374,
                capital: 391,
                govt: 0,
                gdp: 427,
                conflict: 457,
                military: 0,
            },
            gdistats {
                nameindex: 1,
                pop: 339,
                area: 375,
                capital: 392,
                govt: 1,
                gdp: 428,
                conflict: 458,
                military: 3,
            },
            gdistats {
                nameindex: 1,
                pop: 339,
                area: 375,
                capital: 392,
                govt: 1,
                gdp: 428,
                conflict: 459,
                military: 3,
            },
            gdistats {
                nameindex: 2,
                pop: 340,
                area: 376,
                capital: 393,
                govt: 0,
                gdp: 427,
                conflict: 460,
                military: 1,
            },
            gdistats {
                nameindex: 3,
                pop: 341,
                area: 377,
                capital: 394,
                govt: 3,
                gdp: 429,
                conflict: 461,
                military: 1,
            },
            gdistats {
                nameindex: 3,
                pop: 341,
                area: 377,
                capital: 394,
                govt: 3,
                gdp: 429,
                conflict: 461,
                military: 1,
            },
            gdistats {
                nameindex: 4,
                pop: 342,
                area: 378,
                capital: 395,
                govt: 2,
                gdp: 430,
                conflict: 462,
                military: 5,
            },
            gdistats {
                nameindex: 4,
                pop: 342,
                area: 378,
                capital: 395,
                govt: 2,
                gdp: 430,
                conflict: 463,
                military: 5,
            },
            gdistats {
                nameindex: 5,
                pop: 343,
                area: 379,
                capital: 396,
                govt: 0,
                gdp: 431,
                conflict: 464,
                military: 2,
            },
            gdistats {
                nameindex: 5,
                pop: 343,
                area: 379,
                capital: 396,
                govt: 0,
                gdp: 431,
                conflict: 464,
                military: 2,
            },
            gdistats {
                nameindex: 6,
                pop: 344,
                area: 380,
                capital: 397,
                govt: 0,
                gdp: 427,
                conflict: 465,
                military: 0,
            },
            gdistats {
                nameindex: 7,
                pop: 345,
                area: 381,
                capital: 398,
                govt: 4,
                gdp: 432,
                conflict: 457,
                military: 2,
            },
            gdistats {
                nameindex: 8,
                pop: 346,
                area: 382,
                capital: 399,
                govt: 4,
                gdp: 433,
                conflict: 467,
                military: 2,
            },
            gdistats {
                nameindex: 9,
                pop: 347,
                area: 383,
                capital: 400,
                govt: 0,
                gdp: 434,
                conflict: 468,
                military: 1,
            },
            gdistats {
                nameindex: 10,
                pop: 348,
                area: 384,
                capital: 401,
                govt: 0,
                gdp: 435,
                conflict: 469,
                military: 2,
            },
            gdistats {
                nameindex: 11,
                pop: 349,
                area: 385,
                capital: 402,
                govt: 5,
                gdp: 436,
                conflict: 470,
                military: 3,
            },
            gdistats {
                nameindex: 12,
                pop: 350,
                area: 386,
                capital: 403,
                govt: 6,
                gdp: 437,
                conflict: 471,
                military: 2,
            },
            gdistats {
                nameindex: 13,
                pop: 351,
                area: 387,
                capital: 404,
                govt: 0,
                gdp: 438,
                conflict: 472,
                military: 2,
            },
            gdistats {
                nameindex: 14,
                pop: 352,
                area: 388,
                capital: 405,
                govt: 0,
                gdp: 439,
                conflict: 473,
                military: 3,
            },
            gdistats {
                nameindex: 14,
                pop: 352,
                area: 388,
                capital: 405,
                govt: 0,
                gdp: 439,
                conflict: 474,
                military: 3,
            },
            gdistats {
                nameindex: 15,
                pop: 353,
                area: 389,
                capital: 406,
                govt: 7,
                gdp: 440,
                conflict: 475,
                military: 4,
            },
            gdistats {
                nameindex: 34,
                pop: 354,
                area: 390,
                capital: 407,
                govt: 0,
                gdp: 427,
                conflict: 476,
                military: 0,
            },
        ]
    });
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
pub struct nodstats {
    pub nameindex: i32,
    pub pop: i32,
    pub expendable: i32,
    pub capital: i32,
    pub govt: i32,
    pub corruptible: i32,
    pub worth: i32,
    pub conflict: i32,
    pub military: i32,
    pub probability: i32,
}
pub static mut NodStats_26: std::cell::LazyCell<[nodstats; 23]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            nodstats {
                nameindex: 16,
                pop: 355,
                expendable: 38,
                capital: 408,
                govt: 8,
                corruptible: 86,
                worth: 441,
                conflict: 477,
                military: 0,
                probability: 23,
            },
            nodstats {
                nameindex: 17,
                pop: 356,
                expendable: 75,
                capital: 409,
                govt: 0,
                corruptible: 18,
                worth: 442,
                conflict: 478,
                military: 1,
                probability: 82,
            },
            nodstats {
                nameindex: 17,
                pop: 356,
                expendable: 75,
                capital: 409,
                govt: 0,
                corruptible: 18,
                worth: 442,
                conflict: 479,
                military: 1,
                probability: 82,
            },
            nodstats {
                nameindex: 18,
                pop: 357,
                expendable: 50,
                capital: 410,
                govt: 9,
                corruptible: 52,
                worth: 443,
                conflict: 480,
                military: 0,
                probability: 72,
            },
            nodstats {
                nameindex: 18,
                pop: 357,
                expendable: 50,
                capital: 410,
                govt: 9,
                corruptible: 52,
                worth: 443,
                conflict: 481,
                military: 0,
                probability: 72,
            },
            nodstats {
                nameindex: 19,
                pop: 358,
                expendable: 80,
                capital: 411,
                govt: 0,
                corruptible: 85,
                worth: 444,
                conflict: 482,
                military: 2,
                probability: 35,
            },
            nodstats {
                nameindex: 19,
                pop: 358,
                expendable: 80,
                capital: 411,
                govt: 0,
                corruptible: 85,
                worth: 444,
                conflict: 483,
                military: 2,
                probability: 35,
            },
            nodstats {
                nameindex: 20,
                pop: 359,
                expendable: 50,
                capital: 412,
                govt: 10,
                corruptible: 48,
                worth: 444,
                conflict: 484,
                military: 2,
                probability: 24,
            },
            nodstats {
                nameindex: 21,
                pop: 360,
                expendable: 33,
                capital: 413,
                govt: 0,
                corruptible: 28,
                worth: 445,
                conflict: 485,
                military: 3,
                probability: 67,
            },
            nodstats {
                nameindex: 22,
                pop: 361,
                expendable: 75,
                capital: 414,
                govt: 6,
                corruptible: 17,
                worth: 446,
                conflict: 486,
                military: 2,
                probability: 80,
            },
            nodstats {
                nameindex: 23,
                pop: 362,
                expendable: 60,
                capital: 415,
                govt: 7,
                corruptible: 93,
                worth: 447,
                conflict: 487,
                military: 3,
                probability: 50,
            },
            nodstats {
                nameindex: 24,
                pop: 363,
                expendable: 5,
                capital: 416,
                govt: 0,
                corruptible: 84,
                worth: 448,
                conflict: 488,
                military: 2,
                probability: 22,
            },
            nodstats {
                nameindex: 25,
                pop: 364,
                expendable: 55,
                capital: 417,
                govt: 0,
                corruptible: 48,
                worth: 449,
                conflict: 489,
                military: 3,
                probability: 62,
            },
            nodstats {
                nameindex: 26,
                pop: 365,
                expendable: 65,
                capital: 418,
                govt: 0,
                corruptible: 41,
                worth: 450,
                conflict: 490,
                military: 2,
                probability: 49,
            },
            nodstats {
                nameindex: 27,
                pop: 366,
                expendable: 72,
                capital: 419,
                govt: 0,
                corruptible: 74,
                worth: 451,
                conflict: 491,
                military: 3,
                probability: 54,
            },
            nodstats {
                nameindex: 27,
                pop: 366,
                expendable: 72,
                capital: 419,
                govt: 0,
                corruptible: 74,
                worth: 451,
                conflict: 492,
                military: 3,
                probability: 54,
            },
            nodstats {
                nameindex: 17,
                pop: 367,
                expendable: 45,
                capital: 420,
                govt: 6,
                corruptible: 3,
                worth: 442,
                conflict: 493,
                military: 3,
                probability: 100,
            },
            nodstats {
                nameindex: 28,
                pop: 368,
                expendable: 45,
                capital: 421,
                govt: 0,
                corruptible: 63,
                worth: 452,
                conflict: 494,
                military: 2,
                probability: 66,
            },
            nodstats {
                nameindex: 29,
                pop: 369,
                expendable: 55,
                capital: 422,
                govt: 0,
                corruptible: 27,
                worth: 453,
                conflict: 495,
                military: 2,
                probability: 68,
            },
            nodstats {
                nameindex: 30,
                pop: 370,
                expendable: 5,
                capital: 423,
                govt: 0,
                corruptible: 65,
                worth: 454,
                conflict: 496,
                military: 4,
                probability: 74,
            },
            nodstats {
                nameindex: 31,
                pop: 371,
                expendable: 65,
                capital: 424,
                govt: 0,
                corruptible: 52,
                worth: 446,
                conflict: 497,
                military: 2,
                probability: 84,
            },
            nodstats {
                nameindex: 32,
                pop: 372,
                expendable: 2,
                capital: 425,
                govt: 11,
                corruptible: 12,
                worth: 455,
                conflict: 498,
                military: 2,
                probability: 92,
            },
            nodstats {
                nameindex: 33,
                pop: 373,
                expendable: 10,
                capital: 426,
                govt: 0,
                corruptible: 8,
                worth: 456,
                conflict: 499,
                military: 1,
                probability: 100,
            },
        ]
    });
pub unsafe fn Map_Selection_27() {
    let mut anim: *mut ::libc::c_void = std::ptr::null_mut();
    let mut progress: *mut ::libc::c_void = std::ptr::null_mut();
    let mut oldfont: *mut ::libc::c_void = std::ptr::null_mut();
    let mut greyearth: *mut ::libc::c_void = std::ptr::null_mut();
    let mut greyearth2: *mut ::libc::c_void = std::ptr::null_mut();
    let mut localpalette: [u8; 768] = [0_u8; 768];
    let mut scenario: i32 = 0_i32;
    let mut lastscenario: i32 = 0_i32;
    let mut house: i32 =
        ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_5))).Class).House as i32);
    let mut attackxcoord: i32 = 0;
    object_unsafe!(backpage, GraphicBufferClass::construct_1(((20) * (6)), 8));
    let mut grey2palette: *mut u8 =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr();
    let mut progresspalette: *mut u8 =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr();
    (unsafe { KeyboardClass::Clear() });
    oldfont =
        (unsafe { Set_Font_33((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_22))) });
    (unsafe {
        Set_Font_Palette_34((*std::cell::LazyCell::force_mut(&mut *&raw mut _regpal_32)).as_ptr())
    });
    (unsafe { Set_Palette_35((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_13))) });
    scenario = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18))
        + (if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            0
        } else {
            14
        }));
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        lastscenario =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18)) == (14)) as i32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18)) == (15)) {
            return;
        }
    } else {
        lastscenario =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18)) == (12)) as i32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18)) == (13)) {
            return;
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))[(scenario) as usize]
        .Choices[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize])
        == (0))
    {
        return;
    }
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_1)),
            (ThemeType_THEME_MAP1 as i32),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct_2(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12)) = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct_2(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)),
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
        )
    });
    (unsafe {
        BlitListClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_3)))
    });
    greyearth = (unsafe {
        Open_Animation_36(
            c"GREYERTH.WSA".as_ptr(),
            std::ptr::null_mut(),
            0,
            (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                as WSAOpenType),
            localpalette.as_mut_ptr(),
        )
    });
    greyearth2 = (unsafe {
        Open_Animation_36(
            c"E-BWTOCL.WSA".as_ptr(),
            std::ptr::null_mut(),
            0,
            (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                as WSAOpenType),
            grey2palette,
        )
    });
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        anim = (unsafe {
            Open_Animation_36(
                c"HEARTH_E.WSA".as_ptr(),
                std::ptr::null_mut(),
                0,
                (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                    as WSAOpenType),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_14)),
            )
        });
        progress = (unsafe {
            Open_Animation_36(
                if (lastscenario != 0) {
                    c"HBOSNIA.WSA".as_ptr()
                } else {
                    c"EUROPE.WSA".as_ptr()
                },
                std::ptr::null_mut(),
                0,
                (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                    as WSAOpenType),
                progresspalette,
            )
        });
    } else {
        anim = (unsafe {
            Open_Animation_36(
                c"HEARTH_A.WSA".as_ptr(),
                std::ptr::null_mut(),
                0,
                (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                    as WSAOpenType),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_14)),
            )
        });
        progress = (unsafe {
            Open_Animation_36(
                if (lastscenario != 0) {
                    c"HSAFRICA.WSA".as_ptr()
                } else {
                    c"AFRICA.WSA".as_ptr()
                },
                std::ptr::null_mut(),
                0,
                (((WSAOpenType_WSA_OPEN_FROM_MEM as i32) | (WSAOpenType_WSA_OPEN_TO_PAGE as i32))
                    as WSAOpenType),
                progresspalette,
            )
        });
    }
    let mut appear1: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"APPEAR1.AUD".as_ptr()) });
    let mut sfx4: *const ::libc::c_void = (unsafe { MixFileClass::Retrieve(c"SFX4.AUD".as_ptr()) });
    let mut text2: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"TEXT2.AUD".as_ptr()) });
    let mut target1: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"TARGET1.AUD".as_ptr()) });
    let mut target2: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"TARGET2.AUD".as_ptr()) });
    let mut newtarg1: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"NEWTARG1.AUD".as_ptr()) });
    let mut beepy2: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY2.AUD".as_ptr()) });
    let mut beepy3: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY3.AUD".as_ptr()) });
    let mut beepy6: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY6.AUD".as_ptr()) });
    let mut world2: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"WORLD2.AUD".as_ptr()) });
    let mut country1: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"COUNTRY1.AUD".as_ptr()) });
    let mut scold1: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve(c"SCOLD1.AUD".as_ptr()) });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
        )
    });
    (unsafe {
        MouseClass::Erase_Mouse(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_0))),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_8))
                as *mut GraphicBufferClass),
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_10)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_14));
    (unsafe {
        Increase_Palette_Luminance_37(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_38(c"MAP1.PAL".as_ptr()) });
    (unsafe {
        Animate_Frame_39(
            greyearth,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            0,
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9))
                as *mut GraphicBufferClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            0,
            0,
        )
    });
    (unsafe {
        GraphicViewPortClass::Put_Pixel(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            237,
            92,
            (ColorType_TBLACK as i32),
        )
    });
    (unsafe {
        GraphicViewPortClass::Put_Pixel(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            237,
            93,
            (ColorType_TBLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            c"MAP1.PAL".as_ptr(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) =
        localpalette.as_mut_ptr();
    (unsafe {
        Increase_Palette_Luminance_37(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_38(c"MAP_LOCL.PAL".as_ptr()) });
    (unsafe {
        Play_Sample_42(
            appear1,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    110,
                )
            }),
        )
    });
    (unsafe { Fade_Palette_To_43(localpalette.as_mut_ptr(), ((60) / (4)), Some(Call_Back_44)) });
    let mut i: i32 = 0_i32;
    i = 1;
    'loop_: while ((i) < (unsafe { Get_Animation_Frame_Count_45(greyearth) })) {
        'for_body: {
            (unsafe { Call_Back_Delay_46(4) });
            (unsafe {
                Animate_Frame_39(
                    greyearth,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                    i,
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe { Close_Animation_47(greyearth) });
    (unsafe { Write_Interpolation_Palette_48(c"MAP_LOCL.PAL".as_ptr()) });
    (unsafe { Call_Back_Delay_46(4) });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
        )
    });
    (unsafe {
        Animate_Frame_39(
            greyearth2,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            0,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) = grey2palette;
    (unsafe {
        Increase_Palette_Luminance_37(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_38(c"MAP_GRY2.PAL".as_ptr()) });
    (unsafe { Wait_Vert_Blank_49() });
    (unsafe { Set_Palette_35(grey2palette) });
    (unsafe {
        GraphicViewPortClass::Blit_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
        )
    });
    (unsafe { Call_Back_Delay_46(4) });
    i = 1;
    'loop_: while ((i) < (unsafe { Get_Animation_Frame_Count_45(greyearth2) })) {
        'for_body: {
            (unsafe {
                Animate_Frame_39(
                    greyearth2,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                    i,
                )
            });
            (unsafe { Call_Back_Delay_46(4) });
        }
        i.postfix_inc();
    }
    (unsafe { Close_Animation_47(greyearth2) });
    (unsafe { Write_Interpolation_Palette_48(c"MAP_GRY2.PAL".as_ptr()) });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
        )
    });
    (unsafe {
        Animate_Frame_39(
            anim,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            std::ptr::null(),
        )
    });
    (unsafe { Stop_Speaking_50() });
    'loop_: while ((unsafe {
        CDTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_4)),
        )
    }) != 0)
        || ((unsafe { Is_Speaking_51() }) != 0)
    {
        (unsafe { Call_Back_44() });
    }
    (unsafe {
        GraphicViewPortClass::Blit_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            std::ptr::null(),
        )
    });
    (unsafe {
        Play_Sample_42(
            sfx4,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    130,
                )
            }),
        )
    });
    (unsafe {
        Play_Sample_42(
            text2,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    let mut frame: i32 = 1;
    'loop_: while ((frame) < (unsafe { Get_Animation_Frame_Count_45(anim) })) {
        if (((((frame) == (16)) || ((frame) == (33))) || ((frame) == (44))) || ((frame) == (70)))
            || ((frame) == (73))
        {
            (unsafe {
                Play_Sample_42(
                    text2,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            90,
                        )
                    }),
                )
            });
        }
        if ((frame) == (21)) || ((frame) == (27)) {
            (unsafe {
                Play_Sample_42(
                    target1,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            90,
                        )
                    }),
                )
            });
        }
        if (((frame) == (45)) || ((frame) == (47))) || ((frame) == (49)) {
            (unsafe {
                Play_Sample_42(
                    beepy6,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            90,
                        )
                    }),
                )
            });
        }
        if ((frame) == (51)) {
            (unsafe {
                Play_Sample_42(
                    world2,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            90,
                        )
                    }),
                )
            });
        }
        if ((frame) == (70)) || ((frame) == (72)) {
            (unsafe {
                Play_Sample_42(
                    beepy2,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            90,
                        )
                    }),
                )
            });
        }
        if ((frame) == (74)) {
            (unsafe {
                Play_Sample_42(
                    target2,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Sound(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                            110,
                        )
                    }),
                )
            });
        }
        'switch: {
            match { frame } {
                __v if __v == 1 => {
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(742) }),
                                0,
                                10,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                __v if __v == 16 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(742) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_BLACK as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 17 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(742) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_TBLACK as i32),
                        )
                    });
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                c"ANALYZING".as_ptr(),
                                0,
                                10,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                __v if __v == 33 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(743) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_BLACK as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 34 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(743) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_TBLACK as i32),
                        )
                    });
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(744) }),
                                0,
                                10,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                __v if __v == 44 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(744) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_BLACK as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 45 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(744) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_TBLACK as i32),
                        )
                    });
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(745) }),
                                0,
                                10,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                __v if __v == 70 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(745) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_BLACK as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 71 => {
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TextPrintBuffer_12,
                            ))),
                            0,
                            ((2) * (10)),
                            ((2) * (unsafe {
                                String_Pixel_Width_54((unsafe { Text_String_53(745) }))
                            })),
                            ((2) * ((10) + (12))),
                            (ColorType_TBLACK as i32),
                        )
                    });
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(746) }),
                                0,
                                10,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                __v if __v == 74 => {
                    (unsafe {
                        Alloc_Object_52({
                            let __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(747) }),
                                0,
                                22,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _othergreenpal_31))
                                    .as_ptr(),
                            );
                            __p
                        })
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe {
            Animate_Frame_39(
                anim,
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                frame.postfix_inc(),
            )
        });
        (unsafe { Call_Back_Delay_46(3) });
    }
    (unsafe {
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
            0,
            ((2) * (10)),
            ((2) * (unsafe { String_Pixel_Width_54((unsafe { Text_String_53(746) })) })),
            ((2) * ((10) + (24))),
            (ColorType_BLACK as i32),
        )
    });
    (unsafe { Call_Back_Delay_46(1) });
    (unsafe {
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
            0,
            ((2) * (10)),
            ((2) * (unsafe { String_Pixel_Width_54((unsafe { Text_String_53(746) })) })),
            ((2) * ((10) + (24))),
            (ColorType_TBLACK as i32),
        )
    });
    (unsafe { Call_Back_Delay_46(1) });
    (unsafe { Close_Animation_47(anim) });
    (unsafe { KeyboardClass::Clear() });
    (unsafe {
        BlitListClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_3)))
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            0,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) = progresspalette;
    (unsafe {
        Increase_Palette_Luminance_37(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_38(c"MAP_PROG.PAL".as_ptr()) });
    let mut europe: *mut GraphicBufferClass = {
        let __p: *mut GraphicBufferClass = Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
        GraphicBufferClass::construct_3(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                )
            }),
            ((0) as GBC_Enum),
        );
        __p
    };
    (unsafe {
        GraphicViewPortClass::Blit_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut (*europe),
        )
    });
    let mut startframe: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
        [(scenario) as usize]
        .Start[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize];
    if (startframe != 0) {
        (unsafe {
            Animate_Frame_39(
                progress,
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                startframe,
            )
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            )
        });
    }
    (unsafe { Set_Palette_35(progresspalette) });
    (unsafe { Call_Back_Delay_46(45) });
    let mut xcoord: i32 = (if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        0
    } else {
        204
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut backpage,
            xcoord,
            1,
            0,
            0,
            ((20) * (6)),
            8,
        )
    });
    (unsafe {
        Play_Sample_42(
            text2,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        (unsafe {
            Alloc_Object_55({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_1(
                    __p,
                    500,
                    0,
                    2,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
                );
                __p
            })
        });
    } else {
        (unsafe {
            Alloc_Object_55({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_1(
                    __p,
                    501,
                    xcoord,
                    2,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
                );
                __p
            })
        });
    }
    (unsafe { Call_Back_Delay_46(60) });
    (unsafe {
        Play_Sample_42(
            country1,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            ((startframe) + (1)),
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9))
                as *mut GraphicBufferClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            1,
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            &raw mut backpage,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            0,
            0,
            xcoord,
            1,
            ((20) * (6)),
            8,
        )
    });
    (unsafe { Call_Back_Delay_46(85) });
    (unsafe {
        let _x1: i32 = xcoord;
        let _x2: i32 = ((xcoord) + ((6) * (16)));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            _x1,
            0,
            _x2,
            8,
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        let _x1: i32 = ((2) * (xcoord));
        let _x2: i32 = ((2) * ((xcoord) + ((6) * (16))));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
            _x1,
            0,
            _x2,
            ((2) * (8)),
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            std::ptr::null(),
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            &mut backpage,
            xcoord,
            1,
            0,
            0,
            ((20) * (6)),
            8,
        )
    });
    if !(lastscenario != 0) {
        (unsafe {
            Play_Sample_42(
                text2,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                        90,
                    )
                }),
            )
        });
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                Alloc_Object_55({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_1(
                        __p,
                        501,
                        0,
                        12,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
                    );
                    __p
                })
            });
        } else {
            (unsafe {
                Alloc_Object_55({
                    let __p: *mut ScorePrintClass =
                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                    ScorePrintClass::construct_1(
                        __p,
                        500,
                        xcoord,
                        12,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
                    );
                    __p
                })
            });
        }
        (unsafe { Call_Back_Delay_46(65) });
    }
    (unsafe {
        Play_Sample_42(
            country1,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            ((startframe) + (2)),
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9))
                as *mut GraphicBufferClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            1,
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            &raw mut backpage,
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            0,
            0,
            xcoord,
            11,
            ((20) * (6)),
            8,
        )
    });
    if !(lastscenario != 0) {
        (unsafe { Call_Back_Delay_46(85) });
    }
    (unsafe {
        let _x1: i32 = xcoord;
        let _x2: i32 = ((xcoord) + ((6) * (16)));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            _x1,
            12,
            _x2,
            20,
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        let _x1: i32 = ((2) * (xcoord));
        let _x2: i32 = ((2) * ((xcoord) + ((6) * (16))));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
            _x1,
            ((2) * (12)),
            _x2,
            ((2) * (20)),
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            std::ptr::null(),
        )
    });
    startframe = (*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
        [(scenario) as usize]
        .ContAnim[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize];
    (unsafe {
        Play_Sample_42(
            text2,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Alloc_Object_55({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_1(
                __p,
                502,
                0,
                160,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Call_Back_Delay_46(20) });
    (unsafe {
        Alloc_Object_55({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_1(
                __p,
                503,
                0,
                170,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Call_Back_Delay_46(50) });
    if (lastscenario != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_8)),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            BlitListClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_3)),
            )
        });
        (unsafe {
            Bit_It_In_Scale_40(
                0,
                0,
                320,
                200,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9))
                    as *mut GraphicBufferClass),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                0,
                0,
            )
        });
    }
    if (lastscenario != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_15));
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe { Read_Interpolation_Palette_38(c"LASTSCNG.PAL".as_ptr()) });
            (unsafe {
                Interpolate_2X_Scale_41(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicBufferClass),
                    c"LASTSCNG.PAL".as_ptr(),
                )
            });
        } else {
            (unsafe { Read_Interpolation_Palette_38(c"LASTSCNB.PAL".as_ptr()) });
            (unsafe {
                Interpolate_2X_Scale_41(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicBufferClass),
                    c"LASTSCNB.PAL".as_ptr(),
                )
            });
        }
    }
    let mut q: i32 = 0;
    frame = 0;
    'loop_: while ((frame)
        < (if ((lastscenario) != 0) {
            ((unsafe { Get_Animation_Frame_Count_45(progress) }) - (4))
        } else {
            13
        }))
    {
        'for_body: {
            if !(frame != 0) {
                (unsafe {
                    Play_Sample_42(
                        beepy3,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_2,
                                )),
                                90,
                            )
                        }),
                    )
                });
            }
            if ((frame) == (2)) {
                (unsafe {
                    Play_Sample_42(
                        beepy3,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_2,
                                )),
                                90,
                            )
                        }),
                    )
                });
            }
            if ((frame) == (6)) {
                (unsafe {
                    Play_Sample_42(
                        newtarg1,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_2,
                                )),
                                90,
                            )
                        }),
                    )
                });
            }
            if (lastscenario != 0) {
                switch!(match frame {
                    __v if __v == 23 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                Alloc_Object_52({
                                    let __p: *mut MultiStagePrintClass =
                                        Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                                    MultiStagePrintClass::construct(
                                        __p,
                                        (unsafe { Text_String_53(748) }),
                                        0,
                                        10,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _othergreenpal_31,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                        } else {
                            (unsafe {
                                Alloc_Object_52({
                                    let __p: *mut MultiStagePrintClass =
                                        Box::leak(Box::new(<MultiStagePrintClass>::zero_init()));
                                    MultiStagePrintClass::construct(
                                        __p,
                                        (unsafe { Text_String_53(748) }),
                                        210,
                                        10,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _othergreenpal_31,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                        }
                    }
                    __v if __v == 35 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_12,
                                    ))),
                                    0,
                                    ((2) * (10)),
                                    ((2) * (unsafe {
                                        String_Pixel_Width_54((unsafe { Text_String_53(748) }))
                                    })),
                                    ((2) * ((10) + (12))),
                                    (ColorType_BLACK as i32),
                                )
                            });
                        } else {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_12,
                                    ))),
                                    ((2) * (210)),
                                    ((2) * (10)),
                                    ((2) * ((210)
                                        + (unsafe {
                                            String_Pixel_Width_54((unsafe { Text_String_53(748) }))
                                        }))),
                                    ((2) * ((10) + (12))),
                                    (ColorType_BLACK as i32),
                                )
                            });
                        }
                        break;
                    }
                    __v if __v == 36 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_12,
                                    ))),
                                    0,
                                    ((2) * (10)),
                                    ((2) * (unsafe {
                                        String_Pixel_Width_54((unsafe { Text_String_53(748) }))
                                    })),
                                    ((2) * ((10) + (12))),
                                    (ColorType_TBLACK as i32),
                                )
                            });
                        } else {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TextPrintBuffer_12,
                                    ))),
                                    ((2) * (210)),
                                    ((2) * (10)),
                                    ((2) * ((210)
                                        + (unsafe {
                                            String_Pixel_Width_54((unsafe { Text_String_53(748) }))
                                        }))),
                                    ((2) * ((10) + (12))),
                                    (ColorType_TBLACK as i32),
                                )
                            });
                        }
                        break;
                    }
                    _ => {}
                });
            }
            (unsafe {
                Animate_Frame_39(
                    progress,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                    ((startframe) + (frame)),
                )
            });
            (unsafe { Call_Back_Delay_46(6) });
            if ((!(lastscenario != 0)) && ((frame) == (4))) && ((q) < (4)) {
                frame = 2;
                q.postfix_inc();
            }
        }
        frame.postfix_inc();
    }
    let mut selection: i32 = 0;
    let mut color: i32 = 0;
    (unsafe {
        Play_Sample_42(
            beepy6,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    if !(lastscenario != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_BLACK as i32),
            )
        });
    }
    (unsafe {
        Interpolate_2X_Scale_41(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                as *mut GraphicBufferClass),
            std::ptr::null(),
        )
    });
    let mut done: i32 = 0;
    let mut framecounter: i32 = 0;
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        (unsafe {
            let _src: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9));
            let _dest: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9));
            Load_Uncompress_56(
                {
                    let mut __v: CCFileClass = <CCFileClass>::zero_init();
                    CCFileClass::construct(
                        &raw mut __v,
                        if (lastscenario != 0) {
                            c"CLICK_EB.CPS".as_ptr()
                        } else {
                            c"CLICK_E.CPS".as_ptr()
                        },
                    );
                    __v
                },
                _src,
                _dest,
            )
        });
    } else {
        (unsafe {
            let _src: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9));
            let _dest: *mut GraphicBufferClass =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9));
            Load_Uncompress_56(
                {
                    let mut __v: CCFileClass = <CCFileClass>::zero_init();
                    CCFileClass::construct(
                        &raw mut __v,
                        if (lastscenario != 0) {
                            c"CLICK_SA.CPS".as_ptr()
                        } else {
                            c"CLICK_A.CPS".as_ptr()
                        },
                    );
                    __v
                },
                _src,
                _dest,
            )
        });
        if (lastscenario != 0) {
            attackxcoord = 200;
        }
    }
    (unsafe {
        Play_Sample_42(
            text2,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Alloc_Object_55({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_1(
                __p,
                504,
                attackxcoord,
                160,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Cycle_Call_Back_Delay_57(16, progresspalette) });
    (unsafe {
        Alloc_Object_55({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_1(
                __p,
                505,
                attackxcoord,
                170,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_30)).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Cycle_Call_Back_Delay_57(24, progresspalette) });
    'loop_: while ((unsafe { Get_Mouse_State_58() }) > (0)) {
        (unsafe { Show_Mouse_59() });
    }
    (unsafe { KeyboardClass::Clear() });
    'loop_: while !(done != 0) {
        (unsafe { Cycle_Call_Back_Delay_57(1, progresspalette) });
        if ((unsafe { KeyboardClass::Check() }) != 0) {
            if (((unsafe { KeyboardClass::Get() }) & (4351)) == (4097)) {
                selection = 0;
                'loop_: while ((selection)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
                        [(scenario) as usize]
                        .Choices
                        [(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize]))
                {
                    'for_body: {
                        color = (unsafe {
                            GraphicViewPortClass::Get_Pixel(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_9,
                                )),
                                ((unsafe { Get_Mouse_X_60() }) / (2)),
                                ((unsafe { Get_Mouse_Y_61() }) / (2)),
                            )
                        });
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
                            [(scenario) as usize]
                            .CountryColor[(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ScenDir_19,
                        )) as usize][(selection) as usize])
                            == (160))
                        {
                            if ((color) == (128)) || ((color) == (129)) {
                                color = 160;
                            }
                        }
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
                            [(scenario) as usize]
                            .CountryColor[(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ScenDir_19,
                        )) as usize][(selection) as usize])
                            == (color))
                        {
                            (unsafe {
                                Play_Sample_42(
                                    world2,
                                    255,
                                    (unsafe {
                                        OptionsClass::Normalize_Sound(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Options_2,
                                            )),
                                            90,
                                        )
                                    }),
                                )
                            });
                            done = 1;
                            break 'loop_;
                        } else {
                            (unsafe {
                                Play_Sample_42(
                                    scold1,
                                    255,
                                    (unsafe {
                                        OptionsClass::Normalize_Sound(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Options_2,
                                            )),
                                            90,
                                        )
                                    }),
                                )
                            });
                        }
                    }
                    selection.postfix_inc();
                }
            }
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_20)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))[(scenario) as usize]
            .CountryVariant[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize]
            [(selection) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))[(scenario) as usize]
            .CountryDir[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize]
            [(selection) as usize];
    if !(lastscenario != 0) {
        (unsafe { Close_Animation_47(progress) });
        let mut countryshape: *const ::libc::c_void = (unsafe {
            MixFileClass::Retrieve(
                (*if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                    (&c"COUNTRYE.SHP" as *const [libc::c_char; 13])
                } else {
                    (&c"COUNTRYA.SHP" as *const [libc::c_char; 13])
                })
                .as_ptr(),
            )
        });
        (unsafe { Hide_Mouse_62() });
        (unsafe {
            let _x1: i32 = attackxcoord;
            let _x2: i32 = ((attackxcoord) + ((17) * (6)));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                _x1,
                160,
                _x2,
                178,
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            let _x1: i32 = ((2) * (attackxcoord));
            let _x2: i32 = ((2) * ((attackxcoord) + ((17) * (6))));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
                _x1,
                ((2) * (160)),
                _x2,
                ((2) * (178)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            Set_Logic_Page_63(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)))
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                &raw mut (*europe),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            )
        });
        let mut shape: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CountryArray_24))
            [(scenario) as usize]
            .CountryShape[(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as usize]
            [(selection) as usize];
        let mut xyindex: i32 = ((shape)
            + (if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                0
            } else {
                18
            }));
        (unsafe {
            let _x: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryx_28))[(xyindex) as usize];
            let _y: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryy_29))[(xyindex) as usize];
            CC_Draw_Shape_64(countryshape, shape, _x, _y, 0, ((16) | (32)), 0, 0)
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                std::ptr::null(),
            )
        });
        {
            let mut __tmp_0: CCFileClass = <CCFileClass>::zero_init();
            (unsafe {
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct(&raw mut __tmp_0, c"DARK_E.PAL".as_ptr());
                        &mut __tmp_0
                    }),
                    (localpalette.as_mut_ptr() as *mut ::libc::c_void),
                    768,
                )
            })
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) =
            localpalette.as_mut_ptr();
        (unsafe { Increase_Palette_Luminance_37(localpalette.as_mut_ptr(), 30, 30, 30, 63) });
        (unsafe { Read_Interpolation_Palette_38(c"MAP_LOC2.PAL".as_ptr()) });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                c"MAP_LOC2.PAL".as_ptr(),
            )
        });
        (unsafe {
            Fade_Palette_To_43(localpalette.as_mut_ptr(), ((60) / (4)), Some(Call_Back_44))
        });
        countryshape = std::ptr::null();
        (unsafe {
            let _xpos: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryx_28))[(xyindex) as usize];
            let _ypos: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryy_29))[(xyindex) as usize];
            Print_Statistics_65(((color) & (127)), _xpos, _ypos)
        });
    } else {
        {
            let mut __tmp_1: CCFileClass = <CCFileClass>::zero_init();
            (unsafe {
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct(
                            &raw mut __tmp_1,
                            if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                                c"DARK_B.PAL".as_ptr()
                            } else {
                                c"DARK_SA.PAL".as_ptr()
                            },
                        );
                        &mut __tmp_1
                    }),
                    (localpalette.as_mut_ptr() as *mut ::libc::c_void),
                    768,
                )
            })
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_17)) = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_16)) =
            localpalette.as_mut_ptr();
        (unsafe { Increase_Palette_Luminance_37(localpalette.as_mut_ptr(), 30, 30, 30, 63) });
        (unsafe { Read_Interpolation_Palette_38(c"MAP_LOC3.PAL".as_ptr()) });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                c"MAP_LOC3.PAL".as_ptr(),
            )
        });
        (unsafe { Set_Palette_35(localpalette.as_mut_ptr()) });
        (unsafe { Hide_Mouse_62() });
        (unsafe {
            let _x1: i32 = attackxcoord;
            let _x2: i32 = ((attackxcoord) + ((17) * (6)));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                _x1,
                160,
                _x2,
                199,
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            let _x1: i32 = ((2) * (attackxcoord));
            let _x2: i32 = ((2) * ((attackxcoord) + ((17) * (6))));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12))),
                _x1,
                ((2) * (160)),
                _x2,
                ((2) * (199)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11)),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicBufferClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _handle: *mut ::libc::c_void = progress;
            let _frame: i32 = ((unsafe { Get_Animation_Frame_Count_45(progress) }) - (1));
            Animate_Frame_39(
                _handle,
                &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                _frame,
            )
        });
        (unsafe { Set_Palette_35(localpalette.as_mut_ptr()) });
        (unsafe { Close_Animation_47(progress) });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PseudoSeenBuff_11))),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)),
            )
        });
        (unsafe {
            Print_Statistics_65(
                20,
                160,
                if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                    0
                } else {
                    160
                },
            )
        });
    }
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_1)),
            (ThemeType_THEME_NONE as i32),
        )
    });
    (unsafe {
        Fade_Palette_To_43(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_13)),
            ((60) / (4)),
            None,
        )
    });
    {
        let __p = europe;
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = progresspalette;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = grey2palette;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12));
        if !__p.is_null() {
            DestructibleUnsafe::destroy(__p);
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TextPrintBuffer_12)) = std::ptr::null_mut();
    (unsafe {
        BlitListClass::Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitList_3)))
    });
}
static mut _countryx_28: std::cell::LazyCell<[i32; 35]> = std::cell::LazyCell::new(|| unsafe {
    [
        195, 217, 115, 167, 244, 97, 130, 142, 171, 170, 139, 158, 180, 207, 177, 213, 201, 198,
        69, 82, 105, 119, 184, 149, 187, 130, 153, 124, 162, 144, 145, 164, 166, 200, 201,
    ]
});
static mut _countryy_29: std::cell::LazyCell<[i32; 35]> = std::cell::LazyCell::new(|| unsafe {
    [
        35, 57, 82, 75, 93, 111, 108, 91, 100, 111, 120, 136, 136, 117, 158, 143, 167, 21, 45, 80,
        75, 76, 31, 64, 69, 89, 88, 106, 115, 139, 168, 164, 183, 123, 154,
    ]
});
static mut _greenpal_30: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (65 as libc::c_char),
            (66 as libc::c_char),
            (67 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
        ]
    });
static mut _othergreenpal_31: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (33 as libc::c_char),
            (34 as libc::c_char),
            (35 as libc::c_char),
            (36 as libc::c_char),
            (37 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
            (38 as libc::c_char),
        ]
    });
static mut _regpal_32: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (5 as libc::c_char),
            (6 as libc::c_char),
            (7 as libc::c_char),
            (8 as libc::c_char),
            (9 as libc::c_char),
            (10 as libc::c_char),
            (11 as libc::c_char),
            (12 as libc::c_char),
            (13 as libc::c_char),
            (14 as libc::c_char),
            (15 as libc::c_char),
        ]
    });
pub unsafe fn Print_Statistics_65(mut country: i32, mut xpos: i32, mut ypos: i32) {
    let mut index: i32 = 0_i32;
    let mut newx: i32 = 0_i32;
    let mut oldfont: *mut ::libc::c_void = std::ptr::null_mut();
    oldfont =
        (unsafe { Set_Font_33((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_22))) });
    xpos = if ((xpos) > (128)) { 8 } else { 136 };
    ypos = if ((ypos) > (100)) { 8 } else { ((104) - (6)) };
    if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_5))).Class).House as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            Alloc_Object_55({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_1(
                    __p,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryname_68))
                        [((*std::cell::LazyCell::force_mut(&mut *&raw mut GDIStats_25))
                            [(country) as usize]
                            .nameindex) as usize],
                    xpos,
                    ypos,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_72)).as_ptr(),
                );
                __p
            })
        });
        (unsafe {
            Call_Back_Delay_46(
                (((libc::strlen(
                    (unsafe {
                        Text_String_53(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryname_68))
                                [((*std::cell::LazyCell::force_mut(&mut *&raw mut GDIStats_25))
                                    [(country) as usize]
                                    .nameindex) as usize],
                        )
                    }),
                ))
                .wrapping_mul(3_usize)) as i32),
            )
        });
        ypos += 16;
        index = 0;
        'loop_: while ((index) < (7)) {
            'for_body: {
                (unsafe {
                    Alloc_Object_55({
                        let __p: *mut ScorePrintClass =
                            Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                        ScorePrintClass::construct_1(
                            __p,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _gdistatnames_66))
                                [(index) as usize],
                            xpos,
                            ypos,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_72)).as_ptr(),
                        );
                        __p
                    })
                });
                (unsafe {
                    Call_Back_Delay_46(
                        ((libc::strlen(
                            (unsafe {
                                Text_String_53(
                                    (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _gdistatnames_66,
                                    ))[(index) as usize])
                                        + (3)),
                                )
                            }),
                        )) as i32),
                    )
                });
                newx = (((xpos as usize).wrapping_add((6_usize).wrapping_mul(libc::strlen(
                    (unsafe {
                        Text_String_53(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _gdistatnames_66))
                                [(index) as usize],
                        )
                    }),
                )))) as i32);
                'switch: {
                    match { index } {
                        __v if __v == 0 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GDIStats_25,
                                        ))[(country) as usize]
                                            .pop,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 1 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GDIStats_25,
                                        ))[(country) as usize]
                                            .area,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 2 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GDIStats_25,
                                        ))[(country) as usize]
                                            .capital,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 3 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _govtnames_69,
                                        ))
                                            [((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GDIStats_25,
                                            ))[(country) as usize]
                                                .govt)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 4 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GDIStats_25,
                                        ))[(country) as usize]
                                            .gdp,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 5 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GDIStats_25,
                                        ))[(country) as usize]
                                            .conflict,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 6 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _armynames_70,
                                        ))
                                            [((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GDIStats_25,
                                            ))[(country) as usize]
                                                .military)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                ypos += 8;
            }
            index.postfix_inc();
        }
    } else {
        if ((country) > (30)) {
            country = 15;
        } else {
            if ((country) >= (15)) {
                country.postfix_inc();
            }
        }
        country.postfix_inc();
        (unsafe {
            Alloc_Object_55({
                let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                ScorePrintClass::construct_1(
                    __p,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryname_68))
                        [((*std::cell::LazyCell::force_mut(&mut *&raw mut NodStats_26))
                            [(country) as usize]
                            .nameindex) as usize],
                    xpos,
                    ypos,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_72)).as_ptr(),
                );
                __p
            })
        });
        (unsafe {
            Call_Back_Delay_46(
                (((libc::strlen(
                    (unsafe {
                        Text_String_53(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _countryname_68))
                                [((*std::cell::LazyCell::force_mut(&mut *&raw mut NodStats_26))
                                    [(country) as usize]
                                    .nameindex) as usize],
                        )
                    }),
                ))
                .wrapping_mul(3_usize)) as i32),
            )
        });
        ypos += 16;
        index = 0;
        'loop_: while ((index) < (9)) {
            'for_body: {
                (unsafe {
                    Alloc_Object_55({
                        let __p: *mut ScorePrintClass =
                            Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                        ScorePrintClass::construct_1(
                            __p,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _nodstatnames_67))
                                [(index) as usize],
                            xpos,
                            ypos,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_72)).as_ptr(),
                        );
                        __p
                    })
                });
                (unsafe {
                    Call_Back_Delay_46(
                        ((libc::strlen(
                            (unsafe {
                                Text_String_53(
                                    (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _nodstatnames_67,
                                    ))[(index) as usize])
                                        + (3)),
                                )
                            }),
                        )) as i32),
                    )
                });
                newx = (((xpos as usize).wrapping_add((6_usize).wrapping_mul(libc::strlen(
                    (unsafe {
                        Text_String_53(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _nodstatnames_67))
                                [(index) as usize],
                        )
                    }),
                )))) as i32);
                'switch: {
                    match { index } {
                        __v if __v == 0 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NodStats_26,
                                        ))[(country) as usize]
                                            .pop,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 1 => {
                            (unsafe {
                                sprintf_74(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _deststr_73))
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut NodStats_26,
                                    ))[(country) as usize]
                                        .expendable)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _deststr_73,
                                        ))
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 2 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NodStats_26,
                                        ))[(country) as usize]
                                            .capital,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 3 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _govtnames_69,
                                        ))
                                            [((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut NodStats_26,
                                            ))[(country) as usize]
                                                .govt)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 4 => {
                            (unsafe {
                                sprintf_74(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _deststr_73))
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut NodStats_26,
                                    ))[(country) as usize]
                                        .corruptible)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _deststr_73,
                                        ))
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 5 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NodStats_26,
                                        ))[(country) as usize]
                                            .worth,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 6 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut NodStats_26,
                                        ))[(country) as usize]
                                            .conflict,
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 7 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _military_71,
                                        ))
                                            [((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut NodStats_26,
                                            ))[(country) as usize]
                                                .military)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 8 => {
                            (unsafe {
                                sprintf_74(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _deststr_73))
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut NodStats_26,
                                    ))[(country) as usize]
                                        .probability)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(<ScorePrintClass>::zero_init()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _deststr_73,
                                        ))
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _greenpal_72,
                                        ))
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                ypos += 8;
            }
            index.postfix_inc();
        }
    }
    (unsafe {
        Alloc_Object_55({
            let __p: *mut ScorePrintClass = Box::leak(Box::new(<ScorePrintClass>::zero_init()));
            ScorePrintClass::construct_1(
                __p,
                576,
                ((160) - ((17) * (3))),
                ((193) - (6)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _greenpal_72)).as_ptr(),
            );
            __p
        })
    });
    let mut done: i32 = 0;
    'loop_: while !(done != 0) {
        done = 1;
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < (8)) {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))
                        [(x) as usize])
                        .is_null()
                    {
                        done = 0;
                        (unsafe { Call_Back_Delay_46(1) });
                    }
                }
                x.postfix_inc();
            }
        }
    }
    (unsafe { KeyboardClass::Clear() });
    'loop_: while ((unsafe { KeyboardClass::Check() }) != 0) {
        (unsafe { KeyboardClass::Clear() });
    }
    'loop_: while (!((unsafe { KeyboardClass::Check() }) != 0))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_21)) != 0))
    {
        (unsafe { Call_Back_Delay_46(1) });
    }
    (unsafe { KeyboardClass::Clear() });
    (unsafe { Set_Font_33(oldfont) });
}
static mut _gdistatnames_66: std::cell::LazyCell<[i32; 7]> =
    std::cell::LazyCell::new(|| unsafe { [506, 507, 508, 509, 510, 511, 512] });
static mut _nodstatnames_67: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [506, 513, 508, 509, 514, 515, 511, 516, 517] });
static mut _countryname_68: std::cell::LazyCell<[i32; 35]> = std::cell::LazyCell::new(|| unsafe {
    [
        518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 528, 529, 530, 531, 532, 533, 534, 535,
        536, 537, 538, 539, 540, 541, 542, 543, 544, 545, 546, 547, 548, 549, 550, 551, 552,
    ]
});
static mut _govtnames_69: std::cell::LazyCell<[i32; 12]> = std::cell::LazyCell::new(|| unsafe {
    [553, 554, 555, 556, 557, 558, 559, 560, 561, 562, 563, 564]
});
static mut _armynames_70: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [565, 566, 567, 568, 569, 570] });
static mut _military_71: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [571, 572, 573, 574, 575] });
static mut _greenpal_72: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (65 as libc::c_char),
            (66 as libc::c_char),
            (67 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
            (68 as libc::c_char),
        ]
    });
static mut _deststr_73: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 16] });
pub unsafe fn Cycle_Call_Back_Delay_57(mut time: i32, mut pal: *mut u8) {
    let mut r: u8 = 0_u8;
    let mut g: u8 = 0_u8;
    let mut b: u8 = 0_u8;
    let mut i: i32 = 0_i32;
    'loop_: while (time.postfix_dec() != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_75)) =
            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_75)).prefix_inc()) & (3));
        if !(((*std::cell::LazyCell::force_mut(&mut *&raw mut _counter_75)) & (3)) != 0) {
            r = (*pal.offset((((249) * (3)) + (0)) as isize));
            g = (*pal.offset((((249) * (3)) + (1)) as isize));
            b = (*pal.offset((((249) * (3)) + (2)) as isize));
            i = 249;
            'loop_: while ((i) < (254)) {
                'for_body: {
                    (*pal.offset((((i) * (3)) + (0)) as isize)) =
                        (*pal.offset(((((i) + (1)) * (3)) + (0)) as isize));
                    (*pal.offset((((i) * (3)) + (1)) as isize)) =
                        (*pal.offset(((((i) + (1)) * (3)) + (1)) as isize));
                    (*pal.offset((((i) * (3)) + (2)) as isize)) =
                        (*pal.offset(((((i) + (1)) * (3)) + (2)) as isize));
                }
                i.postfix_inc();
            }
            (*pal.offset((((254) * (3)) + (0)) as isize)) = r;
            (*pal.offset((((254) * (3)) + (1)) as isize)) = g;
            (*pal.offset((((254) * (3)) + (2)) as isize)) = b;
            (unsafe { Set_Palette_35(pal) });
        }
        (unsafe { Call_Back_Delay_46(1) });
    }
}
static mut _counter_75: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn LowMedHiStr_76(mut percentage: i32) -> i32 {
    if ((percentage) < (30)) {
        return (577);
    }
    if ((percentage) < (70)) {
        return (578);
    }
    return (579);
}
pub unsafe fn Bit_It_In_Scale_40(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut src: *mut GraphicBufferClass,
    mut dest: *mut GraphicBufferClass,
    mut _a6: *mut GraphicViewPortClass,
    mut delay: i32,
    mut dagger: i32,
) {
    let mut xindex: *mut i16 = std::ptr::null_mut();
    let mut yindex: *mut i16 = std::ptr::null_mut();
    let mut n: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut m: i32 = 0_i32;
    let mut j1: i32 = 0_i32;
    let mut ScaleBuffer: [i16; 520] = [0_i16; 520];
    xindex = ScaleBuffer.as_mut_ptr();
    yindex = xindex.offset((320) as isize);
    i = 0;
    'loop_: while ((i) < (w)) {
        'for_body: {
            (*xindex.offset((i) as isize)) = (i as i16);
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (h)) {
        'for_body: {
            (*yindex.offset((i) as isize)) = (i as i16);
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (w)) {
        'for_body: {
            k = (unsafe { IRandom_77(0, ((w) - (1))) });
            m = i;
            n = ((*xindex.offset((k) as isize)) as i32);
            (*xindex.offset((k) as isize)) = (*xindex.offset((m) as isize));
            (*xindex.offset((m) as isize)) = (n as i16);
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (h)) {
        'for_body: {
            k = (unsafe { IRandom_77(0, ((h) - (1))) });
            m = i;
            n = ((*yindex.offset((k) as isize)) as i32);
            (*yindex.offset((k) as isize)) = (*yindex.offset((m) as isize));
            (*yindex.offset((m) as isize)) = (n as i16);
        }
        i.postfix_inc();
    }
    j = 0;
    'loop_: while ((j) < (h)) {
        'for_body: {
            j1 = j;
            if (((j) & (1)) != 0) {
                i = delay;
                let mut __do_while = true;
                'loop_: while __do_while || (i.postfix_dec() != 0) {
                    __do_while = false;
                    (unsafe { Call_Back_Delay_46(if (i != 0) { 1 } else { 0 }) });
                }
            } else {
                (unsafe { Call_Back_44() });
            }
            if ((unsafe { GraphicViewPortClass::Lock(&raw mut (*src)) }) != 0)
                && ((unsafe { GraphicViewPortClass::Lock(&raw mut (*dest)) }) != 0)
            {
                i = 0;
                'loop_: while ((i) < (w)) {
                    'for_body: {
                        k = ((x) + ((*xindex.offset((i) as isize)) as i32));
                        m = ((y) + ((*yindex.offset((j1) as isize)) as i32));
                        j1.postfix_inc();
                        if ((j1) >= (h)) {
                            j1 = 0;
                        }
                        (unsafe {
                            let _x: i32 = k;
                            let _y: i32 = m;
                            let _color: u8 = (unsafe { Buffer_Get_Pixel_78(src, k, m) });
                            Buffer_Put_Pixel_79(dest, _x, _y, _color)
                        });
                    }
                    i.postfix_inc();
                }
                if (dagger != 0) {
                    {
                        let mut q: i32 = j;
                        'loop_: while ((q) >= (0)) {
                            'for_body: {
                                (unsafe {
                                    let _x: i32 = ((160) - ((j) - (q)));
                                    let _y: i32 = q;
                                    let _color: u8 = (unsafe {
                                        let _x: i32 = ((160) - ((j) - (q)));
                                        let _y: i32 = q;
                                        Buffer_Get_Pixel_78(src, _x, _y)
                                    });
                                    Buffer_Put_Pixel_79(dest, _x, _y, _color)
                                });
                                (unsafe {
                                    let _x: i32 = ((160) + ((j) - (q)));
                                    let _y: i32 = q;
                                    let _color: u8 = (unsafe {
                                        let _x: i32 = ((160) + ((j) - (q)));
                                        let _y: i32 = q;
                                        Buffer_Get_Pixel_78(src, _x, _y)
                                    });
                                    Buffer_Put_Pixel_79(dest, _x, _y, _color)
                                });
                            }
                            q.postfix_dec();
                        }
                    }
                }
            }
            (unsafe { GraphicViewPortClass::Unlock(&raw mut (*src)) });
            (unsafe { GraphicViewPortClass::Unlock(&raw mut (*dest)) });
        }
        j.postfix_inc();
    }
}
pub unsafe fn Bit_It_In_80(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut src: *mut GraphicBufferClass,
    mut dest: *mut GraphicBufferClass,
    mut delay: i32,
    mut dagger: i32,
) {
    (unsafe { Bit_It_In_Scale_40(x, y, w, h, src, dest, std::ptr::null_mut(), delay, dagger) });
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl GraphicViewPortClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_81)).postfix_inc(),
        );
        (unsafe { CNC_Ensure_82(this) });
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(640);
        (&raw mut (*this).Height).write(400);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_81)).postfix_inc(),
        );
        (unsafe { CNC_Ensure_82(this) });
    }
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {}
    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
    ) {
    }
    pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {}
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        if !(name).is_null() {
            (unsafe { strncpy_83((*this).Name.as_mut_ptr(), name, 63_usize) });
        }
        (*this).Name[(63) as usize] = (0 as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_GOOD);
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PlayerType_84))
                as *mut HouseTypeClass),
        );
    }
}
impl ScorePrintClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: i32,
        mut x: i32,
        mut y: i32,
        mut pal: *const libc::c_char,
    ) {
        (&raw mut (*this).Kind).write(0);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).Text).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as libc::c_char);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut pal: *const libc::c_char,
    ) {
        (&raw mut (*this).Kind).write(1);
        (&raw mut (*this).TextId).write(0);
        (&raw mut (*this).Text).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as libc::c_char);
        if !(text).is_null() {
            (unsafe { strncpy_83((*this).Text.as_mut_ptr(), text, 63_usize) });
        }
        (*this).Text[(63) as usize] = (0 as libc::c_char);
    }
}
impl MultiStagePrintClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut pal: *const libc::c_char,
    ) {
        (&raw mut (*this).Text).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as libc::c_char);
        if !(text).is_null() {
            (unsafe { strncpy_83((*this).Text.as_mut_ptr(), text, 63_usize) });
        }
        (*this).Text[(63) as usize] = (0 as libc::c_char);
    }
}
pub static mut CNC_Record_85: std::cell::LazyCell<CNC_MapselTD_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_MapselTD_Record>::default() });
pub static mut CNC_NextBufferId_81: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_Hash_86(mut text: *const libc::c_char) -> i32 {
    let mut hash: u32 = 5381_u32;
    if !(!(text).is_null()) {
        return 0;
    }
    'loop_: while ((*text) != 0) {
        hash = ((hash).wrapping_mul(33_u32)).wrapping_add((((*text) as u8) as u32));
        text.postfix_inc();
    }
    return (((hash) & (2147483647_u32)) as i32);
}
pub unsafe fn CNC_PalHash_87(mut pal: *const u8, mut bytes: i32) -> i32 {
    let mut hash: u32 = 0_u32;
    let mut i: i32 = 0_i32;
    if !(!(pal).is_null()) {
        return 0;
    }
    if ((pal) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_13)).cast_const())) {
        return 1001;
    }
    if ((pal) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_14)).cast_const())) {
        return 1002;
    }
    if ((pal) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_15)).cast_const()))
    {
        return 1003;
    };
    return 1009;
}
pub unsafe fn CNC_Rec_88(
    mut code: i32,
    mut a: i32,
    mut b: i32,
    mut c: i32,
    mut d: i32,
    mut e: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85)).EventsCount) < (8192)) {
        let mut ev: *mut CNC_MapselTD_Event =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85)).Events
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85)).EventsCount)
                    as usize] as *mut CNC_MapselTD_Event);
        (*ev).Code = code;
        (*ev).A = a;
        (*ev).B = b;
        (*ev).C = c;
        (*ev).D = d;
        (*ev).E = e;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            .EventsCount
            .postfix_inc();
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            .Overflow
            .postfix_inc();
    }
}
pub unsafe fn CNC_Ensure_82(mut page: *mut GraphicViewPortClass) {
    if !(!((*page).Pixels).is_null()) {
        if (((*page).Width) <= (0)) {
            (*page).Width = 640;
        }
        if (((*page).Height) <= (0)) {
            (*page).Height = 400;
        }
        (*page).Pixels = Box::leak(
            (0..((((*page).Width) * ((*page).Height)) as usize))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        );
        {
            let mut __tmp_0 = { ((*page).Pixels as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((((*page).Width) * ((*page).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl GraphicViewPortClass {}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_DeleteBuffer as i32),
                _a,
                _b,
                _c,
                0,
                0,
            )
        });
        {
            let __p = (*this).Pixels;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
        (*this).Pixels = std::ptr::null_mut();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Pixel(this: *mut Self, mut x: i32, mut y: i32) -> i32 {
        (unsafe { CNC_Ensure_82(this) });
        if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*this).Width))) || ((y) >= ((*this).Height)) {
            return 0;
        }
        return ((*(*this)
            .Pixels
            .offset((((y) * ((*this).Width)) + (x)) as isize)) as i32);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (unsafe { CNC_Ensure_82(this) });
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_PutPixel as i32),
                (*this).CNC_ID,
                x,
                y,
                color,
                0,
            )
        });
        if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*this).Width))) || ((y) >= ((*this).Height)) {
            return;
        }
        (*(*this)
            .Pixels
            .offset((((y) * ((*this).Width)) + (x)) as isize)) = (color as u8);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { CNC_Ensure_82(this) });
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_FillRect as i32),
                (*this).CNC_ID,
                x1,
                y1,
                x2,
                y2,
            )
        });
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_PutPixel as i32),
                color,
                0,
                0,
                0,
                0,
            )
        });
        if ((x2) < (x1)) {
            let mut t: i32 = x1;
            x1 = x2;
            x2 = t;
        }
        if ((y2) < (y1)) {
            let mut t: i32 = y1;
            y1 = y2;
            y2 = t;
        }
        if ((x1) < (0)) {
            x1 = 0;
        }
        if ((y1) < (0)) {
            y1 = 0;
        }
        if ((x2) >= ((*this).Width)) {
            x2 = (((*this).Width) - (1));
        }
        if ((y2) >= ((*this).Height)) {
            y2 = (((*this).Height) - (1));
        }
        y = y1;
        'loop_: while ((y) <= (y2)) {
            'for_body: {
                x = x1;
                'loop_: while ((x) <= (x2)) {
                    'for_body: {
                        (*(*this)
                            .Pixels
                            .offset((((y) * ((*this).Width)) + (x)) as isize)) = (color as u8);
                    }
                    x.postfix_inc();
                }
            }
            y.postfix_inc();
        }
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe { CNC_Ensure_82(this) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_88((CNC_MapselTD_EventCode_EV_Clear as i32), _a, _b, _c, 0, 0)
        });
        {
            let mut __tmp_1 = { ((*this).Pixels as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..((((*this).Width) * ((*this).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit_9(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { CNC_Ensure_82(this) });
        (unsafe { CNC_Ensure_82((dest)) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*dest).CNC_ID;
            CNC_Rec_88((CNC_MapselTD_EventCode_EV_Blit as i32), _a, _b, sx, sy, dx)
        });
        (unsafe { CNC_Rec_88((CNC_MapselTD_EventCode_EV_BlitWhole as i32), dy, w, h, 0, 0) });
        y = 0;
        'loop_: while ((y) < (h)) {
            'for_body: {
                let mut yy: i32 = ((sy) + (y));
                let mut dy2: i32 = ((dy) + (y));
                if ((((yy) < (0)) || ((dy2) < (0))) || ((yy) >= ((*this).Height)))
                    || ((dy2) >= ((*dest).Height))
                {
                    break 'for_body;
                }
                x = 0;
                'loop_: while ((x) < (w)) {
                    'for_body: {
                        let mut xx: i32 = ((sx) + (x));
                        let mut dx2: i32 = ((dx) + (x));
                        if ((((xx) < (0)) || ((dx2) < (0))) || ((xx) >= ((*this).Width)))
                            || ((dx2) >= ((*dest).Width))
                        {
                            break 'for_body;
                        }
                        (*(*dest)
                            .Pixels
                            .offset((((dy2) * ((*dest).Width)) + (dx2)) as isize)) = (*(*this)
                            .Pixels
                            .offset((((yy) * ((*this).Width)) + (xx)) as isize));
                    }
                    x.postfix_inc();
                }
            }
            y.postfix_inc();
        }
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit_10(this: *mut Self, dest: *mut GraphicViewPortClass) {
        let mut w: i32 = if (((*this).Width) < ((*dest).Width)) {
            (*this).Width
        } else {
            (*dest).Width
        };
        let mut h: i32 = if (((*this).Height) < ((*dest).Height)) {
            (*this).Height
        } else {
            (*dest).Height
        };
        (unsafe { GraphicViewPortClass::Blit_9(this, dest, 0, 0, 0, 0, w, h) });
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        (unsafe { CNC_Ensure_82(this) });
        return 1;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {}
}
pub unsafe fn Buffer_Get_Pixel_78(mut page: *mut GraphicBufferClass, mut x: i32, mut y: i32) -> u8 {
    if !(!(page).is_null()) {
        return 0_u8;
    }
    return ((unsafe { GraphicViewPortClass::Get_Pixel(&raw mut (*page), x, y) }) as u8);
}
pub unsafe fn Buffer_Put_Pixel_79(
    mut page: *mut GraphicBufferClass,
    mut x: i32,
    mut y: i32,
    mut color: u8,
) {
    if !(!(page).is_null()) {
        return;
    }
    (unsafe { CNC_Ensure_82(page) });
    if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*page).Width))) || ((y) >= ((*page).Height)) {
        return;
    }
    (*(*page)
        .Pixels
        .offset((((y) * ((*page).Width)) + (x)) as isize)) = color;
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_FileRead as i32),
                (unsafe { CNC_Hash_86(((*this).Name.as_mut_ptr()).cast_const()) }),
                size,
                0,
                0,
                0,
            )
        });
        if (!(buffer).is_null()) && ((size) > (0)) {
            {
                let byte_0 = buffer as *mut u8;
                for offset in 0..(size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                buffer
            };
        }
    }
}
pub static mut CNC_MixNames_89: std::cell::LazyCell<[[libc::c_char; 64]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 64]; 32] });
pub static mut CNC_MixCount_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixCount_90))) {
            'for_body: {
                if ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixNames_89))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    name,
                )) == (0))
                {
                    (unsafe {
                        CNC_Rec_88(
                            (CNC_MapselTD_EventCode_EV_Retrieve as i32),
                            i,
                            (unsafe { CNC_Hash_86(name) }),
                            0,
                            0,
                            0,
                        )
                    });
                    return ((((i) + (1)) as usize) as *const ::libc::c_void);
                }
            }
            i.postfix_inc();
        }
        i = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixCount_90));
        if ((i) < (32)) {
            (unsafe {
                strncpy_83(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixNames_89))[(i) as usize]
                        .as_mut_ptr(),
                    name,
                    63_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixNames_89))[(i) as usize]
                [(63) as usize] = (0 as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixCount_90)).postfix_inc();
        }
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_Retrieve as i32),
                i,
                (unsafe { CNC_Hash_86(name) }),
                0,
                0,
                0,
            )
        });
        return ((((i) + (1)) as usize) as *const ::libc::c_void);
    }
}
pub static mut CNC_Keys_91: std::cell::LazyCell<[i32; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 256] });
pub static mut CNC_KeyHead_92: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_KeyCount_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_PendingKey_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_ArmAfterClears_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut CNC_ArmedKey_96: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_ClearsSeen_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl KeyboardClass {
    pub unsafe fn Clear() {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_KeyboardClear as i32),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)),
                0,
                0,
                0,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            .KeyboardClears
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClearsSeen_97)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmAfterClears_95)) >= (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClearsSeen_97))
                >= (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmAfterClears_95)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmedKey_96));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmAfterClears_95)) = -1_i32;
        }
    }
}
impl KeyboardClass {
    pub unsafe fn Check() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            .KeyboardChecks
            .postfix_inc();
        return if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)) != (0))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)) > (0)))
        {
            1
        } else {
            0
        };
    }
}
impl KeyboardClass {
    pub unsafe fn Get() -> i32 {
        let mut key: i32 = 0_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            .KeyboardGets
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)) != (0)) {
            key = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)) = 0;
            return key;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)) <= (0)) {
            return 0;
        }
        key = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Keys_91))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92)) + (1)) & (255));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)).postfix_dec();
        return key;
    }
}
pub static mut CNC_MouseObject_98: std::cell::LazyCell<MouseClass> =
    std::cell::LazyCell::new(|| unsafe { <MouseClass>::default() });
pub static mut WWMouse_0: std::cell::LazyCell<*mut MouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseObject_98))
            as *mut MouseClass)
    });
impl MouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass, mut forced: i32) {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_EraseMouse as i32),
                if !(page).is_null() {
                    (*page).CNC_ID
                } else {
                    -1_i32
                },
                forced,
                0,
                0,
                0,
            )
        });
    }
}
pub static mut Theme_1: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: i32) {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_QueueSong as i32),
                theme,
                0,
                0,
                0,
                0,
            )
        });
    }
}
pub static mut Options_2: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| unsafe { <OptionsClass>::default() });
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *mut Self, mut volume: i32) -> i32 {
        (unsafe {
            let _a: i32 = volume;
            let _b: i32 = volume;
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_NormalizeSound as i32),
                _a,
                _b,
                0,
                0,
                0,
            )
        });
        return volume;
    }
}
pub static mut BlitList_3: std::cell::LazyCell<BlitListClass> =
    std::cell::LazyCell::new(|| unsafe { <BlitListClass>::default() });
impl BlitListClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_BlitListClear as i32),
                0,
                0,
                0,
                0,
                0,
            )
        });
    }
}
pub static mut CNC_Countdown_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CountDownTimer_4: std::cell::LazyCell<CDTimerClass> =
    std::cell::LazyCell::new(|| unsafe { <CDTimerClass>::default() });
impl CDTimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99));
    }
}
impl CDTimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99)) = value;
    }
}
pub static mut CNC_PlayerType_84: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CNC_Player_100: std::cell::LazyCell<HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PlayerPtr_5: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Player_100))
            as *mut HouseClass)
    });
impl ScorePrintClass {}
impl ScorePrintClass {}
impl MultiStagePrintClass {}
pub static mut ScoreObjs_6: std::cell::LazyCell<[*mut ::libc::c_void; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 8] });
pub unsafe fn Alloc_Object_55(mut object: *mut ScorePrintClass) -> *mut ::libc::c_void {
    let mut slot: i32 = 0_i32;
    (unsafe {
        let _a: i32 = (*object).Kind;
        let _b: i32 = (*object).TextId;
        let _c: i32 = (*object).X;
        let _d: i32 = (*object).Y;
        let _e: i32 = if (((*object).Kind) == (1)) {
            (unsafe { CNC_Hash_86(((*object).Text.as_mut_ptr()).cast_const()) })
        } else {
            (unsafe { CNC_PalHash_87(((*object).Pal as *const u8), 16) })
        };
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_AllocScore as i32),
            _a,
            _b,
            _c,
            _d,
            _e,
        )
    });
    slot = 0;
    'loop_: while ((slot) < (8)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(slot) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(slot) as usize] =
                    (object as *mut ::libc::c_void);
                break 'loop_;
            }
        }
        slot.postfix_inc();
    }
    return (object as *mut ::libc::c_void);
}
pub unsafe fn Alloc_Object_52(mut object: *mut MultiStagePrintClass) -> *mut ::libc::c_void {
    (unsafe {
        let _a: i32 = (unsafe { CNC_Hash_86(((*object).Text.as_mut_ptr()).cast_const()) });
        let _b: i32 = (*object).X;
        let _c: i32 = (*object).Y;
        let _d: i32 = (unsafe { CNC_PalHash_87(((*object).Pal as *const u8), 16) });
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_AllocMulti as i32),
            _a,
            _b,
            _c,
            _d,
            0,
        )
    });
    return (object as *mut ::libc::c_void);
}
pub static mut SeenBuff_7: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut SeenBuff_7,
                ))
            });
            __static
        }
    });
pub static mut HidPage_8: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut HidPage_8,
                ))
            });
            __static
        }
    });
pub static mut SysMemPage_9: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut SysMemPage_9,
                ))
            });
            __static
        }
    });
pub static mut HiddenPage_10: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut HiddenPage_10,
                ))
            });
            __static
        }
    });
pub static mut PseudoSeenBuff_11: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TextPrintBuffer_12: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CNC_BlackPal_101: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut CNC_GamePal_102: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut CNC_CurPal_103: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut BlackPalette_13: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BlackPal_101)).as_mut_ptr()
    });
pub static mut Palette_14: std::cell::LazyCell<*mut u8> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_GamePal_102)).as_mut_ptr()
});
pub static mut CurrentPalette_15: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_CurPal_103)).as_mut_ptr()
    });
pub static mut InterpolationPalette_16: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut InterpolationPaletteChanged_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Scenario_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScenDir_19: std::cell::LazyCell<ScenarioDirType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioDirType_SCEN_DIR_EAST });
pub static mut ScenVar_20: std::cell::LazyCell<ScenarioVarType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioVarType_SCEN_VAR_NONE });
pub static mut ControlQ_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScoreFontPtr_22: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (1_usize as *mut ::libc::c_void) });
pub unsafe fn Set_Font_33(mut font: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut code: i32 = 0;
    if ((font) == (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreFontPtr_22))) {
        code = 1;
    } else if ((font) == (2_usize as *mut ::libc::c_void)) {
        code = 2;
    }
    (unsafe { CNC_Rec_88((CNC_MapselTD_EventCode_EV_SetFont as i32), code, 0, 0, 0, 0) });
    return (((if ((code) == (1)) { 2 } else { 1 }) as usize) as *mut ::libc::c_void);
}
pub unsafe fn Set_Font_Palette_34(mut pal: *const libc::c_char) {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_SetFontPalette as i32),
            (unsafe { CNC_PalHash_87((pal as *const u8), 16) }),
            0,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn Set_Palette_35(mut pal: *mut u8) {
    let mut which: i32 = 0;
    if ((pal) == (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_13))) {
        which = 1;
    } else if ((pal) == (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_14))) {
        which = 2;
    } else if ((pal) == (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_15))) {
        which = 3;
    }
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_SetPalette as i32),
            (unsafe { CNC_PalHash_87((pal).cast_const(), 768) }),
            which,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn Increase_Palette_Luminance_37(
    mut pal: *mut u8,
    mut r: i32,
    mut g: i32,
    mut b: i32,
    mut lum: i32,
) {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_IncreaseLum as i32),
            (unsafe { CNC_PalHash_87((pal).cast_const(), 768) }),
            r,
            g,
            b,
            lum,
        )
    });
}
pub unsafe fn Read_Interpolation_Palette_38(mut name: *const libc::c_char) {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_ReadInterpPal as i32),
            (unsafe { CNC_Hash_86(name) }),
            0,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn Write_Interpolation_Palette_48(mut name: *const libc::c_char) {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_WriteInterpPal as i32),
            (unsafe { CNC_Hash_86(name) }),
            0,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn Interpolate_2X_Scale_41(
    mut src: *mut GraphicBufferClass,
    mut dest: *mut GraphicViewPortClass,
    mut palname: *const libc::c_char,
) {
    (unsafe {
        let _a: i32 = if !(src).is_null() {
            (*src).CNC_ID
        } else {
            -1_i32
        };
        let _b: i32 = if !(dest).is_null() {
            (*dest).CNC_ID
        } else {
            -1_i32
        };
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_Interp2X as i32),
            _a,
            _b,
            (unsafe { CNC_Hash_86(palname) }),
            0,
            0,
        )
    });
}
pub unsafe fn Fade_Palette_To_43(
    mut pal: *mut u8,
    mut time: i32,
    mut callback: Option<unsafe fn()>,
) {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_FadePalette as i32),
            (unsafe { CNC_PalHash_87((pal).cast_const(), 768) }),
            time,
            if !(callback).is_none() { 1 } else { 0 },
            0,
            0,
        )
    });
}
pub unsafe fn Text_String_53(mut id: i32) -> *const libc::c_char {
    (unsafe {
        sprintf_74(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_104)).as_mut_ptr(),
            c"T%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_104)).as_mut_ptr())
        .cast_const();
}
static mut buffer_104: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn String_Pixel_Width_54(mut text: *const libc::c_char) -> i32 {
    return (((libc::strlen(text)) as i32) * (6));
}
pub unsafe fn Call_Back_44() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
        .CallbackCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99)) > (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99)).postfix_dec();
    }
}
pub unsafe fn Call_Back_Delay_46(mut time: i32) {
    let mut slot: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
        .DelayCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85)).DelayTotal += time;
    slot = 0;
    'loop_: while ((slot) < (8)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(slot) as usize])
                .is_null()
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(slot) as usize] =
                    std::ptr::null_mut();
                break 'loop_;
            }
        }
        slot.postfix_inc();
    }
}
pub static mut CNC_RngState_105: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 12345_u32 });
pub unsafe fn IRandom_77(mut lo: i32, mut hi: i32) -> i32 {
    let mut range: u32 = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RngState_105)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RngState_105))
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    if ((hi) <= (lo)) {
        return lo;
    }
    range = ((((hi) - (lo)) + (1)) as u32);
    return ((lo)
        + (((((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RngState_105)) >> (16))
            & (32767_u32))
            .wrapping_rem(range)) as i32));
}
pub unsafe fn Wait_Vert_Blank_49() {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_WaitVertBlank as i32),
            0,
            0,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn Hide_Mouse_62() {
    (unsafe { CNC_Rec_88((CNC_MapselTD_EventCode_EV_HideMouse as i32), 0, 0, 0, 0, 0) });
}
pub static mut CNC_MouseX_106: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseY_107: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseState_108: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Show_Mouse_59() {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_ShowMouse as i32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108)),
            0,
            0,
            0,
            0,
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108)) > (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108)).postfix_dec();
    }
}
pub unsafe fn Get_Mouse_X_60() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_106));
}
pub unsafe fn Get_Mouse_Y_61() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_107));
}
pub unsafe fn Get_Mouse_State_58() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
        .MouseStateCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108));
}
pub unsafe fn Play_Sample_42(
    mut sample: *const ::libc::c_void,
    mut volume: i32,
    mut priority: i32,
) {
    let mut id: i32 = if !(sample).is_null() {
        (((sample as usize) as i32) - (1))
    } else {
        -1_i32
    };
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_PlaySample as i32),
            id,
            volume,
            priority,
            0,
            0,
        )
    });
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
pub struct CNC_AnimRec {
    pub Name: [libc::c_char; 64],
    pub Frames: i32,
}
impl Default for CNC_AnimRec {
    fn default() -> Self {
        unsafe {
            CNC_AnimRec {
                Name: [(0 as libc::c_char); 64],
                Frames: 0_i32,
            }
        }
    }
}
pub static mut CNC_Anims_109: std::cell::LazyCell<[CNC_AnimRec; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<CNC_AnimRec>::default(); 16] });
pub static mut CNC_AnimCount_110: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_AnimFramesFor_111(mut name: *const libc::c_char) -> i32 {
    if (!(libc::strstr(name, c"GREYERTH".as_ptr()) as *const libc::c_char).is_null())
        || (!(libc::strstr(name, c"E-BWTOCL".as_ptr()) as *const libc::c_char).is_null())
    {
        return 3;
    }
    if !(libc::strstr(name, c"HEARTH".as_ptr()) as *const libc::c_char).is_null() {
        return 80;
    }
    return 40;
}
pub unsafe fn Open_Animation_36(
    mut name: *const libc::c_char,
    mut buffer: *mut libc::c_char,
    mut size: i32,
    mut flags: WSAOpenType,
    mut pal: *mut u8,
) -> *mut ::libc::c_void {
    let mut index: i32 = 0_i32;
    index = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AnimCount_110));
    if ((index) < (16)) {
        (unsafe {
            strncpy_83(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Anims_109))[(index) as usize]
                    .Name
                    .as_mut_ptr(),
                name,
                63_usize,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Anims_109))[(index) as usize].Name
            [(63) as usize] = (0 as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Anims_109))[(index) as usize].Frames =
            (unsafe { CNC_AnimFramesFor_111(name) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AnimCount_110)).postfix_inc();
    }
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_OpenAnim as i32),
            index,
            (unsafe { CNC_Hash_86(name) }),
            (flags as i32),
            (unsafe { CNC_PalHash_87((pal).cast_const(), 768) }),
            0,
        )
    });
    return ((((index) + (1)) as usize) as *mut ::libc::c_void);
}
pub unsafe fn Get_Animation_Frame_Count_45(mut handle: *mut ::libc::c_void) -> i32 {
    let mut index: i32 = if !(handle).is_null() {
        (((handle as usize) as i32) - (1))
    } else {
        -1_i32
    };
    if ((index) < (0))
        || ((index) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AnimCount_110)))
    {
        return 0;
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Anims_109))[(index) as usize]
        .Frames;
}
pub unsafe fn Animate_Frame_39(
    mut handle: *mut ::libc::c_void,
    page: *mut GraphicBufferClass,
    mut frame: i32,
) {
    let mut index: i32 = if !(handle).is_null() {
        (((handle as usize) as i32) - (1))
    } else {
        -1_i32
    };
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_AnimateFrame as i32),
            index,
            (*page).CNC_ID,
            frame,
            0,
            0,
        )
    });
}
pub unsafe fn Close_Animation_47(mut handle: *mut ::libc::c_void) {
    let mut index: i32 = if !(handle).is_null() {
        (((handle as usize) as i32) - (1))
    } else {
        -1_i32
    };
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_CloseAnim as i32),
            index,
            0,
            0,
            0,
            0,
        )
    });
}
pub static mut CNC_ClickPixX_112: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut CNC_ClickPixY_113: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut CNC_ClickPixColor_114: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 128 });
pub unsafe fn Load_Uncompress_56(
    mut file: CCFileClass,
    src: *mut GraphicBufferClass,
    dest: *mut GraphicBufferClass,
) {
    (unsafe {
        let _b: i32 = (*src).CNC_ID;
        let _c: i32 = (*dest).CNC_ID;
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_LoadUncompress as i32),
            (unsafe { CNC_Hash_86((file.Name.as_mut_ptr()).cast_const()) }),
            _b,
            _c,
            0,
            0,
        )
    });
    (unsafe { CNC_Ensure_82((dest)) });
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixX_112)) >= (0))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixY_113)) >= (0)))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixX_112)) < ((*dest).Width)))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixY_113)) < ((*dest).Height))
    {
        (*(*dest).Pixels.offset(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixY_113))
                * ((*dest).Width))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixX_112)))
                as isize,
        )) = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixColor_114)) as u8);
    }
}
pub unsafe fn CC_Draw_Shape_64(
    mut shape: *const ::libc::c_void,
    mut index: i32,
    mut x: i32,
    mut y: i32,
    mut window: i32,
    mut flags: i32,
    mut param1: i32,
    mut param2: i32,
) {
    let mut id: i32 = if !(shape).is_null() {
        (((shape as usize) as i32) - (1))
    } else {
        -1_i32
    };
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_CCDrawShape as i32),
            id,
            index,
            x,
            y,
            ((window) + ((flags) << (8))),
        )
    });
}
pub unsafe fn Set_Logic_Page_63(page: *mut GraphicBufferClass) -> *mut GraphicViewPortClass {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_SetLogicPage as i32),
            (*page).CNC_ID,
            0,
            0,
            0,
            0,
        )
    });
    return (page);
}
pub unsafe fn Is_Speaking_51() -> i32 {
    (unsafe { CNC_Rec_88((CNC_MapselTD_EventCode_EV_IsSpeaking as i32), 0, 0, 0, 0, 0) });
    return 0;
}
pub unsafe fn Stop_Speaking_50() {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_StopSpeaking as i32),
            0,
            0,
            0,
            0,
            0,
        )
    });
}
pub unsafe fn CNC_MapselTD_Record_Get_115() -> *const CNC_MapselTD_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
        as *mut CNC_MapselTD_Record)
        .cast_const();
}
pub unsafe fn CNC_MapselTD_Record_Reset_116() {
    let mut i: i32 = 0_i32;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            as *mut CNC_MapselTD_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_MapselTD_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_85))
            as *mut CNC_MapselTD_Record) as *mut ::libc::c_void)
    };
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreObjs_6))[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PendingKey_94)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmAfterClears_95)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmedKey_96)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClearsSeen_97)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_106)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_107)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RngState_105)) = 12345_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MixCount_90)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AnimCount_110)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixX_112)) = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixY_113)) = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixColor_114)) = 128;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_8)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_9)).CNC_ID = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_10)).CNC_ID = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_81)) = 4;
}
pub unsafe fn CNC_MapselTD_Set_House_117(mut house: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PlayerType_84)).House =
        ((house) as HousesType);
}
pub unsafe fn CNC_MapselTD_Set_Scenario_118(mut scenario: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_18)) = scenario;
}
pub unsafe fn CNC_MapselTD_Set_Scen_Dir_119(mut dir: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) = ((dir) as ScenarioDirType);
}
pub unsafe fn CNC_MapselTD_Set_Mouse_120(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_106)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_107)) = y;
}
pub unsafe fn CNC_MapselTD_Set_Mouse_State_121(mut state: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseState_108)) = state;
}
pub unsafe fn CNC_MapselTD_Arm_Click_After_Clears_122(mut clears: i32, mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmAfterClears_95)) = clears;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ArmedKey_96)) = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClearsSeen_97)) = 0;
}
pub unsafe fn CNC_MapselTD_Set_Control_Q_123(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ControlQ_21)) = value;
}
pub unsafe fn CNC_MapselTD_Set_Countdown_124(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Countdown_99)) = value;
}
pub unsafe fn CNC_MapselTD_Reset_Rng_125(mut seed: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RngState_105)) = seed;
}
pub unsafe fn CNC_MapselTD_Set_Click_Pixel_126(mut x: i32, mut y: i32, mut color: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixX_112)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixY_113)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ClickPixColor_114)) = color;
}
pub unsafe fn CNC_MapselTD_Push_Key_127(mut key: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)) < (256)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Keys_91))
            [(((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyHead_92))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)))
                & (255)) as usize] = key;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyCount_93)).postfix_inc();
    }
}
pub unsafe fn CNC_MapselTD_Scen_Dir_128() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_19)) as i32);
}
pub unsafe fn CNC_MapselTD_Scen_Var_129() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_20)) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CountryRemap_23);
    std::cell::LazyCell::force(&*&raw const CountryArray_24);
    std::cell::LazyCell::force(&*&raw const GDIStats_25);
    std::cell::LazyCell::force(&*&raw const NodStats_26);
    std::cell::LazyCell::force(&*&raw const CNC_Record_85);
    std::cell::LazyCell::force(&*&raw const CNC_NextBufferId_81);
    std::cell::LazyCell::force(&*&raw const CNC_MixNames_89);
    std::cell::LazyCell::force(&*&raw const CNC_MixCount_90);
    std::cell::LazyCell::force(&*&raw const CNC_Keys_91);
    std::cell::LazyCell::force(&*&raw const CNC_KeyHead_92);
    std::cell::LazyCell::force(&*&raw const CNC_KeyCount_93);
    std::cell::LazyCell::force(&*&raw const CNC_PendingKey_94);
    std::cell::LazyCell::force(&*&raw const CNC_ArmAfterClears_95);
    std::cell::LazyCell::force(&*&raw const CNC_ArmedKey_96);
    std::cell::LazyCell::force(&*&raw const CNC_ClearsSeen_97);
    std::cell::LazyCell::force(&*&raw const CNC_MouseObject_98);
    std::cell::LazyCell::force(&*&raw const WWMouse_0);
    std::cell::LazyCell::force(&*&raw const Theme_1);
    std::cell::LazyCell::force(&*&raw const Options_2);
    std::cell::LazyCell::force(&*&raw const BlitList_3);
    std::cell::LazyCell::force(&*&raw const CNC_Countdown_99);
    std::cell::LazyCell::force(&*&raw const CountDownTimer_4);
    std::cell::LazyCell::force(&*&raw const CNC_PlayerType_84);
    std::cell::LazyCell::force(&*&raw const CNC_Player_100);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_5);
    std::cell::LazyCell::force(&*&raw const ScoreObjs_6);
    std::cell::LazyCell::force(&*&raw const SeenBuff_7);
    std::cell::LazyCell::force(&*&raw const HidPage_8);
    std::cell::LazyCell::force(&*&raw const SysMemPage_9);
    std::cell::LazyCell::force(&*&raw const HiddenPage_10);
    std::cell::LazyCell::force(&*&raw const PseudoSeenBuff_11);
    std::cell::LazyCell::force(&*&raw const TextPrintBuffer_12);
    std::cell::LazyCell::force(&*&raw const CNC_BlackPal_101);
    std::cell::LazyCell::force(&*&raw const CNC_GamePal_102);
    std::cell::LazyCell::force(&*&raw const CNC_CurPal_103);
    std::cell::LazyCell::force(&*&raw const BlackPalette_13);
    std::cell::LazyCell::force(&*&raw const Palette_14);
    std::cell::LazyCell::force(&*&raw const CurrentPalette_15);
    std::cell::LazyCell::force(&*&raw const InterpolationPalette_16);
    std::cell::LazyCell::force(&*&raw const InterpolationPaletteChanged_17);
    std::cell::LazyCell::force(&*&raw const Scenario_18);
    std::cell::LazyCell::force(&*&raw const ScenDir_19);
    std::cell::LazyCell::force(&*&raw const ScenVar_20);
    std::cell::LazyCell::force(&*&raw const ControlQ_21);
    std::cell::LazyCell::force(&*&raw const ScoreFontPtr_22);
    std::cell::LazyCell::force(&*&raw const CNC_RngState_105);
    std::cell::LazyCell::force(&*&raw const CNC_MouseX_106);
    std::cell::LazyCell::force(&*&raw const CNC_MouseY_107);
    std::cell::LazyCell::force(&*&raw const CNC_MouseState_108);
    std::cell::LazyCell::force(&*&raw const CNC_Anims_109);
    std::cell::LazyCell::force(&*&raw const CNC_AnimCount_110);
    std::cell::LazyCell::force(&*&raw const CNC_ClickPixX_112);
    std::cell::LazyCell::force(&*&raw const CNC_ClickPixY_113);
    std::cell::LazyCell::force(&*&raw const CNC_ClickPixColor_114);
}
