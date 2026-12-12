use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone, Default)]
pub struct CNC_MapselTD_Event {
    pub Code: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BlitListClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScorePrintClass {
    pub Kind: i32,
    pub TextId: i32,
    pub Text: [c_char; 64],
    pub X: i32,
    pub Y: i32,
    pub Pal: *const c_char,
}
impl Default for ScorePrintClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MultiStagePrintClass {
    pub Text: [c_char; 64],
    pub X: i32,
    pub Y: i32,
    pub Pal: *const c_char,
}
impl Default for MultiStagePrintClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountryRemap_23_SyncCell<T>(T);
impl<T> std::ops::Deref for CountryRemap_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountryRemap_23_SyncCell<T> {}
unsafe impl<T> Send for CountryRemap_23_SyncCell<T> {}

unsafe fn __static_init_CountryRemap_23() -> CountryRemap_23_SyncCell<[u8; 256]> {
    CountryRemap_23_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static CountryRemap_23: std::sync::OnceLock<CountryRemap_23_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountryRemap_23_get() -> &'static [u8; 256] {
    &CountryRemap_23.get_or_init(|| unsafe { __static_init_CountryRemap_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountryRemap_23_get_mut() -> &'static mut [u8; 256] {
    let cell = CountryRemap_23.get_or_init(|| unsafe { __static_init_CountryRemap_23() });
    &mut (*(cell as *const CountryRemap_23_SyncCell<[u8; 256]> as *mut CountryRemap_23_SyncCell<[u8; 256]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct countrylist {
    pub Choices: [i32; 2],
    pub Start: [i32; 2],
    pub ContAnim: [i32; 2],
    pub CountryColor: [[i32; 3]; 2],
    pub CountryShape: [[i32; 3]; 2],
    pub CountryDir: [[ScenarioDirType; 3]; 2],
    pub CountryVariant: [[ScenarioVarType; 3]; 2],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountryArray_24_SyncCell<T>(T);
impl<T> std::ops::Deref for CountryArray_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountryArray_24_SyncCell<T> {}
unsafe impl<T> Send for CountryArray_24_SyncCell<T> {}

unsafe fn __static_init_CountryArray_24() -> CountryArray_24_SyncCell<[countrylist; 27]> {
    CountryArray_24_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static CountryArray_24: std::sync::OnceLock<CountryArray_24_SyncCell<[countrylist; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountryArray_24_get() -> &'static [countrylist; 27] {
    &CountryArray_24.get_or_init(|| unsafe { __static_init_CountryArray_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountryArray_24_get_mut() -> &'static mut [countrylist; 27] {
    let cell = CountryArray_24.get_or_init(|| unsafe { __static_init_CountryArray_24() });
    &mut (*(cell as *const CountryArray_24_SyncCell<[countrylist; 27]> as *mut CountryArray_24_SyncCell<[countrylist; 27]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GDIStats_25_SyncCell<T>(T);
impl<T> std::ops::Deref for GDIStats_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GDIStats_25_SyncCell<T> {}
unsafe impl<T> Send for GDIStats_25_SyncCell<T> {}

unsafe fn __static_init_GDIStats_25() -> GDIStats_25_SyncCell<[gdistats; 22]> {
    GDIStats_25_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static GDIStats_25: std::sync::OnceLock<GDIStats_25_SyncCell<[gdistats; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GDIStats_25_get() -> &'static [gdistats; 22] {
    &GDIStats_25.get_or_init(|| unsafe { __static_init_GDIStats_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GDIStats_25_get_mut() -> &'static mut [gdistats; 22] {
    let cell = GDIStats_25.get_or_init(|| unsafe { __static_init_GDIStats_25() });
    &mut (*(cell as *const GDIStats_25_SyncCell<[gdistats; 22]> as *mut GDIStats_25_SyncCell<[gdistats; 22]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NodStats_26_SyncCell<T>(T);
impl<T> std::ops::Deref for NodStats_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NodStats_26_SyncCell<T> {}
unsafe impl<T> Send for NodStats_26_SyncCell<T> {}

unsafe fn __static_init_NodStats_26() -> NodStats_26_SyncCell<[nodstats; 23]> {
    NodStats_26_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static NodStats_26: std::sync::OnceLock<NodStats_26_SyncCell<[nodstats; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NodStats_26_get() -> &'static [nodstats; 23] {
    &NodStats_26.get_or_init(|| unsafe { __static_init_NodStats_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NodStats_26_get_mut() -> &'static mut [nodstats; 23] {
    let cell = NodStats_26.get_or_init(|| unsafe { __static_init_NodStats_26() });
    &mut (*(cell as *const NodStats_26_SyncCell<[nodstats; 23]> as *mut NodStats_26_SyncCell<[nodstats; 23]>)).0
}
pub unsafe fn Map_Selection_27() {
    let mut anim: *mut c_void = std::ptr::null_mut();
    let mut progress: *mut c_void = std::ptr::null_mut();
    let mut oldfont: *mut c_void = std::ptr::null_mut();
    let mut greyearth: *mut c_void = std::ptr::null_mut();
    let mut greyearth2: *mut c_void = std::ptr::null_mut();
    let mut localpalette: [u8; 768] = [0_u8; 768];
    let mut scenario: i32 = 0_i32;
    let mut lastscenario: i32 = 0_i32;
    let mut house: i32 =
        ((*(*(*PlayerPtr_5_get_mut())).Class).House as i32);
    let mut attackxcoord: i32 = 0;
    let mut backpage: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut backpage, ((20) * (6)), 8);
    let mut grey2palette: *mut u8 =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    let mut progresspalette: *mut u8 =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (unsafe { KeyboardClass::Clear() });
    oldfont =
        (unsafe { Set_Font_33((*ScoreFontPtr_22_get_mut())) });
    (unsafe {
        Set_Font_Palette_34((*_regpal_32_get_mut()).as_ptr())
    });
    (unsafe { Set_Palette_35((*BlackPalette_13_get_mut())) });
    scenario = ((*Scenario_18_get_mut())
        + (if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            0
        } else {
            14
        }));
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        lastscenario =
            (((*Scenario_18_get_mut()) == (14)) as i32);
        if ((*Scenario_18_get_mut()) == (15)) {
            return;
        }
    } else {
        lastscenario =
            (((*Scenario_18_get_mut()) == (12)) as i32);
        if ((*Scenario_18_get_mut()) == (13)) {
            return;
        }
    }
    if (((*CountryArray_24_get_mut())[(scenario) as usize]
        .Choices[(*ScenDir_19_get_mut()) as usize])
        == (0))
    {
        return;
    }
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*Theme_1_get_mut()),
            (ThemeType_THEME_MAP1 as i32),
        )
    });
    (*PseudoSeenBuff_11_get_mut()) = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        GraphicBufferClass::construct_2(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    (*TextPrintBuffer_12_get_mut()) = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        GraphicBufferClass::construct_2(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    (&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    (&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        GraphicViewPortClass::Clear(
            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        BlitListClass::Clear(&raw mut (*BlitList_3_get_mut()))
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
                (*Palette_14_get_mut()),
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
                (*Palette_14_get_mut()),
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
    let mut appear1: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"APPEAR1.AUD".as_ptr()) });
    let mut sfx4: *const c_void = (unsafe { MixFileClass::Retrieve(c"SFX4.AUD".as_ptr()) });
    let mut text2: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"TEXT2.AUD".as_ptr()) });
    let mut target1: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"TARGET1.AUD".as_ptr()) });
    let mut target2: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"TARGET2.AUD".as_ptr()) });
    let mut newtarg1: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"NEWTARG1.AUD".as_ptr()) });
    let mut beepy2: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY2.AUD".as_ptr()) });
    let mut beepy3: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY3.AUD".as_ptr()) });
    let mut beepy6: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"BEEPY6.AUD".as_ptr()) });
    let mut world2: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"WORLD2.AUD".as_ptr()) });
    let mut country1: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"COUNTRY1.AUD".as_ptr()) });
    let mut scold1: *const c_void =
        (unsafe { MixFileClass::Retrieve(c"SCOLD1.AUD".as_ptr()) });
    (unsafe {
        GraphicViewPortClass::Clear(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        MouseClass::Erase_Mouse(
            &raw mut (*(*WWMouse_0_get_mut())),
            (&raw mut (*HidPage_8_get_mut())
                as *mut GraphicBufferClass),
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            (&raw mut (*HiddenPage_10_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (*InterpolationPaletteChanged_17_get_mut()) = 1;
    (*InterpolationPalette_16_get_mut()) =
        (*Palette_14_get_mut());
    (unsafe {
        Increase_Palette_Luminance_37(
            (*InterpolationPalette_16_get_mut()),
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
            &mut (*SysMemPage_9_get_mut()),
            0,
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*SysMemPage_9_get_mut())
                as *mut GraphicBufferClass),
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            0,
            0,
        )
    });
    (unsafe {
        GraphicViewPortClass::Put_Pixel(
            (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            237,
            92,
            (ColorType_TBLACK as i32),
        )
    });
    (unsafe {
        GraphicViewPortClass::Put_Pixel(
            (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            237,
            93,
            (ColorType_TBLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            c"MAP1.PAL".as_ptr(),
        )
    });
    (*InterpolationPaletteChanged_17_get_mut()) = 1;
    (*InterpolationPalette_16_get_mut()) =
        localpalette.as_mut_ptr();
    (unsafe {
        Increase_Palette_Luminance_37(
            (*InterpolationPalette_16_get_mut()),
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
                    &raw mut (*Options_2_get_mut()),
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
                    &mut (*(*PseudoSeenBuff_11_get_mut())),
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
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        Animate_Frame_39(
            greyearth2,
            &mut (*SysMemPage_9_get_mut()),
            0,
        )
    });
    (*InterpolationPaletteChanged_17_get_mut()) = 1;
    (*InterpolationPalette_16_get_mut()) = grey2palette;
    (unsafe {
        Increase_Palette_Luminance_37(
            (*InterpolationPalette_16_get_mut()),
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
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe { Call_Back_Delay_46(4) });
    i = 1;
    'loop_: while ((i) < (unsafe { Get_Animation_Frame_Count_45(greyearth2) })) {
        'for_body: {
            (unsafe {
                Animate_Frame_39(
                    greyearth2,
                    &mut (*(*PseudoSeenBuff_11_get_mut())),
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
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        Animate_Frame_39(
            anim,
            &mut (*SysMemPage_9_get_mut()),
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_10(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            std::ptr::null(),
        )
    });
    (unsafe { Stop_Speaking_50() });
    'loop_: while ((unsafe {
        CDTimerClass::Time(
            &raw mut (*CountDownTimer_4_get_mut()),
        )
    }) != 0)
        || ((unsafe { Is_Speaking_51() }) != 0)
    {
        (unsafe { Call_Back_44() });
    }
    (unsafe {
        GraphicViewPortClass::Blit_10(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            std::ptr::null(),
        )
    });
    (unsafe {
        Play_Sample_42(
            sfx4,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*Options_2_get_mut()),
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
                    &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            &raw mut (*Options_2_get_mut()),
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(742) }),
                                0,
                                10,
                                (*_othergreenpal_31_get_mut())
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                c"ANALYZING".as_ptr(),
                                0,
                                10,
                                (*_othergreenpal_31_get_mut())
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(744) }),
                                0,
                                10,
                                (*_othergreenpal_31_get_mut())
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(745) }),
                                0,
                                10,
                                (*_othergreenpal_31_get_mut())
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(746) }),
                                0,
                                10,
                                (*_othergreenpal_31_get_mut())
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
                            let mut __p: *mut MultiStagePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            MultiStagePrintClass::construct(
                                __p,
                                (unsafe { Text_String_53(747) }),
                                0,
                                22,
                                (*_othergreenpal_31_get_mut())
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
                &mut (*(*PseudoSeenBuff_11_get_mut())),
                frame.postfix_inc(),
            )
        });
        (unsafe { Call_Back_Delay_46(3) });
    }
    (unsafe {
        GraphicViewPortClass::Fill_Rect(
            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
        BlitListClass::Clear(&raw mut (*BlitList_3_get_mut()))
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*SysMemPage_9_get_mut()),
            0,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_10(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    (*InterpolationPaletteChanged_17_get_mut()) = 1;
    (*InterpolationPalette_16_get_mut()) = progresspalette;
    (unsafe {
        Increase_Palette_Luminance_37(
            (*InterpolationPalette_16_get_mut()),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe { Read_Interpolation_Palette_38(c"MAP_PROG.PAL".as_ptr()) });
    let mut europe: *mut GraphicBufferClass = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        GraphicBufferClass::construct_3(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                )
            }),
            ((0) as GBC_Enum),
        );
        __p
    };
    (unsafe {
        GraphicViewPortClass::Blit_10(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*europe) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    let mut startframe: i32 = (*CountryArray_24_get_mut())
        [(scenario) as usize]
        .Start[(*ScenDir_19_get_mut()) as usize];
    if (startframe != 0) {
        (unsafe {
            Animate_Frame_39(
                progress,
                &mut (*SysMemPage_9_get_mut()),
                startframe,
            )
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut backpage as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        (unsafe {
            Alloc_Object_55({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_1(
                    __p,
                    500,
                    0,
                    2,
                    (*_greenpal_30_get_mut()).as_ptr(),
                );
                __p
            })
        });
    } else {
        (unsafe {
            Alloc_Object_55({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_1(
                    __p,
                    501,
                    xcoord,
                    2,
                    (*_greenpal_30_get_mut()).as_ptr(),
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
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*SysMemPage_9_get_mut()),
            ((startframe) + (1)),
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*SysMemPage_9_get_mut())
                as *mut GraphicBufferClass),
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            1,
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            (&raw mut backpage as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            _x1,
            0,
            _x2,
            ((2) * (8)),
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            std::ptr::null(),
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut backpage as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                        &raw mut (*Options_2_get_mut()),
                        90,
                    )
                }),
            )
        });
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                Alloc_Object_55({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_1(
                        __p,
                        501,
                        0,
                        12,
                        (*_greenpal_30_get_mut()).as_ptr(),
                    );
                    __p
                })
            });
        } else {
            (unsafe {
                Alloc_Object_55({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_1(
                        __p,
                        500,
                        xcoord,
                        12,
                        (*_greenpal_30_get_mut()).as_ptr(),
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
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Animate_Frame_39(
            progress,
            &mut (*SysMemPage_9_get_mut()),
            ((startframe) + (2)),
        )
    });
    (unsafe {
        Bit_It_In_Scale_40(
            0,
            0,
            320,
            200,
            (&raw mut (*SysMemPage_9_get_mut())
                as *mut GraphicBufferClass),
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            1,
            1,
        )
    });
    (unsafe {
        GraphicViewPortClass::Blit_9(
            (&raw mut backpage as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            (&mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            _x1,
            ((2) * (12)),
            _x2,
            ((2) * (20)),
            (ColorType_BLACK as i32),
        )
    });
    (unsafe {
        Interpolate_2X_Scale_41(
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            std::ptr::null(),
        )
    });
    startframe = (*CountryArray_24_get_mut())
        [(scenario) as usize]
        .ContAnim[(*ScenDir_19_get_mut()) as usize];
    (unsafe {
        Play_Sample_42(
            text2,
            255,
            (unsafe {
                OptionsClass::Normalize_Sound(
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Alloc_Object_55({
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_1(
                __p,
                502,
                0,
                160,
                (*_greenpal_30_get_mut()).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Call_Back_Delay_46(20) });
    (unsafe {
        Alloc_Object_55({
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_1(
                __p,
                503,
                0,
                170,
                (*_greenpal_30_get_mut()).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Call_Back_Delay_46(50) });
    if (lastscenario != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*HidPage_8_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                ((2) * (160)),
                (((2) * (20)) * (6)),
                ((2) * (176)),
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            BlitListClass::Clear(
                &raw mut (*BlitList_3_get_mut()),
            )
        });
        (unsafe {
            Bit_It_In_Scale_40(
                0,
                0,
                320,
                200,
                (&raw mut (*SysMemPage_9_get_mut())
                    as *mut GraphicBufferClass),
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                0,
                0,
            )
        });
    }
    if (lastscenario != 0) {
        (*InterpolationPaletteChanged_17_get_mut()) = 1;
        (*InterpolationPalette_16_get_mut()) =
            (*CurrentPalette_15_get_mut());
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe { Read_Interpolation_Palette_38(c"LASTSCNG.PAL".as_ptr()) });
            (unsafe {
                Interpolate_2X_Scale_41(
                    (*PseudoSeenBuff_11_get_mut()),
                    ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                    c"LASTSCNG.PAL".as_ptr(),
                )
            });
        } else {
            (unsafe { Read_Interpolation_Palette_38(c"LASTSCNB.PAL".as_ptr()) });
            (unsafe {
                Interpolate_2X_Scale_41(
                    (*PseudoSeenBuff_11_get_mut()),
                    ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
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
                                &raw mut (*Options_2_get_mut()),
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
                                &raw mut (*Options_2_get_mut()),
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
                                &raw mut (*Options_2_get_mut()),
                                90,
                            )
                        }),
                    )
                });
            }
            if (lastscenario != 0) {
                match frame {
                    __v if __v == 23 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                Alloc_Object_52({
                                    let mut __p: *mut MultiStagePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    MultiStagePrintClass::construct(
                                        __p,
                                        (unsafe { Text_String_53(748) }),
                                        0,
                                        10,
                                        (*_othergreenpal_31_get_mut())
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                        } else {
                            (unsafe {
                                Alloc_Object_52({
                                    let mut __p: *mut MultiStagePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    MultiStagePrintClass::construct(
                                        __p,
                                        (unsafe { Text_String_53(748) }),
                                        210,
                                        10,
                                        (*_othergreenpal_31_get_mut())
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                        }
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                    }
                    __v if __v == 35 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                    }
                    __v if __v == 36 => {
                        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                            (unsafe {
                                GraphicViewPortClass::Fill_Rect(
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                                    (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                    }
                    _ => {}
                }
            }
            (unsafe {
                Animate_Frame_39(
                    progress,
                    &mut (*(*PseudoSeenBuff_11_get_mut())),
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
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    if !(lastscenario != 0) {
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                0,
                160,
                ((20) * (6)),
                176,
                (ColorType_TBLACK as i32),
            )
        });
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            (*PseudoSeenBuff_11_get_mut()),
            ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
            std::ptr::null(),
        )
    });
    let mut done: i32 = 0;
    let mut framecounter: i32 = 0;
    if ((house) == (HousesType_HOUSE_GOOD as i32)) {
        (unsafe {
            let _src: *mut GraphicBufferClass =
                &mut (*SysMemPage_9_get_mut());
            let _dest: *mut GraphicBufferClass =
                &mut (*SysMemPage_9_get_mut());
            Load_Uncompress_56(
                {
                    let mut __v: CCFileClass = std::mem::zeroed();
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
                &mut (*SysMemPage_9_get_mut());
            let _dest: *mut GraphicBufferClass =
                &mut (*SysMemPage_9_get_mut());
            Load_Uncompress_56(
                {
                    let mut __v: CCFileClass = std::mem::zeroed();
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
                    &raw mut (*Options_2_get_mut()),
                    90,
                )
            }),
        )
    });
    (unsafe {
        Alloc_Object_55({
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_1(
                __p,
                504,
                attackxcoord,
                160,
                (*_greenpal_30_get_mut()).as_ptr(),
            );
            __p
        })
    });
    (unsafe { Cycle_Call_Back_Delay_57(16, progresspalette) });
    (unsafe {
        Alloc_Object_55({
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_1(
                __p,
                505,
                attackxcoord,
                170,
                (*_greenpal_30_get_mut()).as_ptr(),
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
                'loop__2: while ((selection)
                    < ((*CountryArray_24_get_mut())
                        [(scenario) as usize]
                        .Choices
                        [(*ScenDir_19_get_mut()) as usize]))
                {
                    'for_body: {
                        color = (unsafe {
                            GraphicViewPortClass::Get_Pixel(
                                (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                                ((unsafe { Get_Mouse_X_60() }) / (2)),
                                ((unsafe { Get_Mouse_Y_61() }) / (2)),
                            )
                        });
                        if (((*CountryArray_24_get_mut())
                            [(scenario) as usize]
                            .CountryColor[(*ScenDir_19_get_mut()) as usize][(selection) as usize])
                            == (160))
                        {
                            if ((color) == (128)) || ((color) == (129)) {
                                color = 160;
                            }
                        }
                        if (((*CountryArray_24_get_mut())
                            [(scenario) as usize]
                            .CountryColor[(*ScenDir_19_get_mut()) as usize][(selection) as usize])
                            == (color))
                        {
                            (unsafe {
                                Play_Sample_42(
                                    world2,
                                    255,
                                    (unsafe {
                                        OptionsClass::Normalize_Sound(
                                            &raw mut (*Options_2_get_mut()),
                                            90,
                                        )
                                    }),
                                )
                            });
                            done = 1;
                            break 'loop__2;
                        } else {
                            (unsafe {
                                Play_Sample_42(
                                    scold1,
                                    255,
                                    (unsafe {
                                        OptionsClass::Normalize_Sound(
                                            &raw mut (*Options_2_get_mut()),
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
    (*ScenVar_20_get_mut()) =
        (*CountryArray_24_get_mut())[(scenario) as usize]
            .CountryVariant[(*ScenDir_19_get_mut()) as usize]
            [(selection) as usize];
    (*ScenDir_19_get_mut()) =
        (*CountryArray_24_get_mut())[(scenario) as usize]
            .CountryDir[(*ScenDir_19_get_mut()) as usize]
            [(selection) as usize];
    if !(lastscenario != 0) {
        (unsafe { Close_Animation_47(progress) });
        let mut countryshape: *const c_void = (unsafe {
            MixFileClass::Retrieve(
                (if ((house) == (HousesType_HOUSE_GOOD as i32)) { c"COUNTRYE.SHP".as_ptr() } else { c"COUNTRYA.SHP".as_ptr() }),
            )
        });
        (unsafe { Hide_Mouse_62() });
        (unsafe {
            let _x1: i32 = attackxcoord;
            let _x2: i32 = ((attackxcoord) + ((17) * (6)));
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                _x1,
                ((2) * (160)),
                _x2,
                ((2) * (178)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            Set_Logic_Page_63(&mut (*SysMemPage_9_get_mut()))
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                (&raw mut (*europe) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                (&mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            )
        });
        let mut shape: i32 = (*CountryArray_24_get_mut())
            [(scenario) as usize]
            .CountryShape[(*ScenDir_19_get_mut()) as usize]
            [(selection) as usize];
        let mut xyindex: i32 = ((shape)
            + (if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                0
            } else {
                18
            }));
        (unsafe {
            let _x: i32 =
                (*_countryx_28_get_mut())[(xyindex) as usize];
            let _y: i32 =
                (*_countryy_29_get_mut())[(xyindex) as usize];
            CC_Draw_Shape_64(countryshape, shape, _x, _y, 0, ((16) | (32)), 0, 0)
        });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                (&raw mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                (&mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        {
            let mut __tmp_0: CCFileClass = std::mem::zeroed();
            (unsafe {
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct(&raw mut __tmp_0, c"DARK_E.PAL".as_ptr());
                        &mut __tmp_0
                    }),
                    (localpalette.as_mut_ptr() as *mut c_void),
                    768,
                )
            })
        };
        (*InterpolationPaletteChanged_17_get_mut()) = 1;
        (*InterpolationPalette_16_get_mut()) =
            localpalette.as_mut_ptr();
        (unsafe { Increase_Palette_Luminance_37(localpalette.as_mut_ptr(), 30, 30, 30, 63) });
        (unsafe { Read_Interpolation_Palette_38(c"MAP_LOC2.PAL".as_ptr()) });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                c"MAP_LOC2.PAL".as_ptr(),
            )
        });
        (unsafe {
            Fade_Palette_To_43(localpalette.as_mut_ptr(), ((60) / (4)), Some(Call_Back_44))
        });
        countryshape = std::ptr::null();
        (unsafe {
            let _xpos: i32 =
                (*_countryx_28_get_mut())[(xyindex) as usize];
            let _ypos: i32 =
                (*_countryy_29_get_mut())[(xyindex) as usize];
            Print_Statistics_65(((color) & (127)), _xpos, _ypos)
        });
    } else {
        {
            let mut __tmp_1: CCFileClass = std::mem::zeroed();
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
                    (localpalette.as_mut_ptr() as *mut c_void),
                    768,
                )
            })
        };
        (*InterpolationPaletteChanged_17_get_mut()) = 1;
        (*InterpolationPalette_16_get_mut()) =
            localpalette.as_mut_ptr();
        (unsafe { Increase_Palette_Luminance_37(localpalette.as_mut_ptr(), 30, 30, 30, 63) });
        (unsafe { Read_Interpolation_Palette_38(c"MAP_LOC3.PAL".as_ptr()) });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                c"MAP_LOC3.PAL".as_ptr(),
            )
        });
        (unsafe { Set_Palette_35(localpalette.as_mut_ptr()) });
        (unsafe { Hide_Mouse_62() });
        (unsafe {
            let _x1: i32 = attackxcoord;
            let _x2: i32 = ((attackxcoord) + ((17) * (6)));
            GraphicViewPortClass::Fill_Rect(
                (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                (&raw mut (*(*TextPrintBuffer_12_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                _x1,
                ((2) * (160)),
                _x2,
                ((2) * (199)),
                (ColorType_BLACK as i32),
            )
        });
        (unsafe {
            Interpolate_2X_Scale_41(
                (*PseudoSeenBuff_11_get_mut()),
                ((&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass) as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _handle: *mut c_void = progress;
            let _frame: i32 = ((unsafe { Get_Animation_Frame_Count_45(progress) }) - (1));
            Animate_Frame_39(
                _handle,
                &mut (*(*PseudoSeenBuff_11_get_mut())),
                _frame,
            )
        });
        (unsafe { Set_Palette_35(localpalette.as_mut_ptr()) });
        (unsafe { Close_Animation_47(progress) });
        (unsafe {
            GraphicViewPortClass::Blit_10(
                (&raw mut (*(*PseudoSeenBuff_11_get_mut())) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                (&mut (*SysMemPage_9_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
            &raw mut (*Theme_1_get_mut()),
            (ThemeType_THEME_NONE as i32),
        )
    });
    (unsafe {
        Fade_Palette_To_43(
            (*BlackPalette_13_get_mut()),
            ((60) / (4)),
            None,
        )
    });
    {
        let mut __p = europe;
        if !__p.is_null() {

            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut __p = progresspalette;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut __p = grey2palette;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut __p = (*TextPrintBuffer_12_get_mut());
        if !__p.is_null() {

            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (*TextPrintBuffer_12_get_mut()) = std::ptr::null_mut();
    (unsafe {
        BlitListClass::Clear(&raw mut (*BlitList_3_get_mut()))
    });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _countryx_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _countryx_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _countryx_28_SyncCell<T> {}
unsafe impl<T> Send for _countryx_28_SyncCell<T> {}

unsafe fn __static_init__countryx_28() -> _countryx_28_SyncCell<[i32; 35]> {
    _countryx_28_SyncCell(unsafe {
    [
        195, 217, 115, 167, 244, 97, 130, 142, 171, 170, 139, 158, 180, 207, 177, 213, 201, 198,
        69, 82, 105, 119, 184, 149, 187, 130, 153, 124, 162, 144, 145, 164, 166, 200, 201,
    ]

    })
}

/// The static, initialised exactly once.
pub static _countryx_28: std::sync::OnceLock<_countryx_28_SyncCell<[i32; 35]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _countryx_28_get() -> &'static [i32; 35] {
    &_countryx_28.get_or_init(|| unsafe { __static_init__countryx_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _countryx_28_get_mut() -> &'static mut [i32; 35] {
    let cell = _countryx_28.get_or_init(|| unsafe { __static_init__countryx_28() });
    &mut (*(cell as *const _countryx_28_SyncCell<[i32; 35]> as *mut _countryx_28_SyncCell<[i32; 35]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _countryy_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _countryy_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _countryy_29_SyncCell<T> {}
unsafe impl<T> Send for _countryy_29_SyncCell<T> {}

unsafe fn __static_init__countryy_29() -> _countryy_29_SyncCell<[i32; 35]> {
    _countryy_29_SyncCell(unsafe {
    [
        35, 57, 82, 75, 93, 111, 108, 91, 100, 111, 120, 136, 136, 117, 158, 143, 167, 21, 45, 80,
        75, 76, 31, 64, 69, 89, 88, 106, 115, 139, 168, 164, 183, 123, 154,
    ]

    })
}

/// The static, initialised exactly once.
pub static _countryy_29: std::sync::OnceLock<_countryy_29_SyncCell<[i32; 35]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _countryy_29_get() -> &'static [i32; 35] {
    &_countryy_29.get_or_init(|| unsafe { __static_init__countryy_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _countryy_29_get_mut() -> &'static mut [i32; 35] {
    let cell = _countryy_29.get_or_init(|| unsafe { __static_init__countryy_29() });
    &mut (*(cell as *const _countryy_29_SyncCell<[i32; 35]> as *mut _countryy_29_SyncCell<[i32; 35]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _greenpal_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _greenpal_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _greenpal_30_SyncCell<T> {}
unsafe impl<T> Send for _greenpal_30_SyncCell<T> {}

unsafe fn __static_init__greenpal_30() -> _greenpal_30_SyncCell<[c_char; 16]> {
    _greenpal_30_SyncCell(unsafe {
        [
            (0 as c_char),
            (65 as c_char),
            (66 as c_char),
            (67 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _greenpal_30: std::sync::OnceLock<_greenpal_30_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_30_get() -> &'static [c_char; 16] {
    &_greenpal_30.get_or_init(|| unsafe { __static_init__greenpal_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_30_get_mut() -> &'static mut [c_char; 16] {
    let cell = _greenpal_30.get_or_init(|| unsafe { __static_init__greenpal_30() });
    &mut (*(cell as *const _greenpal_30_SyncCell<[c_char; 16]> as *mut _greenpal_30_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _othergreenpal_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _othergreenpal_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _othergreenpal_31_SyncCell<T> {}
unsafe impl<T> Send for _othergreenpal_31_SyncCell<T> {}

unsafe fn __static_init__othergreenpal_31() -> _othergreenpal_31_SyncCell<[c_char; 16]> {
    _othergreenpal_31_SyncCell(unsafe {
        [
            (0 as c_char),
            (33 as c_char),
            (34 as c_char),
            (35 as c_char),
            (36 as c_char),
            (37 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
            (38 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _othergreenpal_31: std::sync::OnceLock<_othergreenpal_31_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _othergreenpal_31_get() -> &'static [c_char; 16] {
    &_othergreenpal_31.get_or_init(|| unsafe { __static_init__othergreenpal_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _othergreenpal_31_get_mut() -> &'static mut [c_char; 16] {
    let cell = _othergreenpal_31.get_or_init(|| unsafe { __static_init__othergreenpal_31() });
    &mut (*(cell as *const _othergreenpal_31_SyncCell<[c_char; 16]> as *mut _othergreenpal_31_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _regpal_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _regpal_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _regpal_32_SyncCell<T> {}
unsafe impl<T> Send for _regpal_32_SyncCell<T> {}

unsafe fn __static_init__regpal_32() -> _regpal_32_SyncCell<[c_char; 16]> {
    _regpal_32_SyncCell(unsafe {
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (6 as c_char),
            (7 as c_char),
            (8 as c_char),
            (9 as c_char),
            (10 as c_char),
            (11 as c_char),
            (12 as c_char),
            (13 as c_char),
            (14 as c_char),
            (15 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _regpal_32: std::sync::OnceLock<_regpal_32_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _regpal_32_get() -> &'static [c_char; 16] {
    &_regpal_32.get_or_init(|| unsafe { __static_init__regpal_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _regpal_32_get_mut() -> &'static mut [c_char; 16] {
    let cell = _regpal_32.get_or_init(|| unsafe { __static_init__regpal_32() });
    &mut (*(cell as *const _regpal_32_SyncCell<[c_char; 16]> as *mut _regpal_32_SyncCell<[c_char; 16]>)).0
}
pub unsafe fn Print_Statistics_65(mut country: i32, mut xpos: i32, mut ypos: i32) {
    let mut index: i32 = 0_i32;
    let mut newx: i32 = 0_i32;
    let mut oldfont: *mut c_void = std::ptr::null_mut();
    oldfont =
        (unsafe { Set_Font_33((*ScoreFontPtr_22_get_mut())) });
    xpos = if ((xpos) > (128)) { 8 } else { 136 };
    ypos = if ((ypos) > (100)) { 8 } else { ((104) - (6)) };
    if (((*(*(*PlayerPtr_5_get_mut())).Class).House as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            Alloc_Object_55({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_1(
                    __p,
                    (*_countryname_68_get_mut())
                        [((*GDIStats_25_get_mut())
                            [(country) as usize]
                            .nameindex) as usize],
                    xpos,
                    ypos,
                    (*_greenpal_72_get_mut()).as_ptr(),
                );
                __p
            })
        });
        (unsafe {
            Call_Back_Delay_46(
                (((cnc_strlen(
                    (unsafe {
                        Text_String_53(
                            (*_countryname_68_get_mut())
                                [((*GDIStats_25_get_mut())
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
                        let mut __p: *mut ScorePrintClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        ScorePrintClass::construct_1(
                            __p,
                            (*_gdistatnames_66_get_mut())
                                [(index) as usize],
                            xpos,
                            ypos,
                            (*_greenpal_72_get_mut()).as_ptr(),
                        );
                        __p
                    })
                });
                (unsafe {
                    Call_Back_Delay_46(
                        ((cnc_strlen(
                            (unsafe {
                                Text_String_53(
                                    (((*_gdistatnames_66_get_mut())[(index) as usize])
                                        + (3)),
                                )
                            }),
                        )) as i32),
                    )
                });
                newx = (((xpos as usize).wrapping_add((6_usize).wrapping_mul(cnc_strlen(
                    (unsafe {
                        Text_String_53(
                            (*_gdistatnames_66_get_mut())
                                [(index) as usize],
                        )
                    }),
                )))) as i32);
                'switch: {
                    match { index } {
                        __v if __v == 0 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*GDIStats_25_get_mut())[(country) as usize]
                                            .pop,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*GDIStats_25_get_mut())[(country) as usize]
                                            .area,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*GDIStats_25_get_mut())[(country) as usize]
                                            .capital,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*_govtnames_69_get_mut())
                                            [((*GDIStats_25_get_mut())[(country) as usize]
                                                .govt)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*GDIStats_25_get_mut())[(country) as usize]
                                            .gdp,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*GDIStats_25_get_mut())[(country) as usize]
                                            .conflict,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*_armynames_70_get_mut())
                                            [((*GDIStats_25_get_mut())[(country) as usize]
                                                .military)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_1(
                    __p,
                    (*_countryname_68_get_mut())
                        [((*NodStats_26_get_mut())
                            [(country) as usize]
                            .nameindex) as usize],
                    xpos,
                    ypos,
                    (*_greenpal_72_get_mut()).as_ptr(),
                );
                __p
            })
        });
        (unsafe {
            Call_Back_Delay_46(
                (((cnc_strlen(
                    (unsafe {
                        Text_String_53(
                            (*_countryname_68_get_mut())
                                [((*NodStats_26_get_mut())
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
                        let mut __p: *mut ScorePrintClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        ScorePrintClass::construct_1(
                            __p,
                            (*_nodstatnames_67_get_mut())
                                [(index) as usize],
                            xpos,
                            ypos,
                            (*_greenpal_72_get_mut()).as_ptr(),
                        );
                        __p
                    })
                });
                (unsafe {
                    Call_Back_Delay_46(
                        ((cnc_strlen(
                            (unsafe {
                                Text_String_53(
                                    (((*_nodstatnames_67_get_mut())[(index) as usize])
                                        + (3)),
                                )
                            }),
                        )) as i32),
                    )
                });
                newx = (((xpos as usize).wrapping_add((6_usize).wrapping_mul(cnc_strlen(
                    (unsafe {
                        Text_String_53(
                            (*_nodstatnames_67_get_mut())
                                [(index) as usize],
                        )
                    }),
                )))) as i32);
                'switch: {
                    match { index } {
                        __v if __v == 0 => {
                            (unsafe {
                                Alloc_Object_55({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*NodStats_26_get_mut())[(country) as usize]
                                            .pop,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 1 => {
                            (unsafe {
                                cnc_sprintf(
                                    (*_deststr_73_get_mut())
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*NodStats_26_get_mut())[(country) as usize]
                                        .expendable)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*_deststr_73_get_mut())
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*NodStats_26_get_mut())[(country) as usize]
                                            .capital,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*_govtnames_69_get_mut())
                                            [((*NodStats_26_get_mut())[(country) as usize]
                                                .govt)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 4 => {
                            (unsafe {
                                cnc_sprintf(
                                    (*_deststr_73_get_mut())
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*NodStats_26_get_mut())[(country) as usize]
                                        .corruptible)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*_deststr_73_get_mut())
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*NodStats_26_get_mut())[(country) as usize]
                                            .worth,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*NodStats_26_get_mut())[(country) as usize]
                                            .conflict,
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_1(
                                        __p,
                                        (*_military_71_get_mut())
                                            [((*NodStats_26_get_mut())[(country) as usize]
                                                .military)
                                                as usize],
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
                                        .as_ptr(),
                                    );
                                    __p
                                })
                            });
                            break 'switch;
                        }
                        __v if __v == 8 => {
                            (unsafe {
                                cnc_sprintf(
                                    (*_deststr_73_get_mut())
                                        .as_mut_ptr(),
                                    c"%d%%".as_ptr(),
                                    Box::new([((*NodStats_26_get_mut())[(country) as usize]
                                        .probability)
                                        .into()]),
                                )
                            });
                            (unsafe {
                                Alloc_Object_55({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_2(
                                        __p,
                                        ((*_deststr_73_get_mut())
                                        .as_mut_ptr())
                                        .cast_const(),
                                        newx,
                                        ypos,
                                        (*_greenpal_72_get_mut())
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
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_1(
                __p,
                576,
                ((160) - ((17) * (3))),
                ((193) - (6)),
                (*_greenpal_72_get_mut()).as_ptr(),
            );
            __p
        })
    });
    let mut done: i32 = 0;
    'loop_: while !(done != 0) {
        done = 1;
        {
            let mut x: i32 = 0;
            'loop__3: while ((x) < (8)) {
                'for_body: {
                    if !((*ScoreObjs_6_get_mut())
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
        && (!((*ControlQ_21_get_mut()) != 0))
    {
        (unsafe { Call_Back_Delay_46(1) });
    }
    (unsafe { KeyboardClass::Clear() });
    (unsafe { Set_Font_33(oldfont) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gdistatnames_66_SyncCell<T>(T);
impl<T> std::ops::Deref for _gdistatnames_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gdistatnames_66_SyncCell<T> {}
unsafe impl<T> Send for _gdistatnames_66_SyncCell<T> {}

unsafe fn __static_init__gdistatnames_66() -> _gdistatnames_66_SyncCell<[i32; 7]> {
    _gdistatnames_66_SyncCell(unsafe {  [506, 507, 508, 509, 510, 511, 512]
    })
}

/// The static, initialised exactly once.
pub static _gdistatnames_66: std::sync::OnceLock<_gdistatnames_66_SyncCell<[i32; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gdistatnames_66_get() -> &'static [i32; 7] {
    &_gdistatnames_66.get_or_init(|| unsafe { __static_init__gdistatnames_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gdistatnames_66_get_mut() -> &'static mut [i32; 7] {
    let cell = _gdistatnames_66.get_or_init(|| unsafe { __static_init__gdistatnames_66() });
    &mut (*(cell as *const _gdistatnames_66_SyncCell<[i32; 7]> as *mut _gdistatnames_66_SyncCell<[i32; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _nodstatnames_67_SyncCell<T>(T);
impl<T> std::ops::Deref for _nodstatnames_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _nodstatnames_67_SyncCell<T> {}
unsafe impl<T> Send for _nodstatnames_67_SyncCell<T> {}

unsafe fn __static_init__nodstatnames_67() -> _nodstatnames_67_SyncCell<[i32; 9]> {
    _nodstatnames_67_SyncCell(unsafe {  [506, 513, 508, 509, 514, 515, 511, 516, 517]
    })
}

/// The static, initialised exactly once.
pub static _nodstatnames_67: std::sync::OnceLock<_nodstatnames_67_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _nodstatnames_67_get() -> &'static [i32; 9] {
    &_nodstatnames_67.get_or_init(|| unsafe { __static_init__nodstatnames_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _nodstatnames_67_get_mut() -> &'static mut [i32; 9] {
    let cell = _nodstatnames_67.get_or_init(|| unsafe { __static_init__nodstatnames_67() });
    &mut (*(cell as *const _nodstatnames_67_SyncCell<[i32; 9]> as *mut _nodstatnames_67_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _countryname_68_SyncCell<T>(T);
impl<T> std::ops::Deref for _countryname_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _countryname_68_SyncCell<T> {}
unsafe impl<T> Send for _countryname_68_SyncCell<T> {}

unsafe fn __static_init__countryname_68() -> _countryname_68_SyncCell<[i32; 35]> {
    _countryname_68_SyncCell(unsafe {
    [
        518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 528, 529, 530, 531, 532, 533, 534, 535,
        536, 537, 538, 539, 540, 541, 542, 543, 544, 545, 546, 547, 548, 549, 550, 551, 552,
    ]

    })
}

/// The static, initialised exactly once.
pub static _countryname_68: std::sync::OnceLock<_countryname_68_SyncCell<[i32; 35]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _countryname_68_get() -> &'static [i32; 35] {
    &_countryname_68.get_or_init(|| unsafe { __static_init__countryname_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _countryname_68_get_mut() -> &'static mut [i32; 35] {
    let cell = _countryname_68.get_or_init(|| unsafe { __static_init__countryname_68() });
    &mut (*(cell as *const _countryname_68_SyncCell<[i32; 35]> as *mut _countryname_68_SyncCell<[i32; 35]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _govtnames_69_SyncCell<T>(T);
impl<T> std::ops::Deref for _govtnames_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _govtnames_69_SyncCell<T> {}
unsafe impl<T> Send for _govtnames_69_SyncCell<T> {}

unsafe fn __static_init__govtnames_69() -> _govtnames_69_SyncCell<[i32; 12]> {
    _govtnames_69_SyncCell(unsafe {
    [553, 554, 555, 556, 557, 558, 559, 560, 561, 562, 563, 564]

    })
}

/// The static, initialised exactly once.
pub static _govtnames_69: std::sync::OnceLock<_govtnames_69_SyncCell<[i32; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _govtnames_69_get() -> &'static [i32; 12] {
    &_govtnames_69.get_or_init(|| unsafe { __static_init__govtnames_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _govtnames_69_get_mut() -> &'static mut [i32; 12] {
    let cell = _govtnames_69.get_or_init(|| unsafe { __static_init__govtnames_69() });
    &mut (*(cell as *const _govtnames_69_SyncCell<[i32; 12]> as *mut _govtnames_69_SyncCell<[i32; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _armynames_70_SyncCell<T>(T);
impl<T> std::ops::Deref for _armynames_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _armynames_70_SyncCell<T> {}
unsafe impl<T> Send for _armynames_70_SyncCell<T> {}

unsafe fn __static_init__armynames_70() -> _armynames_70_SyncCell<[i32; 6]> {
    _armynames_70_SyncCell(unsafe {  [565, 566, 567, 568, 569, 570]
    })
}

/// The static, initialised exactly once.
pub static _armynames_70: std::sync::OnceLock<_armynames_70_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _armynames_70_get() -> &'static [i32; 6] {
    &_armynames_70.get_or_init(|| unsafe { __static_init__armynames_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _armynames_70_get_mut() -> &'static mut [i32; 6] {
    let cell = _armynames_70.get_or_init(|| unsafe { __static_init__armynames_70() });
    &mut (*(cell as *const _armynames_70_SyncCell<[i32; 6]> as *mut _armynames_70_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _military_71_SyncCell<T>(T);
impl<T> std::ops::Deref for _military_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _military_71_SyncCell<T> {}
unsafe impl<T> Send for _military_71_SyncCell<T> {}

unsafe fn __static_init__military_71() -> _military_71_SyncCell<[i32; 5]> {
    _military_71_SyncCell(unsafe {  [571, 572, 573, 574, 575]
    })
}

/// The static, initialised exactly once.
pub static _military_71: std::sync::OnceLock<_military_71_SyncCell<[i32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _military_71_get() -> &'static [i32; 5] {
    &_military_71.get_or_init(|| unsafe { __static_init__military_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _military_71_get_mut() -> &'static mut [i32; 5] {
    let cell = _military_71.get_or_init(|| unsafe { __static_init__military_71() });
    &mut (*(cell as *const _military_71_SyncCell<[i32; 5]> as *mut _military_71_SyncCell<[i32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _greenpal_72_SyncCell<T>(T);
impl<T> std::ops::Deref for _greenpal_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _greenpal_72_SyncCell<T> {}
unsafe impl<T> Send for _greenpal_72_SyncCell<T> {}

unsafe fn __static_init__greenpal_72() -> _greenpal_72_SyncCell<[c_char; 16]> {
    _greenpal_72_SyncCell(unsafe {
        [
            (0 as c_char),
            (65 as c_char),
            (66 as c_char),
            (67 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
            (68 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _greenpal_72: std::sync::OnceLock<_greenpal_72_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_72_get() -> &'static [c_char; 16] {
    &_greenpal_72.get_or_init(|| unsafe { __static_init__greenpal_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_72_get_mut() -> &'static mut [c_char; 16] {
    let cell = _greenpal_72.get_or_init(|| unsafe { __static_init__greenpal_72() });
    &mut (*(cell as *const _greenpal_72_SyncCell<[c_char; 16]> as *mut _greenpal_72_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _deststr_73_SyncCell<T>(T);
impl<T> std::ops::Deref for _deststr_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _deststr_73_SyncCell<T> {}
unsafe impl<T> Send for _deststr_73_SyncCell<T> {}

unsafe fn __static_init__deststr_73() -> _deststr_73_SyncCell<[c_char; 16]> {
    _deststr_73_SyncCell(unsafe {  [(0 as c_char); 16]
    })
}

/// The static, initialised exactly once.
pub static _deststr_73: std::sync::OnceLock<_deststr_73_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _deststr_73_get() -> &'static [c_char; 16] {
    &_deststr_73.get_or_init(|| unsafe { __static_init__deststr_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _deststr_73_get_mut() -> &'static mut [c_char; 16] {
    let cell = _deststr_73.get_or_init(|| unsafe { __static_init__deststr_73() });
    &mut (*(cell as *const _deststr_73_SyncCell<[c_char; 16]> as *mut _deststr_73_SyncCell<[c_char; 16]>)).0
}
pub unsafe fn Cycle_Call_Back_Delay_57(mut time: i32, mut pal: *mut u8) {
    let mut r: u8 = 0_u8;
    let mut g: u8 = 0_u8;
    let mut b: u8 = 0_u8;
    let mut i: i32 = 0_i32;
    'loop_: while (time.postfix_dec() != 0) {
        (*_counter_75_get_mut()) =
            (((*_counter_75_get_mut()).prefix_inc()) & (3));
        if !(((*_counter_75_get_mut()) & (3)) != 0) {
            r = (*pal.offset((((249) * (3)) + (0)) as isize));
            g = (*pal.offset((((249) * (3)) + (1)) as isize));
            b = (*pal.offset((((249) * (3)) + (2)) as isize));
            i = 249;
            'loop__4: while ((i) < (254)) {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _counter_75_SyncCell<T>(T);
impl<T> std::ops::Deref for _counter_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _counter_75_SyncCell<T> {}
unsafe impl<T> Send for _counter_75_SyncCell<T> {}

unsafe fn __static_init__counter_75() -> _counter_75_SyncCell<i32> {
    _counter_75_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static _counter_75: std::sync::OnceLock<_counter_75_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _counter_75_get() -> &'static i32 {
    &_counter_75.get_or_init(|| unsafe { __static_init__counter_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _counter_75_get_mut() -> &'static mut i32 {
    let cell = _counter_75.get_or_init(|| unsafe { __static_init__counter_75() });
    &mut (*(cell as *const _counter_75_SyncCell<i32> as *mut _counter_75_SyncCell<i32>)).0
}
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
                'loop__5: while __do_while || (i.postfix_dec() != 0) {
                    __do_while = false;
                    (unsafe { Call_Back_Delay_46(if (i != 0) { 1 } else { 0 }) });
                }
            } else {
                (unsafe { Call_Back_44() });
            }
            if ((unsafe { GraphicViewPortClass::Lock((&raw mut (*src) as *mut GraphicBufferClass as *mut GraphicViewPortClass)) }) != 0)
                && ((unsafe { GraphicViewPortClass::Lock((&raw mut (*dest) as *mut GraphicBufferClass as *mut GraphicViewPortClass)) }) != 0)
            {
                i = 0;
                'loop__6: while ((i) < (w)) {
                    'for_body_2: {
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
                        'loop__7: while ((q) >= (0)) {
                            'for_body_3: {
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
            (unsafe { GraphicViewPortClass::Unlock((&raw mut (*src) as *mut GraphicBufferClass as *mut GraphicViewPortClass)) });
            (unsafe { GraphicViewPortClass::Unlock((&raw mut (*dest) as *mut GraphicBufferClass as *mut GraphicViewPortClass)) });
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
            (*CNC_NextBufferId_81_get_mut()).postfix_inc(),
        );
        (unsafe { CNC_Ensure_82(this) });
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Get_Pixel(this: *mut Self, mut x: i32, mut y: i32) -> i32 {
        (unsafe { CNC_Ensure_82(this) });
        if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*this).Width))) || ((y) >= ((*this).Height)) {
            return 0;
        }
        return ((*(*this)
            .Pixels
            .offset((((y) * ((*this).Width)) + (x)) as isize)) as i32);
    }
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
                'loop__8: while ((x) <= (x2)) {
                    'for_body_4: {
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
pub unsafe fn Clear(this: *mut Self) {
        (unsafe { CNC_Ensure_82(this) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_88((CNC_MapselTD_EventCode_EV_Clear as i32), _a, _b, _c, 0, 0)
        });
        {
            let mut __tmp_1 = { ((*this).Pixels as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..((((*this).Width) * ((*this).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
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
        (unsafe { CNC_Ensure_82((dest as *mut GraphicViewPortClass)) });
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
                'loop__9: while ((x) < (w)) {
                    'for_body_5: {
                        let mut xx: i32 = ((sx) + (x));
                        let mut dx2: i32 = ((dx) + (x));
                        if ((((xx) < (0)) || ((dx2) < (0))) || ((xx) >= ((*this).Width)))
                            || ((dx2) >= ((*dest).Width))
                        {
                            break 'for_body_5;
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
pub unsafe fn Lock(this: *mut Self) -> i32 {
        (unsafe { CNC_Ensure_82(this) });
        return 1;
    }
pub unsafe fn Unlock(this: *mut Self) {}
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }
    pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }
}
impl CCFileClass {
pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (*this).Name[(0) as usize] = (0 as c_char);
        if !(name).is_null() {
            (unsafe { cnc_strncpy((*this).Name.as_mut_ptr(), name, 63_usize) });
        }
        (*this).Name[(63) as usize] = (0 as c_char);
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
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
                let mut byte_0 = buffer as *mut u8;
                for offset in 0..(size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                buffer
            };
        }
    }
}
impl ScorePrintClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: i32,
        mut x: i32,
        mut y: i32,
        mut pal: *const c_char,
    ) {
        (&raw mut (*this).Kind).write(0);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).Text).write([(0 as c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as c_char);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut pal: *const c_char,
    ) {
        (&raw mut (*this).Kind).write(1);
        (&raw mut (*this).TextId).write(0);
        (&raw mut (*this).Text).write([(0 as c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as c_char);
        if !(text).is_null() {
            (unsafe { cnc_strncpy((*this).Text.as_mut_ptr(), text, 63_usize) });
        }
        (*this).Text[(63) as usize] = (0 as c_char);
    }
}
impl MultiStagePrintClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut pal: *const c_char,
    ) {
        (&raw mut (*this).Text).write([(0 as c_char); 64]);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Pal).write(pal);
        (*this).Text[(0) as usize] = (0 as c_char);
        if !(text).is_null() {
            (unsafe { cnc_strncpy((*this).Text.as_mut_ptr(), text, 63_usize) });
        }
        (*this).Text[(63) as usize] = (0 as c_char);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Record_85_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Record_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Record_85_SyncCell<T> {}
unsafe impl<T> Send for CNC_Record_85_SyncCell<T> {}

unsafe fn __static_init_CNC_Record_85() -> CNC_Record_85_SyncCell<CNC_MapselTD_Record> {
    CNC_Record_85_SyncCell(unsafe {  <CNC_MapselTD_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static CNC_Record_85: std::sync::OnceLock<CNC_Record_85_SyncCell<CNC_MapselTD_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Record_85_get() -> &'static CNC_MapselTD_Record {
    &CNC_Record_85.get_or_init(|| unsafe { __static_init_CNC_Record_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Record_85_get_mut() -> &'static mut CNC_MapselTD_Record {
    let cell = CNC_Record_85.get_or_init(|| unsafe { __static_init_CNC_Record_85() });
    &mut (*(cell as *const CNC_Record_85_SyncCell<CNC_MapselTD_Record> as *mut CNC_Record_85_SyncCell<CNC_MapselTD_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_NextBufferId_81_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_NextBufferId_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_NextBufferId_81_SyncCell<T> {}
unsafe impl<T> Send for CNC_NextBufferId_81_SyncCell<T> {}

unsafe fn __static_init_CNC_NextBufferId_81() -> CNC_NextBufferId_81_SyncCell<i32> {
    CNC_NextBufferId_81_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_NextBufferId_81: std::sync::OnceLock<CNC_NextBufferId_81_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_NextBufferId_81_get() -> &'static i32 {
    &CNC_NextBufferId_81.get_or_init(|| unsafe { __static_init_CNC_NextBufferId_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_NextBufferId_81_get_mut() -> &'static mut i32 {
    let cell = CNC_NextBufferId_81.get_or_init(|| unsafe { __static_init_CNC_NextBufferId_81() });
    &mut (*(cell as *const CNC_NextBufferId_81_SyncCell<i32> as *mut CNC_NextBufferId_81_SyncCell<i32>)).0
}
pub unsafe fn CNC_Hash_86(mut text: *const c_char) -> i32 {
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
    if ((pal) == ((*BlackPalette_13_get_mut()).cast_const())) {
        return 1001;
    }
    if ((pal) == ((*Palette_14_get_mut()).cast_const())) {
        return 1002;
    }
    if ((pal) == ((*CurrentPalette_15_get_mut()).cast_const()))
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
    if (((*CNC_Record_85_get_mut()).EventsCount) < (8192)) {
        let mut ev: *mut CNC_MapselTD_Event =
            (&mut (*CNC_Record_85_get_mut()).Events
                [((*CNC_Record_85_get_mut()).EventsCount)
                    as usize] as *mut CNC_MapselTD_Event);
        (*ev).Code = code;
        (*ev).A = a;
        (*ev).B = b;
        (*ev).C = c;
        (*ev).D = d;
        (*ev).E = e;
        (*CNC_Record_85_get_mut())
            .EventsCount
            .postfix_inc();
    } else {
        (*CNC_Record_85_get_mut())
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
        (*page).Pixels = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((((*page).Width) * ((*page).Height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        {
            let mut __tmp_0 = { ((*page).Pixels as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((((*page).Width) * ((*page).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}

pub unsafe fn Buffer_Get_Pixel_78(mut page: *mut GraphicBufferClass, mut x: i32, mut y: i32) -> u8 {
    if !(!(page).is_null()) {
        return 0_u8;
    }
    return ((unsafe { GraphicViewPortClass::Get_Pixel((&raw mut (*page) as *mut GraphicBufferClass as *mut GraphicViewPortClass), x, y) }) as u8);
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
    (unsafe { CNC_Ensure_82((page as *mut GraphicViewPortClass)) });
    if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*page).Width))) || ((y) >= ((*page).Height)) {
        return;
    }
    (*(*page)
        .Pixels
        .offset((((y) * ((*page).Width)) + (x)) as isize)) = color;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MixNames_89_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MixNames_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MixNames_89_SyncCell<T> {}
unsafe impl<T> Send for CNC_MixNames_89_SyncCell<T> {}

unsafe fn __static_init_CNC_MixNames_89() -> CNC_MixNames_89_SyncCell<[[c_char; 64]; 32]> {
    CNC_MixNames_89_SyncCell(unsafe {  [[(0 as c_char); 64]; 32]
    })
}

/// The static, initialised exactly once.
pub static CNC_MixNames_89: std::sync::OnceLock<CNC_MixNames_89_SyncCell<[[c_char; 64]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MixNames_89_get() -> &'static [[c_char; 64]; 32] {
    &CNC_MixNames_89.get_or_init(|| unsafe { __static_init_CNC_MixNames_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MixNames_89_get_mut() -> &'static mut [[c_char; 64]; 32] {
    let cell = CNC_MixNames_89.get_or_init(|| unsafe { __static_init_CNC_MixNames_89() });
    &mut (*(cell as *const CNC_MixNames_89_SyncCell<[[c_char; 64]; 32]> as *mut CNC_MixNames_89_SyncCell<[[c_char; 64]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MixCount_90_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MixCount_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MixCount_90_SyncCell<T> {}
unsafe impl<T> Send for CNC_MixCount_90_SyncCell<T> {}

unsafe fn __static_init_CNC_MixCount_90() -> CNC_MixCount_90_SyncCell<i32> {
    CNC_MixCount_90_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MixCount_90: std::sync::OnceLock<CNC_MixCount_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MixCount_90_get() -> &'static i32 {
    &CNC_MixCount_90.get_or_init(|| unsafe { __static_init_CNC_MixCount_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MixCount_90_get_mut() -> &'static mut i32 {
    let cell = CNC_MixCount_90.get_or_init(|| unsafe { __static_init_CNC_MixCount_90() });
    &mut (*(cell as *const CNC_MixCount_90_SyncCell<i32> as *mut CNC_MixCount_90_SyncCell<i32>)).0
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (*CNC_MixCount_90_get_mut())) {
            'for_body: {
                if ((cnc_strcmp(
                    ((*CNC_MixNames_89_get_mut())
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
                    return ((((i) + (1)) as usize) as *const c_void);
                }
            }
            i.postfix_inc();
        }
        i = (*CNC_MixCount_90_get_mut());
        if ((i) < (32)) {
            (unsafe {
                cnc_strncpy(
                    (*CNC_MixNames_89_get_mut())[(i) as usize]
                        .as_mut_ptr(),
                    name,
                    63_usize,
                )
            });
            (*CNC_MixNames_89_get_mut())[(i) as usize]
                [(63) as usize] = (0 as c_char);
            (*CNC_MixCount_90_get_mut()).postfix_inc();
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
        return ((((i) + (1)) as usize) as *const c_void);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Keys_91_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Keys_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Keys_91_SyncCell<T> {}
unsafe impl<T> Send for CNC_Keys_91_SyncCell<T> {}

unsafe fn __static_init_CNC_Keys_91() -> CNC_Keys_91_SyncCell<[i32; 256]> {
    CNC_Keys_91_SyncCell(unsafe {  [0_i32; 256]
    })
}

/// The static, initialised exactly once.
pub static CNC_Keys_91: std::sync::OnceLock<CNC_Keys_91_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Keys_91_get() -> &'static [i32; 256] {
    &CNC_Keys_91.get_or_init(|| unsafe { __static_init_CNC_Keys_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Keys_91_get_mut() -> &'static mut [i32; 256] {
    let cell = CNC_Keys_91.get_or_init(|| unsafe { __static_init_CNC_Keys_91() });
    &mut (*(cell as *const CNC_Keys_91_SyncCell<[i32; 256]> as *mut CNC_Keys_91_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_KeyHead_92_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_KeyHead_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_KeyHead_92_SyncCell<T> {}
unsafe impl<T> Send for CNC_KeyHead_92_SyncCell<T> {}

unsafe fn __static_init_CNC_KeyHead_92() -> CNC_KeyHead_92_SyncCell<i32> {
    CNC_KeyHead_92_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_KeyHead_92: std::sync::OnceLock<CNC_KeyHead_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyHead_92_get() -> &'static i32 {
    &CNC_KeyHead_92.get_or_init(|| unsafe { __static_init_CNC_KeyHead_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyHead_92_get_mut() -> &'static mut i32 {
    let cell = CNC_KeyHead_92.get_or_init(|| unsafe { __static_init_CNC_KeyHead_92() });
    &mut (*(cell as *const CNC_KeyHead_92_SyncCell<i32> as *mut CNC_KeyHead_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_KeyCount_93_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_KeyCount_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_KeyCount_93_SyncCell<T> {}
unsafe impl<T> Send for CNC_KeyCount_93_SyncCell<T> {}

unsafe fn __static_init_CNC_KeyCount_93() -> CNC_KeyCount_93_SyncCell<i32> {
    CNC_KeyCount_93_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_KeyCount_93: std::sync::OnceLock<CNC_KeyCount_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyCount_93_get() -> &'static i32 {
    &CNC_KeyCount_93.get_or_init(|| unsafe { __static_init_CNC_KeyCount_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyCount_93_get_mut() -> &'static mut i32 {
    let cell = CNC_KeyCount_93.get_or_init(|| unsafe { __static_init_CNC_KeyCount_93() });
    &mut (*(cell as *const CNC_KeyCount_93_SyncCell<i32> as *mut CNC_KeyCount_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_PendingKey_94_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_PendingKey_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_PendingKey_94_SyncCell<T> {}
unsafe impl<T> Send for CNC_PendingKey_94_SyncCell<T> {}

unsafe fn __static_init_CNC_PendingKey_94() -> CNC_PendingKey_94_SyncCell<i32> {
    CNC_PendingKey_94_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_PendingKey_94: std::sync::OnceLock<CNC_PendingKey_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_PendingKey_94_get() -> &'static i32 {
    &CNC_PendingKey_94.get_or_init(|| unsafe { __static_init_CNC_PendingKey_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_PendingKey_94_get_mut() -> &'static mut i32 {
    let cell = CNC_PendingKey_94.get_or_init(|| unsafe { __static_init_CNC_PendingKey_94() });
    &mut (*(cell as *const CNC_PendingKey_94_SyncCell<i32> as *mut CNC_PendingKey_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ArmAfterClears_95_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ArmAfterClears_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ArmAfterClears_95_SyncCell<T> {}
unsafe impl<T> Send for CNC_ArmAfterClears_95_SyncCell<T> {}

unsafe fn __static_init_CNC_ArmAfterClears_95() -> CNC_ArmAfterClears_95_SyncCell<i32> {
    CNC_ArmAfterClears_95_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static CNC_ArmAfterClears_95: std::sync::OnceLock<CNC_ArmAfterClears_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ArmAfterClears_95_get() -> &'static i32 {
    &CNC_ArmAfterClears_95.get_or_init(|| unsafe { __static_init_CNC_ArmAfterClears_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ArmAfterClears_95_get_mut() -> &'static mut i32 {
    let cell = CNC_ArmAfterClears_95.get_or_init(|| unsafe { __static_init_CNC_ArmAfterClears_95() });
    &mut (*(cell as *const CNC_ArmAfterClears_95_SyncCell<i32> as *mut CNC_ArmAfterClears_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ArmedKey_96_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ArmedKey_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ArmedKey_96_SyncCell<T> {}
unsafe impl<T> Send for CNC_ArmedKey_96_SyncCell<T> {}

unsafe fn __static_init_CNC_ArmedKey_96() -> CNC_ArmedKey_96_SyncCell<i32> {
    CNC_ArmedKey_96_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_ArmedKey_96: std::sync::OnceLock<CNC_ArmedKey_96_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ArmedKey_96_get() -> &'static i32 {
    &CNC_ArmedKey_96.get_or_init(|| unsafe { __static_init_CNC_ArmedKey_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ArmedKey_96_get_mut() -> &'static mut i32 {
    let cell = CNC_ArmedKey_96.get_or_init(|| unsafe { __static_init_CNC_ArmedKey_96() });
    &mut (*(cell as *const CNC_ArmedKey_96_SyncCell<i32> as *mut CNC_ArmedKey_96_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ClearsSeen_97_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ClearsSeen_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ClearsSeen_97_SyncCell<T> {}
unsafe impl<T> Send for CNC_ClearsSeen_97_SyncCell<T> {}

unsafe fn __static_init_CNC_ClearsSeen_97() -> CNC_ClearsSeen_97_SyncCell<i32> {
    CNC_ClearsSeen_97_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_ClearsSeen_97: std::sync::OnceLock<CNC_ClearsSeen_97_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClearsSeen_97_get() -> &'static i32 {
    &CNC_ClearsSeen_97.get_or_init(|| unsafe { __static_init_CNC_ClearsSeen_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClearsSeen_97_get_mut() -> &'static mut i32 {
    let cell = CNC_ClearsSeen_97.get_or_init(|| unsafe { __static_init_CNC_ClearsSeen_97() });
    &mut (*(cell as *const CNC_ClearsSeen_97_SyncCell<i32> as *mut CNC_ClearsSeen_97_SyncCell<i32>)).0
}
impl KeyboardClass {
pub unsafe fn Clear() {
        (unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_KeyboardClear as i32),
                (*CNC_KeyCount_93_get_mut()),
                (*CNC_PendingKey_94_get_mut()),
                0,
                0,
                0,
            )
        });
        (*CNC_Record_85_get_mut())
            .KeyboardClears
            .postfix_inc();
        (*CNC_KeyHead_92_get_mut()) = 0;
        (*CNC_KeyCount_93_get_mut()) = 0;
        (*CNC_ClearsSeen_97_get_mut()).postfix_inc();
        if ((*CNC_ArmAfterClears_95_get_mut()) >= (0))
            && ((*CNC_ClearsSeen_97_get_mut())
                >= (*CNC_ArmAfterClears_95_get_mut()))
        {
            (*CNC_PendingKey_94_get_mut()) =
                (*CNC_ArmedKey_96_get_mut());
            (*CNC_ArmAfterClears_95_get_mut()) = -1_i32;
        }
    }
pub unsafe fn Check() -> i32 {
        (*CNC_Record_85_get_mut())
            .KeyboardChecks
            .postfix_inc();
        return if (((*CNC_PendingKey_94_get_mut()) != (0))
            || ((*CNC_KeyCount_93_get_mut()) > (0)))
        {
            1
        } else {
            0
        };
    }
pub unsafe fn Get() -> i32 {
        let mut key: i32 = 0_i32;
        (*CNC_Record_85_get_mut())
            .KeyboardGets
            .postfix_inc();
        if ((*CNC_PendingKey_94_get_mut()) != (0)) {
            key = (*CNC_PendingKey_94_get_mut());
            (*CNC_PendingKey_94_get_mut()) = 0;
            return key;
        }
        if ((*CNC_KeyCount_93_get_mut()) <= (0)) {
            return 0;
        }
        key = (*CNC_Keys_91_get_mut())
            [(*CNC_KeyHead_92_get_mut()) as usize];
        (*CNC_KeyHead_92_get_mut()) =
            (((*CNC_KeyHead_92_get_mut()) + (1)) & (255));
        (*CNC_KeyCount_93_get_mut()).postfix_dec();
        return key;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseObject_98_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseObject_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseObject_98_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseObject_98_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseObject_98() -> CNC_MouseObject_98_SyncCell<MouseClass> {
    CNC_MouseObject_98_SyncCell(unsafe {  <MouseClass>::default()
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseObject_98: std::sync::OnceLock<CNC_MouseObject_98_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseObject_98_get() -> &'static MouseClass {
    &CNC_MouseObject_98.get_or_init(|| unsafe { __static_init_CNC_MouseObject_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseObject_98_get_mut() -> &'static mut MouseClass {
    let cell = CNC_MouseObject_98.get_or_init(|| unsafe { __static_init_CNC_MouseObject_98() });
    &mut (*(cell as *const CNC_MouseObject_98_SyncCell<MouseClass> as *mut CNC_MouseObject_98_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_0_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_0_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_0_SyncCell<T> {}

unsafe fn __static_init_WWMouse_0() -> WWMouse_0_SyncCell<*mut MouseClass> {
    WWMouse_0_SyncCell(unsafe {
        (&raw mut (*CNC_MouseObject_98_get_mut())
            as *mut MouseClass)

    })
}

/// The static, initialised exactly once.
pub static WWMouse_0: std::sync::OnceLock<WWMouse_0_SyncCell<*mut MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_0_get() -> &'static *mut MouseClass {
    &WWMouse_0.get_or_init(|| unsafe { __static_init_WWMouse_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_0_get_mut() -> &'static mut *mut MouseClass {
    let cell = WWMouse_0.get_or_init(|| unsafe { __static_init_WWMouse_0() });
    &mut (*(cell as *const WWMouse_0_SyncCell<*mut MouseClass> as *mut WWMouse_0_SyncCell<*mut MouseClass>)).0
}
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_1_SyncCell<T> {}
unsafe impl<T> Send for Theme_1_SyncCell<T> {}

unsafe fn __static_init_Theme_1() -> Theme_1_SyncCell<ThemeClass> {
    Theme_1_SyncCell(unsafe {  <ThemeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Theme_1: std::sync::OnceLock<Theme_1_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_1_get() -> &'static ThemeClass {
    &Theme_1.get_or_init(|| unsafe { __static_init_Theme_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_1_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_1.get_or_init(|| unsafe { __static_init_Theme_1() });
    &mut (*(cell as *const Theme_1_SyncCell<ThemeClass> as *mut Theme_1_SyncCell<ThemeClass>)).0
}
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_2_SyncCell<T> {}
unsafe impl<T> Send for Options_2_SyncCell<T> {}

unsafe fn __static_init_Options_2() -> Options_2_SyncCell<OptionsClass> {
    Options_2_SyncCell(unsafe {  <OptionsClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Options_2: std::sync::OnceLock<Options_2_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_2_get() -> &'static OptionsClass {
    &Options_2.get_or_init(|| unsafe { __static_init_Options_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_2_get_mut() -> &'static mut OptionsClass {
    let cell = Options_2.get_or_init(|| unsafe { __static_init_Options_2() });
    &mut (*(cell as *const Options_2_SyncCell<OptionsClass> as *mut Options_2_SyncCell<OptionsClass>)).0
}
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlitList_3_SyncCell<T>(T);
impl<T> std::ops::Deref for BlitList_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlitList_3_SyncCell<T> {}
unsafe impl<T> Send for BlitList_3_SyncCell<T> {}

unsafe fn __static_init_BlitList_3() -> BlitList_3_SyncCell<BlitListClass> {
    BlitList_3_SyncCell(unsafe {  <BlitListClass>::default()
    })
}

/// The static, initialised exactly once.
pub static BlitList_3: std::sync::OnceLock<BlitList_3_SyncCell<BlitListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlitList_3_get() -> &'static BlitListClass {
    &BlitList_3.get_or_init(|| unsafe { __static_init_BlitList_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlitList_3_get_mut() -> &'static mut BlitListClass {
    let cell = BlitList_3.get_or_init(|| unsafe { __static_init_BlitList_3() });
    &mut (*(cell as *const BlitList_3_SyncCell<BlitListClass> as *mut BlitList_3_SyncCell<BlitListClass>)).0
}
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Countdown_99_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Countdown_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Countdown_99_SyncCell<T> {}
unsafe impl<T> Send for CNC_Countdown_99_SyncCell<T> {}

unsafe fn __static_init_CNC_Countdown_99() -> CNC_Countdown_99_SyncCell<i32> {
    CNC_Countdown_99_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Countdown_99: std::sync::OnceLock<CNC_Countdown_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Countdown_99_get() -> &'static i32 {
    &CNC_Countdown_99.get_or_init(|| unsafe { __static_init_CNC_Countdown_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Countdown_99_get_mut() -> &'static mut i32 {
    let cell = CNC_Countdown_99.get_or_init(|| unsafe { __static_init_CNC_Countdown_99() });
    &mut (*(cell as *const CNC_Countdown_99_SyncCell<i32> as *mut CNC_Countdown_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownTimer_4_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownTimer_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownTimer_4_SyncCell<T> {}
unsafe impl<T> Send for CountDownTimer_4_SyncCell<T> {}

unsafe fn __static_init_CountDownTimer_4() -> CountDownTimer_4_SyncCell<CDTimerClass> {
    CountDownTimer_4_SyncCell(unsafe {  <CDTimerClass>::default()
    })
}

/// The static, initialised exactly once.
pub static CountDownTimer_4: std::sync::OnceLock<CountDownTimer_4_SyncCell<CDTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_4_get() -> &'static CDTimerClass {
    &CountDownTimer_4.get_or_init(|| unsafe { __static_init_CountDownTimer_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_4_get_mut() -> &'static mut CDTimerClass {
    let cell = CountDownTimer_4.get_or_init(|| unsafe { __static_init_CountDownTimer_4() });
    &mut (*(cell as *const CountDownTimer_4_SyncCell<CDTimerClass> as *mut CountDownTimer_4_SyncCell<CDTimerClass>)).0
}
impl CDTimerClass {
pub unsafe fn Time(this: *mut Self) -> i32 {
        return (*CNC_Countdown_99_get_mut());
    }
pub unsafe fn Set(this: *mut Self, mut value: i32) {
        (*CNC_Countdown_99_get_mut()) = value;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_PlayerType_84_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_PlayerType_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_PlayerType_84_SyncCell<T> {}
unsafe impl<T> Send for CNC_PlayerType_84_SyncCell<T> {}

unsafe fn __static_init_CNC_PlayerType_84() -> CNC_PlayerType_84_SyncCell<HouseTypeClass> {
    CNC_PlayerType_84_SyncCell(unsafe {
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CNC_PlayerType_84: std::sync::OnceLock<CNC_PlayerType_84_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_PlayerType_84_get() -> &'static HouseTypeClass {
    &CNC_PlayerType_84.get_or_init(|| unsafe { __static_init_CNC_PlayerType_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_PlayerType_84_get_mut() -> &'static mut HouseTypeClass {
    let cell = CNC_PlayerType_84.get_or_init(|| unsafe { __static_init_CNC_PlayerType_84() });
    &mut (*(cell as *const CNC_PlayerType_84_SyncCell<HouseTypeClass> as *mut CNC_PlayerType_84_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Player_100_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Player_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Player_100_SyncCell<T> {}
unsafe impl<T> Send for CNC_Player_100_SyncCell<T> {}

unsafe fn __static_init_CNC_Player_100() -> CNC_Player_100_SyncCell<HouseClass> {
    CNC_Player_100_SyncCell(unsafe {
        {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CNC_Player_100: std::sync::OnceLock<CNC_Player_100_SyncCell<HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Player_100_get() -> &'static HouseClass {
    &CNC_Player_100.get_or_init(|| unsafe { __static_init_CNC_Player_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Player_100_get_mut() -> &'static mut HouseClass {
    let cell = CNC_Player_100.get_or_init(|| unsafe { __static_init_CNC_Player_100() });
    &mut (*(cell as *const CNC_Player_100_SyncCell<HouseClass> as *mut CNC_Player_100_SyncCell<HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_5_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_5_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_5_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_5() -> PlayerPtr_5_SyncCell<*mut HouseClass> {
    PlayerPtr_5_SyncCell(unsafe {
        (&raw mut (*CNC_Player_100_get_mut())
            as *mut HouseClass)

    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_5: std::sync::OnceLock<PlayerPtr_5_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_5_get() -> &'static *mut HouseClass {
    &PlayerPtr_5.get_or_init(|| unsafe { __static_init_PlayerPtr_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_5_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_5.get_or_init(|| unsafe { __static_init_PlayerPtr_5() });
    &mut (*(cell as *const PlayerPtr_5_SyncCell<*mut HouseClass> as *mut PlayerPtr_5_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreObjs_6_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreObjs_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreObjs_6_SyncCell<T> {}
unsafe impl<T> Send for ScoreObjs_6_SyncCell<T> {}

unsafe fn __static_init_ScoreObjs_6() -> ScoreObjs_6_SyncCell<[*mut c_void; 8]> {
    ScoreObjs_6_SyncCell(unsafe {  [std::ptr::null_mut(); 8]
    })
}

/// The static, initialised exactly once.
pub static ScoreObjs_6: std::sync::OnceLock<ScoreObjs_6_SyncCell<[*mut c_void; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_6_get() -> &'static [*mut c_void; 8] {
    &ScoreObjs_6.get_or_init(|| unsafe { __static_init_ScoreObjs_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_6_get_mut() -> &'static mut [*mut c_void; 8] {
    let cell = ScoreObjs_6.get_or_init(|| unsafe { __static_init_ScoreObjs_6() });
    &mut (*(cell as *const ScoreObjs_6_SyncCell<[*mut c_void; 8]> as *mut ScoreObjs_6_SyncCell<[*mut c_void; 8]>)).0
}
pub unsafe fn Alloc_Object_55(mut object: *mut ScorePrintClass) -> *mut c_void {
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
            if !(!((*ScoreObjs_6_get_mut())[(slot) as usize])
                .is_null())
            {
                (*ScoreObjs_6_get_mut())[(slot) as usize] =
                    (object as *mut c_void);
                break 'loop_;
            }
        }
        slot.postfix_inc();
    }
    return (object as *mut c_void);
}
pub unsafe fn Alloc_Object_52(mut object: *mut MultiStagePrintClass) -> *mut c_void {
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
    return (object as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_7_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_7_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_7_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_7() -> SeenBuff_7_SyncCell<GraphicBufferClass> {
    SeenBuff_7_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_7: std::sync::OnceLock<SeenBuff_7_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_7_get() -> &'static GraphicBufferClass {
    &SeenBuff_7.get_or_init(|| unsafe { __static_init_SeenBuff_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_7_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_7.get_or_init(|| unsafe { __static_init_SeenBuff_7() });
    &mut (*(cell as *const SeenBuff_7_SyncCell<GraphicBufferClass> as *mut SeenBuff_7_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_8_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_8_SyncCell<T> {}
unsafe impl<T> Send for HidPage_8_SyncCell<T> {}

unsafe fn __static_init_HidPage_8() -> HidPage_8_SyncCell<GraphicBufferClass> {
    HidPage_8_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_8: std::sync::OnceLock<HidPage_8_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_8_get() -> &'static GraphicBufferClass {
    &HidPage_8.get_or_init(|| unsafe { __static_init_HidPage_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_8_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_8.get_or_init(|| unsafe { __static_init_HidPage_8() });
    &mut (*(cell as *const HidPage_8_SyncCell<GraphicBufferClass> as *mut HidPage_8_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SysMemPage_9_SyncCell<T>(T);
impl<T> std::ops::Deref for SysMemPage_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SysMemPage_9_SyncCell<T> {}
unsafe impl<T> Send for SysMemPage_9_SyncCell<T> {}

unsafe fn __static_init_SysMemPage_9() -> SysMemPage_9_SyncCell<GraphicBufferClass> {
    SysMemPage_9_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static SysMemPage_9: std::sync::OnceLock<SysMemPage_9_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_9_get() -> &'static GraphicBufferClass {
    &SysMemPage_9.get_or_init(|| unsafe { __static_init_SysMemPage_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_9_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SysMemPage_9.get_or_init(|| unsafe { __static_init_SysMemPage_9() });
    &mut (*(cell as *const SysMemPage_9_SyncCell<GraphicBufferClass> as *mut SysMemPage_9_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_10_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_10_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_10_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_10() -> HiddenPage_10_SyncCell<GraphicBufferClass> {
    HiddenPage_10_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static HiddenPage_10: std::sync::OnceLock<HiddenPage_10_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_10_get() -> &'static GraphicBufferClass {
    &HiddenPage_10.get_or_init(|| unsafe { __static_init_HiddenPage_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_10_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_10.get_or_init(|| unsafe { __static_init_HiddenPage_10() });
    &mut (*(cell as *const HiddenPage_10_SyncCell<GraphicBufferClass> as *mut HiddenPage_10_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PseudoSeenBuff_11_SyncCell<T>(T);
impl<T> std::ops::Deref for PseudoSeenBuff_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PseudoSeenBuff_11_SyncCell<T> {}
unsafe impl<T> Send for PseudoSeenBuff_11_SyncCell<T> {}

unsafe fn __static_init_PseudoSeenBuff_11() -> PseudoSeenBuff_11_SyncCell<*mut GraphicBufferClass> {
    PseudoSeenBuff_11_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PseudoSeenBuff_11: std::sync::OnceLock<PseudoSeenBuff_11_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_11_get() -> &'static *mut GraphicBufferClass {
    &PseudoSeenBuff_11.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_11_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = PseudoSeenBuff_11.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_11() });
    &mut (*(cell as *const PseudoSeenBuff_11_SyncCell<*mut GraphicBufferClass> as *mut PseudoSeenBuff_11_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TextPrintBuffer_12_SyncCell<T>(T);
impl<T> std::ops::Deref for TextPrintBuffer_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TextPrintBuffer_12_SyncCell<T> {}
unsafe impl<T> Send for TextPrintBuffer_12_SyncCell<T> {}

unsafe fn __static_init_TextPrintBuffer_12() -> TextPrintBuffer_12_SyncCell<*mut GraphicBufferClass> {
    TextPrintBuffer_12_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TextPrintBuffer_12: std::sync::OnceLock<TextPrintBuffer_12_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TextPrintBuffer_12_get() -> &'static *mut GraphicBufferClass {
    &TextPrintBuffer_12.get_or_init(|| unsafe { __static_init_TextPrintBuffer_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TextPrintBuffer_12_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = TextPrintBuffer_12.get_or_init(|| unsafe { __static_init_TextPrintBuffer_12() });
    &mut (*(cell as *const TextPrintBuffer_12_SyncCell<*mut GraphicBufferClass> as *mut TextPrintBuffer_12_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_BlackPal_101_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_BlackPal_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_BlackPal_101_SyncCell<T> {}
unsafe impl<T> Send for CNC_BlackPal_101_SyncCell<T> {}

unsafe fn __static_init_CNC_BlackPal_101() -> CNC_BlackPal_101_SyncCell<[u8; 768]> {
    CNC_BlackPal_101_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static CNC_BlackPal_101: std::sync::OnceLock<CNC_BlackPal_101_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_BlackPal_101_get() -> &'static [u8; 768] {
    &CNC_BlackPal_101.get_or_init(|| unsafe { __static_init_CNC_BlackPal_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_BlackPal_101_get_mut() -> &'static mut [u8; 768] {
    let cell = CNC_BlackPal_101.get_or_init(|| unsafe { __static_init_CNC_BlackPal_101() });
    &mut (*(cell as *const CNC_BlackPal_101_SyncCell<[u8; 768]> as *mut CNC_BlackPal_101_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_GamePal_102_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_GamePal_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_GamePal_102_SyncCell<T> {}
unsafe impl<T> Send for CNC_GamePal_102_SyncCell<T> {}

unsafe fn __static_init_CNC_GamePal_102() -> CNC_GamePal_102_SyncCell<[u8; 768]> {
    CNC_GamePal_102_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static CNC_GamePal_102: std::sync::OnceLock<CNC_GamePal_102_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_GamePal_102_get() -> &'static [u8; 768] {
    &CNC_GamePal_102.get_or_init(|| unsafe { __static_init_CNC_GamePal_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_GamePal_102_get_mut() -> &'static mut [u8; 768] {
    let cell = CNC_GamePal_102.get_or_init(|| unsafe { __static_init_CNC_GamePal_102() });
    &mut (*(cell as *const CNC_GamePal_102_SyncCell<[u8; 768]> as *mut CNC_GamePal_102_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_CurPal_103_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_CurPal_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_CurPal_103_SyncCell<T> {}
unsafe impl<T> Send for CNC_CurPal_103_SyncCell<T> {}

unsafe fn __static_init_CNC_CurPal_103() -> CNC_CurPal_103_SyncCell<[u8; 768]> {
    CNC_CurPal_103_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static CNC_CurPal_103: std::sync::OnceLock<CNC_CurPal_103_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_CurPal_103_get() -> &'static [u8; 768] {
    &CNC_CurPal_103.get_or_init(|| unsafe { __static_init_CNC_CurPal_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_CurPal_103_get_mut() -> &'static mut [u8; 768] {
    let cell = CNC_CurPal_103.get_or_init(|| unsafe { __static_init_CNC_CurPal_103() });
    &mut (*(cell as *const CNC_CurPal_103_SyncCell<[u8; 768]> as *mut CNC_CurPal_103_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_13_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_13_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_13_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_13() -> BlackPalette_13_SyncCell<*mut u8> {
    BlackPalette_13_SyncCell(unsafe {
        (*CNC_BlackPal_101_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static BlackPalette_13: std::sync::OnceLock<BlackPalette_13_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_13_get() -> &'static *mut u8 {
    &BlackPalette_13.get_or_init(|| unsafe { __static_init_BlackPalette_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_13_get_mut() -> &'static mut *mut u8 {
    let cell = BlackPalette_13.get_or_init(|| unsafe { __static_init_BlackPalette_13() });
    &mut (*(cell as *const BlackPalette_13_SyncCell<*mut u8> as *mut BlackPalette_13_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_14_SyncCell<T> {}
unsafe impl<T> Send for Palette_14_SyncCell<T> {}

unsafe fn __static_init_Palette_14() -> Palette_14_SyncCell<*mut u8> {
    Palette_14_SyncCell(unsafe {
    (*CNC_GamePal_102_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static Palette_14: std::sync::OnceLock<Palette_14_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_14_get() -> &'static *mut u8 {
    &Palette_14.get_or_init(|| unsafe { __static_init_Palette_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_14_get_mut() -> &'static mut *mut u8 {
    let cell = Palette_14.get_or_init(|| unsafe { __static_init_Palette_14() });
    &mut (*(cell as *const Palette_14_SyncCell<*mut u8> as *mut Palette_14_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_15_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_15_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_15() -> CurrentPalette_15_SyncCell<*mut u8> {
    CurrentPalette_15_SyncCell(unsafe {
        (*CNC_CurPal_103_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_15: std::sync::OnceLock<CurrentPalette_15_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_15_get() -> &'static *mut u8 {
    &CurrentPalette_15.get_or_init(|| unsafe { __static_init_CurrentPalette_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_15_get_mut() -> &'static mut *mut u8 {
    let cell = CurrentPalette_15.get_or_init(|| unsafe { __static_init_CurrentPalette_15() });
    &mut (*(cell as *const CurrentPalette_15_SyncCell<*mut u8> as *mut CurrentPalette_15_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolationPalette_16_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolationPalette_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolationPalette_16_SyncCell<T> {}
unsafe impl<T> Send for InterpolationPalette_16_SyncCell<T> {}

unsafe fn __static_init_InterpolationPalette_16() -> InterpolationPalette_16_SyncCell<*mut u8> {
    InterpolationPalette_16_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static InterpolationPalette_16: std::sync::OnceLock<InterpolationPalette_16_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPalette_16_get() -> &'static *mut u8 {
    &InterpolationPalette_16.get_or_init(|| unsafe { __static_init_InterpolationPalette_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPalette_16_get_mut() -> &'static mut *mut u8 {
    let cell = InterpolationPalette_16.get_or_init(|| unsafe { __static_init_InterpolationPalette_16() });
    &mut (*(cell as *const InterpolationPalette_16_SyncCell<*mut u8> as *mut InterpolationPalette_16_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolationPaletteChanged_17_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolationPaletteChanged_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolationPaletteChanged_17_SyncCell<T> {}
unsafe impl<T> Send for InterpolationPaletteChanged_17_SyncCell<T> {}

unsafe fn __static_init_InterpolationPaletteChanged_17() -> InterpolationPaletteChanged_17_SyncCell<i32> {
    InterpolationPaletteChanged_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static InterpolationPaletteChanged_17: std::sync::OnceLock<InterpolationPaletteChanged_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPaletteChanged_17_get() -> &'static i32 {
    &InterpolationPaletteChanged_17.get_or_init(|| unsafe { __static_init_InterpolationPaletteChanged_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPaletteChanged_17_get_mut() -> &'static mut i32 {
    let cell = InterpolationPaletteChanged_17.get_or_init(|| unsafe { __static_init_InterpolationPaletteChanged_17() });
    &mut (*(cell as *const InterpolationPaletteChanged_17_SyncCell<i32> as *mut InterpolationPaletteChanged_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_18_SyncCell<T> {}
unsafe impl<T> Send for Scenario_18_SyncCell<T> {}

unsafe fn __static_init_Scenario_18() -> Scenario_18_SyncCell<i32> {
    Scenario_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Scenario_18: std::sync::OnceLock<Scenario_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_18_get() -> &'static i32 {
    &Scenario_18.get_or_init(|| unsafe { __static_init_Scenario_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_18_get_mut() -> &'static mut i32 {
    let cell = Scenario_18.get_or_init(|| unsafe { __static_init_Scenario_18() });
    &mut (*(cell as *const Scenario_18_SyncCell<i32> as *mut Scenario_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenDir_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenDir_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenDir_19_SyncCell<T> {}
unsafe impl<T> Send for ScenDir_19_SyncCell<T> {}

unsafe fn __static_init_ScenDir_19() -> ScenDir_19_SyncCell<ScenarioDirType> {
    ScenDir_19_SyncCell(unsafe {  ScenarioDirType_SCEN_DIR_EAST
    })
}

/// The static, initialised exactly once.
pub static ScenDir_19: std::sync::OnceLock<ScenDir_19_SyncCell<ScenarioDirType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_19_get() -> &'static ScenarioDirType {
    &ScenDir_19.get_or_init(|| unsafe { __static_init_ScenDir_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_19_get_mut() -> &'static mut ScenarioDirType {
    let cell = ScenDir_19.get_or_init(|| unsafe { __static_init_ScenDir_19() });
    &mut (*(cell as *const ScenDir_19_SyncCell<ScenarioDirType> as *mut ScenDir_19_SyncCell<ScenarioDirType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenVar_20_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenVar_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenVar_20_SyncCell<T> {}
unsafe impl<T> Send for ScenVar_20_SyncCell<T> {}

unsafe fn __static_init_ScenVar_20() -> ScenVar_20_SyncCell<ScenarioVarType> {
    ScenVar_20_SyncCell(unsafe {  ScenarioVarType_SCEN_VAR_NONE
    })
}

/// The static, initialised exactly once.
pub static ScenVar_20: std::sync::OnceLock<ScenVar_20_SyncCell<ScenarioVarType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_20_get() -> &'static ScenarioVarType {
    &ScenVar_20.get_or_init(|| unsafe { __static_init_ScenVar_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_20_get_mut() -> &'static mut ScenarioVarType {
    let cell = ScenVar_20.get_or_init(|| unsafe { __static_init_ScenVar_20() });
    &mut (*(cell as *const ScenVar_20_SyncCell<ScenarioVarType> as *mut ScenVar_20_SyncCell<ScenarioVarType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ControlQ_21_SyncCell<T>(T);
impl<T> std::ops::Deref for ControlQ_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ControlQ_21_SyncCell<T> {}
unsafe impl<T> Send for ControlQ_21_SyncCell<T> {}

unsafe fn __static_init_ControlQ_21() -> ControlQ_21_SyncCell<i32> {
    ControlQ_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ControlQ_21: std::sync::OnceLock<ControlQ_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_21_get() -> &'static i32 {
    &ControlQ_21.get_or_init(|| unsafe { __static_init_ControlQ_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_21_get_mut() -> &'static mut i32 {
    let cell = ControlQ_21.get_or_init(|| unsafe { __static_init_ControlQ_21() });
    &mut (*(cell as *const ControlQ_21_SyncCell<i32> as *mut ControlQ_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreFontPtr_22_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreFontPtr_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreFontPtr_22_SyncCell<T> {}
unsafe impl<T> Send for ScoreFontPtr_22_SyncCell<T> {}

unsafe fn __static_init_ScoreFontPtr_22() -> ScoreFontPtr_22_SyncCell<*mut c_void> {
    ScoreFontPtr_22_SyncCell(unsafe {  (1_usize as *mut c_void)
    })
}

/// The static, initialised exactly once.
pub static ScoreFontPtr_22: std::sync::OnceLock<ScoreFontPtr_22_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_22_get() -> &'static *mut c_void {
    &ScoreFontPtr_22.get_or_init(|| unsafe { __static_init_ScoreFontPtr_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_22_get_mut() -> &'static mut *mut c_void {
    let cell = ScoreFontPtr_22.get_or_init(|| unsafe { __static_init_ScoreFontPtr_22() });
    &mut (*(cell as *const ScoreFontPtr_22_SyncCell<*mut c_void> as *mut ScoreFontPtr_22_SyncCell<*mut c_void>)).0
}
pub unsafe fn Set_Font_33(mut font: *mut c_void) -> *mut c_void {
    let mut code: i32 = 0;
    if ((font) == (*ScoreFontPtr_22_get_mut())) {
        code = 1;
    } else if ((font) == (2_usize as *mut c_void)) {
        code = 2;
    }
    (unsafe { CNC_Rec_88((CNC_MapselTD_EventCode_EV_SetFont as i32), code, 0, 0, 0, 0) });
    return (((if ((code) == (1)) { 2 } else { 1 }) as usize) as *mut c_void);
}
pub unsafe fn Set_Font_Palette_34(mut pal: *const c_char) {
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
    if ((pal) == (*BlackPalette_13_get_mut())) {
        which = 1;
    } else if ((pal) == (*Palette_14_get_mut())) {
        which = 2;
    } else if ((pal) == (*CurrentPalette_15_get_mut())) {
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
pub unsafe fn Read_Interpolation_Palette_38(mut name: *const c_char) {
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
pub unsafe fn Write_Interpolation_Palette_48(mut name: *const c_char) {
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
    mut palname: *const c_char,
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
    mut callback: Option<
unsafe fn()>,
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
pub unsafe fn Text_String_53(mut id: i32) -> *const c_char {
    (unsafe {
        cnc_sprintf(
            (*buffer_104_get_mut()).as_mut_ptr(),
            c"T%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return ((*buffer_104_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_104_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_104_SyncCell<T> {}
unsafe impl<T> Send for buffer_104_SyncCell<T> {}

unsafe fn __static_init_buffer_104() -> buffer_104_SyncCell<[c_char; 32]> {
    buffer_104_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static buffer_104: std::sync::OnceLock<buffer_104_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_104_get() -> &'static [c_char; 32] {
    &buffer_104.get_or_init(|| unsafe { __static_init_buffer_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_104_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_104.get_or_init(|| unsafe { __static_init_buffer_104() });
    &mut (*(cell as *const buffer_104_SyncCell<[c_char; 32]> as *mut buffer_104_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn String_Pixel_Width_54(mut text: *const c_char) -> i32 {
    return (((cnc_strlen(text)) as i32) * (6));
}
pub unsafe fn Call_Back_44() {
    (*CNC_Record_85_get_mut())
        .CallbackCalls
        .postfix_inc();
    if ((*CNC_Countdown_99_get_mut()) > (0)) {
        (*CNC_Countdown_99_get_mut()).postfix_dec();
    }
}
pub unsafe fn Call_Back_Delay_46(mut time: i32) {
    let mut slot: i32 = 0_i32;
    (*CNC_Record_85_get_mut())
        .DelayCalls
        .postfix_inc();
    (*CNC_Record_85_get_mut()).DelayTotal += time;
    slot = 0;
    'loop_: while ((slot) < (8)) {
        'for_body: {
            if !((*ScoreObjs_6_get_mut())[(slot) as usize])
                .is_null()
            {
                (*ScoreObjs_6_get_mut())[(slot) as usize] =
                    std::ptr::null_mut();
                break 'loop_;
            }
        }
        slot.postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_RngState_105_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_RngState_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_RngState_105_SyncCell<T> {}
unsafe impl<T> Send for CNC_RngState_105_SyncCell<T> {}

unsafe fn __static_init_CNC_RngState_105() -> CNC_RngState_105_SyncCell<u32> {
    CNC_RngState_105_SyncCell(unsafe {  12345_u32
    })
}

/// The static, initialised exactly once.
pub static CNC_RngState_105: std::sync::OnceLock<CNC_RngState_105_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_RngState_105_get() -> &'static u32 {
    &CNC_RngState_105.get_or_init(|| unsafe { __static_init_CNC_RngState_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_RngState_105_get_mut() -> &'static mut u32 {
    let cell = CNC_RngState_105.get_or_init(|| unsafe { __static_init_CNC_RngState_105() });
    &mut (*(cell as *const CNC_RngState_105_SyncCell<u32> as *mut CNC_RngState_105_SyncCell<u32>)).0
}
pub unsafe fn IRandom_77(mut lo: i32, mut hi: i32) -> i32 {
    let mut range: u32 = 0_u32;
    (*CNC_RngState_105_get_mut()) =
        ((*CNC_RngState_105_get_mut())
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    if ((hi) <= (lo)) {
        return lo;
    }
    range = ((((hi) - (lo)) + (1)) as u32);
    return ((lo)
        + (((((*CNC_RngState_105_get_mut()) >> (16))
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseX_106_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseX_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseX_106_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseX_106_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseX_106() -> CNC_MouseX_106_SyncCell<i32> {
    CNC_MouseX_106_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseX_106: std::sync::OnceLock<CNC_MouseX_106_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseX_106_get() -> &'static i32 {
    &CNC_MouseX_106.get_or_init(|| unsafe { __static_init_CNC_MouseX_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseX_106_get_mut() -> &'static mut i32 {
    let cell = CNC_MouseX_106.get_or_init(|| unsafe { __static_init_CNC_MouseX_106() });
    &mut (*(cell as *const CNC_MouseX_106_SyncCell<i32> as *mut CNC_MouseX_106_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseY_107_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseY_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseY_107_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseY_107_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseY_107() -> CNC_MouseY_107_SyncCell<i32> {
    CNC_MouseY_107_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseY_107: std::sync::OnceLock<CNC_MouseY_107_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseY_107_get() -> &'static i32 {
    &CNC_MouseY_107.get_or_init(|| unsafe { __static_init_CNC_MouseY_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseY_107_get_mut() -> &'static mut i32 {
    let cell = CNC_MouseY_107.get_or_init(|| unsafe { __static_init_CNC_MouseY_107() });
    &mut (*(cell as *const CNC_MouseY_107_SyncCell<i32> as *mut CNC_MouseY_107_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseState_108_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseState_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseState_108_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseState_108_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseState_108() -> CNC_MouseState_108_SyncCell<i32> {
    CNC_MouseState_108_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseState_108: std::sync::OnceLock<CNC_MouseState_108_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseState_108_get() -> &'static i32 {
    &CNC_MouseState_108.get_or_init(|| unsafe { __static_init_CNC_MouseState_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseState_108_get_mut() -> &'static mut i32 {
    let cell = CNC_MouseState_108.get_or_init(|| unsafe { __static_init_CNC_MouseState_108() });
    &mut (*(cell as *const CNC_MouseState_108_SyncCell<i32> as *mut CNC_MouseState_108_SyncCell<i32>)).0
}
pub unsafe fn Show_Mouse_59() {
    (unsafe {
        CNC_Rec_88(
            (CNC_MapselTD_EventCode_EV_ShowMouse as i32),
            (*CNC_MouseState_108_get_mut()),
            0,
            0,
            0,
            0,
        )
    });
    if ((*CNC_MouseState_108_get_mut()) > (0)) {
        (*CNC_MouseState_108_get_mut()).postfix_dec();
    }
}
pub unsafe fn Get_Mouse_X_60() -> i32 {
    return (*CNC_MouseX_106_get_mut());
}
pub unsafe fn Get_Mouse_Y_61() -> i32 {
    return (*CNC_MouseY_107_get_mut());
}
pub unsafe fn Get_Mouse_State_58() -> i32 {
    (*CNC_Record_85_get_mut())
        .MouseStateCalls
        .postfix_inc();
    return (*CNC_MouseState_108_get_mut());
}
pub unsafe fn Play_Sample_42(
    mut sample: *const c_void,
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
#[derive(Copy, Clone)]
pub struct CNC_AnimRec {
    pub Name: [c_char; 64],
    pub Frames: i32,
}
impl Default for CNC_AnimRec {
    fn default() -> Self {
        unsafe {
            CNC_AnimRec {
                Name: [(0 as c_char); 64],
                Frames: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Anims_109_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Anims_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Anims_109_SyncCell<T> {}
unsafe impl<T> Send for CNC_Anims_109_SyncCell<T> {}

unsafe fn __static_init_CNC_Anims_109() -> CNC_Anims_109_SyncCell<[CNC_AnimRec; 16]> {
    CNC_Anims_109_SyncCell(unsafe {  [<CNC_AnimRec>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static CNC_Anims_109: std::sync::OnceLock<CNC_Anims_109_SyncCell<[CNC_AnimRec; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Anims_109_get() -> &'static [CNC_AnimRec; 16] {
    &CNC_Anims_109.get_or_init(|| unsafe { __static_init_CNC_Anims_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Anims_109_get_mut() -> &'static mut [CNC_AnimRec; 16] {
    let cell = CNC_Anims_109.get_or_init(|| unsafe { __static_init_CNC_Anims_109() });
    &mut (*(cell as *const CNC_Anims_109_SyncCell<[CNC_AnimRec; 16]> as *mut CNC_Anims_109_SyncCell<[CNC_AnimRec; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_AnimCount_110_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_AnimCount_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_AnimCount_110_SyncCell<T> {}
unsafe impl<T> Send for CNC_AnimCount_110_SyncCell<T> {}

unsafe fn __static_init_CNC_AnimCount_110() -> CNC_AnimCount_110_SyncCell<i32> {
    CNC_AnimCount_110_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_AnimCount_110: std::sync::OnceLock<CNC_AnimCount_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_AnimCount_110_get() -> &'static i32 {
    &CNC_AnimCount_110.get_or_init(|| unsafe { __static_init_CNC_AnimCount_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_AnimCount_110_get_mut() -> &'static mut i32 {
    let cell = CNC_AnimCount_110.get_or_init(|| unsafe { __static_init_CNC_AnimCount_110() });
    &mut (*(cell as *const CNC_AnimCount_110_SyncCell<i32> as *mut CNC_AnimCount_110_SyncCell<i32>)).0
}
pub unsafe fn CNC_AnimFramesFor_111(mut name: *const c_char) -> i32 {
    if (!(cnc_strstr(name, c"GREYERTH".as_ptr()) as *const c_char).is_null())
        || (!(cnc_strstr(name, c"E-BWTOCL".as_ptr()) as *const c_char).is_null())
    {
        return 3;
    }
    if !(cnc_strstr(name, c"HEARTH".as_ptr()) as *const c_char).is_null() {
        return 80;
    }
    return 40;
}
pub unsafe fn Open_Animation_36(
    mut name: *const c_char,
    mut buffer: *mut c_char,
    mut size: i32,
    mut flags: WSAOpenType,
    mut pal: *mut u8,
) -> *mut c_void {
    let mut index: i32 = 0_i32;
    index = (*CNC_AnimCount_110_get_mut());
    if ((index) < (16)) {
        (unsafe {
            cnc_strncpy(
                (*CNC_Anims_109_get_mut())[(index) as usize]
                    .Name
                    .as_mut_ptr(),
                name,
                63_usize,
            )
        });
        (*CNC_Anims_109_get_mut())[(index) as usize].Name
            [(63) as usize] = (0 as c_char);
        (*CNC_Anims_109_get_mut())[(index) as usize].Frames =
            (unsafe { CNC_AnimFramesFor_111(name) });
        (*CNC_AnimCount_110_get_mut()).postfix_inc();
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
    return ((((index) + (1)) as usize) as *mut c_void);
}
pub unsafe fn Get_Animation_Frame_Count_45(mut handle: *mut c_void) -> i32 {
    let mut index: i32 = if !(handle).is_null() {
        (((handle as usize) as i32) - (1))
    } else {
        -1_i32
    };
    if ((index) < (0))
        || ((index) >= (*CNC_AnimCount_110_get_mut()))
    {
        return 0;
    }
    return (*CNC_Anims_109_get_mut())[(index) as usize]
        .Frames;
}
pub unsafe fn Animate_Frame_39(
    mut handle: *mut c_void,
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
pub unsafe fn Close_Animation_47(mut handle: *mut c_void) {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ClickPixX_112_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ClickPixX_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ClickPixX_112_SyncCell<T> {}
unsafe impl<T> Send for CNC_ClickPixX_112_SyncCell<T> {}

unsafe fn __static_init_CNC_ClickPixX_112() -> CNC_ClickPixX_112_SyncCell<i32> {
    CNC_ClickPixX_112_SyncCell(unsafe {  10
    })
}

/// The static, initialised exactly once.
pub static CNC_ClickPixX_112: std::sync::OnceLock<CNC_ClickPixX_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixX_112_get() -> &'static i32 {
    &CNC_ClickPixX_112.get_or_init(|| unsafe { __static_init_CNC_ClickPixX_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixX_112_get_mut() -> &'static mut i32 {
    let cell = CNC_ClickPixX_112.get_or_init(|| unsafe { __static_init_CNC_ClickPixX_112() });
    &mut (*(cell as *const CNC_ClickPixX_112_SyncCell<i32> as *mut CNC_ClickPixX_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ClickPixY_113_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ClickPixY_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ClickPixY_113_SyncCell<T> {}
unsafe impl<T> Send for CNC_ClickPixY_113_SyncCell<T> {}

unsafe fn __static_init_CNC_ClickPixY_113() -> CNC_ClickPixY_113_SyncCell<i32> {
    CNC_ClickPixY_113_SyncCell(unsafe {  10
    })
}

/// The static, initialised exactly once.
pub static CNC_ClickPixY_113: std::sync::OnceLock<CNC_ClickPixY_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixY_113_get() -> &'static i32 {
    &CNC_ClickPixY_113.get_or_init(|| unsafe { __static_init_CNC_ClickPixY_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixY_113_get_mut() -> &'static mut i32 {
    let cell = CNC_ClickPixY_113.get_or_init(|| unsafe { __static_init_CNC_ClickPixY_113() });
    &mut (*(cell as *const CNC_ClickPixY_113_SyncCell<i32> as *mut CNC_ClickPixY_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ClickPixColor_114_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ClickPixColor_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ClickPixColor_114_SyncCell<T> {}
unsafe impl<T> Send for CNC_ClickPixColor_114_SyncCell<T> {}

unsafe fn __static_init_CNC_ClickPixColor_114() -> CNC_ClickPixColor_114_SyncCell<i32> {
    CNC_ClickPixColor_114_SyncCell(unsafe {  128
    })
}

/// The static, initialised exactly once.
pub static CNC_ClickPixColor_114: std::sync::OnceLock<CNC_ClickPixColor_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixColor_114_get() -> &'static i32 {
    &CNC_ClickPixColor_114.get_or_init(|| unsafe { __static_init_CNC_ClickPixColor_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ClickPixColor_114_get_mut() -> &'static mut i32 {
    let cell = CNC_ClickPixColor_114.get_or_init(|| unsafe { __static_init_CNC_ClickPixColor_114() });
    &mut (*(cell as *const CNC_ClickPixColor_114_SyncCell<i32> as *mut CNC_ClickPixColor_114_SyncCell<i32>)).0
}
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
    (unsafe { CNC_Ensure_82((dest as *mut GraphicViewPortClass)) });
    if ((((*CNC_ClickPixX_112_get_mut()) >= (0))
        && ((*CNC_ClickPixY_113_get_mut()) >= (0)))
        && ((*CNC_ClickPixX_112_get_mut()) < ((*dest).Width)))
        && ((*CNC_ClickPixY_113_get_mut()) < ((*dest).Height))
    {
        (*(*dest).Pixels.offset(
            (((*CNC_ClickPixY_113_get_mut())
                * ((*dest).Width))
                + (*CNC_ClickPixX_112_get_mut()))
                as isize,
        )) = ((*CNC_ClickPixColor_114_get_mut()) as u8);
    }
}
pub unsafe fn CC_Draw_Shape_64(
    mut shape: *const c_void,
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
    return (page as *mut GraphicViewPortClass);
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
    return (&raw mut (*CNC_Record_85_get_mut())
        as *mut CNC_MapselTD_Record)
        .cast_const();
}
pub unsafe fn CNC_MapselTD_Record_Reset_116() {
    let mut i: i32 = 0_i32;
    {
        let mut byte_0 = ((&raw mut (*CNC_Record_85_get_mut())
            as *mut CNC_MapselTD_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_MapselTD_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*CNC_Record_85_get_mut())
            as *mut CNC_MapselTD_Record) as *mut c_void)
    };
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            (*ScoreObjs_6_get_mut())[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*CNC_KeyHead_92_get_mut()) = 0;
    (*CNC_KeyCount_93_get_mut()) = 0;
    (*CNC_PendingKey_94_get_mut()) = 0;
    (*CNC_ArmAfterClears_95_get_mut()) = -1_i32;
    (*CNC_ArmedKey_96_get_mut()) = 0;
    (*CNC_ClearsSeen_97_get_mut()) = 0;
    (*CNC_MouseX_106_get_mut()) = 0;
    (*CNC_MouseY_107_get_mut()) = 0;
    (*CNC_MouseState_108_get_mut()) = 0;
    (*CNC_Countdown_99_get_mut()) = 0;
    (*CNC_RngState_105_get_mut()) = 12345_u32;
    (*CNC_MixCount_90_get_mut()) = 0;
    (*CNC_AnimCount_110_get_mut()) = 0;
    (*CNC_ClickPixX_112_get_mut()) = 10;
    (*CNC_ClickPixY_113_get_mut()) = 10;
    (*CNC_ClickPixColor_114_get_mut()) = 128;
    (*SeenBuff_7_get_mut()).CNC_ID = 0;
    (*HidPage_8_get_mut()).CNC_ID = 1;
    (*SysMemPage_9_get_mut()).CNC_ID = 2;
    (*HiddenPage_10_get_mut()).CNC_ID = 3;
    (*CNC_NextBufferId_81_get_mut()) = 4;
}
pub unsafe fn CNC_MapselTD_Set_House_117(mut house: i32) {
    (*CNC_PlayerType_84_get_mut()).House =
        ((house) as HousesType);
}
pub unsafe fn CNC_MapselTD_Set_Scenario_118(mut scenario: i32) {
    (*Scenario_18_get_mut()) = scenario;
}
pub unsafe fn CNC_MapselTD_Set_Scen_Dir_119(mut dir: i32) {
    (*ScenDir_19_get_mut()) = ((dir) as ScenarioDirType);
}
pub unsafe fn CNC_MapselTD_Set_Mouse_120(mut x: i32, mut y: i32) {
    (*CNC_MouseX_106_get_mut()) = x;
    (*CNC_MouseY_107_get_mut()) = y;
}
pub unsafe fn CNC_MapselTD_Set_Mouse_State_121(mut state: i32) {
    (*CNC_MouseState_108_get_mut()) = state;
}
pub unsafe fn CNC_MapselTD_Arm_Click_After_Clears_122(mut clears: i32, mut key: i32) {
    (*CNC_ArmAfterClears_95_get_mut()) = clears;
    (*CNC_ArmedKey_96_get_mut()) = key;
    (*CNC_ClearsSeen_97_get_mut()) = 0;
}
pub unsafe fn CNC_MapselTD_Set_Control_Q_123(mut value: i32) {
    (*ControlQ_21_get_mut()) = value;
}
pub unsafe fn CNC_MapselTD_Set_Countdown_124(mut value: i32) {
    (*CNC_Countdown_99_get_mut()) = value;
}
pub unsafe fn CNC_MapselTD_Reset_Rng_125(mut seed: u32) {
    (*CNC_RngState_105_get_mut()) = seed;
}
pub unsafe fn CNC_MapselTD_Set_Click_Pixel_126(mut x: i32, mut y: i32, mut color: i32) {
    (*CNC_ClickPixX_112_get_mut()) = x;
    (*CNC_ClickPixY_113_get_mut()) = y;
    (*CNC_ClickPixColor_114_get_mut()) = color;
}
pub unsafe fn CNC_MapselTD_Push_Key_127(mut key: i32) {
    if ((*CNC_KeyCount_93_get_mut()) < (256)) {
        (*CNC_Keys_91_get_mut())
            [(((*CNC_KeyHead_92_get_mut())
                + (*CNC_KeyCount_93_get_mut()))
                & (255)) as usize] = key;
        (*CNC_KeyCount_93_get_mut()).postfix_inc();
    }
}
pub unsafe fn CNC_MapselTD_Scen_Dir_128() -> i32 {
    return ((*ScenDir_19_get_mut()) as i32);
}
pub unsafe fn CNC_MapselTD_Scen_Var_129() -> i32 {
    return ((*ScenVar_20_get_mut()) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    *CountryRemap_23_get();
    *CountryArray_24_get();
    *GDIStats_25_get();
    *NodStats_26_get();
    *CNC_Record_85_get();
    *CNC_NextBufferId_81_get();
    *CNC_MixNames_89_get();
    *CNC_MixCount_90_get();
    *CNC_Keys_91_get();
    *CNC_KeyHead_92_get();
    *CNC_KeyCount_93_get();
    *CNC_PendingKey_94_get();
    *CNC_ArmAfterClears_95_get();
    *CNC_ArmedKey_96_get();
    *CNC_ClearsSeen_97_get();
    *CNC_MouseObject_98_get();
    *WWMouse_0_get();
    *Theme_1_get();
    *Options_2_get();
    *BlitList_3_get();
    *CNC_Countdown_99_get();
    *CountDownTimer_4_get();
    *CNC_PlayerType_84_get();
    *CNC_Player_100_get();
    *PlayerPtr_5_get();
    *ScoreObjs_6_get();
    SeenBuff_7_get();
    HidPage_8_get();
    SysMemPage_9_get();
    HiddenPage_10_get();
    *PseudoSeenBuff_11_get();
    *TextPrintBuffer_12_get();
    *CNC_BlackPal_101_get();
    *CNC_GamePal_102_get();
    *CNC_CurPal_103_get();
    *BlackPalette_13_get();
    *Palette_14_get();
    *CurrentPalette_15_get();
    *InterpolationPalette_16_get();
    *InterpolationPaletteChanged_17_get();
    *Scenario_18_get();
    *ScenDir_19_get();
    *ScenVar_20_get();
    *ControlQ_21_get();
    *ScoreFontPtr_22_get();
    *CNC_RngState_105_get();
    *CNC_MouseX_106_get();
    *CNC_MouseY_107_get();
    *CNC_MouseState_108_get();
    *CNC_Anims_109_get();
    *CNC_AnimCount_110_get();
    *CNC_ClickPixX_112_get();
    *CNC_ClickPixY_113_get();
    *CNC_ClickPixColor_114_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: `strstr` (no shim exists), the
// buffer destructor record, and stable names for the crate wrapper.
// ---------------------------------------------------------------------------

/// `strstr` from the C library, for the animation-name table.
pub unsafe fn cnc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        return std::ptr::null_mut();
    }
    let mut nlen: usize = 0;
    while *needle.add(nlen) != 0 {
        nlen += 1;
    }
    if nlen == 0 {
        return haystack as *mut c_char;
    }
    let mut i: usize = 0;
    loop {
        let mut j: usize = 0;
        while j < nlen && *haystack.add(i + j) == *needle.add(j) {
            j += 1;
        }
        if j == nlen {
            return haystack.add(i) as *mut c_char;
        }
        if *haystack.add(i) == 0 {
            return std::ptr::null_mut();
        }
        i += 1;
    }
}

impl Drop for GraphicBufferClass {
    fn drop(&mut self) {
        unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_DeleteBuffer as i32),
                self.CNC_ID,
                self.Width,
                self.Height,
                0,
                0,
            );
        }
    }
}

/// The translated statics never run the shipped constructors, so the
/// player object's `Class` back-pointer is wired here (the crate
/// calls this from its reset and house setters).
pub unsafe fn cnc_mapsel_td_init_player() {
    (*CNC_Player_100_get_mut()).Class =
        &raw mut (*CNC_PlayerType_84_get_mut());
}

pub unsafe fn cnc_mapsel_td_record_ptr() -> *const CNC_MapselTD_Record {
    CNC_MapselTD_Record_Get_115()
}

pub unsafe fn cnc_mapsel_td_record_reset() {
    CNC_MapselTD_Record_Reset_116()
}

pub unsafe fn cnc_mapsel_td_set_house(v: i32) {
    CNC_MapselTD_Set_House_117(v)
}

pub unsafe fn cnc_mapsel_td_set_scenario(v: i32) {
    CNC_MapselTD_Set_Scenario_118(v)
}

pub unsafe fn cnc_mapsel_td_set_scen_dir(v: i32) {
    CNC_MapselTD_Set_Scen_Dir_119(v)
}

pub unsafe fn cnc_mapsel_td_set_mouse(x: i32, y: i32) {
    CNC_MapselTD_Set_Mouse_120(x, y)
}

pub unsafe fn cnc_mapsel_td_set_mouse_state(v: i32) {
    CNC_MapselTD_Set_Mouse_State_121(v)
}

pub unsafe fn cnc_mapsel_td_arm_click_after_clears(clears: i32, key: i32) {
    CNC_MapselTD_Arm_Click_After_Clears_122(clears, key)
}

pub unsafe fn cnc_mapsel_td_set_control_q(v: i32) {
    CNC_MapselTD_Set_Control_Q_123(v)
}

pub unsafe fn cnc_mapsel_td_set_countdown(v: i32) {
    CNC_MapselTD_Set_Countdown_124(v)
}

pub unsafe fn cnc_mapsel_td_reset_rng(seed: u32) {
    CNC_MapselTD_Reset_Rng_125(seed)
}

pub unsafe fn cnc_mapsel_td_set_click_pixel(x: i32, y: i32, color: i32) {
    CNC_MapselTD_Set_Click_Pixel_126(x, y, color)
}

pub unsafe fn cnc_mapsel_td_push_key(key: i32) {
    CNC_MapselTD_Push_Key_127(key)
}

pub unsafe fn cnc_mapsel_td_scen_dir() -> i32 {
    CNC_MapselTD_Scen_Dir_128()
}

pub unsafe fn cnc_mapsel_td_scen_var() -> i32 {
    CNC_MapselTD_Scen_Var_129()
}

/// A fresh buffer with the shipped constructor applied.
pub unsafe fn cnc_mapsel_td_new_buffer(w: i32, h: i32) -> *mut GraphicBufferClass {
    let page: *mut GraphicBufferClass =
        Box::leak(Box::new(std::mem::zeroed::<GraphicBufferClass>()));
    GraphicBufferClass::construct_1(page, w, h);
    page
}

/// Release a buffer from `cnc_mapsel_td_new_buffer` (the shipped
/// destructor records the delete; the pixels stay leaked, as the
/// translator's `new unsigned char[]` lowering leaves them).
pub unsafe fn cnc_mapsel_td_free_buffer(page: *mut GraphicBufferClass) {
    if !page.is_null() {
        drop(Box::from_raw(page));
    }
}
