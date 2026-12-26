use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsType {
    pub ScenarioIndex: i32,
    pub Bases: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Goodies: i32,
    pub Ghosts: i32,
    pub UnitCount: i32,
    pub AIPlayers: i32,
    pub ScenarioDescription: [c_char; 44],
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            GameOptionsType {
                ScenarioIndex: 0_i32,
                Bases: 0_i32,
                Credits: 0_i32,
                Tiberium: 0_i32,
                Goodies: 0_i32,
                Ghosts: 0_i32,
                UnitCount: 0_i32,
                AIPlayers: 0_i32,
                ScenarioDescription: [(0 as c_char); 44],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MultiMission {
    pub ScenarioDescription: [c_char; 44],
}
impl MultiMission {
    pub unsafe fn Description(this: *const Self) -> *const c_char {
        return ((*this).ScenarioDescription).as_ptr();
    }
}
impl Default for MultiMission {
    fn default() -> Self {
        unsafe {
            MultiMission {
                ScenarioDescription: [(0 as c_char); 44],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScenarioListClass {
    pub Items: [*mut MultiMission; 8],
    pub ItemCount: i32,
}
impl ScenarioListClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ItemCount);
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut MultiMission {
        return ((*this).Items[(index) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass {
    pub Options: GameOptionsType,
    pub Handle: [c_char; 12],
    pub PrefColor: PlayerColorType,
    pub ColorIdx: PlayerColorType,
    pub House: HousesType,
    pub MaxAhead: u32,
    pub FrameSendRate: u32,
    pub Scenarios: ScenarioListClass,
    pub GameName: [c_char; 12],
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
    pub UseMCVDeploy: u32,
    pub IsMCVDeploy: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 128],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsShadowGrow: 0_u32,
                IsSpeedBuild: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsInert: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsFromWChat: 0_u32,
                UseMCVDeploy: 0_u32,
                IsMCVDeploy: 0_u32,
                IsEarlyWin: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 128],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameOptionsClass {
    pub GameSpeed: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    FileName: [c_char; 256],
}
impl RawFileClass {
pub unsafe fn construct(this: *mut Self) {
        (*this).FileName[0] = 0;
        (*record_8_get_mut()).RawCtorCalls.postfix_inc();
    }
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).FileName).write([(0 as c_char); 256]);
        (*record_8_get_mut())
            .RawCtorCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*record_8_get_mut())
                    .RawName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
    }
pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        (*record_8_get_mut())
            .RawSetNameCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*record_8_get_mut())
                    .RawName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        return (((*this).FileName).as_mut_ptr()).cast_const();
    }
pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        (*record_8_get_mut())
            .RawIsAvailableCalls
            .postfix_inc();
        return ((*record_8_get_mut()).RawAvailable);
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        (*record_8_get_mut())
            .RawReadCalls
            .postfix_inc();
        if ((n) > ((*record_8_get_mut()).RawFillLen)) {
            n = (*record_8_get_mut()).RawFillLen;
        }
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_8_get_mut())
                            .RawFill
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_0,
                    )
                }
                buffer
            };
        }
        return (n);
    }
pub unsafe fn Size(this: *mut Self) -> i32 {
        (*record_8_get_mut())
            .RawSizeCalls
            .postfix_inc();
        return ((*record_8_get_mut()).RawSizeVal);
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    FileName: [c_char; 256],
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).FileName).write([(0 as c_char); 256]);
        (*record_8_get_mut())
            .CCFileCtorCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*record_8_get_mut())
                    .CCFileName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
    }
pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        (*record_8_get_mut())
            .CCFileIsAvailableCalls
            .postfix_inc();
        return ((*record_8_get_mut()).CCFileAvailable);
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        (*record_8_get_mut())
            .CCFileReadCalls
            .postfix_inc();
        if ((n) > ((*record_8_get_mut()).CCFileFillLen)) {
            n = (*record_8_get_mut()).CCFileFillLen;
        }
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_8_get_mut())
                            .CCFileFill
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_1,
                    )
                }
                buffer
            };
        }
        return (n);
    }
pub unsafe fn Close(this: *mut Self) {
        (*record_8_get_mut())
            .CCFileCloseCalls
            .postfix_inc();
    }
