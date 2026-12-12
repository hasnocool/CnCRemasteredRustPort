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
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct INIClass {}
impl DefaultConstructibleUnsafe for INIClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub IsLibrary: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsLibrary).write(0_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardNews
            .postfix_inc();
        (*this).IsLibrary = 0;
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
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
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SetCalls).write(0_i32);
        (*this).SetCalls = 0;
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
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl DefaultConstructibleUnsafe for AllSurfacesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0_i32);
        (*this).SurfacesRestored = 0;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub AllowSolo: i32,
    pub IsBridge: i32,
    pub BridgeNet: IPXAddressClass,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u32);
        (&raw mut (*this).AllowSolo).write(0_i32);
        (&raw mut (*this).IsBridge).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BridgeNet);
        (*this).Type = GameEnum_GAME_NORMAL;
        (*this).AllowSolo = 0;
        (*this).IsBridge = 0;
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
pub struct SpecialClass {
    pub IsFromInstall: i32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFromInstall).write(0_i32);
        (*this).IsFromInstall = 0;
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
            }
        }
    }
}
pub static mut StubRecord_2: std::cell::LazyCell<StartupStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <StartupStubRecord>::default() });
pub static mut StubRamFreeValue_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubParseResult_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubDiskFreeValue_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubConfigAvailable_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubAudioResult_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubDDEGameInfo_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut StubVideoResults_45: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut StubVideoResultCount_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubVideoResultIndex_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubExePath_48: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut RedAlertINI_3: std::cell::LazyCell<[libc::c_char; 260]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 260] });
pub static mut NewConfig_4: std::cell::LazyCell<NewConfigType> =
    std::cell::LazyCell::new(|| unsafe { <NewConfigType>::default() });
