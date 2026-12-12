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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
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
pub struct GameOptionsType {
    pub ScenarioIndex: i32,
    pub Bases: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Goodies: i32,
    pub Ghosts: i32,
    pub UnitCount: i32,
    pub AIPlayers: i32,
    pub ScenarioDescription: [libc::c_char; 44],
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
                ScenarioDescription: [(0 as libc::c_char); 44],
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
pub struct MultiMission {
    pub ScenarioDescription: [libc::c_char; 44],
}
impl MultiMission {
    pub unsafe fn Description(this: *const Self) -> *const libc::c_char {
        return ((*this).ScenarioDescription).as_ptr();
    }
}
impl Default for MultiMission {
    fn default() -> Self {
        unsafe {
            MultiMission {
                ScenarioDescription: [(0 as libc::c_char); 44],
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
pub struct SessionClass {
    pub Options: GameOptionsType,
    pub Handle: [libc::c_char; 12],
    pub PrefColor: PlayerColorType,
    pub ColorIdx: PlayerColorType,
    pub House: HousesType,
    pub MaxAhead: u32,
    pub FrameSendRate: u32,
    pub Scenarios: ScenarioListClass,
    pub GameName: [libc::c_char; 12],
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
pub struct GameOptionsClass {
    pub GameSpeed: u32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct RawFileClass {
    FileName: [libc::c_char; 256],
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawCtorCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                    .RawName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
    }
}
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawCtorCalls
            .postfix_inc();
        (*this).FileName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = <RawFileClass>::zero_init();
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
    FileName: [libc::c_char; 256],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .CCFileCtorCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                    .CCFileName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .CCFileCtorCalls
            .postfix_inc();
        (*this).FileName[(0) as usize] = (0 as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileName[(0) as usize] =
            (0 as libc::c_char);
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
pub type anon_10 = u32;
pub const anon_10_DDE_CONNECTION_FAILED: anon_10 = 1;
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
pub struct DDEServerClass {
    pub MPlayerGameInfo: *mut libc::c_char,
    pub MPlayerGameInfoLength: i32,
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return ((*this).MPlayerGameInfoLength);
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
pub struct CNC_INTERNET_Record {
    pub RawCtorCalls: i32,
    pub RawName: [libc::c_char; 64],
    pub RawSetNameCalls: i32,
    pub RawIsAvailableCalls: i32,
    pub RawReadCalls: i32,
    pub RawSizeCalls: i32,
    pub RawAvailable: i32,
    pub RawSizeVal: i32,
    pub RawFill: [u8; 256],
    pub RawFillLen: i32,
    pub CCFileCtorCalls: i32,
    pub CCFileName: [libc::c_char; 64],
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
    pub DDEInfo: [libc::c_char; 1024],
    pub ProfileStringCalls: i32,
    pub ProfileIntCalls: i32,
    pub LastSection: [libc::c_char; 32],
    pub LastEntry: [libc::c_char; 32],
    pub FindWindowResult: *mut ::libc::c_void,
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
    pub ScenarioDescs: [[libc::c_char; 64]; 8],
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
                RawName: [(0 as libc::c_char); 64],
                RawSetNameCalls: 0_i32,
                RawIsAvailableCalls: 0_i32,
                RawReadCalls: 0_i32,
                RawSizeCalls: 0_i32,
                RawAvailable: 0_i32,
                RawSizeVal: 0_i32,
                RawFill: [0_u8; 256],
                RawFillLen: 0_i32,
                CCFileCtorCalls: 0_i32,
                CCFileName: [(0 as libc::c_char); 64],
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
                DDEInfo: [(0 as libc::c_char); 1024],
                ProfileStringCalls: 0_i32,
                ProfileIntCalls: 0_i32,
                LastSection: [(0 as libc::c_char); 32],
                LastEntry: [(0 as libc::c_char); 32],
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
                ScenarioDescs: [[(0 as libc::c_char); 64]; 8],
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
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl DefaultConstructibleUnsafe for AllSurfacesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0);
    }
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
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
    Default,
)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCMessageBox {}
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = <CCMessageBox>::zero_init();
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
pub struct Keyboard {}
pub unsafe fn Build_MPlayerID_38(mut c_idx: i32, mut htype: HousesType) -> u16 {
    return ((((c_idx) << (4)) | (htype as i32)) as u16);
}
pub static mut Session_0: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { <SessionClass>::default() });
pub static mut Special_1: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { <SpecialClass>::default() });
pub static mut Options_2: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { <GameOptionsClass>::default() });
pub static mut BuildLevel_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Seed_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnitBuildPenalty_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RequiredCD_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RunningAsDLL_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut DDEServer_11: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe { <DDEServerClass>::default() });
pub static mut record_8: std::cell::LazyCell<CNC_INTERNET_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_INTERNET_Record>::default() });
pub static mut scenario_storage_39: std::cell::LazyCell<[MultiMission; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<MultiMission>::default(); 8] });
pub unsafe fn copy_bounded_9(
    mut dst: *mut libc::c_char,
    mut src: *const libc::c_char,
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
    (*dst.offset((i) as isize)) = (0 as libc::c_char);
}
impl SessionClass {
    pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .ReadScenarioDescriptionsCalls
            .postfix_inc();
    }
}
impl RawFileClass {}
impl RawFileClass {
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawSetNameCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char = (*this).FileName.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                    .RawName
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_bounded_9(_dst, filename, _cap)
        });
        return (((*this).FileName).as_mut_ptr()).cast_const();
    }
}
impl RawFileClass {
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawIsAvailableCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawAvailable);
    }
}
impl RawFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawReadCalls
            .postfix_inc();
        if ((n) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawFillLen)) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawFillLen;
        }
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                            .RawFill
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_0,
                    )
                }
                buffer
            };
        }
        return (n);
    }
}
impl RawFileClass {
    pub unsafe fn Size(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .RawSizeCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawSizeVal);
    }
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .CCFileIsAvailableCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileAvailable);
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut n: i32 = size;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .CCFileReadCalls
            .postfix_inc();
        if ((n) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileFillLen)) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileFillLen;
        }
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                            .CCFileFill
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_1,
                    )
                }
                buffer
            };
        }
        return (n);
    }
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .CCFileCloseCalls
            .postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Get_CD_Drive() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .GetCDDriveCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CDDrive);
    }
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .DDEGetInfoCalls
            .postfix_inc();
        return ((*this).MPlayerGameInfo);
    }
}
pub unsafe fn skip_spaces_40(mut p: *const libc::c_char) -> *const libc::c_char {
    'loop_: while (((*p) as i32) == ((' ' as libc::c_char) as i32))
        || (((*p) as i32) == (('\t' as libc::c_char) as i32))
    {
        p.postfix_inc();
    }
    return (p);
}
pub unsafe fn name_equals_41(
    mut begin: *const libc::c_char,
    mut len: i32,
    mut name: *const libc::c_char,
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
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *const libc::c_char = profile;
    let mut in_section: i32 = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ProfileStringCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .LastSection
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_bounded_9(_dst, section, _cap)
    });
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .LastEntry
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_bounded_9(_dst, entry, _cap)
    });
    if !(profile).is_null() {
        'loop_: while ((*p) != 0) {
            let mut line: *const libc::c_char = (unsafe { skip_spaces_40(p) });
            let mut eol: *const libc::c_char = p;
            'loop_: while ((*eol) != 0) && (((*eol) as i32) != (('\n' as libc::c_char) as i32)) {
                eol.postfix_inc();
            }
            if ((line) < (eol)) && (((*line) as i32) == (('[' as libc::c_char) as i32)) {
                let mut close: *const libc::c_char = line.offset((1) as isize);
                'loop_: while ((close) < (eol))
                    && (((*close) as i32) != ((']' as libc::c_char) as i32))
                {
                    close.postfix_inc();
                }
                in_section = (unsafe {
                    let _begin: *const libc::c_char = line.offset((1) as isize);
                    let _len: i32 = ((((close as usize - (line.offset((1) as isize)) as usize)
                        / ::std::mem::size_of::<libc::c_char>())
                        as i64) as i32);
                    name_equals_41(_begin, _len, section)
                });
            } else if (in_section != 0) && ((line) < (eol)) {
                let mut eq: *const libc::c_char = line;
                'loop_: while ((eq) < (eol)) && (((*eq) as i32) != (('=' as libc::c_char) as i32)) {
                    eq.postfix_inc();
                }
                if ((eq) < (eol)) {
                    let mut name_end: *const libc::c_char = eq;
                    'loop_: while ((name_end) > (line))
                        && ((((*name_end.offset((-1_i32) as isize)) as i32)
                            == ((' ' as libc::c_char) as i32))
                            || (((*name_end.offset((-1_i32) as isize)) as i32)
                                == (('\t' as libc::c_char) as i32)))
                    {
                        name_end.postfix_dec();
                    }
                    if ((unsafe {
                        let _begin: *const libc::c_char = line;
                        let _len: i32 = ((((name_end as usize - line as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        name_equals_41(_begin, _len, entry)
                    }) != 0)
                    {
                        let mut value: *const libc::c_char =
                            (unsafe { skip_spaces_40(eq.offset((1) as isize)) });
                        let mut value_end: *const libc::c_char = value;
                        'loop_: while ((value_end) < (eol))
                            && (((*value_end) as i32) != (('\r' as libc::c_char) as i32))
                        {
                            value_end.postfix_inc();
                        }
                        'loop_: while ((value_end) > (value))
                            && ((((*value_end.offset((-1_i32) as isize)) as i32)
                                == ((' ' as libc::c_char) as i32))
                                || (((*value_end.offset((-1_i32) as isize)) as i32)
                                    == (('\t' as libc::c_char) as i32)))
                        {
                            value_end.postfix_dec();
                        }
                        let mut out_len: i32 = ((((value_end as usize - value as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        let mut cap: i32 = ((retlen) - (1));
                        if ((out_len) > (cap)) {
                            out_len = cap;
                        }
                        if ((out_len) < (0)) {
                            out_len = 0;
                        }
                        {
                            let mut __tmp_2 = { (retbuffer as *mut ::libc::c_void) };
                            let mut __tmp_3 = { (value as *const ::libc::c_void) };
                            let mut __tmp_4 = { (out_len as usize) };
                            if __tmp_4 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                            }
                            __tmp_2
                        };
                        (*retbuffer.offset((out_len) as isize)) = (0 as libc::c_char);
                        return (retbuffer);
                    }
                }
            }
            p = if (((*eol) as i32) == (('\n' as libc::c_char) as i32)) {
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
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: i32,
    mut profile: *const libc::c_char,
) -> i32 {
    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ProfileIntCalls
        .postfix_inc();
    if !(!(profile).is_null()) {
        return (def);
    }
    (unsafe {
        let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
        WWGetPrivateProfileString_42(section, entry, c"".as_ptr(), _retbuffer, _retlen, profile)
    });
    if ((buffer[(0) as usize] as i32) == (0)) {
        return (def);
    }
    return (unsafe { atoi_44((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn FindWindow_45(
    mut class_name: *const libc::c_char,
    mut window_name: *const libc::c_char,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .FindWindowCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FindWindowResult
        as *mut ::libc::c_void);
}
pub unsafe fn Get_CD_Index_46(mut cd_drive: i32, mut timeout: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .GetCDIndexCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexLastDrive = cd_drive;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexLastTimeout = timeout;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexResult);
}
pub unsafe fn Expansion_CS_Present_47() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ExpansionCSCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ExpansionCS) != (0));
}
pub unsafe fn Force_CD_Available_48(mut cd: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ForceCDCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDLastArg = cd;
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDResult) != (0));
}
pub unsafe fn Emergency_Exit_49(mut code: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .EmergencyExitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).EmergencyExitLastCode = code;
}
pub unsafe fn CNC_INTERNET_Record_Get_50() -> *mut CNC_INTERNET_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        as *mut CNC_INTERNET_Record);
}
pub unsafe fn CNC_INTERNET_Record_Reset_51() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            as *mut CNC_INTERNET_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_INTERNET_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            as *mut CNC_INTERNET_Record) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)) as *mut SessionClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1))
            as *mut SpecialClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SpecialClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)) as *mut SpecialClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2))
            as *mut GameOptionsClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GameOptionsClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2))
            as *mut GameOptionsClass) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBuildPenalty_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_7)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfo =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfoLength = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_39))
                    [(i) as usize]
                    .ScenarioDescription[(0) as usize] = (0 as libc::c_char);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                    .Scenarios
                    .Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_39))
                        [(i) as usize] as *mut MultiMission);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Scenarios
        .ItemCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_19)).SurfacesRestored = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_36)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_37)) = false;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_20)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 12]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_20)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_21))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 12]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_21)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_23)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_24)) = HousesType_HOUSE_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_25)) = 0_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_26)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_27)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_28)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_30)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_31)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_32)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_33)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_35)) = 0_u32;
}
pub unsafe fn CNC_INTERNET_Raw_Set_52(
    mut available: i32,
    mut size_val: i32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawAvailable = available;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawSizeVal = size_val;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (256)) {
            n = 256;
        }
        {
            let mut __tmp_5 = { (fill as *const ::libc::c_void) };
            let mut __tmp_6 = { (n as usize) };
            if __tmp_6 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_5,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                        .RawFill
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_6,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                .RawFill
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).RawFillLen = n;
    }
}
pub unsafe fn CNC_INTERNET_CCFile_Set_53(
    mut available: i32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileAvailable = available;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (512)) {
            n = 512;
        }
        {
            let mut __tmp_7 = { (fill as *const ::libc::c_void) };
            let mut __tmp_8 = { (n as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_7,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                        .CCFileFill
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_8,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
                .CCFileFill
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CCFileFillLen = n;
    }
}
pub unsafe fn CNC_INTERNET_DDE_Info_Set_54(mut text: *const libc::c_char) {
    if !(!(text).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfo =
            std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfoLength = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoSet = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoLen = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfo[(0) as usize] =
            (0 as libc::c_char);
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .DDEInfo
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 1024]>() as i32);
        copy_bounded_9(_dst, text, _cap)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoSet = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoLen = ((libc::strlen(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .DDEInfo
            .as_mut_ptr())
        .cast_const(),
    )) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfo =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .DDEInfo
            .as_mut_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)).MPlayerGameInfoLength =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoLen;
}
pub unsafe fn CNC_INTERNET_FindWindow_Set_55(mut result: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FindWindowResult = result;
}
pub unsafe fn CNC_INTERNET_ExpansionCS_Set_56(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ExpansionCS = present;
}
pub unsafe fn CNC_INTERNET_CDDrive_Set_57(mut drive: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CDDrive = drive;
}
pub unsafe fn CNC_INTERNET_GetCDIndex_Set_58(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexResult = result;
}
pub unsafe fn CNC_INTERNET_ForceCD_Set_59(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDResult = result;
}
pub unsafe fn CNC_INTERNET_Scenario_Set_60(mut index: i32, mut desc: *const libc::c_char) {
    if ((index) < (0)) || ((index) >= (8)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .ScenarioDescs[(index) as usize]
            .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_39))[(index) as usize]
                .ScenarioDescription
                .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 44]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Scenarios
        .Items[(index) as usize] =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_39))
            [(index) as usize] as *mut MultiMission);
}
pub unsafe fn CNC_INTERNET_Scenario_Count_Set_61(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ScenarioCount = count;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Scenarios
        .ItemCount = count;
}
pub static mut SeenBuff_15: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut HidPage_16: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPage_17: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Palette_18: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllSurfaces_19: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerName_20: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut MPlayerGameName_21: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut MPlayerColorIdx_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerPrefColor_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerHouse_24: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut MPlayerLocalID_25: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut MPlayerBases_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerCredits_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerTiberium_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGoodies_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGhosts_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerUnitCount_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerMaxAhead_32: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut FrameSendRate_33: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ScenarioIdx_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Scenario_35: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut GameStatisticsPacketSent_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpawnedFromWChat_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SeenWidth;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SeenHeight;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .ClearCalls
            .postfix_inc();
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut redraw: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .TextButtonDrawCalls
            .postfix_inc();
    }
}
impl TextButtonClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .TextButtonInputCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ButtonInput as i32);
    }
}
impl CCMessageBox {
    pub unsafe fn Process_2(this: *mut Self, mut text: i32, mut ok: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .MessageBoxCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxLastText = text;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxResult1;
    }
}
impl CCMessageBox {
    pub unsafe fn Process_3(
        this: *mut Self,
        mut text: i32,
        mut button1: i32,
        mut button2: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .MessageBoxCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxLastText = text;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxResult2;
    }
}
impl Keyboard {
    pub unsafe fn Check() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .KeyboardCheckCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).KeyboardCheckResult;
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .FancyCalls
        .postfix_inc();
}
pub unsafe fn Format_Window_String_63(
    mut text: *mut libc::c_char,
    mut height: i32,
    width: *mut i32,
    height_out: *mut i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .FormatCalls
        .postfix_inc();
    (*width) = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FormatWidth;
    (*height_out) = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FormatHeight;
}
pub unsafe fn Dialog_Box_64(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .DialogCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_65(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Load_Title_Screen_66(
    mut filename: *const libc::c_char,
    mut page: *mut GraphicBufferClass,
    mut palette: *mut u8,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_67() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn Set_Palette_68(mut palette: *mut u8) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .SetPaletteCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_69(page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17)) = (page);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_70() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_71() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Send_Data_To_DDE_Server_72(
    mut data: *mut libc::c_char,
    mut len: i32,
    mut type_: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .SendDDECalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SendDDELastLen = len;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SendDDELastType = type_;
}
pub unsafe fn Text_String_73(mut id: i32) -> *mut libc::c_char {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_74)).as_mut_ptr()
                as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
            c"#%d".as_ptr() as *const libc::c_char,
            (id),
        )
    });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_74)).as_mut_ptr();
}
static mut buffer_74: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn CNC_INTERNET_Seen_Set_75(mut width: i32, mut height: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SeenWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).SeenHeight = height;
}
pub unsafe fn CNC_INTERNET_ButtonInput_Set_76(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ButtonInput = value;
}
pub unsafe fn CNC_INTERNET_MessageBox_Set_77(mut result1: i32, mut result2: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxResult1 = result1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).MessageBoxResult2 = result2;
}
pub unsafe fn CNC_INTERNET_KeyboardCheck_Set_78(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).KeyboardCheckResult = value;
}
pub unsafe fn CNC_INTERNET_Format_Set_79(mut width: i32, mut height: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FormatWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FormatHeight = height;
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
pub static mut PlanetWestwoodHandle_80: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Handle\0") });
pub static mut PlanetWestwoodPassword_81: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password\0") });
pub static mut PlanetWestwoodIPAddress_12: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")
    });
