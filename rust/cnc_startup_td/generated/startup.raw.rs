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
pub type GBCEnum = u32;
pub const GBCEnum_GBC_SYSTEMMEMORY: GBCEnum = 0;
pub const GBCEnum_GBC_VIDEOMEM: GBCEnum = 1;
pub const GBCEnum_GBC_VISIBLE: GBCEnum = 2;
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_2
        };
    }
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_4 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        {
            let mut __tmp_5 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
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
pub struct NewConfigType {
    pub DigitCard: i32,
    pub Port: i32,
    pub IRQ: i32,
    pub DMA: i32,
    pub BitsPerSample: i32,
    pub Reverse: i32,
    pub Speed: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub FileName: [libc::c_char; 260],
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 260]);
        (*this).FileName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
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
pub struct RawFileClass {
    pub Available: i32,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Available).write(0_i32);
        (unsafe {
            let _dst: *mut libc::c_char = (*this).FileName.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 260]>() as u32);
            stub_copy_0(_dst, filename, _size)
        });
        (*this).Available =
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut StubConfigAvailable_1)) {
                1
            } else {
                0
            };
    }
}
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Available).write(0_i32);
        (*this).Available =
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut StubConfigAvailable_1)) {
                1
            } else {
                0
            };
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WinTimerClass {
    pub Freq: i32,
    pub Partial: i32,
}
impl WinTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut freq: i32, mut partial: i32) {
        (&raw mut (*this).Freq).write(0_i32);
        (&raw mut (*this).Partial).write(0_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .TimerNews
            .postfix_inc();
        (*this).Freq = freq;
        (*this).Partial = partial;
    }
}
impl DefaultConstructibleUnsafe for WinTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Freq).write(0_i32);
        (&raw mut (*this).Partial).write(0_i32);
        (*this).Freq = 0;
        (*this).Partial = 0;
    }
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = <WinTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Flags: i32,
    pub InitCalls: i32,
    pub AttachCalls: i32,
    pub ClearCalls: i32,
    pub BlitCalls: i32,
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_i32);
        (&raw mut (*this).InitCalls).write(0_i32);
        (&raw mut (*this).AttachCalls).write(0_i32);
        (&raw mut (*this).ClearCalls).write(0_i32);
        (&raw mut (*this).BlitCalls).write(0_i32);
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0;
        (*this).InitCalls = 0;
        (*this).AttachCalls = 0;
        (*this).ClearCalls = 0;
        (*this).BlitCalls = 0;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWMouseClass {
    pub X: i32,
    pub Y: i32,
}
impl WWMouseClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut page: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .MouseNews
            .postfix_inc();
        (*this).X = x;
        (*this).Y = y;
    }
}
impl DefaultConstructibleUnsafe for WWMouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (*this).X = 0;
        (*this).Y = 0;
    }
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = <WWMouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXClass {
    pub Active: i32,
    pub Socket: i32,
    pub SetSocketCalls: i32,
}
impl DefaultConstructibleUnsafe for IPXClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write(0_i32);
        (&raw mut (*this).Socket).write(0_i32);
        (&raw mut (*this).SetSocketCalls).write(0_i32);
        (*this).Active = 0;
        (*this).Socket = 0;
        (*this).SetSocketCalls = 0;
    }
}
impl Default for IPXClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXClass = <IPXClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DDEServerClass {}
impl DefaultConstructibleUnsafe for DDEServerClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for DDEServerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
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
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsFromInstall: i32,
    pub IsFromWChat: i32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFromInstall).write(0_i32);
        (&raw mut (*this).IsFromWChat).write(0_i32);
        (*this).IsFromInstall = 0;
        (*this).IsFromWChat = 0;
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
pub struct OptionsClass {
    pub GameSpeed: i32,
    pub AdjustCalls: i32,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0_i32);
        (&raw mut (*this).AdjustCalls).write(0_i32);
        (*this).GameSpeed = 0;
        (*this).AdjustCalls = 0;
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type DirType = u32;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 1;
pub const DirType_DIR_E: DirType = 2;
pub const DirType_DIR_SE: DirType = 3;
pub const DirType_DIR_S: DirType = 4;
pub const DirType_DIR_SW: DirType = 5;
pub const DirType_DIR_W: DirType = 6;
pub const DirType_DIR_NW: DirType = 7;
pub const DirType_DIR_MAX: DirType = 8;
pub type MemType = u32;
pub const MemType_MEM_NORMAL: MemType = 0;
pub const MemType_MEM_CLEAR: MemType = 16;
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
pub struct StartupStubRecord {
    pub RamFreeCalls: i32,
    pub ParseCalls: i32,
    pub DiskCalls: i32,
    pub ConfigReadCalls: i32,
    pub CreateWindowCalls: i32,
    pub AudioInitCalls: i32,
    pub VideoModeCalls: i32,
    pub MainGameCalls: i32,
    pub SoundEndCalls: i32,
    pub FreeHeapsCalls: i32,
    pub DLLShutdownCalls: i32,
    pub MFCDFreeAllCalls: i32,
    pub GlyphXPrintCalls: i32,
    pub MessageBoxCalls: i32,
    pub PostMessageCalls: i32,
    pub GetModuleFileNameCalls: i32,
    pub CheckWChatCalls: i32,
    pub CompressedShapesCalls: i32,
    pub KeyboardNews: i32,
    pub TimerNews: i32,
    pub MouseNews: i32,
    pub KeyboardChecks: i32,
    pub KeyboardGets: i32,
    pub IniLoads: i32,
    pub IniSaves: i32,
    pub IniPutBools: i32,
    pub OptionsAdjustCalls: i32,
    pub ClearCalls: i32,
    pub SeenAttachCalls: i32,
    pub SetSocketCalls: i32,
    pub LastVideoWidth: i32,
    pub LastVideoHeight: i32,
    pub LastCreateWidth: i32,
    pub LastCreateHeight: i32,
    pub LastMessageBoxType: i32,
    pub LastPostMessage: i32,
    pub MainGameArgc: i32,
    pub LastGlyphX: [libc::c_char; 128],
    pub MainGameArgv0: [libc::c_char; 256],
    pub ExePathCopy: [libc::c_char; 256],
    pub LastPutBoolSection: [libc::c_char; 64],
    pub LastPutBoolEntry: [libc::c_char; 64],
    pub LastPutBoolValue: i32,
    pub LoadAllocCalls: i32,
    pub ProfileGetCalls: i32,
    pub ProfileIntCalls: i32,
    pub ProfileWriteCalls: i32,
    pub RawSizeCalls: i32,
    pub RawReadCalls: i32,
    pub RawReadLastLen: i32,
    pub RawWriteCalls: i32,
    pub RawWriteLastLen: i32,
    pub RawWriteLastText: [libc::c_char; 512],
    pub FindWindowCalls: i32,
    pub SetForegroundCalls: i32,
    pub ShowWindowCalls: i32,
    pub MMXDetectCalls: i32,
    pub InitMMXCalls: i32,
    pub MixFreeAllCalls: i32,
    pub UninitGameCalls: i32,
    pub GetKeyCalls: i32,
    pub KeyboardCheckCalls: i32,
    pub KeyboardClearCalls: i32,
    pub ConfigStructCalls: i32,
    pub LastFindWindowClass: [libc::c_char; 64],
    pub LastFindWindowName: [libc::c_char; 64],
    pub QuitAfter: i32,
}
impl Default for StartupStubRecord {
    fn default() -> Self {
        unsafe {
            StartupStubRecord {
                RamFreeCalls: 0_i32,
                ParseCalls: 0_i32,
                DiskCalls: 0_i32,
                ConfigReadCalls: 0_i32,
                CreateWindowCalls: 0_i32,
                AudioInitCalls: 0_i32,
                VideoModeCalls: 0_i32,
                MainGameCalls: 0_i32,
                SoundEndCalls: 0_i32,
                FreeHeapsCalls: 0_i32,
                DLLShutdownCalls: 0_i32,
                MFCDFreeAllCalls: 0_i32,
                GlyphXPrintCalls: 0_i32,
                MessageBoxCalls: 0_i32,
                PostMessageCalls: 0_i32,
                GetModuleFileNameCalls: 0_i32,
                CheckWChatCalls: 0_i32,
                CompressedShapesCalls: 0_i32,
                KeyboardNews: 0_i32,
                TimerNews: 0_i32,
                MouseNews: 0_i32,
                KeyboardChecks: 0_i32,
                KeyboardGets: 0_i32,
                IniLoads: 0_i32,
                IniSaves: 0_i32,
                IniPutBools: 0_i32,
                OptionsAdjustCalls: 0_i32,
                ClearCalls: 0_i32,
                SeenAttachCalls: 0_i32,
                SetSocketCalls: 0_i32,
                LastVideoWidth: 0_i32,
                LastVideoHeight: 0_i32,
                LastCreateWidth: 0_i32,
                LastCreateHeight: 0_i32,
                LastMessageBoxType: 0_i32,
                LastPostMessage: 0_i32,
                MainGameArgc: 0_i32,
                LastGlyphX: [(0 as libc::c_char); 128],
                MainGameArgv0: [(0 as libc::c_char); 256],
                ExePathCopy: [(0 as libc::c_char); 256],
                LastPutBoolSection: [(0 as libc::c_char); 64],
                LastPutBoolEntry: [(0 as libc::c_char); 64],
                LastPutBoolValue: 0_i32,
                LoadAllocCalls: 0_i32,
                ProfileGetCalls: 0_i32,
                ProfileIntCalls: 0_i32,
                ProfileWriteCalls: 0_i32,
                RawSizeCalls: 0_i32,
                RawReadCalls: 0_i32,
                RawReadLastLen: 0_i32,
                RawWriteCalls: 0_i32,
                RawWriteLastLen: 0_i32,
                RawWriteLastText: [(0 as libc::c_char); 512],
                FindWindowCalls: 0_i32,
                SetForegroundCalls: 0_i32,
                ShowWindowCalls: 0_i32,
                MMXDetectCalls: 0_i32,
                InitMMXCalls: 0_i32,
                MixFreeAllCalls: 0_i32,
                UninitGameCalls: 0_i32,
                GetKeyCalls: 0_i32,
                KeyboardCheckCalls: 0_i32,
                KeyboardClearCalls: 0_i32,
                ConfigStructCalls: 0_i32,
                LastFindWindowClass: [(0 as libc::c_char); 64],
                LastFindWindowName: [(0 as libc::c_char); 64],
                QuitAfter: 0_i32,
            }
        }
    }
}
pub static mut StubRecord_2: std::cell::LazyCell<StartupStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <StartupStubRecord>::default() });
pub static mut StubRamFreeValue_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubParseResult_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubDiskFreeValue_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubConfigAvailable_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubAudioResult_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubDDEGameInfo_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubVideoResults_46: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut StubVideoResultCount_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubVideoResultIndex_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubExePath_49: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut StubMMXResult_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubFindWindowResult_51: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut StubRawData_52: std::cell::LazyCell<[libc::c_char; 8192]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8192] });
pub static mut StubRawLen_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubMessageBoxResult_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut NewConfig_3: std::cell::LazyCell<NewConfigType> =
    std::cell::LazyCell::new(|| unsafe { <NewConfigType>::default() });