pub static mut Session_5: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionClass = <SessionClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Special_6: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SpecialClass = <SpecialClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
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
pub static mut Keyboard_9: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub static mut BlackPalette_17: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DDEServer_18: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AllSurfaces_19: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut _ShapeBuffer_20: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScreenWidth_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ScreenHeight_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MainWindow_23: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ReadyToQuit_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut RunningAsDLL_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningFromEditor_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpawnedFromWChat_27: std::cell::LazyCell<bool> =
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
pub static mut BigShapeBufferStart_36: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TheaterShapeBufferStart_37: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut UseBigShapeBuffer_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut IsTheaterShape_39: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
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
pub struct StubINIEntry {
    pub Section: [libc::c_char; 64],
    pub Entry: [libc::c_char; 64],
    pub Value: [libc::c_char; 256],
}
impl Default for StubINIEntry {
    fn default() -> Self {
        unsafe {
            StubINIEntry {
                Section: [(0 as libc::c_char); 64],
                Entry: [(0 as libc::c_char); 64],
                Value: [(0 as libc::c_char); 256],
            }
        }
    }
}
pub static mut StubINITable_49: std::cell::LazyCell<[StubINIEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { [<StubINIEntry>::default(); 64] });
pub static mut StubINICount_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn stub_copy_0(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut size: u32) {
    let mut i: u32 = 0_u32;
    if ((size) == (0_u32)) {
        return;
    }
    i = 0_u32;
    'loop_: while (((i).wrapping_add(1_u32)) < (size)) {
        'for_body: {
            (*dst.offset((i) as isize)) = (if !(src).is_null() {
                ((*src.offset((i) as isize)) as i32)
            } else {
                0
            } as libc::c_char);
            if (!(src).is_null()) && (((*src.offset((i) as isize)) as i32) == (0)) {
                return;
            }
        }
        i.postfix_inc();
    }
    (*dst.offset(((size).wrapping_sub(1_u32)) as isize)) = (0 as libc::c_char);
}
pub unsafe fn Stub_INI_Clear_51() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)) = 0;
}
pub unsafe fn Stub_INI_Set_52(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut value: *const libc::c_char,
) {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50))) {
        'for_body: {
            if ((libc::strcmp(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))[(i) as usize]
                    .Section
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
                && ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                        [(i) as usize]
                        .Entry
                        .as_mut_ptr())
                    .cast_const(),
                    entry,
                )) == (0))
            {
                (unsafe {
                    let _dst: *mut libc::c_char =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                            [(i) as usize]
                            .Value
                            .as_mut_ptr();
                    let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
                    stub_copy_0(_dst, value, _size)
                });
                return;
            }
        }
        i.postfix_inc();
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)) < (64)) {
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)) as usize]
                    .Section
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
            stub_copy_0(_dst, section, _size)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)) as usize]
                    .Entry
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
            stub_copy_0(_dst, entry, _size)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)) as usize]
                    .Value
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
            stub_copy_0(_dst, value, _size)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50)).postfix_inc();
    }
}
pub unsafe fn stub_ini_find_53(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
) -> *const libc::c_char {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_50))) {
        'for_body: {
            if ((libc::strcmp(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))[(i) as usize]
                    .Section
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
                && ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                        [(i) as usize]
                        .Entry
                        .as_mut_ptr())
                    .cast_const(),
                    entry,
                )) == (0))
            {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINITable_49))
                    [(i) as usize]
                    .Value
                    .as_mut_ptr())
                .cast_const();
            }
        }
        i.postfix_inc();
    }
    return std::ptr::null();
}
pub unsafe fn Stub_SetVideoResults_54(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_46)) =
        if ((count) < (8)) { count } else { 8 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_47)) = 0;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_46)))
    {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResults_45))[(i) as usize] =
                (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_Reset_55() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            as *mut StartupStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<StartupStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            as *mut StartupStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRamFreeValue_40)) = 20000000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubParseResult_41)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDiskFreeValue_42)) = 20000000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubConfigAvailable_1)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAudioResult_43)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDDEGameInfo_44)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_47)) = 0;
    (unsafe {
        strcpy_56(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_48)).as_mut_ptr(),
            c"C:\\REDALERT.EXE".as_ptr(),
        )
    });
    (unsafe { Stub_INI_Clear_51() });
}
pub unsafe fn Memory_Error_Handler_57() {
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
impl INIClass {
    pub unsafe fn Load_2(this: *mut Self, file: *mut RawFileClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .IniLoads
            .postfix_inc();
        return true;
    }
}
impl INIClass {
    pub unsafe fn Load_3(this: *mut Self, file: *mut FileClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .IniLoads
            .postfix_inc();
        return true;
    }
}
impl INIClass {
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut value: *const libc::c_char = (unsafe { stub_ini_find_53(section, entry) });
        if (value).is_null() {
            return defvalue;
        }
        return ((libc::strcmp(value, c"true".as_ptr())) == (0))
            || ((libc::strcmp(value, c"1".as_ptr())) == (0));
    }
}
impl INIClass {
    pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut value: *const libc::c_char = (unsafe { stub_ini_find_53(section, entry) });
        if (value).is_null() {
            return defvalue;
        }
        return (unsafe { atoi_58(value) });
    }
}
impl INIClass {
    pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: u32,
    ) -> bool {
        let mut value: *const libc::c_char = (unsafe { stub_ini_find_53(section, entry) });
        if (value).is_null() {
            if (!(buffer).is_null()) && (size != 0) {
                (unsafe {
                    stub_copy_0(
                        buffer,
                        if !(defvalue).is_null() {
                            defvalue
                        } else {
                            c"".as_ptr()
                        },
                        size,
                    )
                });
            }
            return false;
        }
        if (!(buffer).is_null()) && (size != 0) {
            (unsafe { stub_copy_0(buffer, value, size) });
        }
        return true;
    }
}
impl INIClass {
    pub unsafe fn Put_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .IniPutBools
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2)).LastPutBoolValue =
            if value { 1 } else { 0 };
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                    .LastPutBoolSection
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
            stub_copy_0(_dst, section, _size)
        });
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
                    .LastPutBoolEntry
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
            stub_copy_0(_dst, entry, _size)
        });
        (unsafe {
            Stub_INI_Set_52(
                section,
                entry,
                if value {
                    c"true".as_ptr()
                } else {
                    c"false".as_ptr()
                },
            )
        });
    }
}
impl INIClass {
    pub unsafe fn Save_8(this: *mut Self, file: *mut RawFileClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .IniSaves
            .postfix_inc();
        return true;
    }
}
impl INIClass {
    pub unsafe fn Save_9(this: *mut Self, file: *mut FileClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .IniSaves
            .postfix_inc();
        return true;
    }
}
impl KeyboardClass {
    pub unsafe fn Get(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardGets
            .postfix_inc();
        return 0;
    }
}
impl KeyboardClass {
    pub unsafe fn Check(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .KeyboardChecks
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) = 0;
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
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
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDDEGameInfo_44));
    }
}
impl MFCD {
    pub unsafe fn Free_All() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
            .MFCDFreeAllCalls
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRamFreeValue_40));
}
pub unsafe fn Parse_Command_Line_60(mut argc: i32, mut argv: *mut *mut libc::c_char) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ParseCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubParseResult_41));
}
pub unsafe fn Disk_Space_Available_61() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .DiskCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDiskFreeValue_42));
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubAudioResult_43));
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
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_47))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultCount_46)))
    {
        let mut result: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResults_45))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_47)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVideoResultIndex_47)).postfix_inc();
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
    file: *mut FileClass,
    mut config: *mut NewConfigType,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .ConfigReadCalls
        .postfix_inc();
    return true;
}
pub unsafe fn Main_Game_67(mut argc: i32, mut argv: *mut *mut libc::c_char) {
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
pub unsafe fn Check_From_WChat_68(mut file: *mut libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .CheckWChatCalls
        .postfix_inc();
}
pub unsafe fn GlyphX_Debug_Print_69(mut text: *const libc::c_char) {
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
pub unsafe fn Sound_End_70() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .SoundEndCalls
        .postfix_inc();
}
pub unsafe fn Free_Heaps_71() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .FreeHeapsCalls
        .postfix_inc();
}
pub unsafe fn DLL_Shutdown_72() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_2))
        .DLLShutdownCalls
        .postfix_inc();
}
pub unsafe fn Free_73(mut ptr: *mut ::libc::c_void) {
    libcc2rs::free_unsafe(ptr);
}
pub unsafe fn MessageBox_74(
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
    return 1;
}
pub unsafe fn PostMessage_75(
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
pub unsafe fn GetModuleFileName_76(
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
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_48)).as_mut_ptr())
                .cast_const(),
            _size,
        )
    });
    if (!(buffer).is_null()) && (size != 0) {
        (unsafe {
            stub_copy_0(
                buffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubExePath_48)).as_mut_ptr())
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
pub unsafe fn getch_77() -> i32 {
    return 0;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub static mut ProgramInstance_79: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut VideoBackBufferAllowed_80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut ProgEndCalled_81: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn DllMain_82(
    mut instance: *mut ::libc::c_void,
    mut fdwReason: u32,
    mut lpvReserved: *mut ::libc::c_void,
) -> i32 {
    lpvReserved;
    'switch: {
        match { fdwReason } {
            __v if __v == 1_u32 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_79)) = instance;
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
                (unsafe { MFCD::Free_All() });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_36))
                    .is_null()
                {
                    (unsafe {
                        Free_73(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BigShapeBufferStart_36,
                            )) as *mut ::libc::c_void),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_36)) =
                        std::ptr::null_mut();
                }
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_37))
                    .is_null()
                {
                    (unsafe {
                        Free_73(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TheaterShapeBufferStart_37,
                            )) as *mut ::libc::c_void),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_37)) =
                        std::ptr::null_mut();
                }
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_20)).is_null() {
                    {
                        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_20));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<u8>(),
                            )))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_20)) =
                        std::ptr::null_mut();
                }
                (unsafe { DLL_Shutdown_72() });
                (unsafe { Free_Heaps_71() });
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
pub unsafe fn DLL_Startup_83(mut command_line_in: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) = true;
    let mut command_show: i32 = 0;
    let mut instance: *mut ::libc::c_void =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_79));
    let mut command_line: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    (unsafe { strcpy_56(command_line.as_mut_ptr(), command_line_in) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpawnedFromWChat_27)) = false;
    if ((unsafe { Ram_Free_59(0) }) < (7000000)) {
        (unsafe { libc::printf(c"Insufficient RAM available.\n".as_ptr() as *const libc::c_char) });
        return (1);
    }
    if (!((libc::strstr(command_line.as_mut_ptr(), c"f:\\projects\\c&c0".as_ptr())).is_null()))
        || (!((libc::strstr(command_line.as_mut_ptr(), c"F:\\PROJECTS\\C&C0".as_ptr())).is_null()))
    {
        (unsafe {
            MessageBox_74(
                std::ptr::null_mut(),
                c"Playing off of the network is not allowed.".as_ptr(),
                c"Red Alert".as_ptr(),
                (((0) | (16)) as u32),
            )
        });
        return (1);
    }
    let mut argc: i32 = 0_i32;
    let mut command_scan: u32 = 0_u32;
    let mut command_char: libc::c_char = (0 as libc::c_char);
    let mut argv: [*mut libc::c_char; 20] = [std::ptr::null_mut(); 20];
    let mut path_to_exe: [libc::c_char; 132] = [(0 as libc::c_char); 132];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgramInstance_79)) = instance;
    (unsafe {
        GetModuleFileName_76(
            instance,
            (&mut path_to_exe[(0) as usize] as *mut libc::c_char),
            132_u32,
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
        let mut red_alert_file_path: *mut libc::c_char = std::ptr::null_mut();
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningFromEditor_26)) {
            red_alert_file_path =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RedAlertINI_3)).as_mut_ptr();
        } else {
            red_alert_file_path = (c"REDALERT.INI".as_ptr()).cast_mut();
        }
        object_unsafe!(
            cfile,
            RawFileClass::construct_1((red_alert_file_path).cast_const())
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9)) = {
            let __p: *mut KeyboardClass = Box::leak(Box::new(<KeyboardClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (unsafe { Check_Use_Compressed_Shapes_65() });
        if ((unsafe { Disk_Space_Available_61() }) < (8388608)) {}
        if (unsafe { RawFileClass::Is_Available(&raw mut cfile) }) {
            (unsafe {
                Read_Private_Config_Struct_66(
                    &mut cfile,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut NewConfig_4))
                        as *mut NewConfigType),
                )
            });
            (unsafe { Read_Setup_Options_84((&mut cfile as *mut RawFileClass)) });
            (unsafe {
                Create_Main_Window_62(
                    instance,
                    command_show,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundOn_28)) = (unsafe {
                Audio_Init_63(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                    16,
                    false,
                    ((11025) * (2)),
                    0,
                )
            });
            let mut video_success: i32 = 0;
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
                (unsafe {
                    MessageBox_74(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                        c"Error - Unable to set the video mode.".as_ptr(),
                        c"Red Alert".as_ptr(),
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
                return (1);
            }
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) = 3072;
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
                        3072,
                        3072,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_15)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                            as *mut GraphicBufferClass),
                        0,
                        40,
                        3072,
                        3072,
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
                        3072,
                        3072,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_15)),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                            as *mut GraphicBufferClass),
                        0,
                        0,
                        3072,
                        3072,
                    )
                });
            }
            (unsafe {
                OptionsClass::Adjust_Variables_For_Resolution(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_7)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_34)) =
                (Some(Memory_Error_Handler_57));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                [(0) as usize] = (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(5) as usize]
                [(0) as usize] = (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(5) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
                )
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningFromEditor_26)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)) = {
                    let __p: *mut WWMouseClass = Box::leak(Box::new(<WWMouseClass>::zero_init()));
                    WWMouseClass::construct_1(
                        __p,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14))
                            as *mut GraphicBufferClass),
                        48,
                        48,
                    );
                    __p
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseInstalled_29)) = 1;
            }
            object_unsafe!(ini, INIClass);
            (unsafe { INIClass::Load_2(&raw mut ini, &mut cfile) });
            if ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall != 0))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_5)).Type as i32)
                    != (GameEnum_GAME_TEN as i32)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_5)).Type as i32)
                    != (GameEnum_GAME_MPATH as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall = ((unsafe {
                    INIClass::Get_Bool(&raw mut ini, c"Intro".as_ptr(), c"PlayIntro".as_ptr(), true)
                })
                    as i32);
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SlowPalette_31)) = (unsafe {
                INIClass::Get_Bool(
                    &raw mut ini,
                    c"Options".as_ptr(),
                    c"SlowPalette".as_ptr(),
                    false,
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BreakoutAllowed_30)) = true;
                (unsafe {
                    INIClass::Put_Bool(
                        &raw mut ini,
                        c"Intro".as_ptr(),
                        c"PlayIntro".as_ptr(),
                        false,
                    )
                });
                (unsafe { INIClass::Save_8(&raw mut ini, &mut cfile) });
            }
            if (unsafe {
                DDEServerClass::Get_MPlayer_Game_Info(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_18)),
                )
            }) {
                (unsafe { Check_From_WChat_68(std::ptr::null_mut()) });
            } else {
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)).IsFromInstall != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BreakoutAllowed_30)) = true;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_Exit_35)) =
                Some(Print_Error_End_Exit_85);
            (unsafe { Main_Game_67(argc, argv.as_mut_ptr()) });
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
                Some(Print_Error_Exit_86);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) = 1;
            (unsafe {
                PostMessage_75(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
                    2_u32,
                    0_u32,
                    0_i64,
                )
            });
            let mut __do_while = true;
            'loop_: while __do_while
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) == (1))
            {
                __do_while = false;
                (unsafe {
                    KeyboardClass::Check(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))),
                    )
                });
            }
            return (0);
        } else {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningFromEditor_26)) {
                libc::puts(c"Run SETUP program first.\n".as_ptr());
                (unsafe {
                    KeyboardClass::Get(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))),
                    )
                });
            }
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
    }
    return (0);
}
pub unsafe fn InitDDraw_87() -> bool {
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
            std::ptr::null_mut(),
            0,
            (((GBCEnum_GBC_VISIBLE as i32) | (GBCEnum_GBC_VIDEOMEM as i32)) as GBCEnum),
        )
    });
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_21)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)),
            std::ptr::null_mut(),
            0,
            (GBCEnum_GBC_VIDEOMEM as GBCEnum),
        )
    });
    (unsafe {
        GraphicBufferClass::Attach_DD_Surface(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                as *mut GraphicBufferClass),
        )
    });
    (unsafe {
        GraphicBufferClass::Attach(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_14)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_12))
                as *mut GraphicBufferClass),
            0,
            0,
            3072,
            3072,
        )
    });
    (unsafe {
        GraphicBufferClass::Attach(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_15)),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_13))
                as *mut GraphicBufferClass),
            0,
            0,
            3072,
            3072,
        )
    });
    return true;
}
pub unsafe fn Prog_End_88(mut why: *const libc::c_char, mut fatal: bool) {
    (unsafe { GlyphX_Debug_Print_69(c"Prog_End()".as_ptr()) });
    if !(why).is_null() {
        (unsafe { GlyphX_Debug_Print_69(why) });
    }
    if fatal {
        (*(std::ptr::null_mut())) = 0;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_5)).Type as i32)
        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        return;
    }
    (unsafe { Sound_End_70() });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_10)) = std::ptr::null_mut();
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_11)) = std::ptr::null_mut();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgEndCalled_81)) = true;
}
pub unsafe fn Print_Error_End_Exit_85(mut string: *mut libc::c_char) {
    (unsafe { Prog_End_88((string).cast_const(), true) });
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (string)) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
        libcc2rs::cpp2rust_exit(1);
    }
}
pub unsafe fn Print_Error_Exit_86(mut string: *mut libc::c_char) {
    (unsafe { GlyphX_Debug_Print_69((string).cast_const()) });
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (string)) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
        libcc2rs::cpp2rust_exit(1);
    }
}
pub unsafe fn Emergency_Exit_89(mut code: i32) {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_25)) {
        return;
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
    (unsafe {
        PaletteClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_17)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_Exit_35)) =
        Some(Print_Error_Exit_86);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) = 3;
    (unsafe {
        PostMessage_75(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_23)),
            2_u32,
            0_u32,
            0_i64,
        )
    });
    let mut __do_while = true;
    'loop_: while __do_while
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadyToQuit_24)) == (3))
    {
        __do_while = false;
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))),
            )
        });
    }
    libcc2rs::cpp2rust_exit(code);
}
pub unsafe fn Read_Setup_Options_84(mut config_file: *mut RawFileClass) {
    if (unsafe { RawFileClass::Is_Available(&raw mut (*config_file)) }) {
        object_unsafe!(ini, INIClass);
        (unsafe { INIClass::Load_2(&raw mut ini, &mut (*config_file)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VideoBackBufferAllowed_80)) = (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                c"Options".as_ptr(),
                c"VideoBackBuffer".as_ptr(),
                true,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowHardwareBlitFills_32)) = (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                c"Options".as_ptr(),
                c"HardwareFills".as_ptr(),
                true,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenHeight_22)) = if (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                c"Options".as_ptr(),
                c"Resolution".as_ptr(),
                false,
            )
        }) {
            3072
        } else {
            3072
        };
        let mut socket: i32 = (unsafe {
            INIClass::Get_Int(&raw mut ini, c"Options".as_ptr(), c"Socket".as_ptr(), 0)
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
        let mut netptr: *mut libc::c_char = netbuf.as_mut_ptr();
        let mut found: bool = (unsafe {
            let _buffer: *mut libc::c_char = netbuf.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 512]>() as u32);
            INIClass::Get_String(
                &raw mut ini,
                c"Options".as_ptr(),
                c"DestNet".as_ptr(),
                std::ptr::null(),
                _buffer,
                _size,
            )
        });
        if ((found) && (!((netptr).is_null())))
            && (libc::strlen((netbuf.as_mut_ptr()).cast_const()) != 0)
        {
            let mut net: [u8; 4] = <[u8; 4]>::default();
            let mut node: [u8; 6] = <[u8; 6]>::default();
            let mut i: i32 = 0;
            let mut p: *mut libc::c_char =
                (unsafe { strtok_90(netbuf.as_mut_ptr(), c".".as_ptr()) });
            let mut x: i32 = 0_i32;
            'loop_: while !((p).is_null()) {
                (unsafe {
                    sscanf_91(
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
                p = (unsafe { strtok_90(std::ptr::null_mut(), c".".as_ptr()) });
            }
            if ((i) >= (4)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_5)).IsBridge = 1;
                {
                    let mut __tmp_1 = { (node.as_mut_ptr() as *mut ::libc::c_void) };
                    let byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 255 as u8;
                    }
                    __tmp_1
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_5)).BridgeNet = {
                    let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                    IPXAddressClass::construct_1(&raw mut __v, net.as_mut_ptr(), node.as_mut_ptr());
                    __v
                };
            }
        }
    }
}
pub unsafe fn Get_OS_Version_92() {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubRecord_2);
    std::cell::LazyCell::force(&*&raw const StubRamFreeValue_40);
    std::cell::LazyCell::force(&*&raw const StubParseResult_41);
    std::cell::LazyCell::force(&*&raw const StubDiskFreeValue_42);
    std::cell::LazyCell::force(&*&raw const StubConfigAvailable_1);
    std::cell::LazyCell::force(&*&raw const StubAudioResult_43);
    std::cell::LazyCell::force(&*&raw const StubDDEGameInfo_44);
    std::cell::LazyCell::force(&*&raw const StubVideoResults_45);
    std::cell::LazyCell::force(&*&raw const StubVideoResultCount_46);
    std::cell::LazyCell::force(&*&raw const StubVideoResultIndex_47);
    std::cell::LazyCell::force(&*&raw const StubExePath_48);
    std::cell::LazyCell::force(&*&raw const RedAlertINI_3);
    std::cell::LazyCell::force(&*&raw const NewConfig_4);
    std::cell::LazyCell::force(&*&raw const Session_5);
    std::cell::LazyCell::force(&*&raw const Special_6);
    std::cell::LazyCell::force(&*&raw const Options_7);
    std::cell::LazyCell::force(&*&raw const Ipx_8);
    std::cell::LazyCell::force(&*&raw const Keyboard_9);
    std::cell::LazyCell::force(&*&raw const WWMouse_10);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_11);
    std::cell::LazyCell::force(&*&raw const VisiblePage_12);
    std::cell::LazyCell::force(&*&raw const HiddenPage_13);
    std::cell::LazyCell::force(&*&raw const SeenBuff_14);
    std::cell::LazyCell::force(&*&raw const HidPage_15);
    std::cell::LazyCell::force(&*&raw const ModeXBuff_16);
    std::cell::LazyCell::force(&*&raw const BlackPalette_17);
    std::cell::LazyCell::force(&*&raw const DDEServer_18);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_19);
    std::cell::LazyCell::force(&*&raw const _ShapeBuffer_20);
    std::cell::LazyCell::force(&*&raw const ScreenWidth_21);
    std::cell::LazyCell::force(&*&raw const ScreenHeight_22);
    std::cell::LazyCell::force(&*&raw const MainWindow_23);
    std::cell::LazyCell::force(&*&raw const ReadyToQuit_24);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_25);
    std::cell::LazyCell::force(&*&raw const RunningFromEditor_26);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_27);
    std::cell::LazyCell::force(&*&raw const SoundOn_28);
    std::cell::LazyCell::force(&*&raw const MouseInstalled_29);
    std::cell::LazyCell::force(&*&raw const BreakoutAllowed_30);
    std::cell::LazyCell::force(&*&raw const SlowPalette_31);
    std::cell::LazyCell::force(&*&raw const AllowHardwareBlitFills_32);
    std::cell::LazyCell::force(&*&raw const WindowList_33);
    std::cell::LazyCell::force(&*&raw const Memory_Error_34);
    std::cell::LazyCell::force(&*&raw const Memory_Error_Exit_35);
    std::cell::LazyCell::force(&*&raw const BigShapeBufferStart_36);
    std::cell::LazyCell::force(&*&raw const TheaterShapeBufferStart_37);
    std::cell::LazyCell::force(&*&raw const UseBigShapeBuffer_38);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_39);
    std::cell::LazyCell::force(&*&raw const StubINITable_49);
    std::cell::LazyCell::force(&*&raw const StubINICount_50);
    std::cell::LazyCell::force(&*&raw const ProgramInstance_79);
    std::cell::LazyCell::force(&*&raw const VideoBackBufferAllowed_80);
    std::cell::LazyCell::force(&*&raw const ProgEndCalled_81);
}
