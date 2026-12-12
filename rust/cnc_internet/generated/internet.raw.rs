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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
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
            }
        }
    }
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
pub static mut DDEServer_10: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe { <DDEServerClass>::default() });
pub static mut record_8: std::cell::LazyCell<CNC_INTERNET_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_INTERNET_Record>::default() });
pub static mut scenario_storage_14: std::cell::LazyCell<[MultiMission; 8]> =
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
pub unsafe fn skip_spaces_15(mut p: *const libc::c_char) -> *const libc::c_char {
    'loop_: while (((*p) as i32) == ((' ' as libc::c_char) as i32))
        || (((*p) as i32) == (('\t' as libc::c_char) as i32))
    {
        p.postfix_inc();
    }
    return (p);
}
pub unsafe fn name_equals_16(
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
pub unsafe fn WWGetPrivateProfileString_17(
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
            let mut line: *const libc::c_char = (unsafe { skip_spaces_15(p) });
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
                    name_equals_16(_begin, _len, section)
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
                        name_equals_16(_begin, _len, entry)
                    }) != 0)
                    {
                        let mut value: *const libc::c_char =
                            (unsafe { skip_spaces_15(eq.offset((1) as isize)) });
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
pub unsafe fn WWGetPrivateProfileInt_18(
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
        WWGetPrivateProfileString_17(section, entry, c"".as_ptr(), _retbuffer, _retlen, profile)
    });
    if ((buffer[(0) as usize] as i32) == (0)) {
        return (def);
    }
    return (unsafe { atoi_19((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn FindWindow_20(
    mut class_name: *const libc::c_char,
    mut window_name: *const libc::c_char,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .FindWindowCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FindWindowResult
        as *mut ::libc::c_void);
}
pub unsafe fn Get_CD_Index_21(mut cd_drive: i32, mut timeout: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .GetCDIndexCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexLastDrive = cd_drive;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexLastTimeout = timeout;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexResult);
}
pub unsafe fn Expansion_CS_Present_22() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ExpansionCSCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ExpansionCS) != (0));
}
pub unsafe fn Force_CD_Available_23(mut cd: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .ForceCDCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDLastArg = cd;
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDResult) != (0));
}
pub unsafe fn Emergency_Exit_24(mut code: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        .EmergencyExitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).EmergencyExitLastCode = code;
}
pub unsafe fn CNC_INTERNET_Record_Get_25() -> *mut CNC_INTERNET_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
        as *mut CNC_INTERNET_Record);
}
pub unsafe fn CNC_INTERNET_Record_Reset_26() {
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfo =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfoLength = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_14))
                    [(i) as usize]
                    .ScenarioDescription[(0) as usize] = (0 as libc::c_char);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                    .Scenarios
                    .Items[(i) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_14))
                        [(i) as usize] as *mut MultiMission);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Scenarios
        .ItemCount = 0;
}
pub unsafe fn CNC_INTERNET_Raw_Set_27(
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
pub unsafe fn CNC_INTERNET_CCFile_Set_28(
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
pub unsafe fn CNC_INTERNET_DDE_Info_Set_29(mut text: *const libc::c_char) {
    if !(!(text).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfo =
            std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfoLength = 0;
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfo =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8))
            .DDEInfo
            .as_mut_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)).MPlayerGameInfoLength =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).DDEInfoLen;
}
pub unsafe fn CNC_INTERNET_FindWindow_Set_30(mut result: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).FindWindowResult = result;
}
pub unsafe fn CNC_INTERNET_ExpansionCS_Set_31(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ExpansionCS = present;
}
pub unsafe fn CNC_INTERNET_CDDrive_Set_32(mut drive: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).CDDrive = drive;
}
pub unsafe fn CNC_INTERNET_GetCDIndex_Set_33(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).GetCDIndexResult = result;
}
pub unsafe fn CNC_INTERNET_ForceCD_Set_34(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ForceCDResult = result;
}
pub unsafe fn CNC_INTERNET_Scenario_Set_35(mut index: i32, mut desc: *const libc::c_char) {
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_14))[(index) as usize]
                .ScenarioDescription
                .as_mut_ptr();
        let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 44]>() as i32);
        copy_bounded_9(_dst, desc, _cap)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Scenarios
        .Items[(index) as usize] =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut scenario_storage_14))
            [(index) as usize] as *mut MultiMission);
}
pub unsafe fn CNC_INTERNET_Scenario_Count_Set_36(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_8)).ScenarioCount = count;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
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
pub static mut PlanetWestwoodHandle_38: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Handle\0") });
pub static mut PlanetWestwoodPassword_39: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"Password\0") });
pub static mut PlanetWestwoodIPAddress_11: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")
    });
