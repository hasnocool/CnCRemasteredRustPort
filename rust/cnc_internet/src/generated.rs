use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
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
            }
        }
    }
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
struct DDEServer_10_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_10_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_10_SyncCell<T> {}

unsafe fn __static_init_DDEServer_10() -> DDEServer_10_SyncCell<DDEServerClass> {
    DDEServer_10_SyncCell(unsafe {  <DDEServerClass>::default()
    })
}

/// The static, initialised exactly once.
pub static DDEServer_10: std::sync::OnceLock<DDEServer_10_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_10_get() -> &'static DDEServerClass {
    &DDEServer_10.get_or_init(|| unsafe { __static_init_DDEServer_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_10_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_10.get_or_init(|| unsafe { __static_init_DDEServer_10() });
    &mut (*(cell as *const DDEServer_10_SyncCell<DDEServerClass> as *mut DDEServer_10_SyncCell<DDEServerClass>)).0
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
struct scenario_storage_14_SyncCell<T>(T);
impl<T> std::ops::Deref for scenario_storage_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for scenario_storage_14_SyncCell<T> {}
unsafe impl<T> Send for scenario_storage_14_SyncCell<T> {}

unsafe fn __static_init_scenario_storage_14() -> scenario_storage_14_SyncCell<[MultiMission; 8]> {
    scenario_storage_14_SyncCell(unsafe {  [<MultiMission>::default(); 8]
    })
}

/// The static, initialised exactly once.
pub static scenario_storage_14: std::sync::OnceLock<scenario_storage_14_SyncCell<[MultiMission; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn scenario_storage_14_get() -> &'static [MultiMission; 8] {
    &scenario_storage_14.get_or_init(|| unsafe { __static_init_scenario_storage_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn scenario_storage_14_get_mut() -> &'static mut [MultiMission; 8] {
    let cell = scenario_storage_14.get_or_init(|| unsafe { __static_init_scenario_storage_14() });
    &mut (*(cell as *const scenario_storage_14_SyncCell<[MultiMission; 8]> as *mut scenario_storage_14_SyncCell<[MultiMission; 8]>)).0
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

pub unsafe fn skip_spaces_15(mut p: *const c_char) -> *const c_char {
    'loop_: while (((*p) as i32) == ((' ' as c_char) as i32))
        || (((*p) as i32) == (('\t' as c_char) as i32))
    {
        p.postfix_inc();
    }
    return (p);
}
pub unsafe fn name_equals_16(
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
pub unsafe fn WWGetPrivateProfileString_17(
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
            let mut line: *const c_char = (unsafe { skip_spaces_15(p) });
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
                    name_equals_16(_begin, _len, section)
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
                        name_equals_16(_begin, _len, entry)
                    }) != 0)
                    {
                        let mut value: *const c_char =
                            (unsafe { skip_spaces_15(eq.offset((1) as isize)) });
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
pub unsafe fn WWGetPrivateProfileInt_18(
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
        WWGetPrivateProfileString_17(section, entry, c"".as_ptr(), _retbuffer, _retlen, profile)
    });
    if ((buffer[(0) as usize] as i32) == (0)) {
        return (def);
    }
    return (unsafe { cnc_atoi((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn FindWindow_20(
    mut class_name: *const c_char,
    mut window_name: *const c_char,
) -> *mut c_void {
    (*record_8_get_mut())
        .FindWindowCalls
        .postfix_inc();
    return ((*record_8_get_mut()).FindWindowResult
        as *mut c_void);
}
pub unsafe fn Get_CD_Index_21(mut cd_drive: i32, mut timeout: i32) -> i32 {
    (*record_8_get_mut())
        .GetCDIndexCalls
        .postfix_inc();
    (*record_8_get_mut()).GetCDIndexLastDrive = cd_drive;
    (*record_8_get_mut()).GetCDIndexLastTimeout = timeout;
    return ((*record_8_get_mut()).GetCDIndexResult);
}
pub unsafe fn Expansion_CS_Present_22() -> bool {
    (*record_8_get_mut())
        .ExpansionCSCalls
        .postfix_inc();
    return (((*record_8_get_mut()).ExpansionCS) != (0));
}
pub unsafe fn Force_CD_Available_23(mut cd: i32) -> bool {
    (*record_8_get_mut())
        .ForceCDCalls
        .postfix_inc();
    (*record_8_get_mut()).ForceCDLastArg = cd;
    return (((*record_8_get_mut()).ForceCDResult) != (0));
}
pub unsafe fn Emergency_Exit_24(mut code: i32) {
    (*record_8_get_mut())
        .EmergencyExitCalls
        .postfix_inc();
    (*record_8_get_mut()).EmergencyExitLastCode = code;
}
pub unsafe fn CNC_INTERNET_Record_Get_25() -> *mut CNC_INTERNET_Record {
    return (&raw mut (*record_8_get_mut())
        as *mut CNC_INTERNET_Record);
}
pub unsafe fn CNC_INTERNET_Record_Reset_26() {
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
    (*DDEServer_10_get_mut()).MPlayerGameInfo =
        std::ptr::null_mut();
    (*DDEServer_10_get_mut()).MPlayerGameInfoLength = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*scenario_storage_14_get_mut())
                    [(i) as usize]
                    .ScenarioDescription[(0) as usize] = (0 as c_char);
                (*Session_0_get_mut())
                    .Scenarios
                    .Items[(i) as usize] =
                    (&mut (*scenario_storage_14_get_mut())
                        [(i) as usize] as *mut MultiMission);
            }
            i.postfix_inc();
        }
    }
    (*Session_0_get_mut())
        .Scenarios
        .ItemCount = 0;
}
pub unsafe fn CNC_INTERNET_Raw_Set_27(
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
pub unsafe fn CNC_INTERNET_CCFile_Set_28(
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
pub unsafe fn CNC_INTERNET_DDE_Info_Set_29(mut text: *const c_char) {
    if !(!(text).is_null()) {
        (*DDEServer_10_get_mut()).MPlayerGameInfo =
            std::ptr::null_mut();
        (*DDEServer_10_get_mut()).MPlayerGameInfoLength = 0;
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
    (*DDEServer_10_get_mut()).MPlayerGameInfo =
        (*record_8_get_mut())
            .DDEInfo
            .as_mut_ptr();
    (*DDEServer_10_get_mut()).MPlayerGameInfoLength =
        (*record_8_get_mut()).DDEInfoLen;
}
pub unsafe fn CNC_INTERNET_FindWindow_Set_30(mut result: *mut c_void) {
    (*record_8_get_mut()).FindWindowResult = result;
}
pub unsafe fn CNC_INTERNET_ExpansionCS_Set_31(mut present: i32) {
    (*record_8_get_mut()).ExpansionCS = present;
}
pub unsafe fn CNC_INTERNET_CDDrive_Set_32(mut drive: i32) {
    (*record_8_get_mut()).CDDrive = drive;
}
pub unsafe fn CNC_INTERNET_GetCDIndex_Set_33(mut result: i32) {
    (*record_8_get_mut()).GetCDIndexResult = result;
}
pub unsafe fn CNC_INTERNET_ForceCD_Set_34(mut result: i32) {
    (*record_8_get_mut()).ForceCDResult = result;
}
pub unsafe fn CNC_INTERNET_Scenario_Set_35(mut index: i32, mut desc: *const c_char) {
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
            (*scenario_storage_14_get_mut())[(index) as usize]
                .ScenarioDescription
                .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[c_char; 44]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (*Session_0_get_mut())
        .Scenarios
        .Items[(index) as usize] =
        (&mut (*scenario_storage_14_get_mut())
            [(index) as usize] as *mut MultiMission);
}
pub unsafe fn CNC_INTERNET_Scenario_Count_Set_36(mut count: i32) {
    (*record_8_get_mut()).ScenarioCount = count;
    (*Session_0_get_mut())
        .Scenarios
        .ItemCount = count;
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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodHandle_38_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodHandle_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodHandle_38_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodHandle_38_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodHandle_38() -> PlanetWestwoodHandle_38_SyncCell<[c_char; 7]> {
    PlanetWestwoodHandle_38_SyncCell(unsafe {  std::mem::transmute(*b"Handle\0")
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodHandle_38: std::sync::OnceLock<PlanetWestwoodHandle_38_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodHandle_38_get() -> &'static [c_char; 7] {
    &PlanetWestwoodHandle_38.get_or_init(|| unsafe { __static_init_PlanetWestwoodHandle_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodHandle_38_get_mut() -> &'static mut [c_char; 7] {
    let cell = PlanetWestwoodHandle_38.get_or_init(|| unsafe { __static_init_PlanetWestwoodHandle_38() });
    &mut (*(cell as *const PlanetWestwoodHandle_38_SyncCell<[c_char; 7]> as *mut PlanetWestwoodHandle_38_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodPassword_39_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodPassword_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodPassword_39_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodPassword_39_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodPassword_39() -> PlanetWestwoodPassword_39_SyncCell<[c_char; 9]> {
    PlanetWestwoodPassword_39_SyncCell(unsafe {  std::mem::transmute(*b"Password\0")
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodPassword_39: std::sync::OnceLock<PlanetWestwoodPassword_39_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPassword_39_get() -> &'static [c_char; 9] {
    &PlanetWestwoodPassword_39.get_or_init(|| unsafe { __static_init_PlanetWestwoodPassword_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPassword_39_get_mut() -> &'static mut [c_char; 9] {
    let cell = PlanetWestwoodPassword_39.get_or_init(|| unsafe { __static_init_PlanetWestwoodPassword_39() });
    &mut (*(cell as *const PlanetWestwoodPassword_39_SyncCell<[c_char; 9]> as *mut PlanetWestwoodPassword_39_SyncCell<[c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIPAddress_11_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIPAddress_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIPAddress_11_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIPAddress_11_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIPAddress_11() -> PlanetWestwoodIPAddress_11_SyncCell<[c_char; 40]> {
    PlanetWestwoodIPAddress_11_SyncCell(unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")

    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIPAddress_11: std::sync::OnceLock<PlanetWestwoodIPAddress_11_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_11_get() -> &'static [c_char; 40] {
    &PlanetWestwoodIPAddress_11.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_11_get_mut() -> &'static mut [c_char; 40] {
    let cell = PlanetWestwoodIPAddress_11.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_11() });
    &mut (*(cell as *const PlanetWestwoodIPAddress_11_SyncCell<[c_char; 40]> as *mut PlanetWestwoodIPAddress_11_SyncCell<[c_char; 40]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodPortNumber_12_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodPortNumber_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodPortNumber_12_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodPortNumber_12_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodPortNumber_12() -> PlanetWestwoodPortNumber_12_SyncCell<i32> {
    PlanetWestwoodPortNumber_12_SyncCell(unsafe {  1234
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodPortNumber_12: std::sync::OnceLock<PlanetWestwoodPortNumber_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_12_get() -> &'static i32 {
    &PlanetWestwoodPortNumber_12.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_12_get_mut() -> &'static mut i32 {
    let cell = PlanetWestwoodPortNumber_12.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_12() });
    &mut (*(cell as *const PlanetWestwoodPortNumber_12_SyncCell<i32> as *mut PlanetWestwoodPortNumber_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIsHost_13_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIsHost_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIsHost_13_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIsHost_13_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIsHost_13() -> PlanetWestwoodIsHost_13_SyncCell<bool> {
    PlanetWestwoodIsHost_13_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIsHost_13: std::sync::OnceLock<PlanetWestwoodIsHost_13_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_13_get() -> &'static bool {
    &PlanetWestwoodIsHost_13.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_13_get_mut() -> &'static mut bool {
    let cell = PlanetWestwoodIsHost_13.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_13() });
    &mut (*(cell as *const PlanetWestwoodIsHost_13_SyncCell<bool> as *mut PlanetWestwoodIsHost_13_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodGameID_40_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodGameID_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodGameID_40_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodGameID_40_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodGameID_40() -> PlanetWestwoodGameID_40_SyncCell<u32> {
    PlanetWestwoodGameID_40_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodGameID_40: std::sync::OnceLock<PlanetWestwoodGameID_40_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodGameID_40_get() -> &'static u32 {
    &PlanetWestwoodGameID_40.get_or_init(|| unsafe { __static_init_PlanetWestwoodGameID_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodGameID_40_get_mut() -> &'static mut u32 {
    let cell = PlanetWestwoodGameID_40.get_or_init(|| unsafe { __static_init_PlanetWestwoodGameID_40() });
    &mut (*(cell as *const PlanetWestwoodGameID_40_SyncCell<u32> as *mut PlanetWestwoodGameID_40_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodStartTime_41_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodStartTime_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodStartTime_41_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodStartTime_41_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodStartTime_41() -> PlanetWestwoodStartTime_41_SyncCell<u32> {
    PlanetWestwoodStartTime_41_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodStartTime_41: std::sync::OnceLock<PlanetWestwoodStartTime_41_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodStartTime_41_get() -> &'static u32 {
    &PlanetWestwoodStartTime_41.get_or_init(|| unsafe { __static_init_PlanetWestwoodStartTime_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodStartTime_41_get_mut() -> &'static mut u32 {
    let cell = PlanetWestwoodStartTime_41.get_or_init(|| unsafe { __static_init_PlanetWestwoodStartTime_41() });
    &mut (*(cell as *const PlanetWestwoodStartTime_41_SyncCell<u32> as *mut PlanetWestwoodStartTime_41_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatHWND_42_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatHWND_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatHWND_42_SyncCell<T> {}
unsafe impl<T> Send for WChatHWND_42_SyncCell<T> {}

unsafe fn __static_init_WChatHWND_42() -> WChatHWND_42_SyncCell<*mut c_void> {
    WChatHWND_42_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WChatHWND_42: std::sync::OnceLock<WChatHWND_42_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatHWND_42_get() -> &'static *mut c_void {
    &WChatHWND_42.get_or_init(|| unsafe { __static_init_WChatHWND_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatHWND_42_get_mut() -> &'static mut *mut c_void {
    let cell = WChatHWND_42.get_or_init(|| unsafe { __static_init_WChatHWND_42() });
    &mut (*(cell as *const WChatHWND_42_SyncCell<*mut c_void> as *mut WChatHWND_42_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameStatisticsPacketSent_43_SyncCell<T>(T);
impl<T> std::ops::Deref for GameStatisticsPacketSent_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameStatisticsPacketSent_43_SyncCell<T> {}
unsafe impl<T> Send for GameStatisticsPacketSent_43_SyncCell<T> {}

unsafe fn __static_init_GameStatisticsPacketSent_43() -> GameStatisticsPacketSent_43_SyncCell<bool> {
    GameStatisticsPacketSent_43_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameStatisticsPacketSent_43: std::sync::OnceLock<GameStatisticsPacketSent_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_43_get() -> &'static bool {
    &GameStatisticsPacketSent_43.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_43_get_mut() -> &'static mut bool {
    let cell = GameStatisticsPacketSent_43.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_43() });
    &mut (*(cell as *const GameStatisticsPacketSent_43_SyncCell<bool> as *mut GameStatisticsPacketSent_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConnectionLost_44_SyncCell<T>(T);
impl<T> std::ops::Deref for ConnectionLost_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConnectionLost_44_SyncCell<T> {}
unsafe impl<T> Send for ConnectionLost_44_SyncCell<T> {}

unsafe fn __static_init_ConnectionLost_44() -> ConnectionLost_44_SyncCell<bool> {
    ConnectionLost_44_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static ConnectionLost_44: std::sync::OnceLock<ConnectionLost_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConnectionLost_44_get() -> &'static bool {
    &ConnectionLost_44.get_or_init(|| unsafe { __static_init_ConnectionLost_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConnectionLost_44_get_mut() -> &'static mut bool {
    let cell = ConnectionLost_44.get_or_init(|| unsafe { __static_init_ConnectionLost_44() });
    &mut (*(cell as *const ConnectionLost_44_SyncCell<bool> as *mut ConnectionLost_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatMaxAhead_45_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatMaxAhead_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatMaxAhead_45_SyncCell<T> {}
unsafe impl<T> Send for WChatMaxAhead_45_SyncCell<T> {}

unsafe fn __static_init_WChatMaxAhead_45() -> WChatMaxAhead_45_SyncCell<i32> {
    WChatMaxAhead_45_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static WChatMaxAhead_45: std::sync::OnceLock<WChatMaxAhead_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatMaxAhead_45_get() -> &'static i32 {
    &WChatMaxAhead_45.get_or_init(|| unsafe { __static_init_WChatMaxAhead_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatMaxAhead_45_get_mut() -> &'static mut i32 {
    let cell = WChatMaxAhead_45.get_or_init(|| unsafe { __static_init_WChatMaxAhead_45() });
    &mut (*(cell as *const WChatMaxAhead_45_SyncCell<i32> as *mut WChatMaxAhead_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WChatSendRate_46_SyncCell<T>(T);
impl<T> std::ops::Deref for WChatSendRate_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WChatSendRate_46_SyncCell<T> {}
unsafe impl<T> Send for WChatSendRate_46_SyncCell<T> {}

unsafe fn __static_init_WChatSendRate_46() -> WChatSendRate_46_SyncCell<i32> {
    WChatSendRate_46_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static WChatSendRate_46: std::sync::OnceLock<WChatSendRate_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WChatSendRate_46_get() -> &'static i32 {
    &WChatSendRate_46.get_or_init(|| unsafe { __static_init_WChatSendRate_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WChatSendRate_46_get_mut() -> &'static mut i32 {
    let cell = WChatSendRate_46.get_or_init(|| unsafe { __static_init_WChatSendRate_46() });
    &mut (*(cell as *const WChatSendRate_46_SyncCell<i32> as *mut WChatSendRate_46_SyncCell<i32>)).0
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShowCommand_47_SyncCell<T>(T);
impl<T> std::ops::Deref for ShowCommand_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShowCommand_47_SyncCell<T> {}
unsafe impl<T> Send for ShowCommand_47_SyncCell<T> {}

unsafe fn __static_init_ShowCommand_47() -> ShowCommand_47_SyncCell<i32> {
    ShowCommand_47_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static ShowCommand_47: std::sync::OnceLock<ShowCommand_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_47_get() -> &'static i32 {
    &ShowCommand_47.get_or_init(|| unsafe { __static_init_ShowCommand_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShowCommand_47_get_mut() -> &'static mut i32 {
    let cell = ShowCommand_47.get_or_init(|| unsafe { __static_init_ShowCommand_47() });
    &mut (*(cell as *const ShowCommand_47_SyncCell<i32> as *mut ShowCommand_47_SyncCell<i32>)).0
}
pub unsafe fn Check_From_WChat_48(mut wchat_name: *mut c_char) {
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
                &raw mut (*DDEServer_10_get_mut()),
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
            WWGetPrivateProfileString_17(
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
                (*PlanetWestwoodIPAddress_11_get_mut())
                    .as_mut_ptr(),
                (key_string.as_mut_ptr()).cast_const(),
            )
        });
        key_string[(0) as usize] = (0 as c_char);
        (unsafe {
            let _retbuffer: *mut c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            WWGetPrivateProfileString_17(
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
        (*PlanetWestwoodPortNumber_12_get_mut()) =
            ((unsafe { cnc_internet_atol((key_string.as_mut_ptr()).cast_const()) }) as i32);
        key_string[(0) as usize] = (0 as c_char);
        (unsafe {
            let _retbuffer: *mut c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
            WWGetPrivateProfileString_17(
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
            (*PlanetWestwoodIsHost_13_get_mut()) = true;
        } else {
            (*PlanetWestwoodIsHost_13_get_mut()) = false;
        }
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
pub unsafe fn Read_Game_Options_52(mut name: *mut c_char) -> i32 {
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
                    &raw mut (*DDEServer_10_get_mut()),
                )
            });
        }
    }
    (unsafe {
        let _retbuffer: *mut c_char =
            (*Session_0_get_mut())
                .Handle
                .as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 12]>() as i32);
        WWGetPrivateProfileString_17(
            c"Options".as_ptr(),
            c"Handle".as_ptr(),
            c"Noname".as_ptr(),
            _retbuffer,
            _retlen,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let ___dest: *mut c_char =
            (*Session_0_get_mut())
                .GameName
                .as_mut_ptr();
        let ___src: *const c_char =
            ((*Session_0_get_mut())
                .Handle
                .as_mut_ptr())
            .cast_const();
        cnc_strcpy(___dest, ___src)
    });
    (*Session_0_get_mut()).ColorIdx = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Color".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    })
        as PlayerColorType);
    (*Session_0_get_mut()).PrefColor =
        (*Session_0_get_mut()).ColorIdx;
    let mut temp: i32 = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Side".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut()).House =
        (((HousesType_HOUSE_USSR as i32) + (temp)) as HousesType);
    (*Session_0_get_mut())
        .Options
        .Credits = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Credits".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut())
        .Options
        .Bases = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Bases".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut())
        .Options
        .Tiberium = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Tiberium".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut())
        .Options
        .Goodies = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Crates".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Special_1_get_mut()).IsShadowGrow = (((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Shadow".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32) & 1);
    (*BuildLevel_3_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"BuildLevel".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut())
        .Options
        .UnitCount = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"UnitCount".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Seed_4_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Seed".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Special_1_get_mut()).IsCaptureTheFlag = (((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"CapFlag".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32) & 1);
    (*UnitBuildPenalty_5_get_mut()) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"BuildRate".as_ptr(),
            100,
            (buffer).cast_const(),
        )
    });
    (*PlanetWestwoodGameID_40_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"GameID".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*PlanetWestwoodStartTime_41_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"StartTime".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*WChatHWND_42_get_mut()) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"HWND".as_ptr(),
            ((unsafe { FindWindow_20(c"OWL_Window".as_ptr(), c"Westwood Chat".as_ptr()) }) as i32),
            (buffer).cast_const(),
        )
    })
        as *mut c_void);
    (*Session_0_get_mut())
        .Options
        .AIPlayers = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"AI".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    if ((*Session_0_get_mut())
        .Options
        .AIPlayers
        != 0)
    {
        (*Session_0_get_mut())
            .Options
            .Ghosts = 1;
    }
    if ((*Session_0_get_mut())
        .Options
        .Tiberium
        != 0)
    {
        (*Special_1_get_mut()).IsTGrowth = 1_u32;
        (*Special_1_get_mut()).IsTSpread = 1_u32;
    } else {
        (*Special_1_get_mut()).IsTGrowth = 0_u32;
        (*Special_1_get_mut()).IsTSpread = 0_u32;
    }
    (unsafe {
        let _retbuffer: *mut c_char =
            (*Session_0_get_mut())
                .Options
                .ScenarioDescription
                .as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 44]>() as i32);
        WWGetPrivateProfileString_17(
            c"Options".as_ptr(),
            c"Scenario".as_ptr(),
            c"SCM01EA.INI".as_ptr(),
            _retbuffer,
            _retlen,
            (buffer).cast_const(),
        )
    });
    (*Session_0_get_mut())
        .Options
        .ScenarioIndex = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe {
                ScenarioListClass::Count(
                    &raw const (*Session_0_get_mut())
                        .Scenarios,
                )
            }))
        {
            'for_body: {
                if !(cnc_strcmp(
                    (unsafe {
                        MultiMission::Description(
                            &raw const (*(unsafe {
                                ScenarioListClass::operator_index(
                                    &raw mut (*Session_0_get_mut())
                                    .Scenarios,
                                    i,
                                )
                            })
                            .cast_const()),
                        )
                    }),
                    ((*Session_0_get_mut())
                        .Options
                        .ScenarioDescription
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    (*Session_0_get_mut())
                        .Options
                        .ScenarioIndex = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    }
    if (*PlanetWestwoodIsHost_13_get_mut()) {
        if (((*Session_0_get_mut())
            .Options
            .ScenarioIndex)
            == (-1_i32))
        {
            if (unsafe { Expansion_CS_Present_22() }) {
                let mut current_drive: i32 = (unsafe { CCFileClass::Get_CD_Drive() });
                if ((unsafe { Get_CD_Index_21(current_drive, ((1) * (60))) }) != (2)) {
                    (*RequiredCD_6_get_mut()) = 2;
                    if !(unsafe {
                        Force_CD_Available_23(
                            (*RequiredCD_6_get_mut()),
                        )
                    }) {
                        if !(*RunningAsDLL_7_get_mut()) {
                            (unsafe { Emergency_Exit_24(1) });
                        }
                    }
                    (unsafe {
                        SessionClass::Read_Scenario_Descriptions(
                            &raw mut (*Session_0_get_mut()),
                        )
                    });
                }
            }
            (*Session_0_get_mut())
                .Options
                .ScenarioIndex = -1_i32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        ScenarioListClass::Count(
                            &raw const (*Session_0_get_mut())
                                .Scenarios,
                        )
                    }))
                {
                    'for_body: {
                        if !(cnc_strcmp(
                            (unsafe {
                                MultiMission::Description(
                                    &raw const (*(unsafe {
                                        ScenarioListClass::operator_index(
                                            &raw mut (*Session_0_get_mut())
                                            .Scenarios,
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }),
                            ((*Session_0_get_mut())
                                .Options
                                .ScenarioDescription
                                .as_mut_ptr())
                            .cast_const(),
                        ) != 0)
                        {
                            (*Session_0_get_mut())
                                .Options
                                .ScenarioIndex = i;
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
    (*Options_2_get_mut()).GameSpeed = 0_u32;
    (*Session_0_get_mut()).MaxAhead = ({
        (*WChatMaxAhead_45_get_mut()) = (unsafe {
            WWGetPrivateProfileInt_18(
                c"Timing".as_ptr(),
                c"MaxAhead".as_ptr(),
                9,
                (buffer).cast_const(),
            )
        });
        (*WChatMaxAhead_45_get_mut())
    } as u32);
    (*Session_0_get_mut()).FrameSendRate = ({
        (*WChatSendRate_46_get_mut()) = (unsafe {
            WWGetPrivateProfileInt_18(
                c"Timing".as_ptr(),
                c"SendRate".as_ptr(),
                3,
                (buffer).cast_const(),
            )
        });
        (*WChatSendRate_46_get_mut())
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
pub unsafe fn Just_Path_53(mut path: *mut c_char, mut destpath: *mut c_char) {
    let mut terminator: *mut c_char = std::ptr::null_mut();
    (unsafe { cnc_strcpy(destpath, (path).cast_const()) });
    terminator = cnc_internet_strrchr(destpath, (('\\' as c_char) as i32));
    if !(terminator).is_null() {
        (*terminator) = (0 as c_char);
    }
}
pub unsafe fn Is_User_WChat_Registered_54(
    mut buffer: *mut c_char,
    mut buffer_len: i32,
) -> bool {
    buffer;
    buffer_len;
    return false;
}
pub unsafe fn Spawn_WChat_55(mut can_launch: bool) -> bool {
    can_launch;
    return false;
}
pub unsafe fn Spawn_Registration_App_56() -> bool {
    return false;
}
pub unsafe fn Do_The_Internet_Menu_Thang_57() -> bool {
    return (false);
}
pub unsafe fn __cpp2rust_init_globals() {
    *Session_0_get();
    *Special_1_get();
    *Options_2_get();
    *BuildLevel_3_get();
    *Seed_4_get();
    *UnitBuildPenalty_5_get();
    *RequiredCD_6_get();
    *RunningAsDLL_7_get();
    *DDEServer_10_get();
    *record_8_get();
    *scenario_storage_14_get();
    *PlanetWestwoodHandle_38_get();
    *PlanetWestwoodPassword_39_get();
    *PlanetWestwoodIPAddress_11_get();
    *PlanetWestwoodPortNumber_12_get();
    *PlanetWestwoodIsHost_13_get();
    *PlanetWestwoodGameID_40_get();
    *PlanetWestwoodStartTime_41_get();
    *WChatHWND_42_get();
    *GameStatisticsPacketSent_43_get();
    *ConnectionLost_44_get();
    *WChatMaxAhead_45_get();
    *WChatSendRate_46_get();
    *SpawnedFromWChat_37_get();
    *ShowCommand_47_get();
}