pub static mut PlanetWestwoodPortNumber_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1234 });
pub static mut PlanetWestwoodIsHost_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlanetWestwoodGameID_82: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut PlanetWestwoodStartTime_83: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WChatHWND_84: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut UseVirtualSubnetServer_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut InternetMaxPlayers_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut WChatMaxAhead_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut WChatSendRate_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Check_From_WChat_89(mut wchat_name: *mut libc::c_char) {
    let mut default_string: [libc::c_char; 6] = std::mem::transmute(*b"Error\0");
    let mut key_string: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    let mut ini_file: *mut libc::c_char = std::ptr::null_mut();
    object_unsafe!(wchat_file, RawFileClass);
    if !(wchat_name).is_null() {
        ini_file = Box::leak(
            (0..8192_usize)
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
    } else {
        ini_file = (unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)),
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
                    (ini_file as *mut ::libc::c_void),
                    _size,
                )
            });
        }
        key_string[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _retbuffer: *mut libc::c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Address".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(libc::strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        (unsafe {
            strcpy_90(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIPAddress_12))
                    .as_mut_ptr(),
                (key_string.as_mut_ptr()).cast_const(),
            )
        });
        key_string[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _retbuffer: *mut libc::c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Port".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(libc::strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodPortNumber_13)) =
            ((unsafe { atol_91((key_string.as_mut_ptr()).cast_const()) }) as i32);
        key_string[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _retbuffer: *mut libc::c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            WWGetPrivateProfileString_42(
                c"Internet".as_ptr(),
                c"Host".as_ptr(),
                (default_string.as_mut_ptr()).cast_const(),
                _retbuffer,
                _retlen,
                (ini_file).cast_const(),
            )
        });
        if !(libc::strcmp(
            (key_string.as_mut_ptr()).cast_const(),
            (default_string.as_mut_ptr()).cast_const(),
        ) != 0)
        {
            if !(wchat_name).is_null() {
                {
                    let __p = ini_file;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        if !(unsafe { strchr_92(key_string.as_mut_ptr(), (('1' as libc::c_char) as i32)) })
            .is_null()
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIsHost_14)) = true;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIsHost_14)) = false;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UseVirtualSubnetServer_85)) = ((unsafe {
            WWGetPrivateProfileInt_43(
                c"Internet".as_ptr(),
                c"UseVSS".as_ptr(),
                0,
                (ini_file).cast_const(),
            )
        }) != 0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsFromWChat = (true as u32);
    }
    if !(wchat_name).is_null() {
        {
            let __p = ini_file;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn Read_Game_Options_93(mut name: *mut libc::c_char) -> i32 {
    let mut buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut filename : [ libc::c_char ; 256] = std::mem::transmute(*b"INVALID.123\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
    if !(name).is_null() {
        (unsafe { strcpy_90(filename.as_mut_ptr(), (name).cast_const()) });
    }
    object_unsafe!(
        file,
        CCFileClass::construct_1((filename.as_mut_ptr()).cast_const())
    );
    if (!(name).is_null())
        && (!((unsafe { CCFileClass::Is_Available(&raw mut file, (false as i32)) }) != 0))
    {
        return (0);
    } else {
        if !(name).is_null() {
            buffer = Box::leak(
                (0..8192_usize)
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            {
                let mut __tmp_0 = { (buffer as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..8192_usize {
                    *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
                }
                __tmp_0
            };
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut ::libc::c_void),
                    ((8192) - (1)),
                )
            });
            (unsafe { CCFileClass::Close(&raw mut file) });
        } else {
            buffer = (unsafe {
                DDEServerClass::Get_MPlayer_Game_Info(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)),
                )
            });
        }
    }
    (unsafe {
        let _retbuffer: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_20)).as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 12]>() as i32);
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
        strcpy_90(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_21)).as_mut_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_20)).as_mut_ptr())
                .cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_22)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Color".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_23)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_22));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_24)) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Side".as_ptr(),
            (HousesType_HOUSE_GOOD as i32),
            (buffer).cast_const(),
        )
    }) as HousesType);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_27)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Credits".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_26)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Bases".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_28)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Tiberium".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_29)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Crates".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_30)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"AI".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_3)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"BuildLevel".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_31)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"UnitCount".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_4)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Seed".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsCaptureTheFlag = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"CaptureTheFlag".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodGameID_82)) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"GameID".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodStartTime_83)) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"StartTime".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatHWND_84)) = ((unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"HWND".as_ptr(),
            ((unsafe { FindWindow_45(c"OWL_Window".as_ptr(), c"Westwood Chat".as_ptr()) }) as i32),
            (buffer).cast_const(),
        )
    })
        as *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InternetMaxPlayers_86)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Internet".as_ptr(),
            c"MaxPlayers".as_ptr(),
            2,
            (buffer).cast_const(),
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_28)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTGrowth = 1_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTSpread = 1_u32;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTGrowth = 0_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTSpread = 0_u32;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_34)) = (unsafe {
        WWGetPrivateProfileInt_43(
            c"Options".as_ptr(),
            c"Scenario".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_35)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_34)) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).GameSpeed = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_25)) = ((unsafe {
        Build_MPlayerID_38(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_22)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_24)),
        )
    }) as u8);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_32)) = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatMaxAhead_87)) = (unsafe {
            WWGetPrivateProfileInt_43(
                c"Timing".as_ptr(),
                c"MaxAhead".as_ptr(),
                9,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatMaxAhead_87))
    } as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_33)) = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatSendRate_88)) = (unsafe {
            WWGetPrivateProfileInt_43(
                c"Timing".as_ptr(),
                c"SendRate".as_ptr(),
                3,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatSendRate_88))
    } as u32);
    if !(name).is_null() {
        {
            let __p = buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    return (1);
}
pub unsafe fn Just_Path_94(mut path: *mut libc::c_char, mut destpath: *mut libc::c_char) {
    let mut terminator: *mut libc::c_char = std::ptr::null_mut();
    (unsafe { strcpy_90(destpath, (path).cast_const()) });
    terminator = libc::strrchr(destpath, (('\\' as libc::c_char) as i32));
    if !(terminator).is_null() {
        (*terminator) = (0 as libc::c_char);
    }
}
pub unsafe fn Is_User_WChat_Registered_95(
    mut buffer: *mut libc::c_char,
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
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_15)),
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
    let mut packet: [libc::c_char; 10] = std::mem::transmute(*b"Hello\0\0\0\0\0");
    let mut width: i32 = ((120) * (factor));
    let mut height: i32 = ((80) * (factor));
    (unsafe { Fancy_Text_Print_62(0, 0, 0, 0, 0, ((2) | (8))) });
    (unsafe {
        Format_Window_String_63(
            (unsafe { Text_String_73(728) }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_15)),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    object_unsafe!(
        cancelbtn,
        TextButtonClass(
            (anon_99_BUTTON_CANCEL as i32),
            27,
            ((((1) | (2)) | (4)) | (8)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        )
    );
    (unsafe { Fancy_Text_Print_62(0, 0, 0, 1, 0, ((((1) | (2)) | (4)) | (8))) });
    let mut users_name: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    let mut buffer_len: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
    let mut process: bool = false;
    let mut display: bool = false;
    let mut input: i32 = 0_i32;
    if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsFromWChat != 0))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_37)))
    {
        if (unsafe { Is_User_WChat_Registered_95(users_name.as_mut_ptr(), buffer_len) }) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_36)) = false;
            if !(unsafe { Spawn_WChat_96(true) }) {
                (unsafe {
                    Set_Logic_Page_69(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_15)),
                    )
                });
                (unsafe {
                    Load_Title_Screen_66(
                        c"HTITLE.PCX".as_ptr(),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_16))
                            as *mut GraphicBufferClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
                (unsafe {
                    Set_Palette_68((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)))
                });
                {
                    let mut __tmp_1: CCMessageBox = <CCMessageBox>::zero_init();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_1);
                                &mut __tmp_1
                            }),
                            731,
                            37,
                        )
                    })
                };
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                    )
                });
                return (false);
            }
        } else {
            (unsafe {
                Set_Logic_Page_69(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_15)),
                )
            });
            (unsafe {
                Load_Title_Screen_66(
                    c"HTITLE.PCX".as_ptr(),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_16))
                        as *mut GraphicBufferClass),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
            (unsafe {
                Set_Palette_68((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)))
            });
            if {
                let mut __tmp_2: CCMessageBox = <CCMessageBox>::zero_init();
                ((unsafe {
                    CCMessageBox::Process_3(
                        &mut (*{
                            DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_2);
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
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
                    )
                });
                return (false);
            } else {
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_17))),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_19)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_19)).SurfacesRestored = 0;
            display = true;
        }
        if display {
            (unsafe {
                Set_Logic_Page_69(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_15)),
                )
            });
            (unsafe { Hide_Mouse_70() });
            (unsafe {
                Load_Title_Screen_66(
                    c"HTITLE.PCX".as_ptr(),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_16))
                        as *mut GraphicBufferClass),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_67() });
            (unsafe {
                Set_Palette_68((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)))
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_11)),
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
                        let _data: *mut libc::c_char = packet.as_mut_ptr();
                        let _len: i32 = ((libc::strlen((packet.as_mut_ptr()).cast_const())) as i32);
                        Send_Data_To_DDE_Server_72(
                            _data,
                            _len,
                            (anon_10_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_36)) =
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
    std::cell::LazyCell::force(&*&raw const Session_0);
    std::cell::LazyCell::force(&*&raw const Special_1);
    std::cell::LazyCell::force(&*&raw const Options_2);
    std::cell::LazyCell::force(&*&raw const BuildLevel_3);
    std::cell::LazyCell::force(&*&raw const Seed_4);
    std::cell::LazyCell::force(&*&raw const UnitBuildPenalty_5);
    std::cell::LazyCell::force(&*&raw const RequiredCD_6);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_7);
    std::cell::LazyCell::force(&*&raw const DDEServer_11);
    std::cell::LazyCell::force(&*&raw const record_8);
    std::cell::LazyCell::force(&*&raw const scenario_storage_39);
    std::cell::LazyCell::force(&*&raw const SeenBuff_15);
    std::cell::LazyCell::force(&*&raw const HidPage_16);
    std::cell::LazyCell::force(&*&raw const LogicPage_17);
    std::cell::LazyCell::force(&*&raw const Palette_18);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_19);
    std::cell::LazyCell::force(&*&raw const MPlayerName_20);
    std::cell::LazyCell::force(&*&raw const MPlayerGameName_21);
    std::cell::LazyCell::force(&*&raw const MPlayerColorIdx_22);
    std::cell::LazyCell::force(&*&raw const MPlayerPrefColor_23);
    std::cell::LazyCell::force(&*&raw const MPlayerHouse_24);
    std::cell::LazyCell::force(&*&raw const MPlayerLocalID_25);
    std::cell::LazyCell::force(&*&raw const MPlayerBases_26);
    std::cell::LazyCell::force(&*&raw const MPlayerCredits_27);
    std::cell::LazyCell::force(&*&raw const MPlayerTiberium_28);
    std::cell::LazyCell::force(&*&raw const MPlayerGoodies_29);
    std::cell::LazyCell::force(&*&raw const MPlayerGhosts_30);
    std::cell::LazyCell::force(&*&raw const MPlayerUnitCount_31);
    std::cell::LazyCell::force(&*&raw const MPlayerMaxAhead_32);
    std::cell::LazyCell::force(&*&raw const FrameSendRate_33);
    std::cell::LazyCell::force(&*&raw const ScenarioIdx_34);
    std::cell::LazyCell::force(&*&raw const Scenario_35);
    std::cell::LazyCell::force(&*&raw const GameStatisticsPacketSent_36);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_37);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodHandle_80);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodPassword_81);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIPAddress_12);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodPortNumber_13);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIsHost_14);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodGameID_82);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodStartTime_83);
    std::cell::LazyCell::force(&*&raw const WChatHWND_84);
    std::cell::LazyCell::force(&*&raw const UseVirtualSubnetServer_85);
    std::cell::LazyCell::force(&*&raw const InternetMaxPlayers_86);
    std::cell::LazyCell::force(&*&raw const WChatMaxAhead_87);
    std::cell::LazyCell::force(&*&raw const WChatSendRate_88);
}