pub unsafe fn Get_CD_Drive() -> i32 {
        (*record_8_get_mut())
            .GetCDDriveCalls
            .postfix_inc();
        return ((*record_8_get_mut()).CDDrive);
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
pub type anon_10 = u32;
pub const anon_10_DDE_CONNECTION_FAILED: anon_10 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDEServerClass {
    pub MPlayerGameInfo: *mut c_char,
    pub MPlayerGameInfoLength: i32,
}
impl DDEServerClass {
pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return ((*this).MPlayerGameInfoLength);
    }
pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut c_char {
        (*record_8_get_mut())
            .DDEGetInfoCalls
            .postfix_inc();
        return ((*this).MPlayerGameInfo);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_INTERNET_Record {
    pub RawCtorCalls: i32,
    pub RawName: [c_char; 64],
    pub RawSetNameCalls: i32,
    pub RawIsAvailableCalls: i32,
    pub RawReadCalls: i32,
    pub RawSizeCalls: i32,
    pub RawAvailable: i32,
    pub RawSizeVal: i32,
    pub RawFill: [u8; 256],
    pub RawFillLen: i32,
    pub CCFileCtorCalls: i32,
    pub CCFileName: [c_char; 64],
    pub CCFileIsAvailableCalls: i32,
    pub CCFileReadCalls: i32,
    pub CCFileCloseCalls: i32,
    pub CCFileAvailable: i32,
    pub CCFileFill: [u8; 512],
    pub CCFileFillLen: i32,
    pub CDDrive: i32,
    pub GetCDDriveCalls: i32,
    pub DDEGetInfoCalls: i32,
    pub DDEInfoLen: i32,
    pub DDEInfoSet: i32,
    pub DDEInfo: [c_char; 1024],
    pub ProfileStringCalls: i32,
    pub ProfileIntCalls: i32,
    pub LastSection: [c_char; 32],
    pub LastEntry: [c_char; 32],
    pub FindWindowResult: *mut c_void,
    pub FindWindowCalls: i32,
    pub ExpansionCS: i32,
    pub ExpansionCSCalls: i32,
    pub GetCDIndexResult: i32,
    pub GetCDIndexCalls: i32,
    pub GetCDIndexLastDrive: i32,
    pub GetCDIndexLastTimeout: i32,
    pub ForceCDResult: i32,
    pub ForceCDCalls: i32,
    pub ForceCDLastArg: i32,
    pub EmergencyExitCalls: i32,
    pub EmergencyExitLastCode: i32,
    pub ReadScenarioDescriptionsCalls: i32,
    pub ScenarioDescs: [[c_char; 64]; 8],
    pub ScenarioCount: i32,
    pub SeenWidth: i32,
    pub SeenHeight: i32,
    pub ClearCalls: i32,
    pub FancyCalls: i32,
    pub FormatCalls: i32,
    pub FormatWidth: i32,
    pub FormatHeight: i32,
    pub DialogCalls: i32,
    pub CaptionCalls: i32,
    pub LoadTitleCalls: i32,
    pub BlitCalls: i32,
    pub SetPaletteCalls: i32,
    pub SetLogicPageCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub SendDDECalls: i32,
    pub SendDDELastLen: i32,
    pub SendDDELastType: i32,
    pub TextButtonCtorCalls: i32,
    pub TextButtonDrawCalls: i32,
    pub TextButtonInputCalls: i32,
    pub ButtonInput: i32,
    pub MessageBoxCalls: i32,
    pub MessageBoxLastText: i32,
    pub MessageBoxResult1: i32,
    pub MessageBoxResult2: i32,
    pub KeyboardCheckCalls: i32,
    pub KeyboardCheckResult: i32,
}
impl Default for CNC_INTERNET_Record {
    fn default() -> Self {
        unsafe {
            CNC_INTERNET_Record {
                RawCtorCalls: 0_i32,
                RawName: [(0 as c_char); 64],
                RawSetNameCalls: 0_i32,
                RawIsAvailableCalls: 0_i32,
                RawReadCalls: 0_i32,
                RawSizeCalls: 0_i32,
                RawAvailable: 0_i32,
                RawSizeVal: 0_i32,
                RawFill: [0_u8; 256],
                RawFillLen: 0_i32,
                CCFileCtorCalls: 0_i32,
                CCFileName: [(0 as c_char); 64],
                CCFileIsAvailableCalls: 0_i32,
                CCFileReadCalls: 0_i32,
                CCFileCloseCalls: 0_i32,
                CCFileAvailable: 0_i32,
                CCFileFill: [0_u8; 512],
                CCFileFillLen: 0_i32,
                CDDrive: 0_i32,
                GetCDDriveCalls: 0_i32,
                DDEGetInfoCalls: 0_i32,
                DDEInfoLen: 0_i32,
                DDEInfoSet: 0_i32,
                DDEInfo: [(0 as c_char); 1024],
                ProfileStringCalls: 0_i32,
                ProfileIntCalls: 0_i32,
                LastSection: [(0 as c_char); 32],
                LastEntry: [(0 as c_char); 32],
                FindWindowResult: std::ptr::null_mut(),
                FindWindowCalls: 0_i32,
                ExpansionCS: 0_i32,
                ExpansionCSCalls: 0_i32,
                GetCDIndexResult: 0_i32,
                GetCDIndexCalls: 0_i32,
                GetCDIndexLastDrive: 0_i32,
                GetCDIndexLastTimeout: 0_i32,
                ForceCDResult: 0_i32,
                ForceCDCalls: 0_i32,
                ForceCDLastArg: 0_i32,
                EmergencyExitCalls: 0_i32,
                EmergencyExitLastCode: 0_i32,
                ReadScenarioDescriptionsCalls: 0_i32,
                ScenarioDescs: [[(0 as c_char); 64]; 8],
                ScenarioCount: 0_i32,
                SeenWidth: 0_i32,
                SeenHeight: 0_i32,
                ClearCalls: 0_i32,
                FancyCalls: 0_i32,
                FormatCalls: 0_i32,
                FormatWidth: 0_i32,
                FormatHeight: 0_i32,
                DialogCalls: 0_i32,
                CaptionCalls: 0_i32,
                LoadTitleCalls: 0_i32,
                BlitCalls: 0_i32,
                SetPaletteCalls: 0_i32,
                SetLogicPageCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                SendDDECalls: 0_i32,
                SendDDELastLen: 0_i32,
                SendDDELastType: 0_i32,
                TextButtonCtorCalls: 0_i32,
                TextButtonDrawCalls: 0_i32,
                TextButtonInputCalls: 0_i32,
                ButtonInput: 0_i32,
                MessageBoxCalls: 0_i32,
                MessageBoxLastText: 0_i32,
                MessageBoxResult1: 0_i32,
                MessageBoxResult2: 0_i32,
                KeyboardCheckCalls: 0_i32,
                KeyboardCheckResult: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub Id: i32,
    pub TextId: i32,
    pub Flags: i32,
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl TextButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Id).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*record_8_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
pub unsafe fn Draw_Me(this: *mut Self, mut redraw: bool) {
        (*record_8_get_mut())
            .TextButtonDrawCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_8_get_mut())
            .TextButtonInputCalls
            .postfix_inc();
        return ((*record_8_get_mut()).ButtonInput as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCMessageBox {}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
pub unsafe fn Build_MPlayerID_38(mut c_idx: i32, mut htype: HousesType) -> u16 {
    return ((((c_idx) << (4)) | (htype as i32)) as u16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_0_SyncCell<T> {}
unsafe impl<T> Send for Session_0_SyncCell<T> {}

unsafe fn __static_init_Session_0() -> Session_0_SyncCell<SessionClass> {
    Session_0_SyncCell(unsafe {  <SessionClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Session_0: std::sync::OnceLock<Session_0_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_0_get() -> &'static SessionClass {
    &Session_0.get_or_init(|| unsafe { __static_init_Session_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_0_get_mut() -> &'static mut SessionClass {
    let cell = Session_0.get_or_init(|| unsafe { __static_init_Session_0() });
    &mut (*(cell as *const Session_0_SyncCell<SessionClass> as *mut Session_0_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_1_SyncCell<T> {}
unsafe impl<T> Send for Special_1_SyncCell<T> {}

unsafe fn __static_init_Special_1() -> Special_1_SyncCell<SpecialClass> {
    Special_1_SyncCell(unsafe {  <SpecialClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Special_1: std::sync::OnceLock<Special_1_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_1_get() -> &'static SpecialClass {
    &Special_1.get_or_init(|| unsafe { __static_init_Special_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_1_get_mut() -> &'static mut SpecialClass {
    let cell = Special_1.get_or_init(|| unsafe { __static_init_Special_1() });
    &mut (*(cell as *const Special_1_SyncCell<SpecialClass> as *mut Special_1_SyncCell<SpecialClass>)).0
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

unsafe fn __static_init_Options_2() -> Options_2_SyncCell<GameOptionsClass> {
    Options_2_SyncCell(unsafe {  <GameOptionsClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Options_2: std::sync::OnceLock<Options_2_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_2_get() -> &'static GameOptionsClass {
    &Options_2.get_or_init(|| unsafe { __static_init_Options_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_2_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_2.get_or_init(|| unsafe { __static_init_Options_2() });
    &mut (*(cell as *const Options_2_SyncCell<GameOptionsClass> as *mut Options_2_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_3_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_3_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_3_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_3() -> BuildLevel_3_SyncCell<i32> {
    BuildLevel_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_3: std::sync::OnceLock<BuildLevel_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_3_get() -> &'static i32 {
    &BuildLevel_3.get_or_init(|| unsafe { __static_init_BuildLevel_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_3_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_3.get_or_init(|| unsafe { __static_init_BuildLevel_3() });
    &mut (*(cell as *const BuildLevel_3_SyncCell<i32> as *mut BuildLevel_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_4_SyncCell<T> {}
unsafe impl<T> Send for Seed_4_SyncCell<T> {}

unsafe fn __static_init_Seed_4() -> Seed_4_SyncCell<i32> {
    Seed_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Seed_4: std::sync::OnceLock<Seed_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_4_get() -> &'static i32 {
    &Seed_4.get_or_init(|| unsafe { __static_init_Seed_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_4_get_mut() -> &'static mut i32 {
    let cell = Seed_4.get_or_init(|| unsafe { __static_init_Seed_4() });
    &mut (*(cell as *const Seed_4_SyncCell<i32> as *mut Seed_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBuildPenalty_5_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBuildPenalty_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBuildPenalty_5_SyncCell<T> {}
unsafe impl<T> Send for UnitBuildPenalty_5_SyncCell<T> {}

unsafe fn __static_init_UnitBuildPenalty_5() -> UnitBuildPenalty_5_SyncCell<i32> {
    UnitBuildPenalty_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnitBuildPenalty_5: std::sync::OnceLock<UnitBuildPenalty_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_5_get() -> &'static i32 {
    &UnitBuildPenalty_5.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_5_get_mut() -> &'static mut i32 {
    let cell = UnitBuildPenalty_5.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_5() });
    &mut (*(cell as *const UnitBuildPenalty_5_SyncCell<i32> as *mut UnitBuildPenalty_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_6_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_6_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_6_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_6() -> RequiredCD_6_SyncCell<i32> {
    RequiredCD_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_6: std::sync::OnceLock<RequiredCD_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_6_get() -> &'static i32 {
    &RequiredCD_6.get_or_init(|| unsafe { __static_init_RequiredCD_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_6_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_6.get_or_init(|| unsafe { __static_init_RequiredCD_6() });
    &mut (*(cell as *const RequiredCD_6_SyncCell<i32> as *mut RequiredCD_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_7_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_7_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_7_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_7() -> RunningAsDLL_7_SyncCell<bool> {
    RunningAsDLL_7_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_7: std::sync::OnceLock<RunningAsDLL_7_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_7_get() -> &'static bool {
    &RunningAsDLL_7.get_or_init(|| unsafe { __static_init_RunningAsDLL_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_7_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_7.get_or_init(|| unsafe { __static_init_RunningAsDLL_7() });
    &mut (*(cell as *const RunningAsDLL_7_SyncCell<bool> as *mut RunningAsDLL_7_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_11_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_11_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_11_SyncCell<T> {}

unsafe fn __static_init_DDEServer_11() -> DDEServer_11_SyncCell<DDEServerClass> {
    DDEServer_11_SyncCell(unsafe {  <DDEServerClass>::default()
    })
}

/// The static, initialised exactly once.
pub static DDEServer_11: std::sync::OnceLock<DDEServer_11_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_11_get() -> &'static DDEServerClass {
    &DDEServer_11.get_or_init(|| unsafe { __static_init_DDEServer_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_11_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_11.get_or_init(|| unsafe { __static_init_DDEServer_11() });
    &mut (*(cell as *const DDEServer_11_SyncCell<DDEServerClass> as *mut DDEServer_11_SyncCell<DDEServerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_8_SyncCell<T>(T);
impl<T> std::ops::Deref for record_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_8_SyncCell<T> {}
unsafe impl<T> Send for record_8_SyncCell<T> {}

unsafe fn __static_init_record_8() -> record_8_SyncCell<CNC_INTERNET_Record> {
    record_8_SyncCell(unsafe {  <CNC_INTERNET_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static record_8: std::sync::OnceLock<record_8_SyncCell<CNC_INTERNET_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_8_get() -> &'static CNC_INTERNET_Record {
    &record_8.get_or_init(|| unsafe { __static_init_record_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_8_get_mut() -> &'static mut CNC_INTERNET_Record {
    let cell = record_8.get_or_init(|| unsafe { __static_init_record_8() });
    &mut (*(cell as *const record_8_SyncCell<CNC_INTERNET_Record> as *mut record_8_SyncCell<CNC_INTERNET_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct scenario_storage_39_SyncCell<T>(T);
impl<T> std::ops::Deref for scenario_storage_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for scenario_storage_39_SyncCell<T> {}
unsafe impl<T> Send for scenario_storage_39_SyncCell<T> {}

unsafe fn __static_init_scenario_storage_39() -> scenario_storage_39_SyncCell<[MultiMission; 8]> {
    scenario_storage_39_SyncCell(unsafe {  [<MultiMission>::default(); 8]
    })
}

/// The static, initialised exactly once.
pub static scenario_storage_39: std::sync::OnceLock<scenario_storage_39_SyncCell<[MultiMission; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn scenario_storage_39_get() -> &'static [MultiMission; 8] {
    &scenario_storage_39.get_or_init(|| unsafe { __static_init_scenario_storage_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn scenario_storage_39_get_mut() -> &'static mut [MultiMission; 8] {
    let cell = scenario_storage_39.get_or_init(|| unsafe { __static_init_scenario_storage_39() });
    &mut (*(cell as *const scenario_storage_39_SyncCell<[MultiMission; 8]> as *mut scenario_storage_39_SyncCell<[MultiMission; 8]>)).0
}
pub unsafe fn copy_bounded_9(
    mut dst: *mut c_char,
    mut src: *const c_char,
    mut cap: i32,
) {
    let mut i: i32 = 0;
    if (!(!(dst).is_null())) || ((cap) <= (0)) {
        return;
    }
    if !(src).is_null() {
        'loop_: while ((*src.offset((i) as isize)) != 0) && (((i) + (1)) < (cap)) {
            (*dst.offset((i) as isize)) = (*src.offset((i) as isize));
            i.postfix_inc();
        }
    }
    (*dst.offset((i) as isize)) = (0 as c_char);
}
impl SessionClass {
    pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) {
        (*record_8_get_mut())
            .ReadScenarioDescriptionsCalls
            .postfix_inc();
    }
}

pub unsafe fn skip_spaces_40(mut p: *const c_char) -> *const c_char {
    'loop_: while (((*p) as i32) == ((' ' as c_char) as i32))
        || (((*p) as i32) == (('\t' as c_char) as i32))
    {
        p.postfix_inc();
    }
    return (p);
}
pub unsafe fn name_equals_41(
    mut begin: *const c_char,
    mut len: i32,
    mut name: *const c_char,
) -> i32 {
    let mut i: i32 = 0;
    if !(!(name).is_null()) {
        return (0);
    }
    'loop_: while ((i) < (len)) && ((*name.offset((i) as isize)) != 0) {
        if (((*begin.offset((i) as isize)) as i32) != ((*name.offset((i) as isize)) as i32)) {
            return (0);
        }
        i.postfix_inc();
    }
    return ((((i) == (len)) && (((*name.offset((i) as isize)) as i32) == (0))) as i32);
}
pub unsafe fn WWGetPrivateProfileString_42(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *const c_char,
) -> *mut c_char {
    let mut p: *const c_char = profile;
    let mut in_section: i32 = 0;
    (*record_8_get_mut())
        .ProfileStringCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_8_get_mut())
            .LastSection
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_bounded_9(_dst, section, _cap)
    });
    (unsafe {
        let _dst: *mut c_char = (*record_8_get_mut())
            .LastEntry
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_bounded_9(_dst, entry, _cap)
    });
    if !(profile).is_null() {
        'loop_: while ((*p) != 0) {
            let mut line: *const c_char = (unsafe { skip_spaces_40(p) });
            let mut eol: *const c_char = p;
            'loop__2: while ((*eol) != 0) && (((*eol) as i32) != (('\n' as c_char) as i32)) {
                eol.postfix_inc();
            }
            if ((line) < (eol)) && (((*line) as i32) == (('[' as c_char) as i32)) {
                let mut close: *const c_char = line.offset((1) as isize);
                'loop__3: while ((close) < (eol))
                    && (((*close) as i32) != ((']' as c_char) as i32))
                {
                    close.postfix_inc();
                }
                in_section = (unsafe {
                    let _begin: *const c_char = line.offset((1) as isize);
                    let _len: i32 = ((((close as usize - (line.offset((1) as isize)) as usize)
                        / ::std::mem::size_of::<c_char>())
                        as i64) as i32);
                    name_equals_41(_begin, _len, section)
                });
            } else if (in_section != 0) && ((line) < (eol)) {
                let mut eq: *const c_char = line;
                'loop__4: while ((eq) < (eol)) && (((*eq) as i32) != (('=' as c_char) as i32)) {
                    eq.postfix_inc();
                }
                if ((eq) < (eol)) {
                    let mut name_end: *const c_char = eq;
                    'loop__5: while ((name_end) > (line))
                        && ((((*name_end.offset((-1_i32) as isize)) as i32)
                            == ((' ' as c_char) as i32))
                            || (((*name_end.offset((-1_i32) as isize)) as i32)
                                == (('\t' as c_char) as i32)))
                    {
                        name_end.postfix_dec();
                    }
                    if ((unsafe {
                        let _begin: *const c_char = line;
                        let _len: i32 = ((((name_end as usize - line as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        name_equals_41(_begin, _len, entry)
                    }) != 0)
                    {
                        let mut value: *const c_char =
                            (unsafe { skip_spaces_40(eq.offset((1) as isize)) });
                        let mut value_end: *const c_char = value;
                        'loop__6: while ((value_end) < (eol))
                            && (((*value_end) as i32) != (('\r' as c_char) as i32))
                        {
                            value_end.postfix_inc();
                        }
                        'loop__7: while ((value_end) > (value))
                            && ((((*value_end.offset((-1_i32) as isize)) as i32)
                                == ((' ' as c_char) as i32))
                                || (((*value_end.offset((-1_i32) as isize)) as i32)
                                    == (('\t' as c_char) as i32)))
                        {
                            value_end.postfix_dec();
                        }
                        let mut out_len: i32 = ((((value_end as usize - value as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        let mut cap: i32 = ((retlen) - (1));
                        if ((out_len) > (cap)) {
                            out_len = cap;
                        }
                        if ((out_len) < (0)) {
                            out_len = 0;
                        }
                        {
                            let mut __tmp_2 = { (retbuffer as *mut c_void) };
                            let mut __tmp_3 = { (value as *const c_void) };
                            let mut __tmp_4 = { (out_len as usize) };
                            if __tmp_4 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                            }
                            __tmp_2
                        };
                        (*retbuffer.offset((out_len) as isize)) = (0 as c_char);
                        return (retbuffer);
                    }
                }
            }
            p = if (((*eol) as i32) == (('\n' as c_char) as i32)) {
                eol.offset((1) as isize)
            } else {
                eol
            };
        }
    }
    (unsafe { copy_bounded_9(retbuffer, def, retlen) });
    return (retbuffer);
}
pub unsafe fn WWGetPrivateProfileInt_43(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: i32,
    mut profile: *const c_char,
) -> i32 {
    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
    (*record_8_get_mut())
        .ProfileIntCalls
        .postfix_inc();
    if !(!(profile).is_null()) {
        return (def);
    }
    (unsafe {
        let _retbuffer: *mut c_char = buffer.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
        WWGetPrivateProfileString_42(section, entry, c"".as_ptr(), _retbuffer, _retlen, profile)
    });
    if ((buffer[(0) as usize] as i32) == (0)) {
        return (def);
    }
    return (unsafe { cnc_atoi((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn FindWindow_45(
    mut class_name: *const c_char,
    mut window_name: *const c_char,
) -> *mut c_void {
    (*record_8_get_mut())
        .FindWindowCalls
        .postfix_inc();
    return ((*record_8_get_mut()).FindWindowResult
        as *mut c_void);
}
pub unsafe fn Get_CD_Index_46(mut cd_drive: i32, mut timeout: i32) -> i32 {
    (*record_8_get_mut())
        .GetCDIndexCalls
        .postfix_inc();
    (*record_8_get_mut()).GetCDIndexLastDrive = cd_drive;
    (*record_8_get_mut()).GetCDIndexLastTimeout = timeout;
    return ((*record_8_get_mut()).GetCDIndexResult);
}
pub unsafe fn Expansion_CS_Present_47() -> bool {
    (*record_8_get_mut())
        .ExpansionCSCalls
        .postfix_inc();
    return (((*record_8_get_mut()).ExpansionCS) != (0));
}
pub unsafe fn Force_CD_Available_48(mut cd: i32) -> bool {
    (*record_8_get_mut())
        .ForceCDCalls
        .postfix_inc();
    (*record_8_get_mut()).ForceCDLastArg = cd;
    return (((*record_8_get_mut()).ForceCDResult) != (0));
}
pub unsafe fn Emergency_Exit_49(mut code: i32) {
    (*record_8_get_mut())
        .EmergencyExitCalls
        .postfix_inc();
    (*record_8_get_mut()).EmergencyExitLastCode = code;
}
pub unsafe fn CNC_INTERNET_Record_Get_50() -> *mut CNC_INTERNET_Record {
    return (&raw mut (*record_8_get_mut())
        as *mut CNC_INTERNET_Record);
}
pub unsafe fn CNC_INTERNET_Record_Reset_51() {
    {
        let mut byte_0 = ((&raw mut (*record_8_get_mut())
            as *mut CNC_INTERNET_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_INTERNET_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_8_get_mut())
            as *mut CNC_INTERNET_Record) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Session_0_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_0_get_mut()) as *mut SessionClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Special_1_get_mut())
            as *mut SpecialClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SpecialClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Special_1_get_mut()) as *mut SpecialClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Options_2_get_mut())
            as *mut GameOptionsClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GameOptionsClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Options_2_get_mut())
            as *mut GameOptionsClass) as *mut c_void)
    };
    (*BuildLevel_3_get_mut()) = 0;
    (*Seed_4_get_mut()) = 0;
    (*UnitBuildPenalty_5_get_mut()) = 0;
    (*RequiredCD_6_get_mut()) = 0;
    (*RunningAsDLL_7_get_mut()) = false;
    (*DDEServer_11_get_mut()).MPlayerGameInfo =
        std::ptr::null_mut();
    (*DDEServer_11_get_mut()).MPlayerGameInfoLength = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*scenario_storage_39_get_mut())
                    [(i) as usize]
                    .ScenarioDescription[(0) as usize] = (0 as c_char);
                (*Session_0_get_mut())
                    .Scenarios
                    .Items[(i) as usize] =
                    (&mut (*scenario_storage_39_get_mut())
                        [(i) as usize] as *mut MultiMission);
            }
            i.postfix_inc();
        }
    }
    (*Session_0_get_mut())
        .Scenarios
        .ItemCount = 0;
    (*AllSurfaces_19_get_mut()).SurfacesRestored = 0;
    (*LogicPage_17_get_mut()) = std::ptr::null_mut();
    (*Palette_18_get_mut()) = std::ptr::null_mut();
    (*GameStatisticsPacketSent_36_get_mut()) = false;
    (*SpawnedFromWChat_37_get_mut()) = false;
    {
        let mut byte_0 = ((*MPlayerName_20_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 12]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MPlayerName_20_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*MPlayerGameName_21_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 12]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MPlayerGameName_21_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*MPlayerColorIdx_22_get_mut()) = 0;
    (*MPlayerPrefColor_23_get_mut()) = 0;
    (*MPlayerHouse_24_get_mut()) = HousesType_HOUSE_NONE;
    (*MPlayerLocalID_25_get_mut()) = 0_u8;
    (*MPlayerBases_26_get_mut()) = 0;
    (*MPlayerCredits_27_get_mut()) = 0;
    (*MPlayerTiberium_28_get_mut()) = 0;
    (*MPlayerGoodies_29_get_mut()) = 0;
    (*MPlayerGhosts_30_get_mut()) = 0;
    (*MPlayerUnitCount_31_get_mut()) = 0;
    (*MPlayerMaxAhead_32_get_mut()) = 0_u32;
    (*FrameSendRate_33_get_mut()) = 0_u32;
    (*ScenarioIdx_34_get_mut()) = 0;
    (*Scenario_35_get_mut()) = 0_u32;
}
pub unsafe fn CNC_INTERNET_Raw_Set_52(
    mut available: i32,
    mut size_val: i32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*record_8_get_mut()).RawAvailable = available;
    (*record_8_get_mut()).RawSizeVal = size_val;
    (*record_8_get_mut()).RawFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (256)) {
            n = 256;
        }
        {
            let mut __tmp_5 = { (fill as *const c_void) };
            let mut __tmp_6 = { (n as usize) };
            if __tmp_6 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_5,
                    ((*record_8_get_mut())
                        .RawFill
                        .as_mut_ptr() as *mut c_void),
                    __tmp_6,
                )
            }
            ((*record_8_get_mut())
                .RawFill
                .as_mut_ptr() as *mut c_void)
        };
        (*record_8_get_mut()).RawFillLen = n;
    }
}
pub unsafe fn CNC_INTERNET_CCFile_Set_53(
    mut available: i32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*record_8_get_mut()).CCFileAvailable = available;
    (*record_8_get_mut()).CCFileFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (512)) {
            n = 512;
        }
        {
            let mut __tmp_7 = { (fill as *const c_void) };
            let mut __tmp_8 = { (n as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_7,
                    ((*record_8_get_mut())
                        .CCFileFill
                        .as_mut_ptr() as *mut c_void),
                    __tmp_8,
                )
            }
            ((*record_8_get_mut())
                .CCFileFill
                .as_mut_ptr() as *mut c_void)
        };
        (*record_8_get_mut()).CCFileFillLen = n;
    }
}
pub unsafe fn CNC_INTERNET_DDE_Info_Set_54(mut text: *const c_char) {
    if !(!(text).is_null()) {
        (*DDEServer_11_get_mut()).MPlayerGameInfo =
            std::ptr::null_mut();
        (*DDEServer_11_get_mut()).MPlayerGameInfoLength = 0;
        (*record_8_get_mut()).DDEInfoSet = 0;
        (*record_8_get_mut()).DDEInfoLen = 0;
        (*record_8_get_mut()).DDEInfo[(0) as usize] =
            (0 as c_char);
        return;
    }
    (unsafe {
        let _dst: *mut c_char = (*record_8_get_mut())
            .DDEInfo
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 1024]>() as i32);
        copy_bounded_9(_dst, text, _cap)
    });
    (*record_8_get_mut()).DDEInfoSet = 1;
    (*record_8_get_mut()).DDEInfoLen = ((cnc_strlen(
        ((*record_8_get_mut())
            .DDEInfo
            .as_mut_ptr())
        .cast_const(),
    )) as i32);
    (*DDEServer_11_get_mut()).MPlayerGameInfo =
        (*record_8_get_mut())
            .DDEInfo
            .as_mut_ptr();
    (*DDEServer_11_get_mut()).MPlayerGameInfoLength =
        (*record_8_get_mut()).DDEInfoLen;
}
pub unsafe fn CNC_INTERNET_FindWindow_Set_55(mut result: *mut c_void) {
    (*record_8_get_mut()).FindWindowResult = result;
}
pub unsafe fn CNC_INTERNET_ExpansionCS_Set_56(mut present: i32) {
    (*record_8_get_mut()).ExpansionCS = present;
}
pub unsafe fn CNC_INTERNET_CDDrive_Set_57(mut drive: i32) {
    (*record_8_get_mut()).CDDrive = drive;
}
pub unsafe fn CNC_INTERNET_GetCDIndex_Set_58(mut result: i32) {
    (*record_8_get_mut()).GetCDIndexResult = result;
}
pub unsafe fn CNC_INTERNET_ForceCD_Set_59(mut result: i32) {
    (*record_8_get_mut()).ForceCDResult = result;
}
pub unsafe fn CNC_INTERNET_Scenario_Set_60(mut index: i32, mut desc: *const c_char) {
    if ((index) < (0)) || ((index) >= (8)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char = (*record_8_get_mut())
            .ScenarioDescs[(index) as usize]
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (unsafe {
        let _dst: *mut c_char =
            (*scenario_storage_39_get_mut())[(index) as usize]
                .ScenarioDescription
                .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 44]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (*Session_0_get_mut())
        .Scenarios
        .Items[(index) as usize] =
        (&mut (*scenario_storage_39_get_mut())
            [(index) as usize] as *mut MultiMission);
}
pub unsafe fn CNC_INTERNET_Scenario_Count_Set_61(mut count: i32) {
    (*record_8_get_mut()).ScenarioCount = count;
    (*Session_0_get_mut())
        .Scenarios
        .ItemCount = count;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_15_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_15_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_15() -> SeenBuff_15_SyncCell<GraphicBufferClass> {
    SeenBuff_15_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_15: std::sync::OnceLock<SeenBuff_15_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_15_get() -> &'static GraphicBufferClass {
    &SeenBuff_15.get_or_init(|| unsafe { __static_init_SeenBuff_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_15_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_15.get_or_init(|| unsafe { __static_init_SeenBuff_15() });
    &mut (*(cell as *const SeenBuff_15_SyncCell<GraphicBufferClass> as *mut SeenBuff_15_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_16_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_16_SyncCell<T> {}
unsafe impl<T> Send for HidPage_16_SyncCell<T> {}

unsafe fn __static_init_HidPage_16() -> HidPage_16_SyncCell<GraphicBufferClass> {
    HidPage_16_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static HidPage_16: std::sync::OnceLock<HidPage_16_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_16_get() -> &'static GraphicBufferClass {
    &HidPage_16.get_or_init(|| unsafe { __static_init_HidPage_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_16_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_16.get_or_init(|| unsafe { __static_init_HidPage_16() });
    &mut (*(cell as *const HidPage_16_SyncCell<GraphicBufferClass> as *mut HidPage_16_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_17_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_17_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_17_SyncCell<T> {}

unsafe fn __static_init_LogicPage_17() -> LogicPage_17_SyncCell<*mut GraphicBufferClass> {
    LogicPage_17_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LogicPage_17: std::sync::OnceLock<LogicPage_17_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_17_get() -> &'static *mut GraphicBufferClass {
    &LogicPage_17.get_or_init(|| unsafe { __static_init_LogicPage_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_17_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = LogicPage_17.get_or_init(|| unsafe { __static_init_LogicPage_17() });
    &mut (*(cell as *const LogicPage_17_SyncCell<*mut GraphicBufferClass> as *mut LogicPage_17_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_18_SyncCell<T> {}
unsafe impl<T> Send for Palette_18_SyncCell<T> {}

unsafe fn __static_init_Palette_18() -> Palette_18_SyncCell<*mut u8> {
    Palette_18_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Palette_18: std::sync::OnceLock<Palette_18_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_18_get() -> &'static *mut u8 {
    &Palette_18.get_or_init(|| unsafe { __static_init_Palette_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_18_get_mut() -> &'static mut *mut u8 {
    let cell = Palette_18.get_or_init(|| unsafe { __static_init_Palette_18() });
    &mut (*(cell as *const Palette_18_SyncCell<*mut u8> as *mut Palette_18_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_19_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_19_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_19_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_19() -> AllSurfaces_19_SyncCell<AllSurfacesClass> {
    AllSurfaces_19_SyncCell(unsafe {
        {
            let mut __v: AllSurfacesClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_19: std::sync::OnceLock<AllSurfaces_19_SyncCell<AllSurfacesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_19_get() -> &'static AllSurfacesClass {
    &AllSurfaces_19.get_or_init(|| unsafe { __static_init_AllSurfaces_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_19_get_mut() -> &'static mut AllSurfacesClass {
    let cell = AllSurfaces_19.get_or_init(|| unsafe { __static_init_AllSurfaces_19() });
    &mut (*(cell as *const AllSurfaces_19_SyncCell<AllSurfacesClass> as *mut AllSurfaces_19_SyncCell<AllSurfacesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerName_20_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerName_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerName_20_SyncCell<T> {}
unsafe impl<T> Send for MPlayerName_20_SyncCell<T> {}

unsafe fn __static_init_MPlayerName_20() -> MPlayerName_20_SyncCell<[c_char; 12]> {
    MPlayerName_20_SyncCell(unsafe {  [(0 as c_char); 12]
    })
}

/// The static, initialised exactly once.
pub static MPlayerName_20: std::sync::OnceLock<MPlayerName_20_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_20_get() -> &'static [c_char; 12] {
    &MPlayerName_20.get_or_init(|| unsafe { __static_init_MPlayerName_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_20_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerName_20.get_or_init(|| unsafe { __static_init_MPlayerName_20() });
    &mut (*(cell as *const MPlayerName_20_SyncCell<[c_char; 12]> as *mut MPlayerName_20_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGameName_21_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGameName_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGameName_21_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGameName_21_SyncCell<T> {}

unsafe fn __static_init_MPlayerGameName_21() -> MPlayerGameName_21_SyncCell<[c_char; 12]> {
    MPlayerGameName_21_SyncCell(unsafe {  [(0 as c_char); 12]
    })
}

/// The static, initialised exactly once.
pub static MPlayerGameName_21: std::sync::OnceLock<MPlayerGameName_21_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_21_get() -> &'static [c_char; 12] {
    &MPlayerGameName_21.get_or_init(|| unsafe { __static_init_MPlayerGameName_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_21_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerGameName_21.get_or_init(|| unsafe { __static_init_MPlayerGameName_21() });
    &mut (*(cell as *const MPlayerGameName_21_SyncCell<[c_char; 12]> as *mut MPlayerGameName_21_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerColorIdx_22_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerColorIdx_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerColorIdx_22_SyncCell<T> {}
unsafe impl<T> Send for MPlayerColorIdx_22_SyncCell<T> {}

unsafe fn __static_init_MPlayerColorIdx_22() -> MPlayerColorIdx_22_SyncCell<i32> {
    MPlayerColorIdx_22_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerColorIdx_22: std::sync::OnceLock<MPlayerColorIdx_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_22_get() -> &'static i32 {
    &MPlayerColorIdx_22.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_22_get_mut() -> &'static mut i32 {
    let cell = MPlayerColorIdx_22.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_22() });
    &mut (*(cell as *const MPlayerColorIdx_22_SyncCell<i32> as *mut MPlayerColorIdx_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerPrefColor_23_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerPrefColor_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerPrefColor_23_SyncCell<T> {}
unsafe impl<T> Send for MPlayerPrefColor_23_SyncCell<T> {}

unsafe fn __static_init_MPlayerPrefColor_23() -> MPlayerPrefColor_23_SyncCell<i32> {
    MPlayerPrefColor_23_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerPrefColor_23: std::sync::OnceLock<MPlayerPrefColor_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_23_get() -> &'static i32 {
    &MPlayerPrefColor_23.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_23_get_mut() -> &'static mut i32 {
    let cell = MPlayerPrefColor_23.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_23() });
    &mut (*(cell as *const MPlayerPrefColor_23_SyncCell<i32> as *mut MPlayerPrefColor_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouse_24_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouse_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouse_24_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouse_24_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouse_24() -> MPlayerHouse_24_SyncCell<HousesType> {
    MPlayerHouse_24_SyncCell(unsafe {  (0 as c_char)
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouse_24: std::sync::OnceLock<MPlayerHouse_24_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_24_get() -> &'static HousesType {
    &MPlayerHouse_24.get_or_init(|| unsafe { __static_init_MPlayerHouse_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_24_get_mut() -> &'static mut HousesType {
    let cell = MPlayerHouse_24.get_or_init(|| unsafe { __static_init_MPlayerHouse_24() });
    &mut (*(cell as *const MPlayerHouse_24_SyncCell<HousesType> as *mut MPlayerHouse_24_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_25_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_25_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_25_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_25() -> MPlayerLocalID_25_SyncCell<u8> {
    MPlayerLocalID_25_SyncCell(unsafe {  0_u8
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_25: std::sync::OnceLock<MPlayerLocalID_25_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_25_get() -> &'static u8 {
    &MPlayerLocalID_25.get_or_init(|| unsafe { __static_init_MPlayerLocalID_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_25_get_mut() -> &'static mut u8 {
    let cell = MPlayerLocalID_25.get_or_init(|| unsafe { __static_init_MPlayerLocalID_25() });
    &mut (*(cell as *const MPlayerLocalID_25_SyncCell<u8> as *mut MPlayerLocalID_25_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBases_26_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBases_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBases_26_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBases_26_SyncCell<T> {}

unsafe fn __static_init_MPlayerBases_26() -> MPlayerBases_26_SyncCell<i32> {
    MPlayerBases_26_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerBases_26: std::sync::OnceLock<MPlayerBases_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_26_get() -> &'static i32 {
    &MPlayerBases_26.get_or_init(|| unsafe { __static_init_MPlayerBases_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_26_get_mut() -> &'static mut i32 {
    let cell = MPlayerBases_26.get_or_init(|| unsafe { __static_init_MPlayerBases_26() });
    &mut (*(cell as *const MPlayerBases_26_SyncCell<i32> as *mut MPlayerBases_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCredits_27_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCredits_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCredits_27_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCredits_27_SyncCell<T> {}

unsafe fn __static_init_MPlayerCredits_27() -> MPlayerCredits_27_SyncCell<i32> {
    MPlayerCredits_27_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerCredits_27: std::sync::OnceLock<MPlayerCredits_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_27_get() -> &'static i32 {
    &MPlayerCredits_27.get_or_init(|| unsafe { __static_init_MPlayerCredits_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_27_get_mut() -> &'static mut i32 {
    let cell = MPlayerCredits_27.get_or_init(|| unsafe { __static_init_MPlayerCredits_27() });
    &mut (*(cell as *const MPlayerCredits_27_SyncCell<i32> as *mut MPlayerCredits_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTiberium_28_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTiberium_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTiberium_28_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTiberium_28_SyncCell<T> {}

unsafe fn __static_init_MPlayerTiberium_28() -> MPlayerTiberium_28_SyncCell<i32> {
    MPlayerTiberium_28_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerTiberium_28: std::sync::OnceLock<MPlayerTiberium_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_28_get() -> &'static i32 {
    &MPlayerTiberium_28.get_or_init(|| unsafe { __static_init_MPlayerTiberium_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_28_get_mut() -> &'static mut i32 {
    let cell = MPlayerTiberium_28.get_or_init(|| unsafe { __static_init_MPlayerTiberium_28() });
    &mut (*(cell as *const MPlayerTiberium_28_SyncCell<i32> as *mut MPlayerTiberium_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGoodies_29_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGoodies_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGoodies_29_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGoodies_29_SyncCell<T> {}

unsafe fn __static_init_MPlayerGoodies_29() -> MPlayerGoodies_29_SyncCell<i32> {
    MPlayerGoodies_29_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerGoodies_29: std::sync::OnceLock<MPlayerGoodies_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_29_get() -> &'static i32 {
    &MPlayerGoodies_29.get_or_init(|| unsafe { __static_init_MPlayerGoodies_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_29_get_mut() -> &'static mut i32 {
    let cell = MPlayerGoodies_29.get_or_init(|| unsafe { __static_init_MPlayerGoodies_29() });
    &mut (*(cell as *const MPlayerGoodies_29_SyncCell<i32> as *mut MPlayerGoodies_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGhosts_30_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGhosts_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGhosts_30_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGhosts_30_SyncCell<T> {}

unsafe fn __static_init_MPlayerGhosts_30() -> MPlayerGhosts_30_SyncCell<i32> {
    MPlayerGhosts_30_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerGhosts_30: std::sync::OnceLock<MPlayerGhosts_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_30_get() -> &'static i32 {
    &MPlayerGhosts_30.get_or_init(|| unsafe { __static_init_MPlayerGhosts_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_30_get_mut() -> &'static mut i32 {
    let cell = MPlayerGhosts_30.get_or_init(|| unsafe { __static_init_MPlayerGhosts_30() });
    &mut (*(cell as *const MPlayerGhosts_30_SyncCell<i32> as *mut MPlayerGhosts_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerUnitCount_31_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerUnitCount_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerUnitCount_31_SyncCell<T> {}
unsafe impl<T> Send for MPlayerUnitCount_31_SyncCell<T> {}

unsafe fn __static_init_MPlayerUnitCount_31() -> MPlayerUnitCount_31_SyncCell<i32> {
    MPlayerUnitCount_31_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MPlayerUnitCount_31: std::sync::OnceLock<MPlayerUnitCount_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_31_get() -> &'static i32 {
    &MPlayerUnitCount_31.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_31_get_mut() -> &'static mut i32 {
    let cell = MPlayerUnitCount_31.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_31() });
    &mut (*(cell as *const MPlayerUnitCount_31_SyncCell<i32> as *mut MPlayerUnitCount_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMaxAhead_32_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMaxAhead_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMaxAhead_32_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMaxAhead_32_SyncCell<T> {}

unsafe fn __static_init_MPlayerMaxAhead_32() -> MPlayerMaxAhead_32_SyncCell<u32> {
    MPlayerMaxAhead_32_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static MPlayerMaxAhead_32: std::sync::OnceLock<MPlayerMaxAhead_32_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_32_get() -> &'static u32 {
    &MPlayerMaxAhead_32.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_32_get_mut() -> &'static mut u32 {
    let cell = MPlayerMaxAhead_32.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_32() });
    &mut (*(cell as *const MPlayerMaxAhead_32_SyncCell<u32> as *mut MPlayerMaxAhead_32_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FrameSendRate_33_SyncCell<T>(T);
impl<T> std::ops::Deref for FrameSendRate_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FrameSendRate_33_SyncCell<T> {}
unsafe impl<T> Send for FrameSendRate_33_SyncCell<T> {}

unsafe fn __static_init_FrameSendRate_33() -> FrameSendRate_33_SyncCell<u32> {
    FrameSendRate_33_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static FrameSendRate_33: std::sync::OnceLock<FrameSendRate_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_33_get() -> &'static u32 {
    &FrameSendRate_33.get_or_init(|| unsafe { __static_init_FrameSendRate_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_33_get_mut() -> &'static mut u32 {
    let cell = FrameSendRate_33.get_or_init(|| unsafe { __static_init_FrameSendRate_33() });
    &mut (*(cell as *const FrameSendRate_33_SyncCell<u32> as *mut FrameSendRate_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioIdx_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioIdx_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioIdx_34_SyncCell<T> {}
unsafe impl<T> Send for ScenarioIdx_34_SyncCell<T> {}

unsafe fn __static_init_ScenarioIdx_34() -> ScenarioIdx_34_SyncCell<i32> {
    ScenarioIdx_34_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static ScenarioIdx_34: std::sync::OnceLock<ScenarioIdx_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_34_get() -> &'static i32 {
    &ScenarioIdx_34.get_or_init(|| unsafe { __static_init_ScenarioIdx_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_34_get_mut() -> &'static mut i32 {
    let cell = ScenarioIdx_34.get_or_init(|| unsafe { __static_init_ScenarioIdx_34() });
    &mut (*(cell as *const ScenarioIdx_34_SyncCell<i32> as *mut ScenarioIdx_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_35_SyncCell<T> {}
unsafe impl<T> Send for Scenario_35_SyncCell<T> {}

unsafe fn __static_init_Scenario_35() -> Scenario_35_SyncCell<u32> {
    Scenario_35_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Scenario_35: std::sync::OnceLock<Scenario_35_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_35_get() -> &'static u32 {
    &Scenario_35.get_or_init(|| unsafe { __static_init_Scenario_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_35_get_mut() -> &'static mut u32 {
    let cell = Scenario_35.get_or_init(|| unsafe { __static_init_Scenario_35() });
    &mut (*(cell as *const Scenario_35_SyncCell<u32> as *mut Scenario_35_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameStatisticsPacketSent_36_SyncCell<T>(T);
impl<T> std::ops::Deref for GameStatisticsPacketSent_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameStatisticsPacketSent_36_SyncCell<T> {}
unsafe impl<T> Send for GameStatisticsPacketSent_36_SyncCell<T> {}

unsafe fn __static_init_GameStatisticsPacketSent_36() -> GameStatisticsPacketSent_36_SyncCell<bool> {
    GameStatisticsPacketSent_36_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameStatisticsPacketSent_36: std::sync::OnceLock<GameStatisticsPacketSent_36_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_36_get() -> &'static bool {
    &GameStatisticsPacketSent_36.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_36_get_mut() -> &'static mut bool {
    let cell = GameStatisticsPacketSent_36.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_36() });
    &mut (*(cell as *const GameStatisticsPacketSent_36_SyncCell<bool> as *mut GameStatisticsPacketSent_36_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpawnedFromWChat_37_SyncCell<T>(T);
impl<T> std::ops::Deref for SpawnedFromWChat_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpawnedFromWChat_37_SyncCell<T> {}
unsafe impl<T> Send for SpawnedFromWChat_37_SyncCell<T> {}

unsafe fn __static_init_SpawnedFromWChat_37() -> SpawnedFromWChat_37_SyncCell<bool> {
    SpawnedFromWChat_37_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static SpawnedFromWChat_37: std::sync::OnceLock<SpawnedFromWChat_37_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_37_get() -> &'static bool {
    &SpawnedFromWChat_37.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_37_get_mut() -> &'static mut bool {
    let cell = SpawnedFromWChat_37.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_37() });
    &mut (*(cell as *const SpawnedFromWChat_37_SyncCell<bool> as *mut SpawnedFromWChat_37_SyncCell<bool>)).0
}
impl GraphicBufferClass {
pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*record_8_get_mut()).SeenWidth;
    }
pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*record_8_get_mut()).SeenHeight;
    }
pub unsafe fn Clear(this: *mut Self) {
        (*record_8_get_mut())
            .ClearCalls
            .postfix_inc();
    }
}

impl CCMessageBox {
pub unsafe fn Process_2(this: *mut Self, mut text: i32, mut ok: i32) -> i32 {
        (*record_8_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (*record_8_get_mut()).MessageBoxLastText = text;
        return (*record_8_get_mut()).MessageBoxResult1;
    }
pub unsafe fn Process_3(
        this: *mut Self,
        mut text: i32,
        mut button1: i32,
        mut button2: i32,
    ) -> i32 {
        (*record_8_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (*record_8_get_mut()).MessageBoxLastText = text;
        return (*record_8_get_mut()).MessageBoxResult2;
    }
}

impl Keyboard {
    pub unsafe fn Check() -> i32 {
        (*record_8_get_mut())
            .KeyboardCheckCalls
            .postfix_inc();
        return (*record_8_get_mut()).KeyboardCheckResult;
    }
}
pub unsafe fn Fancy_Text_Print_62(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fg: i32,
    mut bg: i32,
    mut flags: i32,
) {
    (*record_8_get_mut())
        .FancyCalls
        .postfix_inc();
}
pub unsafe fn Format_Window_String_63(
    mut text: *mut c_char,
    mut height: i32,
    width: *mut i32,
    height_out: *mut i32,
) {
    (*record_8_get_mut())
        .FormatCalls
        .postfix_inc();
    (*width) = (*record_8_get_mut()).FormatWidth;
    (*height_out) = (*record_8_get_mut()).FormatHeight;
}
pub unsafe fn Dialog_Box_64(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_8_get_mut())
        .DialogCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_65(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_8_get_mut())
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Load_Title_Screen_66(
    mut filename: *const c_char,
    mut page: *mut GraphicBufferClass,
    mut palette: *mut u8,
) {
    (*record_8_get_mut())
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_67() {
    (*record_8_get_mut())
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn Set_Palette_68(mut palette: *mut u8) {
    (*record_8_get_mut())
        .SetPaletteCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_69(page: *mut GraphicBufferClass) {
    (*LogicPage_17_get_mut()) = (page);
    (*record_8_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_70() {
    (*record_8_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_71() {
    (*record_8_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Send_Data_To_DDE_Server_72(
    mut data: *mut c_char,
    mut len: i32,
    mut type_: i32,
) {
    (*record_8_get_mut())
        .SendDDECalls
        .postfix_inc();
    (*record_8_get_mut()).SendDDELastLen = len;
    (*record_8_get_mut()).SendDDELastType = type_;
}
pub unsafe fn Text_String_73(mut id: i32) -> *mut c_char {
    (unsafe {
        cnc_snprintf(
            (*buffer_74_get_mut()).as_mut_ptr()
                as *mut c_char,
            ::std::mem::size_of::<[c_char; 32]>() as usize,
            c"#%d".as_ptr() as *const c_char,
            (id),
        )
    });
    return (*buffer_74_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_74_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_74_SyncCell<T> {}
unsafe impl<T> Send for buffer_74_SyncCell<T> {}

unsafe fn __static_init_buffer_74() -> buffer_74_SyncCell<[c_char; 32]> {
    buffer_74_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static buffer_74: std::sync::OnceLock<buffer_74_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_74_get() -> &'static [c_char; 32] {
    &buffer_74.get_or_init(|| unsafe { __static_init_buffer_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_74_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_74.get_or_init(|| unsafe { __static_init_buffer_74() });
    &mut (*(cell as *const buffer_74_SyncCell<[c_char; 32]> as *mut buffer_74_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn CNC_INTERNET_Seen_Set_75(mut width: i32, mut height: i32) {
    (*record_8_get_mut()).SeenWidth = width;
    (*record_8_get_mut()).SeenHeight = height;
}
pub unsafe fn CNC_INTERNET_ButtonInput_Set_76(mut value: i32) {
    (*record_8_get_mut()).ButtonInput = value;
}
pub unsafe fn CNC_INTERNET_MessageBox_Set_77(mut result1: i32, mut result2: i32) {
    (*record_8_get_mut()).MessageBoxResult1 = result1;
    (*record_8_get_mut()).MessageBoxResult2 = result2;
}
pub unsafe fn CNC_INTERNET_KeyboardCheck_Set_78(mut value: i32) {
    (*record_8_get_mut()).KeyboardCheckResult = value;
}
pub unsafe fn CNC_INTERNET_Format_Set_79(mut width: i32, mut height: i32) {
    (*record_8_get_mut()).FormatWidth = width;
    (*record_8_get_mut()).FormatHeight = height;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodHandle_80_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodHandle_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodHandle_80_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodHandle_80_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodHandle_80() -> PlanetWestwoodHandle_80_SyncCell<[c_char; 7]> {
    PlanetWestwoodHandle_80_SyncCell(unsafe {  std::mem::transmute(*b"Handle\0")
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodHandle_80: std::sync::OnceLock<PlanetWestwoodHandle_80_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodHandle_80_get() -> &'static [c_char; 7] {
    &PlanetWestwoodHandle_80.get_or_init(|| unsafe { __static_init_PlanetWestwoodHandle_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodHandle_80_get_mut() -> &'static mut [c_char; 7] {
    let cell = PlanetWestwoodHandle_80.get_or_init(|| unsafe { __static_init_PlanetWestwoodHandle_80() });
    &mut (*(cell as *const PlanetWestwoodHandle_80_SyncCell<[c_char; 7]> as *mut PlanetWestwoodHandle_80_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodPassword_81_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodPassword_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodPassword_81_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodPassword_81_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodPassword_81() -> PlanetWestwoodPassword_81_SyncCell<[c_char; 9]> {
    PlanetWestwoodPassword_81_SyncCell(unsafe {  std::mem::transmute(*b"Password\0")
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodPassword_81: std::sync::OnceLock<PlanetWestwoodPassword_81_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPassword_81_get() -> &'static [c_char; 9] {
    &PlanetWestwoodPassword_81.get_or_init(|| unsafe { __static_init_PlanetWestwoodPassword_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPassword_81_get_mut() -> &'static mut [c_char; 9] {
    let cell = PlanetWestwoodPassword_81.get_or_init(|| unsafe { __static_init_PlanetWestwoodPassword_81() });
    &mut (*(cell as *const PlanetWestwoodPassword_81_SyncCell<[c_char; 9]> as *mut PlanetWestwoodPassword_81_SyncCell<[c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIPAddress_12_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIPAddress_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIPAddress_12_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIPAddress_12_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIPAddress_12() -> PlanetWestwoodIPAddress_12_SyncCell<[c_char; 40]> {
    PlanetWestwoodIPAddress_12_SyncCell(unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")

    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIPAddress_12: std::sync::OnceLock<PlanetWestwoodIPAddress_12_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_12_get() -> &'static [c_char; 40] {
    &PlanetWestwoodIPAddress_12.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_12_get_mut() -> &'static mut [c_char; 40] {
    let cell = PlanetWestwoodIPAddress_12.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_12() });
    &mut (*(cell as *const PlanetWestwoodIPAddress_12_SyncCell<[c_char; 40]> as *mut PlanetWestwoodIPAddress_12_SyncCell<[c_char; 40]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodPortNumber_13_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodPortNumber_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodPortNumber_13_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodPortNumber_13_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodPortNumber_13() -> PlanetWestwoodPortNumber_13_SyncCell<i32> {
    PlanetWestwoodPortNumber_13_SyncCell(unsafe {  1234
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodPortNumber_13: std::sync::OnceLock<PlanetWestwoodPortNumber_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_13_get() -> &'static i32 {
    &PlanetWestwoodPortNumber_13.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_13_get_mut() -> &'static mut i32 {
    let cell = PlanetWestwoodPortNumber_13.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_13() });
    &mut (*(cell as *const PlanetWestwoodPortNumber_13_SyncCell<i32> as *mut PlanetWestwoodPortNumber_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIsHost_14_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIsHost_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIsHost_14_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIsHost_14_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIsHost_14() -> PlanetWestwoodIsHost_14_SyncCell<bool> {
    PlanetWestwoodIsHost_14_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIsHost_14: std::sync::OnceLock<PlanetWestwoodIsHost_14_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_14_get() -> &'static bool {
    &PlanetWestwoodIsHost_14.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_14_get_mut() -> &'static mut bool {
    let cell = PlanetWestwoodIsHost_14.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_14() });
    &mut (*(cell as *const PlanetWestwoodIsHost_14_SyncCell<bool> as *mut PlanetWestwoodIsHost_14_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodGameID_82_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodGameID_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodGameID_82_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodGameID_82_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodGameID_82() -> PlanetWestwoodGameID_82_SyncCell<u32> {
    PlanetWestwoodGameID_82_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodGameID_82: std::sync::OnceLock<PlanetWestwoodGameID_82_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodGameID_82_get() -> &'static u32 {
    &PlanetWestwoodGameID_82.get_or_init(|| unsafe { __static_init_PlanetWestwoodGameID_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodGameID_82_get_mut() -> &'static mut u32 {
    let cell = PlanetWestwoodGameID_82.get_or_init(|| unsafe { __static_init_PlanetWestwoodGameID_82() });
    &mut (*(cell as *const PlanetWestwoodGameID_82_SyncCell<u32> as *mut PlanetWestwoodGameID_82_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodStartTime_83_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodStartTime_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodStartTime_83_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodStartTime_83_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodStartTime_83() -> PlanetWestwoodStartTime_83_SyncCell<u32> {
    PlanetWestwoodStartTime_83_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodStartTime_83: std::sync::OnceLock<PlanetWestwoodStartTime_83_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodStartTime_83_get() -> &'static u32 {
    &PlanetWestwoodStartTime_83.get_or_init(|| unsafe { __static_init_PlanetWestwoodStartTime_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodStartTime_83_get_mut() -> &'static mut u32 {
    let cell = PlanetWestwoodStartTime_83.get_or_init(|| unsafe { __static_init_PlanetWestwoodStartTime_83() });
    &mut (*(cell as *const PlanetWestwoodStartTime_83_SyncCell<u32> as *mut PlanetWestwoodStartTime_83_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatHWND_84_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatHWND_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatHWND_84_SyncCell<T> {}
unsafe impl<T> Send for WChatHWND_84_SyncCell<T> {}

unsafe fn __static_init_WChatHWND_84() -> WChatHWND_84_SyncCell<*mut c_void> {
    WChatHWND_84_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WChatHWND_84: std::sync::OnceLock<WChatHWND_84_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatHWND_84_get() -> &'static *mut c_void {
    &WChatHWND_84.get_or_init(|| unsafe { __static_init_WChatHWND_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatHWND_84_get_mut() -> &'static mut *mut c_void {
    let cell = WChatHWND_84.get_or_init(|| unsafe { __static_init_WChatHWND_84() });
    &mut (*(cell as *const WChatHWND_84_SyncCell<*mut c_void> as *mut WChatHWND_84_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseVirtualSubnetServer_85_SyncCell<T>(T);
impl<T> std::ops::Deref for UseVirtualSubnetServer_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseVirtualSubnetServer_85_SyncCell<T> {}
unsafe impl<T> Send for UseVirtualSubnetServer_85_SyncCell<T> {}

unsafe fn __static_init_UseVirtualSubnetServer_85() -> UseVirtualSubnetServer_85_SyncCell<bool> {
    UseVirtualSubnetServer_85_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static UseVirtualSubnetServer_85: std::sync::OnceLock<UseVirtualSubnetServer_85_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseVirtualSubnetServer_85_get() -> &'static bool {
    &UseVirtualSubnetServer_85.get_or_init(|| unsafe { __static_init_UseVirtualSubnetServer_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseVirtualSubnetServer_85_get_mut() -> &'static mut bool {
    let cell = UseVirtualSubnetServer_85.get_or_init(|| unsafe { __static_init_UseVirtualSubnetServer_85() });
    &mut (*(cell as *const UseVirtualSubnetServer_85_SyncCell<bool> as *mut UseVirtualSubnetServer_85_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InternetMaxPlayers_86_SyncCell<T>(T);
impl<T> std::ops::Deref for InternetMaxPlayers_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InternetMaxPlayers_86_SyncCell<T> {}
unsafe impl<T> Send for InternetMaxPlayers_86_SyncCell<T> {}

unsafe fn __static_init_InternetMaxPlayers_86() -> InternetMaxPlayers_86_SyncCell<i32> {
    InternetMaxPlayers_86_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InternetMaxPlayers_86: std::sync::OnceLock<InternetMaxPlayers_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InternetMaxPlayers_86_get() -> &'static i32 {
    &InternetMaxPlayers_86.get_or_init(|| unsafe { __static_init_InternetMaxPlayers_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InternetMaxPlayers_86_get_mut() -> &'static mut i32 {
    let cell = InternetMaxPlayers_86.get_or_init(|| unsafe { __static_init_InternetMaxPlayers_86() });
    &mut (*(cell as *const InternetMaxPlayers_86_SyncCell<i32> as *mut InternetMaxPlayers_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatMaxAhead_87_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatMaxAhead_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatMaxAhead_87_SyncCell<T> {}
unsafe impl<T> Send for WChatMaxAhead_87_SyncCell<T> {}

unsafe fn __static_init_WChatMaxAhead_87() -> WChatMaxAhead_87_SyncCell<i32> {
    WChatMaxAhead_87_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static WChatMaxAhead_87: std::sync::OnceLock<WChatMaxAhead_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatMaxAhead_87_get() -> &'static i32 {
    &WChatMaxAhead_87.get_or_init(|| unsafe { __static_init_WChatMaxAhead_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatMaxAhead_87_get_mut() -> &'static mut i32 {
    let cell = WChatMaxAhead_87.get_or_init(|| unsafe { __static_init_WChatMaxAhead_87() });
    &mut (*(cell as *const WChatMaxAhead_87_SyncCell<i32> as *mut WChatMaxAhead_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatSendRate_88_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatSendRate_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatSendRate_88_SyncCell<T> {}
unsafe impl<T> Send for WChatSendRate_88_SyncCell<T> {}

unsafe fn __static_init_WChatSendRate_88() -> WChatSendRate_88_SyncCell<i32> {
    WChatSendRate_88_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static WChatSendRate_88: std::sync::OnceLock<WChatSendRate_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatSendRate_88_get() -> &'static i32 {
    &WChatSendRate_88.get_or_init(|| unsafe { __static_init_WChatSendRate_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatSendRate_88_get_mut() -> &'static mut i32 {
    let cell = WChatSendRate_88.get_or_init(|| unsafe { __static_init_WChatSendRate_88() });
    &mut (*(cell as *const WChatSendRate_88_SyncCell<i32> as *mut WChatSendRate_88_SyncCell<i32>)).0
}
pub unsafe fn Check_From_WChat_89(mut wchat_name: *mut c_char) {
    let mut default_string: [c_char; 6] = std::mem::transmute(*b"Error\0");
    let mut key_string: [c_char; 256] = [(0 as c_char); 256];
    let mut ini_file: *mut c_char = std::ptr::null_mut();
    let mut wchat_file: RawFileClass = std::mem::zeroed();
    (unsafe { RawFileClass::construct(&raw mut wchat_file) });
    if !(wchat_name).is_null() {
        ini_file = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..8192_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    } else {
        ini_file = (unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*DDEServer_11_get_mut()),
            )
        });
    }
    if !(wchat_name).is_null() {
        (unsafe { RawFileClass::Set_Name(&raw mut wchat_file, (wchat_name).cast_const()) });
    }
    if (!(!(wchat_name).is_null()))
        || ((unsafe { RawFileClass::Is_Available(&raw mut wchat_file, (false as i32)) }) != 0)
    {
        if !(wchat_name).is_null() {
            (unsafe {
                let _size: i32 = (unsafe { RawFileClass::Size(&raw mut wchat_file) });
                RawFileClass::Read(
                    &raw mut wchat_file,
                    (ini_file as *mut c_void),
                    _size,
                )
            });
        }
        key_string[(0) as usize] = (0 as c_char);
        (unsafe {
            let _retbuffer: *mut c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Address".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(cnc_strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let mut __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        (unsafe {
            cnc_strcpy(
                (*PlanetWestwoodIPAddress_12_get_mut())
                    .as_mut_ptr(),
                (key_string.as_mut_ptr()).cast_const(),
            )
        });
        key_string[(0) as usize] = (0 as c_char);
        (unsafe {
            let _retbuffer: *mut c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Port".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(cnc_strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let mut __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        (*PlanetWestwoodPortNumber_13_get_mut()) =
            ((unsafe { cnc_internet_atol((key_string.as_mut_ptr()).cast_const()) }) as i32);
        key_string[(0) as usize] = (0 as c_char);
        (unsafe {
            let _retbuffer: *mut c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Host".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(cnc_strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let mut __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        if !(unsafe { cnc_strchr(key_string.as_mut_ptr(), (('1' as c_char) as i32)) })
            .is_null()
        {
            (*PlanetWestwoodIsHost_14_get_mut()) = true;
        } else {
            (*PlanetWestwoodIsHost_14_get_mut()) = false;
        }
        (*UseVirtualSubnetServer_85_get_mut()) = ((unsafe {
            WWGetPrivateProfileInt_43(
                c"Internet".as_ptr(),
                c"UseVSS".as_ptr(),
                0,
                (ini_file).cast_const(),
            )
        }) != 0);
        (*Special_1_get_mut()).IsFromWChat = (true as u32);
    }
    if !(wchat_name).is_null() {
        {
            let mut __p = ini_file;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn Read_Game_Options_93(mut name: *mut c_char) -> i32 {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut filename : [ c_char ; 256] = std::mem::transmute(*b"INVALID.123\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
    if !(name).is_null() {
        (unsafe { cnc_strcpy(filename.as_mut_ptr(), (name).cast_const()) });
    }
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (filename.as_mut_ptr()).cast_const());
    if (!(name).is_null())
        && (!((unsafe { CCFileClass::Is_Available(&raw mut file, (false as i32)) }) != 0))
    {
        return (0);
    } else {
        if !(name).is_null() {
            buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..8192_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            {
                let mut __tmp_0 = { (buffer as *mut c_void) };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..8192_usize {
                    *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                }
                __tmp_0
            };
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut c_void),
                    ((8192) - (1)),
                )
            });
            (unsafe { CCFileClass::Close(&raw mut file) });
        } else {
            buffer = (unsafe {
                DDEServerClass::Get_MPlayer_Game_Info(
                    &raw mut (*DDEServer_11_get_mut()),
                )
            });
        }
    }
    (unsafe {
        let _retbuffer: *mut c_char =
            (*MPlayerName_20_get_mut()).as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 12]>() as i32);
        WWGetPrivateProfileString_42(
            c"Options".as_ptr(),
            c"Handle".as_ptr(),
            c"Noname".as_ptr(),
            _retbuffer,
            _retlen,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        cnc_strcpy(
            (*MPlayerGameName_21_get_mut()).as_mut_ptr(),
            ((*MPlayerName_20_get_mut()).as_mut_ptr())
                .cast_const(),
        )
    });
    (*MPlayerColorIdx_22_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Color".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerPrefColor_23_get_mut()) =
        (*MPlayerColorIdx_22_get_mut());
    (*MPlayerHouse_24_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Side".as_ptr(),
            (HousesType_HOUSE_GOOD as i32),
            (buffer).cast_const(),
        )
    }) as HousesType);
    (*MPlayerCredits_27_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Credits".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerBases_26_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Bases".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerTiberium_28_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Tiberium".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerGoodies_29_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Crates".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerGhosts_30_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"AI".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*BuildLevel_3_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"BuildLevel".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*MPlayerUnitCount_31_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"UnitCount".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Seed_4_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Seed".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Special_1_get_mut()).IsCaptureTheFlag = (((unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"CaptureTheFlag".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32) & 1);
    (*PlanetWestwoodGameID_82_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"GameID".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*PlanetWestwoodStartTime_83_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"StartTime".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*WChatHWND_84_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"HWND".as_ptr(),
            ((unsafe { FindWindow_45(c"OWL_Window".as_ptr(), c"Westwood Chat".as_ptr()) }) as i32),
            (buffer).cast_const(),
        )
    })
        as *mut c_void);
    (*InternetMaxPlayers_86_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"MaxPlayers".as_ptr(),
            2,
            (buffer).cast_const(),
        )
    });
    if ((*MPlayerTiberium_28_get_mut()) != 0) {
        (*Special_1_get_mut()).IsTGrowth = 1_u32;
        (*Special_1_get_mut()).IsTSpread = 1_u32;
    } else {
        (*Special_1_get_mut()).IsTGrowth = 0_u32;
        (*Special_1_get_mut()).IsTSpread = 0_u32;
    }
    (*ScenarioIdx_34_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Scenario".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Scenario_35_get_mut()) =
        ((*ScenarioIdx_34_get_mut()) as u32);
    (*Options_2_get_mut()).GameSpeed = 0_u32;
    (*MPlayerLocalID_25_get_mut()) = ((unsafe {
        Build_MPlayerID_38(
            (*MPlayerColorIdx_22_get_mut()),
            (*MPlayerHouse_24_get_mut()),
        )
    }) as u8);
    (*MPlayerMaxAhead_32_get_mut()) = ({
        (*WChatMaxAhead_87_get_mut()) = (unsafe {
            WWGetPrivateProfileInt_43(
                c"Timing".as_ptr(),
                c"MaxAhead".as_ptr(),
                9,
                (buffer).cast_const(),
            )
        });
        (*WChatMaxAhead_87_get_mut())
    } as u32);
    (*FrameSendRate_33_get_mut()) = ({
        (*WChatSendRate_88_get_mut()) = (unsafe {
            WWGetPrivateProfileInt_43(
                c"Timing".as_ptr(),
                c"SendRate".as_ptr(),
                3,
                (buffer).cast_const(),
            )
        });
        (*WChatSendRate_88_get_mut())
    } as u32);
    if !(name).is_null() {
        {
            let mut __p = buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    return (1);
}
pub unsafe fn Just_Path_94(mut path: *mut c_char, mut destpath: *mut c_char) {
    let mut terminator: *mut c_char = std::ptr::null_mut();
    (unsafe { cnc_strcpy(destpath, (path).cast_const()) });
    terminator = cnc_internet_strrchr(destpath, (('\\' as c_char) as i32));
    if !(terminator).is_null() {
        (*terminator) = (0 as c_char);
    }
}
pub unsafe fn Is_User_WChat_Registered_95(
    mut buffer: *mut c_char,
    mut buffer_len: i32,
) -> bool {
    buffer;
    buffer_len;
    return false;
}
pub unsafe fn Spawn_WChat_96(mut can_launch: bool) -> bool {
    can_launch;
    return false;
}
pub unsafe fn Spawn_Registration_App_97() -> bool {
    return false;
}
pub unsafe fn Do_The_Internet_Menu_Thang_98() -> bool {
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw const (*SeenBuff_15_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((120) * (factor));
    let mut d_dialog_h: i32 = ((80) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_margin1: i32 = 10;
    let mut d_txt6_h: i32 = 15;
    let mut d_cancel_w: i32 = ((40) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 = ((d_dialog_cx) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((20) * (factor)));
    let mut packet: [c_char; 10] = std::mem::transmute(*b"Hello\0\0\0\0\0");
    let mut width: i32 = ((120) * (factor));
    let mut height: i32 = ((80) * (factor));
    (unsafe { Fancy_Text_Print_62(0, 0, 0, 0, 0, ((2) | (8))) });
    (unsafe {
        Format_Window_String_63(
            (unsafe { Text_String_73(728) }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw const (*SeenBuff_15_get_mut()),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn,
            (anon_99_BUTTON_CANCEL as i32),
            27,
            ((((1) | (2)) | (4)) | (8)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        );
    (unsafe { Fancy_Text_Print_62(0, 0, 0, 1, 0, ((((1) | (2)) | (4)) | (8))) });
    let mut users_name: [c_char; 256] = [(0 as c_char); 256];
    let mut buffer_len: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
    let mut process: bool = false;
    let mut display: bool = false;
    let mut input: i32 = 0_i32;
    if (!((*Special_1_get_mut()).IsFromWChat != 0))
        && (!(*SpawnedFromWChat_37_get_mut()))
    {
        if (unsafe { Is_User_WChat_Registered_95(users_name.as_mut_ptr(), buffer_len) }) {
            (*GameStatisticsPacketSent_36_get_mut()) = false;
            if !(unsafe { Spawn_WChat_96(true) }) {
                (unsafe {
                    Set_Logic_Page_69(
                        &mut (*SeenBuff_15_get_mut()),
                    )
                });
                (unsafe {
                    Load_Title_Screen_66(
                        c"HTITLE.PCX".as_ptr(),
                        (&raw mut (*HidPage_16_get_mut())
                            as *mut GraphicBufferClass),
                        (*Palette_18_get_mut()),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
                (unsafe {
                    Set_Palette_68((*Palette_18_get_mut()))
                });
                {
                    let mut __tmp_1: CCMessageBox = std::mem::zeroed();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{

                                &mut __tmp_1
                            }),
                            731,
                            37,
                        )
                    })
                };
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*(*LogicPage_17_get_mut())),
                    )
                });
                return (false);
            }
        } else {
            (unsafe {
                Set_Logic_Page_69(
                    &mut (*SeenBuff_15_get_mut()),
                )
            });
            (unsafe {
                Load_Title_Screen_66(
                    c"HTITLE.PCX".as_ptr(),
                    (&raw mut (*HidPage_16_get_mut())
                        as *mut GraphicBufferClass),
                    (*Palette_18_get_mut()),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
            (unsafe {
                Set_Palette_68((*Palette_18_get_mut()))
            });
            if {
                let mut __tmp_2: CCMessageBox = std::mem::zeroed();
                ((unsafe {
                    CCMessageBox::Process_3(
                        &mut (*{

                            &mut __tmp_2
                        }),
                        729,
                        730,
                        27,
                    )
                }) != 0)
            } {
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*(*LogicPage_17_get_mut())),
                    )
                });
                return (false);
            } else {
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*(*LogicPage_17_get_mut())),
                    )
                });
                (unsafe { Spawn_Registration_App_97() });
                return (false);
            }
        }
    }
    process = true;
    display = true;
    'loop_: while process {
        if ((*AllSurfaces_19_get_mut()).SurfacesRestored != 0)
        {
            (*AllSurfaces_19_get_mut()).SurfacesRestored = 0;
            display = true;
        }
        if display {
            (unsafe {
                Set_Logic_Page_69(
                    &mut (*SeenBuff_15_get_mut()),
                )
            });
            (unsafe { Hide_Mouse_70() });
            (unsafe {
                Load_Title_Screen_66(
                    c"HTITLE.PCX".as_ptr(),
                    (&raw mut (*HidPage_16_get_mut())
                        as *mut GraphicBufferClass),
                    (*Palette_18_get_mut()),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
            (unsafe {
                Set_Palette_68((*Palette_18_get_mut()))
            });
            (unsafe { Dialog_Box_64(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
            (unsafe { Draw_Caption_65(0, d_dialog_x, d_dialog_y, d_dialog_w) });
            (unsafe {
                Fancy_Text_Print_62(
                    728,
                    ((d_dialog_cx) - ((width) / (2))),
                    ((d_dialog_y) + ((25) * (factor))),
                    1,
                    0,
                    (((2) | (4)) | (8)),
                )
            });
            (unsafe { TextButtonClass::Draw_Me(&raw mut cancelbtn, true) });
            (unsafe { Show_Mouse_71() });
            display = false;
        }
        if !(unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*DDEServer_11_get_mut()),
            )
        })
        .is_null()
        {
            return (true);
        }
        input = (unsafe { TextButtonClass::Input(&raw mut cancelbtn) });
        'switch: {
            match { input } {
                __v if __v == (27) || __v == ((anon_99_BUTTON_CANCEL as i32) | (32768)) => {
                    process = false;
                    (unsafe {
                        let _data: *mut c_char = packet.as_mut_ptr();
                        let _len: i32 = ((cnc_strlen((packet.as_mut_ptr()).cast_const())) as i32);
                        Send_Data_To_DDE_Server_72(
                            _data,
                            _len,
                            (anon_10_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*GameStatisticsPacketSent_36_get_mut()) =
                        false;
                    (unsafe { Spawn_WChat_96(false) });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    return (false);
}
pub type anon_99 = u32;
pub const anon_99_BUTTON_CANCEL: anon_99 = 100;
pub unsafe fn __cpp2rust_init_globals() {
    *Session_0_get();
    *Special_1_get();
    *Options_2_get();
    *BuildLevel_3_get();
    *Seed_4_get();
    *UnitBuildPenalty_5_get();
    *RequiredCD_6_get();
    *RunningAsDLL_7_get();
    *DDEServer_11_get();
    *record_8_get();
    *scenario_storage_39_get();
    *SeenBuff_15_get();
    *HidPage_16_get();
    *LogicPage_17_get();
    *Palette_18_get();
    *AllSurfaces_19_get();
    *MPlayerName_20_get();
    *MPlayerGameName_21_get();
    *MPlayerColorIdx_22_get();
    *MPlayerPrefColor_23_get();
    *MPlayerHouse_24_get();
    *MPlayerLocalID_25_get();
    *MPlayerBases_26_get();
    *MPlayerCredits_27_get();
    *MPlayerTiberium_28_get();
    *MPlayerGoodies_29_get();
    *MPlayerGhosts_30_get();
    *MPlayerUnitCount_31_get();
    *MPlayerMaxAhead_32_get();
    *FrameSendRate_33_get();
    *ScenarioIdx_34_get();
    *Scenario_35_get();
    *GameStatisticsPacketSent_36_get();
    *SpawnedFromWChat_37_get();
    *PlanetWestwoodHandle_80_get();
    *PlanetWestwoodPassword_81_get();
    *PlanetWestwoodIPAddress_12_get();
    *PlanetWestwoodPortNumber_13_get();
    *PlanetWestwoodIsHost_14_get();
    *PlanetWestwoodGameID_82_get();
    *PlanetWestwoodStartTime_83_get();
    *WChatHWND_84_get();
    *UseVirtualSubnetServer_85_get();
    *InternetMaxPlayers_86_get();
    *WChatMaxAhead_87_get();
    *WChatSendRate_88_get();
}

/// `snprintf` for the stub TU's single `"%d"` site (Text_String).
pub unsafe fn cnc_snprintf(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg: i32,
) -> i32 {
    unsafe {
        if dst.is_null() || size == 0 {
            return 0;
        }
        let text = format!("{}", arg);
        let bytes = text.as_bytes();
        let n = bytes.len().min(size - 1);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, n);
        *dst.add(n) = 0;
        n as i32
    }
}