pub static mut PlanetWestwoodPortNumber_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1234 });
pub static mut PlanetWestwoodIsHost_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlanetWestwoodGameID_40: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut PlanetWestwoodStartTime_41: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WChatHWND_42: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameStatisticsPacketSent_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ConnectionLost_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut WChatMaxAhead_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut WChatSendRate_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SpawnedFromWChat_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ShowCommand_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Check_From_WChat_48(mut wchat_name: *mut libc::c_char) {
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)),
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
            WWGetPrivateProfileString_17(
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
            strcpy_49(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIPAddress_11))
                    .as_mut_ptr(),
                (key_string.as_mut_ptr()).cast_const(),
            )
        });
        key_string[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _retbuffer: *mut libc::c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            WWGetPrivateProfileString_17(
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodPortNumber_12)) =
            ((unsafe { atol_50((key_string.as_mut_ptr()).cast_const()) }) as i32);
        key_string[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _retbuffer: *mut libc::c_char = key_string.as_mut_ptr();
            let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
            WWGetPrivateProfileString_17(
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
        if !(unsafe { strchr_51(key_string.as_mut_ptr(), (('1' as libc::c_char) as i32)) })
            .is_null()
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIsHost_13)) = true;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIsHost_13)) = false;
        }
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
pub unsafe fn Read_Game_Options_52(mut name: *mut libc::c_char) -> i32 {
    let mut buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut filename : [ libc::c_char ; 256] = std::mem::transmute(*b"INVALID.123\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
    if !(name).is_null() {
        (unsafe { strcpy_49(filename.as_mut_ptr(), (name).cast_const()) });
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)),
                )
            });
        }
    }
    (unsafe {
        let _retbuffer: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                .Handle
                .as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 12]>() as i32);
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
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                .GameName
                .as_mut_ptr();
        let ___src: *const libc::c_char =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                .Handle
                .as_mut_ptr())
            .cast_const();
        strcpy_49(___dest, ___src)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).ColorIdx = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Color".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    })
        as PlayerColorType);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).PrefColor =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).ColorIdx;
    let mut temp: i32 = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Side".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).House =
        (((HousesType_HOUSE_USSR as i32) + (temp)) as HousesType);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .Credits = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Credits".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .Bases = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Bases".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .Tiberium = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Tiberium".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .Goodies = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Crates".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsShadowGrow = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Shadow".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_3)) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"BuildLevel".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .UnitCount = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"UnitCount".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_4)) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"Seed".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsCaptureTheFlag = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"CapFlag".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBuildPenalty_5)) = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"BuildRate".as_ptr(),
            100,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodGameID_40)) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"GameID".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodStartTime_41)) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"StartTime".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatHWND_42)) = ((unsafe {
        WWGetPrivateProfileInt_18(
            c"Internet".as_ptr(),
            c"HWND".as_ptr(),
            ((unsafe { FindWindow_20(c"OWL_Window".as_ptr(), c"Westwood Chat".as_ptr()) }) as i32),
            (buffer).cast_const(),
        )
    })
        as *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .AIPlayers = (unsafe {
        WWGetPrivateProfileInt_18(
            c"Options".as_ptr(),
            c"AI".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .AIPlayers
        != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
            .Options
            .Ghosts = 1;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .Tiberium
        != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTGrowth = 1_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTSpread = 1_u32;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTGrowth = 0_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsTSpread = 0_u32;
    }
    (unsafe {
        let _retbuffer: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                .Options
                .ScenarioDescription
                .as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 44]>() as i32);
        WWGetPrivateProfileString_17(
            c"Options".as_ptr(),
            c"Scenario".as_ptr(),
            c"SCM01EA.INI".as_ptr(),
            _retbuffer,
            _retlen,
            (buffer).cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
        .Options
        .ScenarioIndex = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe {
                ScenarioListClass::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                        .Scenarios,
                )
            }))
        {
            'for_body: {
                if !(libc::strcmp(
                    (unsafe {
                        MultiMission::Description(
                            &raw const (*(unsafe {
                                ScenarioListClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_0,
                                    ))
                                    .Scenarios,
                                    i,
                                )
                            })
                            .cast_const()),
                        )
                    }),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                        .Options
                        .ScenarioDescription
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                        .Options
                        .ScenarioIndex = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIsHost_13)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
            .Options
            .ScenarioIndex)
            == (-1_i32))
        {
            if (unsafe { Expansion_CS_Present_22() }) {
                let mut current_drive: i32 = (unsafe { CCFileClass::Get_CD_Drive() });
                if ((unsafe { Get_CD_Index_21(current_drive, ((1) * (60))) }) != (2)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_6)) = 2;
                    if !(unsafe {
                        Force_CD_Available_23(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_6)),
                        )
                    }) {
                        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_7)) {
                            (unsafe { Emergency_Exit_24(1) });
                        }
                    }
                    (unsafe {
                        SessionClass::Read_Scenario_Descriptions(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)),
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                .Options
                .ScenarioIndex = -1_i32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        ScenarioListClass::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                                .Scenarios,
                        )
                    }))
                {
                    'for_body: {
                        if !(libc::strcmp(
                            (unsafe {
                                MultiMission::Description(
                                    &raw const (*(unsafe {
                                        ScenarioListClass::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_0,
                                            ))
                                            .Scenarios,
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
                                .Options
                                .ScenarioDescription
                                .as_mut_ptr())
                            .cast_const(),
                        ) != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0))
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).GameSpeed = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).MaxAhead = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatMaxAhead_45)) = (unsafe {
            WWGetPrivateProfileInt_18(
                c"Timing".as_ptr(),
                c"MaxAhead".as_ptr(),
                9,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatMaxAhead_45))
    } as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_0)).FrameSendRate = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatSendRate_46)) = (unsafe {
            WWGetPrivateProfileInt_18(
                c"Timing".as_ptr(),
                c"SendRate".as_ptr(),
                3,
                (buffer).cast_const(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WChatSendRate_46))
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
pub unsafe fn Just_Path_53(mut path: *mut libc::c_char, mut destpath: *mut libc::c_char) {
    let mut terminator: *mut libc::c_char = std::ptr::null_mut();
    (unsafe { strcpy_49(destpath, (path).cast_const()) });
    terminator = libc::strrchr(destpath, (('\\' as libc::c_char) as i32));
    if !(terminator).is_null() {
        (*terminator) = (0 as libc::c_char);
    }
}
pub unsafe fn Is_User_WChat_Registered_54(
    mut buffer: *mut libc::c_char,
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
    std::cell::LazyCell::force(&*&raw const Session_0);
    std::cell::LazyCell::force(&*&raw const Special_1);
    std::cell::LazyCell::force(&*&raw const Options_2);
    std::cell::LazyCell::force(&*&raw const BuildLevel_3);
    std::cell::LazyCell::force(&*&raw const Seed_4);
    std::cell::LazyCell::force(&*&raw const UnitBuildPenalty_5);
    std::cell::LazyCell::force(&*&raw const RequiredCD_6);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_7);
    std::cell::LazyCell::force(&*&raw const DDEServer_10);
    std::cell::LazyCell::force(&*&raw const record_8);
    std::cell::LazyCell::force(&*&raw const scenario_storage_14);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodHandle_38);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodPassword_39);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIPAddress_11);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodPortNumber_12);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIsHost_13);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodGameID_40);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodStartTime_41);
    std::cell::LazyCell::force(&*&raw const WChatHWND_42);
    std::cell::LazyCell::force(&*&raw const GameStatisticsPacketSent_43);
    std::cell::LazyCell::force(&*&raw const ConnectionLost_44);
    std::cell::LazyCell::force(&*&raw const WChatMaxAhead_45);
    std::cell::LazyCell::force(&*&raw const WChatSendRate_46);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_37);
    std::cell::LazyCell::force(&*&raw const ShowCommand_47);
}