pub static mut Special_6: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SpecialClass = <SpecialClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut IsBridge_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut BridgeNet_5: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Palette_18: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MMXAvailable_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut IsV107_20: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut CC95AlreadyRunning_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Options_7: std::cell::LazyCell<OptionsClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: OptionsClass = <OptionsClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Ipx_8: std::cell::LazyCell<IPXClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: IPXClass = <IPXClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Kbd_9: std::cell::LazyCell<Keyboard> =
    std::cell::LazyCell::new(|| unsafe { <Keyboard>::default() });
pub static mut WWMouse_10: std::cell::LazyCell<*mut WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut WindowsTimer_11: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut VisiblePage_12: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_13: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_14: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_15: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ModeXBuff_16: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DDEServer_17: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ScreenWidth_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ScreenHeight_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MainWindow_23: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ReadyToQuit_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SoundOn_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MouseInstalled_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut BreakoutAllowed_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SlowPalette_31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut AllowHardwareBlitFills_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut WindowList_33: std::cell::LazyCell<[[i32; 2]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 2]; 9] });
pub static mut Memory_Error_34: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut Memory_Error_Exit_35: std::cell::LazyCell<Option<unsafe fn(*mut libc::c_char)>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn Stub_SetVideoResults_55(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_47)) =
        if ((count) < (8)) { count } else { 8 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_48)) = 0;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_47)))
    {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResults_46))[(i) as usize] =
                (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn stub_copy_0(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut size: u32) {
    let mut i: u32 = 0_u32;
    if (!(!(dst).is_null())) || (!(size != 0)) {
        return;
    }
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    i = 0_u32;
    'loop_: while (((i).wrapping_add(1_u32)) < (size)) && ((*src.offset((i) as isize)) != 0) {
        'for_body: {
            (*dst.offset((i) as isize)) = (*src.offset((i) as isize));
        }
        i.postfix_inc();
    }
    (*dst.offset((i) as isize)) = (0 as libc::c_char);
}
pub unsafe fn Stub_Reset_56() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            as *mut StartupStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<StartupStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            as *mut StartupStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRamFreeValue_41)) = 20000000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubParseResult_42)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDiskFreeValue_43)) = 20000000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubConfigAvailable_1)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAudioResult_44)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDDEGameInfo_45)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_47)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_48)) = 0;
    (unsafe {
        strcpy_57(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_49)).as_mut_ptr(),
            c"C:\\CONQUER.EXE".as_ptr(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMMXResult_50)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFindWindowResult_51)) =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawData_52))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMessageBoxResult_54)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MMXAvailable_19)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_20)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_4)) = 0;
}
pub unsafe fn Memory_Error_Handler_58() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .GlyphXPrintCalls
        .postfix_inc();
}
impl IPXAddressClass {}
impl RawFileClass {}
impl RawFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*this).Available) != (0));
    }
}
impl RawFileClass {
    pub unsafe fn Size(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .RawSizeCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) + (1));
    }
}
impl RawFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .RawReadCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).RawReadLastLen =
            (size as i32);
        let mut n: i32 =
            if ((size) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53))) {
                size
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53))
            };
        if (!(buffer).is_null()) && ((size) > (0)) {
            {
                let byte_0 = buffer as *mut u8;
                for offset in 0..(size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                buffer
            };
        }
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_6 = { (n as usize) };
                if __tmp_6 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawData_52))
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_6,
                    )
                }
                buffer
            };
        }
        return n;
    }
}
impl RawFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .RawWriteCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).RawWriteLastLen =
            (size as i32);
        let mut n: i32 = if ((size) < (511)) { size } else { 511 };
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buffer,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                            .RawWriteLastText
                            .as_mut_ptr() as *mut ::libc::c_void),
                        __tmp_7,
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                    .RawWriteLastText
                    .as_mut_ptr() as *mut ::libc::c_void)
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).RawWriteLastText
            [(n) as usize] = ('\0' as libc::c_char);
        return size;
    }
}
impl Keyboard {
    pub unsafe fn Get(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardGets
            .postfix_inc();
        return 0;
    }
}
impl Keyboard {
    pub unsafe fn Check() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardCheckCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).QuitAfter) > (0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).KeyboardCheckCalls)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).QuitAfter))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) = true;
        }
        return 0;
    }
}
impl Keyboard {
    pub unsafe fn Clear() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardClearCalls
            .postfix_inc();
    }
}
impl WinTimerClass {}
impl WinTimerClass {
    pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> i32 {
        return 0;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
        mut flags: GBCEnum,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = (flags as i32);
        (*this).InitCalls.postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .ClearCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Attach(
        this: *mut Self,
        mut page: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).AttachCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .SeenAttachCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Attach_DD_Surface(this: *mut Self, mut page: *mut GraphicBufferClass) {
        (*this).AttachCalls.postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(this: *mut Self, source: *mut GraphicBufferClass) {
        (*this).BlitCalls.postfix_inc();
    }
}
impl WWMouseClass {}
impl IPXClass {
    pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (*this).Active;
    }
}
impl IPXClass {
    pub unsafe fn Set_Socket(this: *mut Self, mut socket: i32) {
        (*this).Socket = socket;
        (*this).SetSocketCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .SetSocketCalls
            .postfix_inc();
    }
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDDEGameInfo_45));
    }
}
impl MixFileClass {
    pub unsafe fn Free_All() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .MixFreeAllCalls
            .postfix_inc();
    }
}
impl OptionsClass {
    pub unsafe fn Adjust_Variables_For_Resolution(this: *mut Self) {
        (*this).AdjustCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .OptionsAdjustCalls
            .postfix_inc();
    }
}
pub unsafe fn Ram_Free_59(mut type_: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .RamFreeCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRamFreeValue_41));
}
pub unsafe fn Parse_Command_Line_60(mut argc: i32, mut argv: *mut *mut libc::c_char) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ParseCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubParseResult_42));
}
pub unsafe fn Disk_Space_Available_61() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .DiskCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDiskFreeValue_43));
}
pub unsafe fn Create_Main_Window_62(
    mut instance: *mut ::libc::c_void,
    mut command_show: i32,
    mut width: i32,
    mut height: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .CreateWindowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastCreateWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastCreateHeight = height;
}
pub unsafe fn Audio_Init_63(
    mut window: *mut ::libc::c_void,
    mut bits: i32,
    mut stereo: bool,
    mut rate: i32,
    mut param: i32,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .AudioInitCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAudioResult_44));
}
pub unsafe fn Set_Video_Mode_64(
    mut window: *mut ::libc::c_void,
    mut width: i32,
    mut height: i32,
    mut bits: i32,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .VideoModeCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastVideoWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastVideoHeight = height;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_48))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_47)))
    {
        let mut result: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResults_46))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_48)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_48)).postfix_inc();
        return ((result) != (0));
    }
    return true;
}
pub unsafe fn Check_Use_Compressed_Shapes_65() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .CompressedShapesCalls
        .postfix_inc();
}
pub unsafe fn Read_Private_Config_Struct_66(
    mut profile: *mut libc::c_char,
    mut config: *mut NewConfigType,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ConfigStructCalls
        .postfix_inc();
    return true;
}
pub unsafe fn CCDebugString_67(mut text: *const libc::c_char) {}
pub unsafe fn Main_Game_68(mut argc: i32, mut argv: *mut *mut libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .MainGameCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).MainGameArgc = argc;
    if (((argc) > (0)) && (!(argv).is_null())) && (!(*argv.offset((0) as isize)).is_null()) {
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                    .MainGameArgv0
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
            stub_copy_0(_dst, (*argv.offset((0) as isize)).cast_const(), _size)
        });
    }
}
pub unsafe fn Check_From_WChat_69(mut file: *mut libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .CheckWChatCalls
        .postfix_inc();
}
pub unsafe fn GlyphX_Debug_Print_70(mut text: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .GlyphXPrintCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                .LastGlyphX
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 128]>() as u32);
        stub_copy_0(_dst, text, _size)
    });
}
pub unsafe fn Sound_End_71() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .SoundEndCalls
        .postfix_inc();
}
pub unsafe fn Free_Heaps_72() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .FreeHeapsCalls
        .postfix_inc();
}
pub unsafe fn DLL_Shutdown_73() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .DLLShutdownCalls
        .postfix_inc();
}
pub unsafe fn Free_74(mut ptr: *mut ::libc::c_void) {
    libcc2rs::free_unsafe(ptr);
}
pub unsafe fn MessageBox_75(
    mut window: *mut ::libc::c_void,
    mut text: *const libc::c_char,
    mut caption: *const libc::c_char,
    mut type_: u32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .MessageBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastMessageBoxType =
        (type_ as i32);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMessageBoxResult_54));
}
pub unsafe fn PostMessage_76(
    mut window: *mut ::libc::c_void,
    mut message: u32,
    mut wparam: u32,
    mut lparam: i64,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .PostMessageCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastPostMessage =
        (message as i32);
    return 1;
}
pub unsafe fn GetModuleFileName_77(
    mut instance: *mut ::libc::c_void,
    mut buffer: *mut libc::c_char,
    mut size: u32,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .GetModuleFileNameCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                .ExePathCopy
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
        stub_copy_0(
            _dst,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_49)).as_mut_ptr())
                .cast_const(),
            _size,
        )
    });
    if (!(buffer).is_null()) && (size != 0) {
        (unsafe {
            stub_copy_0(
                buffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_49)).as_mut_ptr())
                    .cast_const(),
                size,
            )
        });
    }
    return if (size != 0) {
        ((libc::strlen((buffer).cast_const())) as u32)
    } else {
        0_u32
    };
}
pub unsafe fn getch_78() -> i32 {
    return 0;
}
pub static mut GameToPlay_40: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| unsafe { GameEnum_GAME_NORMAL });
pub unsafe fn Alloc_79(mut size: u32, mut type_: MemType) -> *mut ::libc::c_void {
    let mut ptr: *mut ::libc::c_void =
        libcc2rs::malloc_unsafe((if (size != 0) { size } else { 1_u32 } as usize));
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let byte_0 = ptr as *mut u8;
            for offset in 0..(size as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn operator_new_arr_80(mut size: usize, mut type_: MemType) -> *mut ::libc::c_void {
    let mut ptr: *mut ::libc::c_void =
        libcc2rs::malloc_unsafe(if (size != 0) { size } else { 1_usize });
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let byte_0 = ptr as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Text_String_81(mut id: i32) -> *mut libc::c_char {
    (unsafe {
        sprintf_83(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_82)).as_mut_ptr(),
            c"#%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_82)).as_mut_ptr();
}
static mut buffer_82: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub unsafe fn stricmp_84(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if !(!(a).is_null()) {
        a = c"".as_ptr();
    }
    if !(!(b).is_null()) {
        b = c"".as_ptr();
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (((*a) as u8) as i32);
        let mut cb: i32 = (((*b) as u8) as i32);
        if ((ca) >= (('A' as libc::c_char) as i32)) && ((ca) <= (('Z' as libc::c_char) as i32)) {
            ca += 32;
        }
        if ((cb) >= (('A' as libc::c_char) as i32)) && ((cb) <= (('Z' as libc::c_char) as i32)) {
            cb += 32;
        }
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
pub unsafe fn operator_new_85(mut size: usize, mut type_: MemType) -> *mut ::libc::c_void {
    let mut ptr: *mut ::libc::c_void =
        libcc2rs::malloc_unsafe(if (size != 0) { size } else { 1_usize });
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let byte_0 = ptr as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Uninit_Game_86() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .UninitGameCalls
        .postfix_inc();
}
pub unsafe fn Get_Key_87() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .GetKeyCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn FindWindow_88(
    mut class_name: *const libc::c_char,
    mut window_name: *const libc::c_char,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .FindWindowCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                .LastFindWindowClass
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
        stub_copy_0(_dst, class_name, _size)
    });
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                .LastFindWindowName
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
        stub_copy_0(_dst, window_name, _size)
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubFindWindowResult_51))
        as *mut ::libc::c_void);
}
pub unsafe fn SetForegroundWindow_89(mut _a0: *mut ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .SetForegroundCalls
        .postfix_inc();
    return 1;
}
pub unsafe fn ShowWindow_90(mut _a0: *mut ::libc::c_void, mut _a1: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ShowWindowCalls
        .postfix_inc();
    return 1;
}
pub unsafe fn Detect_MMX_Availability_91() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .MMXDetectCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMMXResult_50));
}
pub unsafe fn Init_MMX_92() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .InitMMXCalls
        .postfix_inc();
}
pub unsafe fn Load_Alloc_Data_93(_a0: *mut RawFileClass) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .LoadAllocCalls
        .postfix_inc();
    let mut ptr: *mut ::libc::c_void = libcc2rs::malloc_unsafe(
        ((if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) > (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53))
        } else {
            1
        }) as usize),
    );
    if (!(ptr).is_null()) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) > (0))
    {
        {
            let mut __tmp_8 =
                { ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawData_52)).as_mut_ptr()
                        as *const ::libc::c_void),
                    ptr,
                    __tmp_8,
                )
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Stub_SetRawContent_94(mut text: *const libc::c_char) {
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawData_52)).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 8192]>() as u32);
        stub_copy_0(_dst, text, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawLen_53)) = ((libc::strlen(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRawData_52)).as_mut_ptr())
            .cast_const(),
    )) as i32);
}
pub unsafe fn Profile_FindSection_95(
    mut profile: *const libc::c_char,
    mut section: *const libc::c_char,
    mut body_start: *mut *const libc::c_char,
    mut body_end: *mut *const libc::c_char,
) -> bool {
    let mut p: *const libc::c_char = profile;
    let mut in_section: bool = false;
    (*body_start) = std::ptr::null();
    (*body_end) = std::ptr::null();
    'loop_: while ((*p) != 0) {
        let mut line: *const libc::c_char = p;
        let mut nl: *const libc::c_char =
            (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
        let mut line_end: *const libc::c_char = if !(nl).is_null() {
            nl
        } else {
            p.offset((libc::strlen(p)) as isize)
        };
        let mut next: *const libc::c_char = if !(nl).is_null() {
            nl.offset((1) as isize)
        } else {
            line_end
        };
        let mut e: *const libc::c_char = line_end;
        'loop_: while ((e) > (line))
            && (((((*e.offset((-1_i32) as isize)) as i32) == (('\r' as libc::c_char) as i32))
                || (((*e.offset((-1_i32) as isize)) as i32) == ((' ' as libc::c_char) as i32)))
                || (((*e.offset((-1_i32) as isize)) as i32) == (('\t' as libc::c_char) as i32)))
        {
            e.postfix_dec();
        }
        let mut s: *const libc::c_char = line;
        'loop_: while ((s) < (e))
            && ((((*s) as i32) == ((' ' as libc::c_char) as i32))
                || (((*s) as i32) == (('\t' as libc::c_char) as i32)))
        {
            s.postfix_inc();
        }
        if ((s) < (e)) && (((*s) as i32) == (('[' as libc::c_char) as i32)) {
            let mut close: *const libc::c_char = s.offset((1) as isize);
            'loop_: while ((close) < (e)) && (((*close) as i32) != ((']' as libc::c_char) as i32)) {
                close.postfix_inc();
            }
            if in_section {
                (*body_end) = line;
                return true;
            }
            if (((close) < (e))
                && (((((close as usize - (s.offset((1) as isize)) as usize)
                    / ::std::mem::size_of::<libc::c_char>()) as i64)
                    as usize)
                    == (libc::strlen(section))))
                && ((unsafe {
                    let ___s2: *const libc::c_char = section;
                    let ___n: usize = libc::strlen(section);
                    strncasecmp_96(s.offset((1) as isize), ___s2, ___n)
                }) == (0))
            {
                in_section = true;
                (*body_start) = next;
            }
        }
        p = next;
        if !(!(nl).is_null()) {
            break;
        }
    }
    if in_section {
        (*body_end) = profile.offset((libc::strlen(profile)) as isize);
        return true;
    }
    return false;
}
pub unsafe fn Profile_Copy_97(
    mut ret: *mut libc::c_char,
    mut retlen: i32,
    mut src: *const libc::c_char,
    mut len: usize,
) {
    if (!(!(ret).is_null())) || ((retlen) <= (0)) {
        return;
    }
    let mut n: usize = if ((len) < (((retlen) - (1)) as usize)) {
        len
    } else {
        (((retlen) - (1)) as usize)
    };
    {
        let mut __tmp_9 = { (ret as *mut ::libc::c_void) };
        let mut __tmp_10 = { (src as *const ::libc::c_void) };
        if n != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, n)
        }
        __tmp_9
    };
    (*ret.offset((n) as isize)) = ('\0' as libc::c_char);
}
pub unsafe fn WWGetPrivateProfileString_98(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut body: *const libc::c_char = std::ptr::null();
    let mut body_end: *const libc::c_char = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ProfileGetCalls
        .postfix_inc();
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        (unsafe {
            let _src: *const libc::c_char = if !(def).is_null() { def } else { c"".as_ptr() };
            let _len: usize = if !(def).is_null() {
                libc::strlen(def)
            } else {
                0_usize
            };
            Profile_Copy_97(retbuffer, retlen, _src, _len)
        });
        return retbuffer;
    }
    if !(unsafe {
        Profile_FindSection_95(
            (profile).cast_const(),
            section,
            (&mut body as *mut *const libc::c_char),
            (&mut body_end as *mut *const libc::c_char),
        )
    }) {
        (unsafe {
            let _src: *const libc::c_char = if !(def).is_null() { def } else { c"".as_ptr() };
            let _len: usize = if !(def).is_null() {
                libc::strlen(def)
            } else {
                0_usize
            };
            Profile_Copy_97(retbuffer, retlen, _src, _len)
        });
        return retbuffer;
    }
    if !(!(entry).is_null()) {
        let mut out: i32 = 0;
        let mut p: *const libc::c_char = body;
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const libc::c_char =
                (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
            let mut line_end: *const libc::c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut eq: *const libc::c_char = std::ptr::null();
            {
                let mut q: *const libc::c_char = p;
                'loop_: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as libc::c_char) as i32)) {
                            eq = q;
                            break 'loop_;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if (!(eq).is_null()) && ((eq) > (p)) {
                let mut ke: *const libc::c_char = eq;
                'loop_: while ((ke) > (p))
                    && (((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\r' as libc::c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if ((ke) > (p)) && ((out) < ((retlen) - (1))) {
                    let mut klen: usize = ((((ke as usize - p as usize)
                        / ::std::mem::size_of::<libc::c_char>())
                        as i64) as usize);
                    let mut room: usize = ((((retlen) - (1)) - (out)) as usize);
                    if ((klen) > (room)) {
                        klen = room;
                    }
                    {
                        let mut __tmp_11 =
                            { (retbuffer.offset((out) as isize) as *mut ::libc::c_void) };
                        let mut __tmp_12 = { (p as *const ::libc::c_void) };
                        if klen != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, klen)
                        }
                        __tmp_11
                    };
                    out += (klen as i32);
                    if ((out) < (retlen)) {
                        (*retbuffer.offset((out.postfix_inc()) as isize)) = ('\0' as libc::c_char);
                    }
                }
            }
            if (!(!(nl).is_null())) || ((nl) >= (body_end)) {
                break;
            }
            p = nl.offset((1) as isize);
        }
        if (!(retbuffer).is_null()) && ((retlen) > (0)) {
            (*retbuffer.offset(
                (if ((out) < (retlen)) {
                    out
                } else {
                    ((retlen) - (1))
                }) as isize,
            )) = ('\0' as libc::c_char);
        }
        return retbuffer;
    }
    {
        let mut p: *const libc::c_char = body;
        let mut elen: usize = libc::strlen(entry);
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const libc::c_char =
                (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
            let mut line_end: *const libc::c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut eq: *const libc::c_char = std::ptr::null();
            {
                let mut q: *const libc::c_char = p;
                'loop_: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as libc::c_char) as i32)) {
                            eq = q;
                            break 'loop_;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const libc::c_char = eq;
                'loop_: while ((ke) > (p))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if (((((ke as usize - p as usize) / ::std::mem::size_of::<libc::c_char>()) as i64)
                    as usize)
                    == (elen))
                    && ((unsafe { strncasecmp_96(p, entry, elen) }) == (0))
                {
                    let mut vs: *const libc::c_char = eq.offset((1) as isize);
                    'loop_: while ((vs) < (line_end))
                        && ((((*vs) as i32) == ((' ' as libc::c_char) as i32))
                            || (((*vs) as i32) == (('\t' as libc::c_char) as i32)))
                    {
                        vs.postfix_inc();
                    }
                    let mut ve: *const libc::c_char = line_end;
                    'loop_: while ((ve) > (vs))
                        && (((((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\r' as libc::c_char) as i32))
                            || (((*ve.offset((-1_i32) as isize)) as i32)
                                == ((' ' as libc::c_char) as i32)))
                            || (((*ve.offset((-1_i32) as isize)) as i32)
                                == (('\t' as libc::c_char) as i32)))
                    {
                        ve.postfix_dec();
                    }
                    (unsafe {
                        let _src: *const libc::c_char = vs;
                        let _len: usize = ((((ve as usize - vs as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as usize);
                        Profile_Copy_97(retbuffer, retlen, _src, _len)
                    });
                    return retbuffer;
                }
            }
            if (!(!(nl).is_null())) || ((nl) >= (body_end)) {
                break;
            }
            p = nl.offset((1) as isize);
        }
    }
    (unsafe {
        let _src: *const libc::c_char = if !(def).is_null() { def } else { c"".as_ptr() };
        let _len: usize = if !(def).is_null() {
            libc::strlen(def)
        } else {
            0_usize
        };
        Profile_Copy_97(retbuffer, retlen, _src, _len)
    });
    return retbuffer;
}
pub unsafe fn WWGetPrivateProfileInt_99(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: i32,
    mut profile: *mut libc::c_char,
) -> i32 {
    let mut buf: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ProfileIntCalls
        .postfix_inc();
    (unsafe {
        let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        WWGetPrivateProfileString_98(
            section,
            entry,
            std::ptr::null(),
            _retbuffer,
            _retlen,
            profile,
        )
    });
    if !(buf[(0) as usize] != 0) {
        return def;
    }
    return (unsafe { atoi_100((buf.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileString_101(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut string: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut body: *const libc::c_char = std::ptr::null();
    let mut body_end: *const libc::c_char = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ProfileWriteCalls
        .postfix_inc();
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return false;
    }
    if !(unsafe {
        Profile_FindSection_95(
            (profile).cast_const(),
            section,
            (&mut body as *mut *const libc::c_char),
            (&mut body_end as *mut *const libc::c_char),
        )
    }) {
        let mut len: usize = libc::strlen((profile).cast_const());
        if (!(entry).is_null()) && (!(string).is_null()) {
            (unsafe {
                sprintf_83(
                    profile.offset((len) as isize),
                    c"[%s]\n%s=%s\n".as_ptr(),
                    Box::new([(section).into(), (entry).into(), (string).into()]),
                )
            });
        } else if !(entry).is_null() {
            (unsafe {
                sprintf_83(
                    profile.offset((len) as isize),
                    c"[%s]\n".as_ptr(),
                    Box::new([(section).into()]),
                )
            });
        }
        return true;
    }
    if !(!(entry).is_null()) {
        return true;
    }
    {
        let mut p: *const libc::c_char = body;
        let mut elen: usize = libc::strlen(entry);
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const libc::c_char =
                (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
            let mut line_end: *const libc::c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut after: *const libc::c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl.offset((1) as isize)
            } else {
                body_end
            };
            let mut eq: *const libc::c_char = std::ptr::null();
            {
                let mut q: *const libc::c_char = p;
                'loop_: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as libc::c_char) as i32)) {
                            eq = q;
                            break 'loop_;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const libc::c_char = eq;
                'loop_: while ((ke) > (p))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if (((((ke as usize - p as usize) / ::std::mem::size_of::<libc::c_char>()) as i64)
                    as usize)
                    == (elen))
                    && ((unsafe { strncasecmp_96(p, entry, elen) }) == (0))
                {
                    if !(!(string).is_null()) {
                        if (((p as *mut libc::c_char).cast_const()) != (after)) {
                            {
                                let mut __tmp_13 =
                                    { ((p as *mut libc::c_char) as *mut ::libc::c_void) };
                                let mut __tmp_14 = { (after as *const ::libc::c_void) };
                                let mut __tmp_15 = { (libc::strlen(after)).wrapping_add(1_usize) };
                                if __tmp_15 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
                                }
                                __tmp_13
                            };
                        }
                    } else {
                        let mut tmp: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                        (unsafe {
                            libc::snprintf(
                                tmp.as_mut_ptr() as *mut libc::c_char,
                                ::std::mem::size_of::<[libc::c_char; 512]>() as usize,
                                c"%s=%s\n".as_ptr() as *const libc::c_char,
                                (entry),
                                (string),
                            )
                        });
                        if ((((p as *mut libc::c_char)
                            .offset((libc::strlen((tmp.as_mut_ptr()).cast_const())) as isize))
                        .cast_const())
                            != (after))
                        {
                            {
                                let mut __tmp_16 = {
                                    ((p as *mut libc::c_char).offset(
                                        (libc::strlen((tmp.as_mut_ptr()).cast_const())) as isize,
                                    ) as *mut ::libc::c_void)
                                };
                                let mut __tmp_17 = { (after as *const ::libc::c_void) };
                                let mut __tmp_18 = { (libc::strlen(after)).wrapping_add(1_usize) };
                                if __tmp_18 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_17, __tmp_16, __tmp_18)
                                }
                                __tmp_16
                            };
                        }
                        {
                            let mut __tmp_19 =
                                { ((p as *mut libc::c_char) as *mut ::libc::c_void) };
                            let mut __tmp_20 = { (tmp.as_mut_ptr() as *const ::libc::c_void) };
                            let mut __tmp_21 = { libc::strlen((tmp.as_mut_ptr()).cast_const()) };
                            if __tmp_21 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_20, __tmp_19, __tmp_21)
                            }
                            __tmp_19
                        };
                    }
                    return true;
                }
            }
            if (!(!(nl).is_null())) || ((nl) >= (body_end)) {
                break;
            }
            p = nl.offset((1) as isize);
        }
    }
    if !(string).is_null() {
        let mut tmp: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        (unsafe {
            libc::snprintf(
                tmp.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 512]>() as usize,
                c"%s=%s\n".as_ptr() as *const libc::c_char,
                (entry),
                (string),
            )
        });
        if ((((body_end as *mut libc::c_char)
            .offset((libc::strlen((tmp.as_mut_ptr()).cast_const())) as isize))
        .cast_const())
            != (body_end))
        {
            {
                let mut __tmp_22 = {
                    ((body_end as *mut libc::c_char)
                        .offset((libc::strlen((tmp.as_mut_ptr()).cast_const())) as isize)
                        as *mut ::libc::c_void)
                };
                let mut __tmp_23 = { (body_end as *const ::libc::c_void) };
                let mut __tmp_24 = { (libc::strlen(body_end)).wrapping_add(1_usize) };
                if __tmp_24 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, __tmp_24)
                }
                __tmp_22
            };
        }
        {
            let mut __tmp_25 = { ((body_end as *mut libc::c_char) as *mut ::libc::c_void) };
            let mut __tmp_26 = { (tmp.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_27 = { libc::strlen((tmp.as_mut_ptr()).cast_const()) };
            if __tmp_27 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_26, __tmp_25, __tmp_27)
            }
            __tmp_25
        };
    }
    return true;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub static mut WinTimer_102: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut VideoBackBufferAllowed_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut SpawnedFromWChat_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ProgEndCalled_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ProgramInstance_105: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn DllMain_106(
    mut instance: *mut ::libc::c_void,
    mut fdwReason: u32,
    mut lpvReserved: *mut ::libc::c_void,
) -> i32 {
    lpvReserved;
    'switch: {
        match { fdwReason } {
            __v if __v == 1_u32 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_105)) = instance;
                break 'switch;
            }
            __v if __v == 0_u32 => {
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)) =
                        std::ptr::null_mut();
                }
                (unsafe { DLL_Shutdown_73() });
                (unsafe { MixFileClass::Free_All() });
                (unsafe { Uninit_Game_86() });
                break 'switch;
            }
            __v if __v == 2_u32 || __v == 3_u32 => {
                break 'switch;
            }
            _ => {}
        }
    };
    return (true as i32);
}
pub unsafe fn DLL_Startup_107(mut command_line_in: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) = true;
    let mut command_show: i32 = 0;
    let mut instance: *mut ::libc::c_void =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_105));
    let mut command_line: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    (unsafe { strcpy_57(command_line.as_mut_ptr(), command_line_in) });
    (unsafe { CCDebugString_67(c"C&C95 - Starting up.\n".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_27)) = false;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CC95AlreadyRunning_26)) != 0) {
        let mut ccwindow: *mut ::libc::c_void = std::ptr::null_mut();
        ccwindow = (unsafe {
            FindWindow_88(c"Command & Conquer".as_ptr(), c"Command & Conquer".as_ptr())
        });
        if !(ccwindow).is_null() {
            (unsafe { SetForegroundWindow_89(ccwindow) });
            (unsafe { ShowWindow_90(ccwindow, 9) });
        }
        return (0);
    }
    if ((unsafe { Ram_Free_59((MemType_MEM_NORMAL as i32)) }) < (5000000)) {
        (unsafe { libc::printf(c"Insufficient RAM available.\n".as_ptr() as *const libc::c_char) });
        return (1);
    }
    let mut argc: i32 = 0_i32;
    let mut command_scan: u32 = 0_u32;
    let mut command_char: libc::c_char = (0 as libc::c_char);
    let mut argv: [*mut libc::c_char; 20] = [std::ptr::null_mut(); 20];
    let mut path_to_exe: [libc::c_char; 280] = [(0 as libc::c_char); 280];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_105)) = instance;
    (unsafe {
        GetModuleFileName_77(
            instance,
            (&mut path_to_exe[(0) as usize] as *mut libc::c_char),
            280_u32,
        )
    });
    argc = 1;
    argv[(0) as usize] = (&mut path_to_exe[(0) as usize] as *mut libc::c_char);
    command_scan = 0_u32;
    let mut __do_while = true;
    'loop_: while __do_while
        || ((((command_char as i32) != (0)) && ((command_char as i32) != (13))) && ((argc) < (20)))
    {
        __do_while = false;
        let mut __do_while = true;
        'loop_: while __do_while || ((command_char as i32) == ((' ' as libc::c_char) as i32)) {
            __do_while = false;
            command_char = (*(command_line
                .as_mut_ptr()
                .offset((command_scan.postfix_inc()) as isize)));
        }
        if ((command_char as i32) != (0)) && ((command_char as i32) != (13)) {
            argv[(argc.postfix_inc()) as usize] = command_line
                .as_mut_ptr()
                .offset((command_scan) as isize)
                .offset(-((1) as isize));
            let mut in_quotes: bool = false;
            let mut __do_while = true;
            'loop_: while __do_while
                || ((((in_quotes) || ((command_char as i32) != ((' ' as libc::c_char) as i32)))
                    && ((command_char as i32) != (0)))
                    && ((command_char as i32) != (13)))
            {
                __do_while = false;
                command_char = (*(command_line
                    .as_mut_ptr()
                    .offset((command_scan.postfix_inc()) as isize)));
                if ((command_char as i32) == (('\"' as libc::c_char) as i32)) {
                    in_quotes = !(in_quotes);
                }
            }
            (*(command_line
                .as_mut_ptr()
                .offset((command_scan) as isize)
                .offset(-((1) as isize)))) = (0 as libc::c_char);
        }
    }
    if (unsafe { Parse_Command_Line_60(argc, argv.as_mut_ptr()) }) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)) = {
            let __p: *mut WinTimerClass = Box::leak(Box::new(<WinTimerClass>::zero_init()));
            WinTimerClass::construct_1(__p, 60, 0);
            __p
        };
        object_unsafe!(cfile, RawFileClass::construct_1(c"CONQUER.INI".as_ptr()));
        if (unsafe { Detect_MMX_Availability_91() }) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MMXAvailable_19)) = true;
        }
        (unsafe { Check_Use_Compressed_Shapes_65() });
        if ((unsafe { Disk_Space_Available_61() }) < (4194304)) {
            let mut reply: i32 = (unsafe {
                MessageBox_75 ( std::ptr::null_mut() , c"Warning - you are critically low on free disk space for virtual memory and save games. Do you want to play C&C anyway?" .as_ptr() , c"Command & Conquer" .as_ptr() , ( ( ( ( 32 ) | ( 4 ) ) ) as u32 ) , )
            });
            if ((reply) == (7)) {
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                return (1);
            }
        }
        if (unsafe { RawFileClass::Is_Available(&raw mut cfile) }) {
            let mut cdata: *mut libc::c_char =
                ((unsafe { Load_Alloc_Data_93(&mut cfile) }) as *mut libc::c_char);
            (unsafe {
                Read_Private_Config_Struct_66(
                    cdata,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut NewConfig_3))
                        as *mut NewConfigType),
                )
            });
            {
                let __p = cdata;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            (unsafe { Read_Setup_Options_108((&mut cfile as *mut RawFileClass)) });
            (unsafe { CCDebugString_67(c"C&C95 - Creating main window.\n".as_ptr()) });
            (unsafe {
                Create_Main_Window_62(
                    instance,
                    command_show,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                )
            });
            (unsafe { CCDebugString_67(c"C&C95 - Initialising audio.\n".as_ptr()) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundOn_28)) = (unsafe {
                Audio_Init_63(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                    16,
                    false,
                    ((11025) * (2)),
                    0,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)) =
                Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
            let mut video_success: i32 = 0;
            (unsafe { CCDebugString_67(c"C&C95 - Setting video mode.\n".as_ptr()) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) == (400)) {
                if (unsafe {
                    Set_Video_Mode_64(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        8,
                    )
                }) {
                    video_success = 1;
                } else {
                    if (unsafe {
                        Set_Video_Mode_64(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                            480,
                            8,
                        )
                    }) {
                        video_success = 1;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) = 480;
                    }
                }
            } else {
                if (unsafe {
                    Set_Video_Mode_64(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        8,
                    )
                }) {
                    video_success = 1;
                }
            }
            if !(video_success != 0) {
                (unsafe { CCDebugString_67(c"C&C95 - Failed to set video mode.\n".as_ptr()) });
                (unsafe {
                    MessageBox_75(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                        (unsafe { Text_String_81(733) }).cast_const(),
                        c"Command & Conquer".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)).is_null() {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<u8>(),
                            )))
                        }
                    };
                }
                return (1);
            }
            (unsafe { CCDebugString_67(c"C&C95 - Initialising video surfaces.\n".as_ptr()) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)) == (320)) {
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ModeXBuff_16)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        std::ptr::null_mut(),
                        0,
                        (((GBCEnum_GBC_VISIBLE as i32) | (GBCEnum_GBC_VIDEOMEM as i32)) as GBCEnum),
                    )
                });
            } else {
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) = 1536;
            if ((unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
                )
            }) == (480))
            {
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12))
                            as *mut GraphicBufferClass),
                        0,
                        40,
                        1536,
                        1536,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_15)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                            as *mut GraphicBufferClass),
                        0,
                        40,
                        1536,
                        1536,
                    )
                });
            } else {
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12))
                            as *mut GraphicBufferClass),
                        0,
                        0,
                        1536,
                        1536,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_15)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                            as *mut GraphicBufferClass),
                        0,
                        0,
                        1536,
                        1536,
                    )
                });
            }
            (unsafe {
                CCDebugString_67(c"C&C95 - Adjusting variables for resolution.\n".as_ptr())
            });
            (unsafe {
                OptionsClass::Adjust_Variables_For_Resolution(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_7)),
                )
            });
            (unsafe { CCDebugString_67(c"C&C95 - Setting palette.\n".as_ptr()) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                [(0) as usize] = ((unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            }) >> (3));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_34)) =
                (Some(Memory_Error_Handler_58));
            (unsafe { CCDebugString_67(c"C&C95 - Entering MMX detection.\n".as_ptr()) });
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut MMXAvailable_19)) {
                (unsafe { Init_MMX_92() });
            }
            (unsafe { CCDebugString_67(c"C&C95 - Creating mouse class.\n".as_ptr()) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)) = {
                let __p: *mut WWMouseClass = Box::leak(Box::new(<WWMouseClass>::zero_init()));
                WWMouseClass::construct_1(
                    __p,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14))
                        as *mut GraphicBufferClass),
                    32,
                    32,
                );
                __p
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseInstalled_29)) = 1;
            (unsafe { CCDebugString_67(c"C&C95 - Reading CONQUER.INI.\n".as_ptr()) });
            let mut buffer: *mut libc::c_char =
                ((unsafe { Alloc_79(64000_u32, MemType_MEM_NORMAL) }) as *mut libc::c_char);
            (unsafe {
                let _size: i32 = (unsafe { RawFileClass::Size(&raw mut cfile) });
                RawFileClass::Read(&raw mut cfile, (buffer as *mut ::libc::c_void), _size)
            });
            (*buffer.offset((unsafe { RawFileClass::Size(&raw mut cfile) }) as isize)) =
                ('\0' as libc::c_char);
            let mut tempbuff: [libc::c_char; 5] = [(0 as libc::c_char); 5];
            (unsafe {
                WWGetPrivateProfileString_98(
                    c"Intro".as_ptr(),
                    c"PlayIntro".as_ptr(),
                    c"Yes".as_ptr(),
                    tempbuff.as_mut_ptr(),
                    4,
                    buffer,
                )
            });
            if ((unsafe { stricmp_84((tempbuff.as_mut_ptr()).cast_const(), c"No".as_ptr()) })
                == (0))
                || (*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_27))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall =
                    (false as i32);
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall =
                    (true as i32);
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SlowPalette_31)) = ((unsafe {
                WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"SlowPalette".as_ptr(), 1, buffer)
            }) != 0);
            (unsafe {
                WWWritePrivateProfileString_101(
                    c"Intro".as_ptr(),
                    c"PlayIntro".as_ptr(),
                    c"No".as_ptr(),
                    buffer,
                )
            });
            (unsafe {
                let _buffer: *const ::libc::c_void = (buffer as *const ::libc::c_void);
                let _size: i32 = ((libc::strlen((buffer).cast_const())) as i32);
                RawFileClass::Write(&raw mut cfile, _buffer, _size)
            });
            (unsafe { Free_74((buffer as *mut ::libc::c_void)) });
            (unsafe {
                CCDebugString_67(
                    c"C&C95 - Checking availability of C&CSPAWN.INI packet from WChat.\n".as_ptr(),
                )
            });
            if (unsafe {
                DDEServerClass::Get_MPlayer_Game_Info(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_17)),
                )
            }) {
                (unsafe { CCDebugString_67(c"C&C95 - C&CSPAWN.INI packet available.\n".as_ptr()) });
                (unsafe { Check_From_WChat_69(std::ptr::null_mut()) });
            } else {
                (unsafe {
                    CCDebugString_67(c"C&C95 - C&CSPAWN.INI packet not arrived yet.\n".as_ptr())
                });
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BreakoutAllowed_30)) = false;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_Exit_35)) =
                Some(Print_Error_End_Exit_109);
            (unsafe { CCDebugString_67(c"C&C95 - Entering main game.\n".as_ptr()) });
            (unsafe { Main_Game_68(argc, argv.as_mut_ptr()) });
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
                return (0);
            }
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_Exit_35)) =
                Some(Print_Error_Exit_110);
            (unsafe { CCDebugString_67(c"C&C95 - About to exit.\n".as_ptr()) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) = true;
            (unsafe {
                PostMessage_76(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                    2_u32,
                    0_u32,
                    0_i64,
                )
            });
            let mut __do_while = true;
            'loop_: while __do_while
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) as i32)
                    == (1))
            {
                __do_while = false;
                (unsafe { Keyboard::Check() });
            }
            (unsafe { CCDebugString_67(c"C&C95 - Returned from final message loop.\n".as_ptr()) });
            return (0);
        } else {
            libc::puts(c"Run SETUP program first.".as_ptr());
            libc::puts(c"\n".as_ptr());
            (unsafe {
                Keyboard::Get(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Kbd_9)))
            });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)) =
                std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)) = std::ptr::null_mut();
        }
    }
    return (0);
}
pub unsafe fn Prog_End_111(mut why: *const libc::c_char, mut fatal: bool) {
    (unsafe { GlyphX_Debug_Print_70(c"Prog_End()".as_ptr()) });
    if !(why).is_null() {
        (unsafe { GlyphX_Debug_Print_70(why) });
    }
    if fatal {
        (*(std::ptr::null_mut())) = 0;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
        == (GameEnum_GAME_MODEM as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_NULL_MODEM as i32))
    {}
    (unsafe { CCDebugString_67(c"C&C95 - About to call Sound_End.\n".as_ptr()) });
    (unsafe { Sound_End_71() });
    (unsafe { CCDebugString_67(c"C&C95 - Returned from Sound_End.\n".as_ptr()) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting mouse object.\n".as_ptr()) });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)) = std::ptr::null_mut();
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting windows timer.\n".as_ptr()) });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)) = std::ptr::null_mut();
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting palette object.\n".as_ptr()) });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_18)) = std::ptr::null_mut();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgEndCalled_104)) = true;
}
pub unsafe fn Delete_Swap_Files_112() {}
pub unsafe fn Print_Error_End_Exit_109(mut string: *mut libc::c_char) {
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (string)) });
    (unsafe { Get_Key_87() });
    (unsafe { Prog_End_111(std::ptr::null(), false) });
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (string)) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
        libcc2rs::cpp2rust_exit(1);
    }
}
pub unsafe fn Print_Error_Exit_110(mut string: *mut libc::c_char) {
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (string)) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
        libcc2rs::cpp2rust_exit(1);
    }
}
pub unsafe fn Read_Setup_Options_108(mut config_file: *mut RawFileClass) {
    let mut buffer: *mut libc::c_char = Box::leak(
        (0..((unsafe { RawFileClass::Size(&raw mut (*config_file)) }) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    if (unsafe { RawFileClass::Is_Available(&raw mut (*config_file)) }) {
        (unsafe {
            let _size: i32 = (unsafe { RawFileClass::Size(&raw mut (*config_file)) });
            RawFileClass::Read(
                &raw mut (*config_file),
                (buffer as *mut ::libc::c_void),
                _size,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VideoBackBufferAllowed_103)) = ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"VideoBackBuffer".as_ptr(), 1, buffer)
        }) != 0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowHardwareBlitFills_32)) = ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"HardwareFills".as_ptr(), 1, buffer)
        }) != 0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) = if ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"Resolution".as_ptr(), 0, buffer)
        }) != 0)
        {
            1536
        } else {
            1536
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_20)) = ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"Compatibility".as_ptr(), 0, buffer)
        }) != 0);
        let mut socket: i32 = (unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"Socket".as_ptr(), 0, buffer)
        });
        if ((socket) > (0)) {
            socket += 16384;
            if ((socket) >= (16384)) && ((socket) < (32768)) {
                (unsafe {
                    IPXClass::Set_Socket(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_8)),
                        socket,
                    )
                });
            }
        }
        let mut netbuf: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        {
            let mut __tmp_0 = { (netbuf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 512]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        let mut netptr: *mut libc::c_char = (unsafe {
            let _retbuffer: *mut libc::c_char = netbuf.as_mut_ptr();
            let _retbuffer_size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
            WWGetPrivateProfileString_98(
                c"Options".as_ptr(),
                c"DestNet".as_ptr(),
                std::ptr::null(),
                _retbuffer,
                _retbuffer_size,
                buffer,
            )
        });
        if (!(netptr).is_null()) && (libc::strlen((netbuf.as_mut_ptr()).cast_const()) != 0) {
            let mut net: [u8; 4] = <[u8; 4]>::default();
            let mut node: [u8; 6] = <[u8; 6]>::default();
            let mut i: i32 = 0;
            let mut p: *mut libc::c_char =
                (unsafe { strtok_113(netbuf.as_mut_ptr(), c".".as_ptr()) });
            let mut x: i32 = 0_i32;
            'loop_: while !(p).is_null() {
                (unsafe {
                    sscanf_114(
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
                p = (unsafe { strtok_113(std::ptr::null_mut(), c".".as_ptr()) });
            }
            if ((i) >= (4)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_4)) = 1;
                {
                    let mut __tmp_1 = { (node.as_mut_ptr() as *mut ::libc::c_void) };
                    let byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 255 as u8;
                    }
                    __tmp_1
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_5)) = {
                    let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                    IPXAddressClass::construct_1(&raw mut __v, net.as_mut_ptr(), node.as_mut_ptr());
                    __v
                };
            }
        }
    }
    {
        let __p = buffer;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubRecord_2);
    std::cell::LazyCell::force(&*&raw const StubRamFreeValue_41);
    std::cell::LazyCell::force(&*&raw const StubParseResult_42);
    std::cell::LazyCell::force(&*&raw const StubDiskFreeValue_43);
    std::cell::LazyCell::force(&*&raw const StubConfigAvailable_1);
    std::cell::LazyCell::force(&*&raw const StubAudioResult_44);
    std::cell::LazyCell::force(&*&raw const StubDDEGameInfo_45);
    std::cell::LazyCell::force(&*&raw const StubVideoResults_46);
    std::cell::LazyCell::force(&*&raw const StubVideoResultCount_47);
    std::cell::LazyCell::force(&*&raw const StubVideoResultIndex_48);
    std::cell::LazyCell::force(&*&raw const StubExePath_49);
    std::cell::LazyCell::force(&*&raw const StubMMXResult_50);
    std::cell::LazyCell::force(&*&raw const StubFindWindowResult_51);
    std::cell::LazyCell::force(&*&raw const StubRawData_52);
    std::cell::LazyCell::force(&*&raw const StubRawLen_53);
    std::cell::LazyCell::force(&*&raw const StubMessageBoxResult_54);
    std::cell::LazyCell::force(&*&raw const NewConfig_3);
    std::cell::LazyCell::force(&*&raw const Special_6);
    std::cell::LazyCell::force(&*&raw const IsBridge_4);
    std::cell::LazyCell::force(&*&raw const BridgeNet_5);
    std::cell::LazyCell::force(&*&raw const Palette_18);
    std::cell::LazyCell::force(&*&raw const MMXAvailable_19);
    std::cell::LazyCell::force(&*&raw const IsV107_20);
    std::cell::LazyCell::force(&*&raw const CC95AlreadyRunning_26);
    std::cell::LazyCell::force(&*&raw const Options_7);
    std::cell::LazyCell::force(&*&raw const Ipx_8);
    std::cell::LazyCell::force(&*&raw const Kbd_9);
    std::cell::LazyCell::force(&*&raw const WWMouse_10);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_11);
    std::cell::LazyCell::force(&*&raw const VisiblePage_12);
    std::cell::LazyCell::force(&*&raw const HiddenPage_13);
    std::cell::LazyCell::force(&*&raw const SeenBuff_14);
    std::cell::LazyCell::force(&*&raw const HidPage_15);
    std::cell::LazyCell::force(&*&raw const ModeXBuff_16);
    std::cell::LazyCell::force(&*&raw const DDEServer_17);
    std::cell::LazyCell::force(&*&raw const ScreenWidth_21);
    std::cell::LazyCell::force(&*&raw const ScreenHeight_22);
    std::cell::LazyCell::force(&*&raw const MainWindow_23);
    std::cell::LazyCell::force(&*&raw const ReadyToQuit_24);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_25);
    std::cell::LazyCell::force(&*&raw const SoundOn_28);
    std::cell::LazyCell::force(&*&raw const MouseInstalled_29);
    std::cell::LazyCell::force(&*&raw const BreakoutAllowed_30);
    std::cell::LazyCell::force(&*&raw const SlowPalette_31);
    std::cell::LazyCell::force(&*&raw const AllowHardwareBlitFills_32);
    std::cell::LazyCell::force(&*&raw const WindowList_33);
    std::cell::LazyCell::force(&*&raw const Memory_Error_34);
    std::cell::LazyCell::force(&*&raw const Memory_Error_Exit_35);
    std::cell::LazyCell::force(&*&raw const GameToPlay_40);
    std::cell::LazyCell::force(&*&raw const WinTimer_102);
    std::cell::LazyCell::force(&*&raw const VideoBackBufferAllowed_103);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_27);
    std::cell::LazyCell::force(&*&raw const ProgEndCalled_104);
    std::cell::LazyCell::force(&*&raw const ProgramInstance_105);
}
