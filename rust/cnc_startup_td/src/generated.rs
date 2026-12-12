use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (net as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_3 = { (node as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_2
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
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct FileClass {
    pub FileName: [c_char; 260],
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    pub FileName: [c_char; 260],
    pub Available: i32,
}
impl RawFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Available).write(0_i32);
        (unsafe {
            let _dst: *mut c_char = (*this).FileName.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 260]>() as u32);
            stub_copy_0(_dst, filename, _size)
        });
        (*this).Available =
            if (*StubConfigAvailable_1_get_mut()) {
                1
            } else {
                0
            };
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*this).Available) != (0));
    }
pub unsafe fn Size(this: *mut Self) -> i32 {
        (*StubRecord_2_get_mut())
            .RawSizeCalls
            .postfix_inc();
        return ((*StubRawLen_53_get_mut()) + (1));
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        (*StubRecord_2_get_mut())
            .RawReadCalls
            .postfix_inc();
        (*StubRecord_2_get_mut()).RawReadLastLen =
            (size as i32);
        let mut n: i32 =
            if ((size) < (*StubRawLen_53_get_mut())) {
                size
            } else {
                (*StubRawLen_53_get_mut())
            };
        if (!(buffer).is_null()) && ((size) > (0)) {
            {
                let mut byte_0 = buffer as *mut u8;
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
                        ((*StubRawData_52_get_mut())
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_6,
                    )
                }
                buffer
            };
        }
        return n;
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        (*StubRecord_2_get_mut())
            .RawWriteCalls
            .postfix_inc();
        (*StubRecord_2_get_mut()).RawWriteLastLen =
            (size as i32);
        let mut n: i32 = if ((size) < (511)) { size } else { 511 };
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buffer,
                        ((*StubRecord_2_get_mut())
                            .RawWriteLastText
                            .as_mut_ptr() as *mut c_void),
                        __tmp_7,
                    )
                }
                ((*StubRecord_2_get_mut())
                    .RawWriteLastText
                    .as_mut_ptr() as *mut c_void)
            };
        }
        (*StubRecord_2_get_mut()).RawWriteLastText
            [(n) as usize] = ('\0' as c_char);
        return size;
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
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WinTimerClass {
    pub Freq: i32,
    pub Partial: i32,
}
impl WinTimerClass {
pub unsafe fn construct_1(this: *mut Self, mut freq: i32, mut partial: i32) {
        (&raw mut (*this).Freq).write(0_i32);
        (&raw mut (*this).Partial).write(0_i32);
        (*StubRecord_2_get_mut())
            .TimerNews
            .postfix_inc();
        (*this).Freq = freq;
        (*this).Partial = partial;
    }
pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> i32 {
        return 0;
    }
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Flags: i32,
    pub InitCalls: i32,
    pub AttachCalls: i32,
    pub ClearCalls: i32,
    pub BlitCalls: i32,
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
        (*StubRecord_2_get_mut())
            .MouseNews
            .postfix_inc();
        (*this).X = x;
        (*this).Y = y;
    }
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXClass {
    pub Active: i32,
    pub Socket: i32,
    pub SetSocketCalls: i32,
}
impl Default for IPXClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DDEServerClass {}
impl Default for DDEServerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DDEServerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsFromInstall: i32,
    pub IsFromWChat: i32,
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
pub struct OptionsClass {
    pub GameSpeed: i32,
    pub AdjustCalls: i32,
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();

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
#[derive(Copy, Clone)]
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
    pub LastGlyphX: [c_char; 128],
    pub MainGameArgv0: [c_char; 256],
    pub ExePathCopy: [c_char; 256],
    pub LastPutBoolSection: [c_char; 64],
    pub LastPutBoolEntry: [c_char; 64],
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
    pub RawWriteLastText: [c_char; 512],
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
    pub LastFindWindowClass: [c_char; 64],
    pub LastFindWindowName: [c_char; 64],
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
                LastGlyphX: [(0 as c_char); 128],
                MainGameArgv0: [(0 as c_char); 256],
                ExePathCopy: [(0 as c_char); 256],
                LastPutBoolSection: [(0 as c_char); 64],
                LastPutBoolEntry: [(0 as c_char); 64],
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
                RawWriteLastText: [(0 as c_char); 512],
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
                LastFindWindowClass: [(0 as c_char); 64],
                LastFindWindowName: [(0 as c_char); 64],
                QuitAfter: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRecord_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRecord_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRecord_2_SyncCell<T> {}
unsafe impl<T> Send for StubRecord_2_SyncCell<T> {}

unsafe fn __static_init_StubRecord_2() -> StubRecord_2_SyncCell<StartupStubRecord> {
    StubRecord_2_SyncCell(unsafe {  <StartupStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static StubRecord_2: std::sync::OnceLock<StubRecord_2_SyncCell<StartupStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_2_get() -> &'static StartupStubRecord {
    &StubRecord_2.get_or_init(|| unsafe { __static_init_StubRecord_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_2_get_mut() -> &'static mut StartupStubRecord {
    let cell = StubRecord_2.get_or_init(|| unsafe { __static_init_StubRecord_2() });
    &mut (*(cell as *const StubRecord_2_SyncCell<StartupStubRecord> as *mut StubRecord_2_SyncCell<StartupStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRamFreeValue_41_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRamFreeValue_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRamFreeValue_41_SyncCell<T> {}
unsafe impl<T> Send for StubRamFreeValue_41_SyncCell<T> {}

unsafe fn __static_init_StubRamFreeValue_41() -> StubRamFreeValue_41_SyncCell<i32> {
    StubRamFreeValue_41_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubRamFreeValue_41: std::sync::OnceLock<StubRamFreeValue_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRamFreeValue_41_get() -> &'static i32 {
    &StubRamFreeValue_41.get_or_init(|| unsafe { __static_init_StubRamFreeValue_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRamFreeValue_41_get_mut() -> &'static mut i32 {
    let cell = StubRamFreeValue_41.get_or_init(|| unsafe { __static_init_StubRamFreeValue_41() });
    &mut (*(cell as *const StubRamFreeValue_41_SyncCell<i32> as *mut StubRamFreeValue_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubParseResult_42_SyncCell<T>(T);
impl<T> std::ops::Deref for StubParseResult_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubParseResult_42_SyncCell<T> {}
unsafe impl<T> Send for StubParseResult_42_SyncCell<T> {}

unsafe fn __static_init_StubParseResult_42() -> StubParseResult_42_SyncCell<bool> {
    StubParseResult_42_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static StubParseResult_42: std::sync::OnceLock<StubParseResult_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubParseResult_42_get() -> &'static bool {
    &StubParseResult_42.get_or_init(|| unsafe { __static_init_StubParseResult_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubParseResult_42_get_mut() -> &'static mut bool {
    let cell = StubParseResult_42.get_or_init(|| unsafe { __static_init_StubParseResult_42() });
    &mut (*(cell as *const StubParseResult_42_SyncCell<bool> as *mut StubParseResult_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDiskFreeValue_43_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDiskFreeValue_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDiskFreeValue_43_SyncCell<T> {}
unsafe impl<T> Send for StubDiskFreeValue_43_SyncCell<T> {}

unsafe fn __static_init_StubDiskFreeValue_43() -> StubDiskFreeValue_43_SyncCell<i32> {
    StubDiskFreeValue_43_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubDiskFreeValue_43: std::sync::OnceLock<StubDiskFreeValue_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDiskFreeValue_43_get() -> &'static i32 {
    &StubDiskFreeValue_43.get_or_init(|| unsafe { __static_init_StubDiskFreeValue_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDiskFreeValue_43_get_mut() -> &'static mut i32 {
    let cell = StubDiskFreeValue_43.get_or_init(|| unsafe { __static_init_StubDiskFreeValue_43() });
    &mut (*(cell as *const StubDiskFreeValue_43_SyncCell<i32> as *mut StubDiskFreeValue_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubConfigAvailable_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StubConfigAvailable_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubConfigAvailable_1_SyncCell<T> {}
unsafe impl<T> Send for StubConfigAvailable_1_SyncCell<T> {}

unsafe fn __static_init_StubConfigAvailable_1() -> StubConfigAvailable_1_SyncCell<bool> {
    StubConfigAvailable_1_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static StubConfigAvailable_1: std::sync::OnceLock<StubConfigAvailable_1_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubConfigAvailable_1_get() -> &'static bool {
    &StubConfigAvailable_1.get_or_init(|| unsafe { __static_init_StubConfigAvailable_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubConfigAvailable_1_get_mut() -> &'static mut bool {
    let cell = StubConfigAvailable_1.get_or_init(|| unsafe { __static_init_StubConfigAvailable_1() });
    &mut (*(cell as *const StubConfigAvailable_1_SyncCell<bool> as *mut StubConfigAvailable_1_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubAudioResult_44_SyncCell<T>(T);
impl<T> std::ops::Deref for StubAudioResult_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubAudioResult_44_SyncCell<T> {}
unsafe impl<T> Send for StubAudioResult_44_SyncCell<T> {}

unsafe fn __static_init_StubAudioResult_44() -> StubAudioResult_44_SyncCell<bool> {
    StubAudioResult_44_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static StubAudioResult_44: std::sync::OnceLock<StubAudioResult_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubAudioResult_44_get() -> &'static bool {
    &StubAudioResult_44.get_or_init(|| unsafe { __static_init_StubAudioResult_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubAudioResult_44_get_mut() -> &'static mut bool {
    let cell = StubAudioResult_44.get_or_init(|| unsafe { __static_init_StubAudioResult_44() });
    &mut (*(cell as *const StubAudioResult_44_SyncCell<bool> as *mut StubAudioResult_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDDEGameInfo_45_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDDEGameInfo_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDDEGameInfo_45_SyncCell<T> {}
unsafe impl<T> Send for StubDDEGameInfo_45_SyncCell<T> {}

unsafe fn __static_init_StubDDEGameInfo_45() -> StubDDEGameInfo_45_SyncCell<bool> {
    StubDDEGameInfo_45_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static StubDDEGameInfo_45: std::sync::OnceLock<StubDDEGameInfo_45_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDDEGameInfo_45_get() -> &'static bool {
    &StubDDEGameInfo_45.get_or_init(|| unsafe { __static_init_StubDDEGameInfo_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDDEGameInfo_45_get_mut() -> &'static mut bool {
    let cell = StubDDEGameInfo_45.get_or_init(|| unsafe { __static_init_StubDDEGameInfo_45() });
    &mut (*(cell as *const StubDDEGameInfo_45_SyncCell<bool> as *mut StubDDEGameInfo_45_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResults_46_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResults_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResults_46_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResults_46_SyncCell<T> {}

unsafe fn __static_init_StubVideoResults_46() -> StubVideoResults_46_SyncCell<[i32; 8]> {
    StubVideoResults_46_SyncCell(unsafe {  [0_i32; 8]
    })
}

/// The static, initialised exactly once.
pub static StubVideoResults_46: std::sync::OnceLock<StubVideoResults_46_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResults_46_get() -> &'static [i32; 8] {
    &StubVideoResults_46.get_or_init(|| unsafe { __static_init_StubVideoResults_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResults_46_get_mut() -> &'static mut [i32; 8] {
    let cell = StubVideoResults_46.get_or_init(|| unsafe { __static_init_StubVideoResults_46() });
    &mut (*(cell as *const StubVideoResults_46_SyncCell<[i32; 8]> as *mut StubVideoResults_46_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResultCount_47_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResultCount_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResultCount_47_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResultCount_47_SyncCell<T> {}

unsafe fn __static_init_StubVideoResultCount_47() -> StubVideoResultCount_47_SyncCell<i32> {
    StubVideoResultCount_47_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubVideoResultCount_47: std::sync::OnceLock<StubVideoResultCount_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultCount_47_get() -> &'static i32 {
    &StubVideoResultCount_47.get_or_init(|| unsafe { __static_init_StubVideoResultCount_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultCount_47_get_mut() -> &'static mut i32 {
    let cell = StubVideoResultCount_47.get_or_init(|| unsafe { __static_init_StubVideoResultCount_47() });
    &mut (*(cell as *const StubVideoResultCount_47_SyncCell<i32> as *mut StubVideoResultCount_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResultIndex_48_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResultIndex_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResultIndex_48_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResultIndex_48_SyncCell<T> {}

unsafe fn __static_init_StubVideoResultIndex_48() -> StubVideoResultIndex_48_SyncCell<i32> {
    StubVideoResultIndex_48_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubVideoResultIndex_48: std::sync::OnceLock<StubVideoResultIndex_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultIndex_48_get() -> &'static i32 {
    &StubVideoResultIndex_48.get_or_init(|| unsafe { __static_init_StubVideoResultIndex_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultIndex_48_get_mut() -> &'static mut i32 {
    let cell = StubVideoResultIndex_48.get_or_init(|| unsafe { __static_init_StubVideoResultIndex_48() });
    &mut (*(cell as *const StubVideoResultIndex_48_SyncCell<i32> as *mut StubVideoResultIndex_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExePath_49_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExePath_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExePath_49_SyncCell<T> {}
unsafe impl<T> Send for StubExePath_49_SyncCell<T> {}

unsafe fn __static_init_StubExePath_49() -> StubExePath_49_SyncCell<[c_char; 256]> {
    StubExePath_49_SyncCell(unsafe {  [(0 as c_char); 256]
    })
}

/// The static, initialised exactly once.
pub static StubExePath_49: std::sync::OnceLock<StubExePath_49_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExePath_49_get() -> &'static [c_char; 256] {
    &StubExePath_49.get_or_init(|| unsafe { __static_init_StubExePath_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExePath_49_get_mut() -> &'static mut [c_char; 256] {
    let cell = StubExePath_49.get_or_init(|| unsafe { __static_init_StubExePath_49() });
    &mut (*(cell as *const StubExePath_49_SyncCell<[c_char; 256]> as *mut StubExePath_49_SyncCell<[c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMMXResult_50_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMMXResult_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMMXResult_50_SyncCell<T> {}
unsafe impl<T> Send for StubMMXResult_50_SyncCell<T> {}

unsafe fn __static_init_StubMMXResult_50() -> StubMMXResult_50_SyncCell<bool> {
    StubMMXResult_50_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static StubMMXResult_50: std::sync::OnceLock<StubMMXResult_50_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMMXResult_50_get() -> &'static bool {
    &StubMMXResult_50.get_or_init(|| unsafe { __static_init_StubMMXResult_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMMXResult_50_get_mut() -> &'static mut bool {
    let cell = StubMMXResult_50.get_or_init(|| unsafe { __static_init_StubMMXResult_50() });
    &mut (*(cell as *const StubMMXResult_50_SyncCell<bool> as *mut StubMMXResult_50_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFindWindowResult_51_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFindWindowResult_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFindWindowResult_51_SyncCell<T> {}
unsafe impl<T> Send for StubFindWindowResult_51_SyncCell<T> {}

unsafe fn __static_init_StubFindWindowResult_51() -> StubFindWindowResult_51_SyncCell<*mut c_void> {
    StubFindWindowResult_51_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static StubFindWindowResult_51: std::sync::OnceLock<StubFindWindowResult_51_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFindWindowResult_51_get() -> &'static *mut c_void {
    &StubFindWindowResult_51.get_or_init(|| unsafe { __static_init_StubFindWindowResult_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFindWindowResult_51_get_mut() -> &'static mut *mut c_void {
    let cell = StubFindWindowResult_51.get_or_init(|| unsafe { __static_init_StubFindWindowResult_51() });
    &mut (*(cell as *const StubFindWindowResult_51_SyncCell<*mut c_void> as *mut StubFindWindowResult_51_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRawData_52_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRawData_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRawData_52_SyncCell<T> {}
unsafe impl<T> Send for StubRawData_52_SyncCell<T> {}

unsafe fn __static_init_StubRawData_52() -> StubRawData_52_SyncCell<[c_char; 8192]> {
    StubRawData_52_SyncCell(unsafe {  [(0 as c_char); 8192]
    })
}

/// The static, initialised exactly once.
pub static StubRawData_52: std::sync::OnceLock<StubRawData_52_SyncCell<[c_char; 8192]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRawData_52_get() -> &'static [c_char; 8192] {
    &StubRawData_52.get_or_init(|| unsafe { __static_init_StubRawData_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRawData_52_get_mut() -> &'static mut [c_char; 8192] {
    let cell = StubRawData_52.get_or_init(|| unsafe { __static_init_StubRawData_52() });
    &mut (*(cell as *const StubRawData_52_SyncCell<[c_char; 8192]> as *mut StubRawData_52_SyncCell<[c_char; 8192]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRawLen_53_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRawLen_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRawLen_53_SyncCell<T> {}
unsafe impl<T> Send for StubRawLen_53_SyncCell<T> {}

unsafe fn __static_init_StubRawLen_53() -> StubRawLen_53_SyncCell<i32> {
    StubRawLen_53_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubRawLen_53: std::sync::OnceLock<StubRawLen_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRawLen_53_get() -> &'static i32 {
    &StubRawLen_53.get_or_init(|| unsafe { __static_init_StubRawLen_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRawLen_53_get_mut() -> &'static mut i32 {
    let cell = StubRawLen_53.get_or_init(|| unsafe { __static_init_StubRawLen_53() });
    &mut (*(cell as *const StubRawLen_53_SyncCell<i32> as *mut StubRawLen_53_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMessageBoxResult_54_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMessageBoxResult_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMessageBoxResult_54_SyncCell<T> {}
unsafe impl<T> Send for StubMessageBoxResult_54_SyncCell<T> {}

unsafe fn __static_init_StubMessageBoxResult_54() -> StubMessageBoxResult_54_SyncCell<i32> {
    StubMessageBoxResult_54_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static StubMessageBoxResult_54: std::sync::OnceLock<StubMessageBoxResult_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMessageBoxResult_54_get() -> &'static i32 {
    &StubMessageBoxResult_54.get_or_init(|| unsafe { __static_init_StubMessageBoxResult_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMessageBoxResult_54_get_mut() -> &'static mut i32 {
    let cell = StubMessageBoxResult_54.get_or_init(|| unsafe { __static_init_StubMessageBoxResult_54() });
    &mut (*(cell as *const StubMessageBoxResult_54_SyncCell<i32> as *mut StubMessageBoxResult_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewConfig_3_SyncCell<T>(T);
impl<T> std::ops::Deref for NewConfig_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewConfig_3_SyncCell<T> {}
unsafe impl<T> Send for NewConfig_3_SyncCell<T> {}

unsafe fn __static_init_NewConfig_3() -> NewConfig_3_SyncCell<NewConfigType> {
    NewConfig_3_SyncCell(unsafe {  <NewConfigType>::default()
    })
}

/// The static, initialised exactly once.
pub static NewConfig_3: std::sync::OnceLock<NewConfig_3_SyncCell<NewConfigType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_3_get() -> &'static NewConfigType {
    &NewConfig_3.get_or_init(|| unsafe { __static_init_NewConfig_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_3_get_mut() -> &'static mut NewConfigType {
    let cell = NewConfig_3.get_or_init(|| unsafe { __static_init_NewConfig_3() });
    &mut (*(cell as *const NewConfig_3_SyncCell<NewConfigType> as *mut NewConfig_3_SyncCell<NewConfigType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_6_SyncCell<T> {}
unsafe impl<T> Send for Special_6_SyncCell<T> {}

unsafe fn __static_init_Special_6() -> Special_6_SyncCell<SpecialClass> {
    Special_6_SyncCell(unsafe {
    {
        let mut __v: SpecialClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Special_6: std::sync::OnceLock<Special_6_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_6_get() -> &'static SpecialClass {
    &Special_6.get_or_init(|| unsafe { __static_init_Special_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_6_get_mut() -> &'static mut SpecialClass {
    let cell = Special_6.get_or_init(|| unsafe { __static_init_Special_6() });
    &mut (*(cell as *const Special_6_SyncCell<SpecialClass> as *mut Special_6_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsBridge_4_SyncCell<T>(T);
impl<T> std::ops::Deref for IsBridge_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsBridge_4_SyncCell<T> {}
unsafe impl<T> Send for IsBridge_4_SyncCell<T> {}

unsafe fn __static_init_IsBridge_4() -> IsBridge_4_SyncCell<i32> {
    IsBridge_4_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static IsBridge_4: std::sync::OnceLock<IsBridge_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_4_get() -> &'static i32 {
    &IsBridge_4.get_or_init(|| unsafe { __static_init_IsBridge_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_4_get_mut() -> &'static mut i32 {
    let cell = IsBridge_4.get_or_init(|| unsafe { __static_init_IsBridge_4() });
    &mut (*(cell as *const IsBridge_4_SyncCell<i32> as *mut IsBridge_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BridgeNet_5_SyncCell<T>(T);
impl<T> std::ops::Deref for BridgeNet_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BridgeNet_5_SyncCell<T> {}
unsafe impl<T> Send for BridgeNet_5_SyncCell<T> {}

unsafe fn __static_init_BridgeNet_5() -> BridgeNet_5_SyncCell<IPXAddressClass> {
    BridgeNet_5_SyncCell(unsafe {
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static BridgeNet_5: std::sync::OnceLock<BridgeNet_5_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_5_get() -> &'static IPXAddressClass {
    &BridgeNet_5.get_or_init(|| unsafe { __static_init_BridgeNet_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_5_get_mut() -> &'static mut IPXAddressClass {
    let cell = BridgeNet_5.get_or_init(|| unsafe { __static_init_BridgeNet_5() });
    &mut (*(cell as *const BridgeNet_5_SyncCell<IPXAddressClass> as *mut BridgeNet_5_SyncCell<IPXAddressClass>)).0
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
struct MMXAvailable_19_SyncCell<T>(T);
impl<T> std::ops::Deref for MMXAvailable_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MMXAvailable_19_SyncCell<T> {}
unsafe impl<T> Send for MMXAvailable_19_SyncCell<T> {}

unsafe fn __static_init_MMXAvailable_19() -> MMXAvailable_19_SyncCell<bool> {
    MMXAvailable_19_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static MMXAvailable_19: std::sync::OnceLock<MMXAvailable_19_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_19_get() -> &'static bool {
    &MMXAvailable_19.get_or_init(|| unsafe { __static_init_MMXAvailable_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_19_get_mut() -> &'static mut bool {
    let cell = MMXAvailable_19.get_or_init(|| unsafe { __static_init_MMXAvailable_19() });
    &mut (*(cell as *const MMXAvailable_19_SyncCell<bool> as *mut MMXAvailable_19_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsV107_20_SyncCell<T>(T);
impl<T> std::ops::Deref for IsV107_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsV107_20_SyncCell<T> {}
unsafe impl<T> Send for IsV107_20_SyncCell<T> {}

unsafe fn __static_init_IsV107_20() -> IsV107_20_SyncCell<bool> {
    IsV107_20_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static IsV107_20: std::sync::OnceLock<IsV107_20_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsV107_20_get() -> &'static bool {
    &IsV107_20.get_or_init(|| unsafe { __static_init_IsV107_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsV107_20_get_mut() -> &'static mut bool {
    let cell = IsV107_20.get_or_init(|| unsafe { __static_init_IsV107_20() });
    &mut (*(cell as *const IsV107_20_SyncCell<bool> as *mut IsV107_20_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC95AlreadyRunning_26_SyncCell<T>(T);
impl<T> std::ops::Deref for CC95AlreadyRunning_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC95AlreadyRunning_26_SyncCell<T> {}
unsafe impl<T> Send for CC95AlreadyRunning_26_SyncCell<T> {}

unsafe fn __static_init_CC95AlreadyRunning_26() -> CC95AlreadyRunning_26_SyncCell<i32> {
    CC95AlreadyRunning_26_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static CC95AlreadyRunning_26: std::sync::OnceLock<CC95AlreadyRunning_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC95AlreadyRunning_26_get() -> &'static i32 {
    &CC95AlreadyRunning_26.get_or_init(|| unsafe { __static_init_CC95AlreadyRunning_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC95AlreadyRunning_26_get_mut() -> &'static mut i32 {
    let cell = CC95AlreadyRunning_26.get_or_init(|| unsafe { __static_init_CC95AlreadyRunning_26() });
    &mut (*(cell as *const CC95AlreadyRunning_26_SyncCell<i32> as *mut CC95AlreadyRunning_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_7_SyncCell<T> {}
unsafe impl<T> Send for Options_7_SyncCell<T> {}

unsafe fn __static_init_Options_7() -> Options_7_SyncCell<OptionsClass> {
    Options_7_SyncCell(unsafe {
    {
        let mut __v: OptionsClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Options_7: std::sync::OnceLock<Options_7_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_7_get() -> &'static OptionsClass {
    &Options_7.get_or_init(|| unsafe { __static_init_Options_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_7_get_mut() -> &'static mut OptionsClass {
    let cell = Options_7.get_or_init(|| unsafe { __static_init_Options_7() });
    &mut (*(cell as *const Options_7_SyncCell<OptionsClass> as *mut Options_7_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_8_SyncCell<T> {}
unsafe impl<T> Send for Ipx_8_SyncCell<T> {}

unsafe fn __static_init_Ipx_8() -> Ipx_8_SyncCell<IPXClass> {
    Ipx_8_SyncCell(unsafe {
    {
        let mut __v: IPXClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Ipx_8: std::sync::OnceLock<Ipx_8_SyncCell<IPXClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_8_get() -> &'static IPXClass {
    &Ipx_8.get_or_init(|| unsafe { __static_init_Ipx_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_8_get_mut() -> &'static mut IPXClass {
    let cell = Ipx_8.get_or_init(|| unsafe { __static_init_Ipx_8() });
    &mut (*(cell as *const Ipx_8_SyncCell<IPXClass> as *mut Ipx_8_SyncCell<IPXClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Kbd_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Kbd_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Kbd_9_SyncCell<T> {}
unsafe impl<T> Send for Kbd_9_SyncCell<T> {}

unsafe fn __static_init_Kbd_9() -> Kbd_9_SyncCell<Keyboard> {
    Kbd_9_SyncCell(unsafe {  <Keyboard>::default()
    })
}

/// The static, initialised exactly once.
pub static Kbd_9: std::sync::OnceLock<Kbd_9_SyncCell<Keyboard>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Kbd_9_get() -> &'static Keyboard {
    &Kbd_9.get_or_init(|| unsafe { __static_init_Kbd_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Kbd_9_get_mut() -> &'static mut Keyboard {
    let cell = Kbd_9.get_or_init(|| unsafe { __static_init_Kbd_9() });
    &mut (*(cell as *const Kbd_9_SyncCell<Keyboard> as *mut Kbd_9_SyncCell<Keyboard>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_10_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_10_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_10_SyncCell<T> {}

unsafe fn __static_init_WWMouse_10() -> WWMouse_10_SyncCell<*mut WWMouseClass> {
    WWMouse_10_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WWMouse_10: std::sync::OnceLock<WWMouse_10_SyncCell<*mut WWMouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_10_get() -> &'static *mut WWMouseClass {
    &WWMouse_10.get_or_init(|| unsafe { __static_init_WWMouse_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_10_get_mut() -> &'static mut *mut WWMouseClass {
    let cell = WWMouse_10.get_or_init(|| unsafe { __static_init_WWMouse_10() });
    &mut (*(cell as *const WWMouse_10_SyncCell<*mut WWMouseClass> as *mut WWMouse_10_SyncCell<*mut WWMouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowsTimer_11_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowsTimer_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowsTimer_11_SyncCell<T> {}
unsafe impl<T> Send for WindowsTimer_11_SyncCell<T> {}

unsafe fn __static_init_WindowsTimer_11() -> WindowsTimer_11_SyncCell<*mut WinTimerClass> {
    WindowsTimer_11_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WindowsTimer_11: std::sync::OnceLock<WindowsTimer_11_SyncCell<*mut WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_11_get() -> &'static *mut WinTimerClass {
    &WindowsTimer_11.get_or_init(|| unsafe { __static_init_WindowsTimer_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_11_get_mut() -> &'static mut *mut WinTimerClass {
    let cell = WindowsTimer_11.get_or_init(|| unsafe { __static_init_WindowsTimer_11() });
    &mut (*(cell as *const WindowsTimer_11_SyncCell<*mut WinTimerClass> as *mut WindowsTimer_11_SyncCell<*mut WinTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_12_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_12_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_12_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_12() -> VisiblePage_12_SyncCell<GraphicBufferClass> {
    VisiblePage_12_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static VisiblePage_12: std::sync::OnceLock<VisiblePage_12_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_12_get() -> &'static GraphicBufferClass {
    &VisiblePage_12.get_or_init(|| unsafe { __static_init_VisiblePage_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_12_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_12.get_or_init(|| unsafe { __static_init_VisiblePage_12() });
    &mut (*(cell as *const VisiblePage_12_SyncCell<GraphicBufferClass> as *mut VisiblePage_12_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_13_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_13_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_13_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_13() -> HiddenPage_13_SyncCell<GraphicBufferClass> {
    HiddenPage_13_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HiddenPage_13: std::sync::OnceLock<HiddenPage_13_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_13_get() -> &'static GraphicBufferClass {
    &HiddenPage_13.get_or_init(|| unsafe { __static_init_HiddenPage_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_13_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_13.get_or_init(|| unsafe { __static_init_HiddenPage_13() });
    &mut (*(cell as *const HiddenPage_13_SyncCell<GraphicBufferClass> as *mut HiddenPage_13_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_14_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_14_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_14() -> SeenBuff_14_SyncCell<GraphicBufferClass> {
    SeenBuff_14_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_14: std::sync::OnceLock<SeenBuff_14_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_14_get() -> &'static GraphicBufferClass {
    &SeenBuff_14.get_or_init(|| unsafe { __static_init_SeenBuff_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_14_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_14.get_or_init(|| unsafe { __static_init_SeenBuff_14() });
    &mut (*(cell as *const SeenBuff_14_SyncCell<GraphicBufferClass> as *mut SeenBuff_14_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_15_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_15_SyncCell<T> {}
unsafe impl<T> Send for HidPage_15_SyncCell<T> {}

unsafe fn __static_init_HidPage_15() -> HidPage_15_SyncCell<GraphicBufferClass> {
    HidPage_15_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_15: std::sync::OnceLock<HidPage_15_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_15_get() -> &'static GraphicBufferClass {
    &HidPage_15.get_or_init(|| unsafe { __static_init_HidPage_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_15_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_15.get_or_init(|| unsafe { __static_init_HidPage_15() });
    &mut (*(cell as *const HidPage_15_SyncCell<GraphicBufferClass> as *mut HidPage_15_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModeXBuff_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ModeXBuff_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModeXBuff_16_SyncCell<T> {}
unsafe impl<T> Send for ModeXBuff_16_SyncCell<T> {}

unsafe fn __static_init_ModeXBuff_16() -> ModeXBuff_16_SyncCell<GraphicBufferClass> {
    ModeXBuff_16_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static ModeXBuff_16: std::sync::OnceLock<ModeXBuff_16_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_16_get() -> &'static GraphicBufferClass {
    &ModeXBuff_16.get_or_init(|| unsafe { __static_init_ModeXBuff_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_16_get_mut() -> &'static mut GraphicBufferClass {
    let cell = ModeXBuff_16.get_or_init(|| unsafe { __static_init_ModeXBuff_16() });
    &mut (*(cell as *const ModeXBuff_16_SyncCell<GraphicBufferClass> as *mut ModeXBuff_16_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_17_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_17_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_17_SyncCell<T> {}

unsafe fn __static_init_DDEServer_17() -> DDEServer_17_SyncCell<DDEServerClass> {
    DDEServer_17_SyncCell(unsafe {
        {
            let mut __v: DDEServerClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static DDEServer_17: std::sync::OnceLock<DDEServer_17_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_17_get() -> &'static DDEServerClass {
    &DDEServer_17.get_or_init(|| unsafe { __static_init_DDEServer_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_17_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_17.get_or_init(|| unsafe { __static_init_DDEServer_17() });
    &mut (*(cell as *const DDEServer_17_SyncCell<DDEServerClass> as *mut DDEServer_17_SyncCell<DDEServerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenWidth_21_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenWidth_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenWidth_21_SyncCell<T> {}
unsafe impl<T> Send for ScreenWidth_21_SyncCell<T> {}

unsafe fn __static_init_ScreenWidth_21() -> ScreenWidth_21_SyncCell<i32> {
    ScreenWidth_21_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static ScreenWidth_21: std::sync::OnceLock<ScreenWidth_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_21_get() -> &'static i32 {
    &ScreenWidth_21.get_or_init(|| unsafe { __static_init_ScreenWidth_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_21_get_mut() -> &'static mut i32 {
    let cell = ScreenWidth_21.get_or_init(|| unsafe { __static_init_ScreenWidth_21() });
    &mut (*(cell as *const ScreenWidth_21_SyncCell<i32> as *mut ScreenWidth_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenHeight_22_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenHeight_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenHeight_22_SyncCell<T> {}
unsafe impl<T> Send for ScreenHeight_22_SyncCell<T> {}

unsafe fn __static_init_ScreenHeight_22() -> ScreenHeight_22_SyncCell<i32> {
    ScreenHeight_22_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static ScreenHeight_22: std::sync::OnceLock<ScreenHeight_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_22_get() -> &'static i32 {
    &ScreenHeight_22.get_or_init(|| unsafe { __static_init_ScreenHeight_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_22_get_mut() -> &'static mut i32 {
    let cell = ScreenHeight_22.get_or_init(|| unsafe { __static_init_ScreenHeight_22() });
    &mut (*(cell as *const ScreenHeight_22_SyncCell<i32> as *mut ScreenHeight_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_23_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_23_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_23_SyncCell<T> {}

unsafe fn __static_init_MainWindow_23() -> MainWindow_23_SyncCell<*mut c_void> {
    MainWindow_23_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainWindow_23: std::sync::OnceLock<MainWindow_23_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_23_get() -> &'static *mut c_void {
    &MainWindow_23.get_or_init(|| unsafe { __static_init_MainWindow_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_23_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_23.get_or_init(|| unsafe { __static_init_MainWindow_23() });
    &mut (*(cell as *const MainWindow_23_SyncCell<*mut c_void> as *mut MainWindow_23_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadyToQuit_24_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadyToQuit_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadyToQuit_24_SyncCell<T> {}
unsafe impl<T> Send for ReadyToQuit_24_SyncCell<T> {}

unsafe fn __static_init_ReadyToQuit_24() -> ReadyToQuit_24_SyncCell<bool> {
    ReadyToQuit_24_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static ReadyToQuit_24: std::sync::OnceLock<ReadyToQuit_24_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_24_get() -> &'static bool {
    &ReadyToQuit_24.get_or_init(|| unsafe { __static_init_ReadyToQuit_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_24_get_mut() -> &'static mut bool {
    let cell = ReadyToQuit_24.get_or_init(|| unsafe { __static_init_ReadyToQuit_24() });
    &mut (*(cell as *const ReadyToQuit_24_SyncCell<bool> as *mut ReadyToQuit_24_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_25_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_25_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_25_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_25() -> RunningAsDLL_25_SyncCell<bool> {
    RunningAsDLL_25_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_25: std::sync::OnceLock<RunningAsDLL_25_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_25_get() -> &'static bool {
    &RunningAsDLL_25.get_or_init(|| unsafe { __static_init_RunningAsDLL_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_25_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_25.get_or_init(|| unsafe { __static_init_RunningAsDLL_25() });
    &mut (*(cell as *const RunningAsDLL_25_SyncCell<bool> as *mut RunningAsDLL_25_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundOn_28_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundOn_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundOn_28_SyncCell<T> {}
unsafe impl<T> Send for SoundOn_28_SyncCell<T> {}

unsafe fn __static_init_SoundOn_28() -> SoundOn_28_SyncCell<bool> {
    SoundOn_28_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static SoundOn_28: std::sync::OnceLock<SoundOn_28_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_28_get() -> &'static bool {
    &SoundOn_28.get_or_init(|| unsafe { __static_init_SoundOn_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_28_get_mut() -> &'static mut bool {
    let cell = SoundOn_28.get_or_init(|| unsafe { __static_init_SoundOn_28() });
    &mut (*(cell as *const SoundOn_28_SyncCell<bool> as *mut SoundOn_28_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseInstalled_29_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseInstalled_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseInstalled_29_SyncCell<T> {}
unsafe impl<T> Send for MouseInstalled_29_SyncCell<T> {}

unsafe fn __static_init_MouseInstalled_29() -> MouseInstalled_29_SyncCell<i32> {
    MouseInstalled_29_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MouseInstalled_29: std::sync::OnceLock<MouseInstalled_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_29_get() -> &'static i32 {
    &MouseInstalled_29.get_or_init(|| unsafe { __static_init_MouseInstalled_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_29_get_mut() -> &'static mut i32 {
    let cell = MouseInstalled_29.get_or_init(|| unsafe { __static_init_MouseInstalled_29() });
    &mut (*(cell as *const MouseInstalled_29_SyncCell<i32> as *mut MouseInstalled_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BreakoutAllowed_30_SyncCell<T>(T);
impl<T> std::ops::Deref for BreakoutAllowed_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BreakoutAllowed_30_SyncCell<T> {}
unsafe impl<T> Send for BreakoutAllowed_30_SyncCell<T> {}

unsafe fn __static_init_BreakoutAllowed_30() -> BreakoutAllowed_30_SyncCell<bool> {
    BreakoutAllowed_30_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static BreakoutAllowed_30: std::sync::OnceLock<BreakoutAllowed_30_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_30_get() -> &'static bool {
    &BreakoutAllowed_30.get_or_init(|| unsafe { __static_init_BreakoutAllowed_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_30_get_mut() -> &'static mut bool {
    let cell = BreakoutAllowed_30.get_or_init(|| unsafe { __static_init_BreakoutAllowed_30() });
    &mut (*(cell as *const BreakoutAllowed_30_SyncCell<bool> as *mut BreakoutAllowed_30_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SlowPalette_31_SyncCell<T>(T);
impl<T> std::ops::Deref for SlowPalette_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SlowPalette_31_SyncCell<T> {}
unsafe impl<T> Send for SlowPalette_31_SyncCell<T> {}

unsafe fn __static_init_SlowPalette_31() -> SlowPalette_31_SyncCell<bool> {
    SlowPalette_31_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static SlowPalette_31: std::sync::OnceLock<SlowPalette_31_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_31_get() -> &'static bool {
    &SlowPalette_31.get_or_init(|| unsafe { __static_init_SlowPalette_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_31_get_mut() -> &'static mut bool {
    let cell = SlowPalette_31.get_or_init(|| unsafe { __static_init_SlowPalette_31() });
    &mut (*(cell as *const SlowPalette_31_SyncCell<bool> as *mut SlowPalette_31_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowHardwareBlitFills_32_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowHardwareBlitFills_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowHardwareBlitFills_32_SyncCell<T> {}
unsafe impl<T> Send for AllowHardwareBlitFills_32_SyncCell<T> {}

unsafe fn __static_init_AllowHardwareBlitFills_32() -> AllowHardwareBlitFills_32_SyncCell<bool> {
    AllowHardwareBlitFills_32_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static AllowHardwareBlitFills_32: std::sync::OnceLock<AllowHardwareBlitFills_32_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowHardwareBlitFills_32_get() -> &'static bool {
    &AllowHardwareBlitFills_32.get_or_init(|| unsafe { __static_init_AllowHardwareBlitFills_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowHardwareBlitFills_32_get_mut() -> &'static mut bool {
    let cell = AllowHardwareBlitFills_32.get_or_init(|| unsafe { __static_init_AllowHardwareBlitFills_32() });
    &mut (*(cell as *const AllowHardwareBlitFills_32_SyncCell<bool> as *mut AllowHardwareBlitFills_32_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_33_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_33_SyncCell<T> {}
unsafe impl<T> Send for WindowList_33_SyncCell<T> {}

unsafe fn __static_init_WindowList_33() -> WindowList_33_SyncCell<[[i32; 2]; 9]> {
    WindowList_33_SyncCell(unsafe {  [[0_i32; 2]; 9]
    })
}

/// The static, initialised exactly once.
pub static WindowList_33: std::sync::OnceLock<WindowList_33_SyncCell<[[i32; 2]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_33_get() -> &'static [[i32; 2]; 9] {
    &WindowList_33.get_or_init(|| unsafe { __static_init_WindowList_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_33_get_mut() -> &'static mut [[i32; 2]; 9] {
    let cell = WindowList_33.get_or_init(|| unsafe { __static_init_WindowList_33() });
    &mut (*(cell as *const WindowList_33_SyncCell<[[i32; 2]; 9]> as *mut WindowList_33_SyncCell<[[i32; 2]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Memory_Error_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Memory_Error_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Memory_Error_34_SyncCell<T> {}
unsafe impl<T> Send for Memory_Error_34_SyncCell<T> {}

unsafe fn __static_init_Memory_Error_34() -> Memory_Error_34_SyncCell<Option<
unsafe fn()>> {
    Memory_Error_34_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Memory_Error_34: std::sync::OnceLock<Memory_Error_34_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_34_get() -> &'static Option<
unsafe fn()> {
    &Memory_Error_34.get_or_init(|| unsafe { __static_init_Memory_Error_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_34_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = Memory_Error_34.get_or_init(|| unsafe { __static_init_Memory_Error_34() });
    &mut (*(cell as *const Memory_Error_34_SyncCell<Option<
unsafe fn()>> as *mut Memory_Error_34_SyncCell<Option<
unsafe fn()>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Memory_Error_Exit_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Memory_Error_Exit_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Memory_Error_Exit_35_SyncCell<T> {}
unsafe impl<T> Send for Memory_Error_Exit_35_SyncCell<T> {}

unsafe fn __static_init_Memory_Error_Exit_35() -> Memory_Error_Exit_35_SyncCell<Option<
unsafe fn(*mut c_char)>> {
    Memory_Error_Exit_35_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Memory_Error_Exit_35: std::sync::OnceLock<Memory_Error_Exit_35_SyncCell<Option<
unsafe fn(*mut c_char)>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_Exit_35_get() -> &'static Option<
unsafe fn(*mut c_char)> {
    &Memory_Error_Exit_35.get_or_init(|| unsafe { __static_init_Memory_Error_Exit_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_Exit_35_get_mut() -> &'static mut Option<
unsafe fn(*mut c_char)> {
    let cell = Memory_Error_Exit_35.get_or_init(|| unsafe { __static_init_Memory_Error_Exit_35() });
    &mut (*(cell as *const Memory_Error_Exit_35_SyncCell<Option<
unsafe fn(*mut c_char)>> as *mut Memory_Error_Exit_35_SyncCell<Option<
unsafe fn(*mut c_char)>>)).0
}
pub unsafe fn Stub_SetVideoResults_55(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*StubVideoResultCount_47_get_mut()) =
        if ((count) < (8)) { count } else { 8 };
    (*StubVideoResultIndex_48_get_mut()) = 0;
    i = 0;
    'loop_: while ((i) < (*StubVideoResultCount_47_get_mut()))
    {
        'for_body: {
            (*StubVideoResults_46_get_mut())[(i) as usize] =
                (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn stub_copy_0(mut dst: *mut c_char, mut src: *const c_char, mut size: u32) {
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
    (*dst.offset((i) as isize)) = (0 as c_char);
}
pub unsafe fn Stub_Reset_56() {
    {
        let mut byte_0 = ((&raw mut (*StubRecord_2_get_mut())
            as *mut StartupStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<StartupStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*StubRecord_2_get_mut())
            as *mut StartupStubRecord) as *mut c_void)
    };
    (*StubRamFreeValue_41_get_mut()) = 20000000;
    (*StubParseResult_42_get_mut()) = true;
    (*StubDiskFreeValue_43_get_mut()) = 20000000;
    (*StubConfigAvailable_1_get_mut()) = true;
    (*StubAudioResult_44_get_mut()) = true;
    (*StubDDEGameInfo_45_get_mut()) = false;
    (*StubVideoResultCount_47_get_mut()) = 0;
    (*StubVideoResultIndex_48_get_mut()) = 0;
    (unsafe {
        cnc_strcpy(
            (*StubExePath_49_get_mut()).as_mut_ptr(),
            c"C:\\CONQUER.EXE".as_ptr(),
        )
    });
    (*StubMMXResult_50_get_mut()) = false;
    (*StubFindWindowResult_51_get_mut()) =
        std::ptr::null_mut();
    (*StubRawData_52_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*StubRawLen_53_get_mut()) = 0;
    (*StubMessageBoxResult_54_get_mut()) = 1;
    (*MMXAvailable_19_get_mut()) = false;
    (*IsV107_20_get_mut()) = false;
    (*IsBridge_4_get_mut()) = 0;
}
pub unsafe fn Memory_Error_Handler_58() {
    (*StubRecord_2_get_mut())
        .GlyphXPrintCalls
        .postfix_inc();
}

impl Keyboard {
pub unsafe fn Get(this: *mut Self) -> i32 {
        (*StubRecord_2_get_mut())
            .KeyboardGets
            .postfix_inc();
        return 0;
    }
pub unsafe fn Check() -> i32 {
        (*StubRecord_2_get_mut())
            .KeyboardCheckCalls
            .postfix_inc();
        if (((*StubRecord_2_get_mut()).QuitAfter) > (0))
            && (((*StubRecord_2_get_mut()).KeyboardCheckCalls)
                >= ((*StubRecord_2_get_mut()).QuitAfter))
        {
            (*ReadyToQuit_24_get_mut()) = true;
        }
        return 0;
    }
pub unsafe fn Clear() {
        (*StubRecord_2_get_mut())
            .KeyboardClearCalls
            .postfix_inc();
    }
}

impl GraphicBufferClass {
pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut size: i32,
        mut flags: GBCEnum,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = (flags as i32);
        (*this).InitCalls.postfix_inc();
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
        (*StubRecord_2_get_mut())
            .ClearCalls
            .postfix_inc();
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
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
        (*StubRecord_2_get_mut())
            .SeenAttachCalls
            .postfix_inc();
    }
pub unsafe fn Attach_DD_Surface(this: *mut Self, mut page: *mut GraphicBufferClass) {
        (*this).AttachCalls.postfix_inc();
    }
pub unsafe fn Blit(this: *mut Self, source: *mut GraphicBufferClass) {
        (*this).BlitCalls.postfix_inc();
    }
}

impl IPXClass {
pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (*this).Active;
    }
pub unsafe fn Set_Socket(this: *mut Self, mut socket: i32) {
        (*this).Socket = socket;
        (*this).SetSocketCalls.postfix_inc();
        (*StubRecord_2_get_mut())
            .SetSocketCalls
            .postfix_inc();
    }
}

impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> bool {
        return (*StubDDEGameInfo_45_get_mut());
    }
}
impl MixFileClass {
    pub unsafe fn Free_All() {
        (*StubRecord_2_get_mut())
            .MixFreeAllCalls
            .postfix_inc();
    }
}
impl OptionsClass {
    pub unsafe fn Adjust_Variables_For_Resolution(this: *mut Self) {
        (*this).AdjustCalls.postfix_inc();
        (*StubRecord_2_get_mut())
            .OptionsAdjustCalls
            .postfix_inc();
    }
}
pub unsafe fn Ram_Free_59(mut type_: i32) -> i32 {
    (*StubRecord_2_get_mut())
        .RamFreeCalls
        .postfix_inc();
    return (*StubRamFreeValue_41_get_mut());
}
pub unsafe fn Parse_Command_Line_60(mut argc: i32, mut argv: *mut *mut c_char) -> bool {
    (*StubRecord_2_get_mut())
        .ParseCalls
        .postfix_inc();
    return (*StubParseResult_42_get_mut());
}
pub unsafe fn Disk_Space_Available_61() -> i32 {
    (*StubRecord_2_get_mut())
        .DiskCalls
        .postfix_inc();
    return (*StubDiskFreeValue_43_get_mut());
}
pub unsafe fn Create_Main_Window_62(
    mut instance: *mut c_void,
    mut command_show: i32,
    mut width: i32,
    mut height: i32,
) {
    (*StubRecord_2_get_mut())
        .CreateWindowCalls
        .postfix_inc();
    (*StubRecord_2_get_mut()).LastCreateWidth = width;
    (*StubRecord_2_get_mut()).LastCreateHeight = height;
}
pub unsafe fn Audio_Init_63(
    mut window: *mut c_void,
    mut bits: i32,
    mut stereo: bool,
    mut rate: i32,
    mut param: i32,
) -> bool {
    (*StubRecord_2_get_mut())
        .AudioInitCalls
        .postfix_inc();
    return (*StubAudioResult_44_get_mut());
}
pub unsafe fn Set_Video_Mode_64(
    mut window: *mut c_void,
    mut width: i32,
    mut height: i32,
    mut bits: i32,
) -> bool {
    (*StubRecord_2_get_mut())
        .VideoModeCalls
        .postfix_inc();
    (*StubRecord_2_get_mut()).LastVideoWidth = width;
    (*StubRecord_2_get_mut()).LastVideoHeight = height;
    if ((*StubVideoResultIndex_48_get_mut())
        < (*StubVideoResultCount_47_get_mut()))
    {
        let mut result: i32 = (*StubVideoResults_46_get_mut())
            [(*StubVideoResultIndex_48_get_mut()) as usize];
        (*StubVideoResultIndex_48_get_mut()).postfix_inc();
        return ((result) != (0));
    }
    return true;
}
pub unsafe fn Check_Use_Compressed_Shapes_65() {
    (*StubRecord_2_get_mut())
        .CompressedShapesCalls
        .postfix_inc();
}
pub unsafe fn Read_Private_Config_Struct_66(
    mut profile: *mut c_char,
    mut config: *mut NewConfigType,
) -> bool {
    (*StubRecord_2_get_mut())
        .ConfigStructCalls
        .postfix_inc();
    return true;
}
pub unsafe fn CCDebugString_67(mut text: *const c_char) {}
pub unsafe fn Main_Game_68(mut argc: i32, mut argv: *mut *mut c_char) {
    (*StubRecord_2_get_mut())
        .MainGameCalls
        .postfix_inc();
    (*StubRecord_2_get_mut()).MainGameArgc = argc;
    if (((argc) > (0)) && (!(argv).is_null())) && (!(*argv.offset((0) as isize)).is_null()) {
        (unsafe {
            let _dst: *mut c_char =
                (*StubRecord_2_get_mut())
                    .MainGameArgv0
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
            stub_copy_0(_dst, (*argv.offset((0) as isize)).cast_const(), _size)
        });
    }
}
pub unsafe fn Check_From_WChat_69(mut file: *mut c_char) {
    (*StubRecord_2_get_mut())
        .CheckWChatCalls
        .postfix_inc();
}
pub unsafe fn GlyphX_Debug_Print_70(mut text: *const c_char) {
    (*StubRecord_2_get_mut())
        .GlyphXPrintCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char =
            (*StubRecord_2_get_mut())
                .LastGlyphX
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 128]>() as u32);
        stub_copy_0(_dst, text, _size)
    });
}
pub unsafe fn Sound_End_71() {
    (*StubRecord_2_get_mut())
        .SoundEndCalls
        .postfix_inc();
}
pub unsafe fn Free_Heaps_72() {
    (*StubRecord_2_get_mut())
        .FreeHeapsCalls
        .postfix_inc();
}
pub unsafe fn DLL_Shutdown_73() {
    (*StubRecord_2_get_mut())
        .DLLShutdownCalls
        .postfix_inc();
}
pub unsafe fn Free_74(mut ptr: *mut c_void) {
    cnc_free(ptr);
}
pub unsafe fn MessageBox_75(
    mut window: *mut c_void,
    mut text: *const c_char,
    mut caption: *const c_char,
    mut type_: u32,
) -> i32 {
    (*StubRecord_2_get_mut())
        .MessageBoxCalls
        .postfix_inc();
    (*StubRecord_2_get_mut()).LastMessageBoxType =
        (type_ as i32);
    return (*StubMessageBoxResult_54_get_mut());
}
pub unsafe fn PostMessage_76(
    mut window: *mut c_void,
    mut message: u32,
    mut wparam: u32,
    mut lparam: i64,
) -> i32 {
    (*StubRecord_2_get_mut())
        .PostMessageCalls
        .postfix_inc();
    (*StubRecord_2_get_mut()).LastPostMessage =
        (message as i32);
    return 1;
}
pub unsafe fn GetModuleFileName_77(
    mut instance: *mut c_void,
    mut buffer: *mut c_char,
    mut size: u32,
) -> u32 {
    (*StubRecord_2_get_mut())
        .GetModuleFileNameCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char =
            (*StubRecord_2_get_mut())
                .ExePathCopy
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
        stub_copy_0(
            _dst,
            ((*StubExePath_49_get_mut()).as_mut_ptr())
                .cast_const(),
            _size,
        )
    });
    if (!(buffer).is_null()) && (size != 0) {
        (unsafe {
            stub_copy_0(
                buffer,
                ((*StubExePath_49_get_mut()).as_mut_ptr())
                    .cast_const(),
                size,
            )
        });
    }
    return if (size != 0) {
        ((cnc_strlen((buffer).cast_const())) as u32)
    } else {
        0_u32
    };
}
pub unsafe fn getch_78() -> i32 {
    return 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_40_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_40_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_40_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_40() -> GameToPlay_40_SyncCell<GameEnum> {
    GameToPlay_40_SyncCell(unsafe {  GameEnum_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_40: std::sync::OnceLock<GameToPlay_40_SyncCell<GameEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_40_get() -> &'static GameEnum {
    &GameToPlay_40.get_or_init(|| unsafe { __static_init_GameToPlay_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_40_get_mut() -> &'static mut GameEnum {
    let cell = GameToPlay_40.get_or_init(|| unsafe { __static_init_GameToPlay_40() });
    &mut (*(cell as *const GameToPlay_40_SyncCell<GameEnum> as *mut GameToPlay_40_SyncCell<GameEnum>)).0
}
pub unsafe fn Alloc_79(mut size: u32, mut type_: MemType) -> *mut c_void {
    let mut ptr: *mut c_void =
        malloc_unsafe((if (size != 0) { size } else { 1_u32 } as usize));
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let mut byte_0 = ptr as *mut u8;
            for offset in 0..(size as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn operator_new_arr_80(mut size: usize, mut type_: MemType) -> *mut c_void {
    let mut ptr: *mut c_void =
        malloc_unsafe(if (size != 0) { size } else { 1_usize });
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let mut byte_0 = ptr as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Text_String_81(mut id: i32) -> *mut c_char {
    (unsafe {
        cnc_sprintf(
            (*buffer_82_get_mut()).as_mut_ptr(),
            c"#%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (*buffer_82_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_82_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_82_SyncCell<T> {}
unsafe impl<T> Send for buffer_82_SyncCell<T> {}

unsafe fn __static_init_buffer_82() -> buffer_82_SyncCell<[c_char; 64]> {
    buffer_82_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static buffer_82: std::sync::OnceLock<buffer_82_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_82_get() -> &'static [c_char; 64] {
    &buffer_82.get_or_init(|| unsafe { __static_init_buffer_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_82_get_mut() -> &'static mut [c_char; 64] {
    let cell = buffer_82.get_or_init(|| unsafe { __static_init_buffer_82() });
    &mut (*(cell as *const buffer_82_SyncCell<[c_char; 64]> as *mut buffer_82_SyncCell<[c_char; 64]>)).0
}
pub unsafe fn stricmp_84(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if !(!(a).is_null()) {
        a = c"".as_ptr();
    }
    if !(!(b).is_null()) {
        b = c"".as_ptr();
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (((*a) as u8) as i32);
        let mut cb: i32 = (((*b) as u8) as i32);
        if ((ca) >= (('A' as c_char) as i32)) && ((ca) <= (('Z' as c_char) as i32)) {
            ca += 32;
        }
        if ((cb) >= (('A' as c_char) as i32)) && ((cb) <= (('Z' as c_char) as i32)) {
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
pub unsafe fn operator_new_85(mut size: usize, mut type_: MemType) -> *mut c_void {
    let mut ptr: *mut c_void =
        malloc_unsafe(if (size != 0) { size } else { 1_usize });
    if (!(ptr).is_null()) && ((type_ as i32) == (MemType_MEM_CLEAR as i32)) {
        {
            let mut byte_0 = ptr as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Uninit_Game_86() {
    (*StubRecord_2_get_mut())
        .UninitGameCalls
        .postfix_inc();
}
pub unsafe fn Get_Key_87() -> i32 {
    (*StubRecord_2_get_mut())
        .GetKeyCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn FindWindow_88(
    mut class_name: *const c_char,
    mut window_name: *const c_char,
) -> *mut c_void {
    (*StubRecord_2_get_mut())
        .FindWindowCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char =
            (*StubRecord_2_get_mut())
                .LastFindWindowClass
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
        stub_copy_0(_dst, class_name, _size)
    });
    (unsafe {
        let _dst: *mut c_char =
            (*StubRecord_2_get_mut())
                .LastFindWindowName
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
        stub_copy_0(_dst, window_name, _size)
    });
    return ((*StubFindWindowResult_51_get_mut())
        as *mut c_void);
}
pub unsafe fn SetForegroundWindow_89(mut _a0: *mut c_void) -> i32 {
    (*StubRecord_2_get_mut())
        .SetForegroundCalls
        .postfix_inc();
    return 1;
}
pub unsafe fn ShowWindow_90(mut _a0: *mut c_void, mut _a1: i32) -> i32 {
    (*StubRecord_2_get_mut())
        .ShowWindowCalls
        .postfix_inc();
    return 1;
}
pub unsafe fn Detect_MMX_Availability_91() -> bool {
    (*StubRecord_2_get_mut())
        .MMXDetectCalls
        .postfix_inc();
    return (*StubMMXResult_50_get_mut());
}
pub unsafe fn Init_MMX_92() {
    (*StubRecord_2_get_mut())
        .InitMMXCalls
        .postfix_inc();
}
pub unsafe fn Load_Alloc_Data_93(_a0: *mut RawFileClass) -> *mut c_void {
    (*StubRecord_2_get_mut())
        .LoadAllocCalls
        .postfix_inc();
    let mut ptr: *mut c_void = malloc_unsafe(
        ((if ((*StubRawLen_53_get_mut()) > (0)) {
            (*StubRawLen_53_get_mut())
        } else {
            1
        }) as usize),
    );
    if (!(ptr).is_null()) && ((*StubRawLen_53_get_mut()) > (0))
    {
        {
            let mut __tmp_8 =
                { ((*StubRawLen_53_get_mut()) as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*StubRawData_52_get_mut()).as_mut_ptr()
                        as *const c_void),
                    ptr,
                    __tmp_8,
                )
            }
            ptr
        };
    }
    return ptr;
}
pub unsafe fn Stub_SetRawContent_94(mut text: *const c_char) {
    (unsafe {
        let _dst: *mut c_char =
            (*StubRawData_52_get_mut()).as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 8192]>() as u32);
        stub_copy_0(_dst, text, _size)
    });
    (*StubRawLen_53_get_mut()) = ((cnc_strlen(
        ((*StubRawData_52_get_mut()).as_mut_ptr())
            .cast_const(),
    )) as i32);
}
pub unsafe fn Profile_FindSection_95(
    mut profile: *const c_char,
    mut section: *const c_char,
    mut body_start: *mut *const c_char,
    mut body_end: *mut *const c_char,
) -> bool {
    let mut p: *const c_char = profile;
    let mut in_section: bool = false;
    (*body_start) = std::ptr::null();
    (*body_end) = std::ptr::null();
    'loop_: while ((*p) != 0) {
        let mut line: *const c_char = p;
        let mut nl: *const c_char =
            (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
        let mut line_end: *const c_char = if !(nl).is_null() {
            nl
        } else {
            p.offset((cnc_strlen(p)) as isize)
        };
        let mut next: *const c_char = if !(nl).is_null() {
            nl.offset((1) as isize)
        } else {
            line_end
        };
        let mut e: *const c_char = line_end;
        'loop__2: while ((e) > (line))
            && (((((*e.offset((-1_i32) as isize)) as i32) == (('\r' as c_char) as i32))
                || (((*e.offset((-1_i32) as isize)) as i32) == ((' ' as c_char) as i32)))
                || (((*e.offset((-1_i32) as isize)) as i32) == (('\t' as c_char) as i32)))
        {
            e.postfix_dec();
        }
        let mut s: *const c_char = line;
        'loop__3: while ((s) < (e))
            && ((((*s) as i32) == ((' ' as c_char) as i32))
                || (((*s) as i32) == (('\t' as c_char) as i32)))
        {
            s.postfix_inc();
        }
        if ((s) < (e)) && (((*s) as i32) == (('[' as c_char) as i32)) {
            let mut close: *const c_char = s.offset((1) as isize);
            'loop__4: while ((close) < (e)) && (((*close) as i32) != ((']' as c_char) as i32)) {
                close.postfix_inc();
            }
            if in_section {
                (*body_end) = line;
                return true;
            }
            if (((close) < (e))
                && (((((close as usize - (s.offset((1) as isize)) as usize)
                    / ::std::mem::size_of::<c_char>()) as i64)
                    as usize)
                    == (cnc_strlen(section))))
                && ((unsafe {
                    let ___s2: *const c_char = section;
                    let ___n: usize = cnc_strlen(section);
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
        (*body_end) = profile.offset((cnc_strlen(profile)) as isize);
        return true;
    }
    return false;
}
pub unsafe fn Profile_Copy_97(
    mut ret: *mut c_char,
    mut retlen: i32,
    mut src: *const c_char,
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
        let mut __tmp_9 = { (ret as *mut c_void) };
        let mut __tmp_10 = { (src as *const c_void) };
        if n != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, n)
        }
        __tmp_9
    };
    (*ret.offset((n) as isize)) = ('\0' as c_char);
}
pub unsafe fn WWGetPrivateProfileString_98(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> *mut c_char {
    let mut body: *const c_char = std::ptr::null();
    let mut body_end: *const c_char = std::ptr::null();
    (*StubRecord_2_get_mut())
        .ProfileGetCalls
        .postfix_inc();
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        (unsafe {
            let _src: *const c_char = if !(def).is_null() { def } else { c"".as_ptr() };
            let _len: usize = if !(def).is_null() {
                cnc_strlen(def)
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
            (&mut body as *mut *const c_char),
            (&mut body_end as *mut *const c_char),
        )
    }) {
        (unsafe {
            let _src: *const c_char = if !(def).is_null() { def } else { c"".as_ptr() };
            let _len: usize = if !(def).is_null() {
                cnc_strlen(def)
            } else {
                0_usize
            };
            Profile_Copy_97(retbuffer, retlen, _src, _len)
        });
        return retbuffer;
    }
    if !(!(entry).is_null()) {
        let mut out: i32 = 0;
        let mut p: *const c_char = body;
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const c_char =
                (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
            let mut line_end: *const c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut eq: *const c_char = std::ptr::null();
            {
                let mut q: *const c_char = p;
                'loop__5: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as c_char) as i32)) {
                            eq = q;
                            break 'loop__5;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if (!(eq).is_null()) && ((eq) > (p)) {
                let mut ke: *const c_char = eq;
                'loop__6: while ((ke) > (p))
                    && (((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\r' as c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if ((ke) > (p)) && ((out) < ((retlen) - (1))) {
                    let mut klen: usize = ((((ke as usize - p as usize)
                        / ::std::mem::size_of::<c_char>())
                        as i64) as usize);
                    let mut room: usize = ((((retlen) - (1)) - (out)) as usize);
                    if ((klen) > (room)) {
                        klen = room;
                    }
                    {
                        let mut __tmp_11 =
                            { (retbuffer.offset((out) as isize) as *mut c_void) };
                        let mut __tmp_12 = { (p as *const c_void) };
                        if klen != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, klen)
                        }
                        __tmp_11
                    };
                    out += (klen as i32);
                    if ((out) < (retlen)) {
                        (*retbuffer.offset((out.postfix_inc()) as isize)) = ('\0' as c_char);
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
            )) = ('\0' as c_char);
        }
        return retbuffer;
    }
    {
        let mut p: *const c_char = body;
        let mut elen: usize = cnc_strlen(entry);
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const c_char =
                (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
            let mut line_end: *const c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut eq: *const c_char = std::ptr::null();
            {
                let mut q: *const c_char = p;
                'loop__7: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as c_char) as i32)) {
                            eq = q;
                            break 'loop__7;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const c_char = eq;
                'loop__8: while ((ke) > (p))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if (((((ke as usize - p as usize) / ::std::mem::size_of::<c_char>()) as i64)
                    as usize)
                    == (elen))
                    && ((unsafe { strncasecmp_96(p, entry, elen) }) == (0))
                {
                    let mut vs: *const c_char = eq.offset((1) as isize);
                    'loop__9: while ((vs) < (line_end))
                        && ((((*vs) as i32) == ((' ' as c_char) as i32))
                            || (((*vs) as i32) == (('\t' as c_char) as i32)))
                    {
                        vs.postfix_inc();
                    }
                    let mut ve: *const c_char = line_end;
                    'loop__10: while ((ve) > (vs))
                        && (((((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\r' as c_char) as i32))
                            || (((*ve.offset((-1_i32) as isize)) as i32)
                                == ((' ' as c_char) as i32)))
                            || (((*ve.offset((-1_i32) as isize)) as i32)
                                == (('\t' as c_char) as i32)))
                    {
                        ve.postfix_dec();
                    }
                    (unsafe {
                        let _src: *const c_char = vs;
                        let _len: usize = ((((ve as usize - vs as usize)
                            / ::std::mem::size_of::<c_char>())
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
        let _src: *const c_char = if !(def).is_null() { def } else { c"".as_ptr() };
        let _len: usize = if !(def).is_null() {
            cnc_strlen(def)
        } else {
            0_usize
        };
        Profile_Copy_97(retbuffer, retlen, _src, _len)
    });
    return retbuffer;
}
pub unsafe fn WWGetPrivateProfileInt_99(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: i32,
    mut profile: *mut c_char,
) -> i32 {
    let mut buf: [c_char; 64] = [(0 as c_char); 64];
    (*StubRecord_2_get_mut())
        .ProfileIntCalls
        .postfix_inc();
    (unsafe {
        let _retbuffer: *mut c_char = buf.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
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
    return (unsafe { cnc_atoi((buf.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileString_101(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut string: *const c_char,
    mut profile: *mut c_char,
) -> bool {
    let mut body: *const c_char = std::ptr::null();
    let mut body_end: *const c_char = std::ptr::null();
    (*StubRecord_2_get_mut())
        .ProfileWriteCalls
        .postfix_inc();
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return false;
    }
    if !(unsafe {
        Profile_FindSection_95(
            (profile).cast_const(),
            section,
            (&mut body as *mut *const c_char),
            (&mut body_end as *mut *const c_char),
        )
    }) {
        let mut len: usize = cnc_strlen((profile).cast_const());
        if (!(entry).is_null()) && (!(string).is_null()) {
            (unsafe {
                cnc_sprintf(
                    profile.offset((len) as isize),
                    c"[%s]\n%s=%s\n".as_ptr(),
                    Box::new([CrtArg::Str(section), CrtArg::Str(entry), CrtArg::Str(string)]),
                )
            });
        } else if !(entry).is_null() {
            (unsafe {
                cnc_sprintf(
                    profile.offset((len) as isize),
                    c"[%s]\n".as_ptr(),
                    Box::new([CrtArg::Str(section)]),
                )
            });
        }
        return true;
    }
    if !(!(entry).is_null()) {
        return true;
    }
    {
        let mut p: *const c_char = body;
        let mut elen: usize = cnc_strlen(entry);
        'loop_: while ((p) < (body_end)) {
            let mut nl: *const c_char =
                (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
            let mut line_end: *const c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl
            } else {
                body_end
            };
            let mut after: *const c_char = if (!(nl).is_null()) && ((nl) < (body_end)) {
                nl.offset((1) as isize)
            } else {
                body_end
            };
            let mut eq: *const c_char = std::ptr::null();
            {
                let mut q: *const c_char = p;
                'loop__11: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as c_char) as i32)) {
                            eq = q;
                            break 'loop__11;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const c_char = eq;
                'loop__12: while ((ke) > (p))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                if (((((ke as usize - p as usize) / ::std::mem::size_of::<c_char>()) as i64)
                    as usize)
                    == (elen))
                    && ((unsafe { strncasecmp_96(p, entry, elen) }) == (0))
                {
                    if !(!(string).is_null()) {
                        if (((p as *mut c_char).cast_const()) != (after)) {
                            {
                                let mut __tmp_13 =
                                    { ((p as *mut c_char) as *mut c_void) };
                                let mut __tmp_14 = { (after as *const c_void) };
                                let mut __tmp_15 = { (cnc_strlen(after)).wrapping_add(1_usize) };
                                if __tmp_15 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
                                }
                                __tmp_13
                            };
                        }
                    } else {
                        let mut tmp: [c_char; 512] = [(0 as c_char); 512];
                        (unsafe {
                            cnc_snprintf(
                                tmp.as_mut_ptr() as *mut c_char,
                                ::std::mem::size_of::<[c_char; 512]>() as usize,
                                c"%s=%s\n".as_ptr() as *const c_char,
                                (entry),
                                (string),
                            )
                        });
                        if ((((p as *mut c_char)
                            .offset((cnc_strlen((tmp.as_mut_ptr()).cast_const())) as isize))
                        .cast_const())
                            != (after))
                        {
                            {
                                let mut __tmp_16 = {
                                    ((p as *mut c_char).offset(
                                        (cnc_strlen((tmp.as_mut_ptr()).cast_const())) as isize,
                                    ) as *mut c_void)
                                };
                                let mut __tmp_17 = { (after as *const c_void) };
                                let mut __tmp_18 = { (cnc_strlen(after)).wrapping_add(1_usize) };
                                if __tmp_18 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_17, __tmp_16, __tmp_18)
                                }
                                __tmp_16
                            };
                        }
                        {
                            let mut __tmp_19 =
                                { ((p as *mut c_char) as *mut c_void) };
                            let mut __tmp_20 = { (tmp.as_mut_ptr() as *const c_void) };
                            let mut __tmp_21 = { cnc_strlen((tmp.as_mut_ptr()).cast_const()) };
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
        let mut tmp: [c_char; 512] = [(0 as c_char); 512];
        (unsafe {
            cnc_snprintf(
                tmp.as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 512]>() as usize,
                c"%s=%s\n".as_ptr() as *const c_char,
                (entry),
                (string),
            )
        });
        if ((((body_end as *mut c_char)
            .offset((cnc_strlen((tmp.as_mut_ptr()).cast_const())) as isize))
        .cast_const())
            != (body_end))
        {
            {
                let mut __tmp_22 = {
                    ((body_end as *mut c_char)
                        .offset((cnc_strlen((tmp.as_mut_ptr()).cast_const())) as isize)
                        as *mut c_void)
                };
                let mut __tmp_23 = { (body_end as *const c_void) };
                let mut __tmp_24 = { (cnc_strlen(body_end)).wrapping_add(1_usize) };
                if __tmp_24 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, __tmp_24)
                }
                __tmp_22
            };
        }
        {
            let mut __tmp_25 = { ((body_end as *mut c_char) as *mut c_void) };
            let mut __tmp_26 = { (tmp.as_mut_ptr() as *const c_void) };
            let mut __tmp_27 = { cnc_strlen((tmp.as_mut_ptr()).cast_const()) };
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinTimer_102_SyncCell<T>(T);
impl<T> std::ops::Deref for WinTimer_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinTimer_102_SyncCell<T> {}
unsafe impl<T> Send for WinTimer_102_SyncCell<T> {}

unsafe fn __static_init_WinTimer_102() -> WinTimer_102_SyncCell<*mut WinTimerClass> {
    WinTimer_102_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WinTimer_102: std::sync::OnceLock<WinTimer_102_SyncCell<*mut WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinTimer_102_get() -> &'static *mut WinTimerClass {
    &WinTimer_102.get_or_init(|| unsafe { __static_init_WinTimer_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinTimer_102_get_mut() -> &'static mut *mut WinTimerClass {
    let cell = WinTimer_102.get_or_init(|| unsafe { __static_init_WinTimer_102() });
    &mut (*(cell as *const WinTimer_102_SyncCell<*mut WinTimerClass> as *mut WinTimer_102_SyncCell<*mut WinTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VideoBackBufferAllowed_103_SyncCell<T>(T);
impl<T> std::ops::Deref for VideoBackBufferAllowed_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VideoBackBufferAllowed_103_SyncCell<T> {}
unsafe impl<T> Send for VideoBackBufferAllowed_103_SyncCell<T> {}

unsafe fn __static_init_VideoBackBufferAllowed_103() -> VideoBackBufferAllowed_103_SyncCell<bool> {
    VideoBackBufferAllowed_103_SyncCell(unsafe {  true
    })
}

/// The static, initialised exactly once.
pub static VideoBackBufferAllowed_103: std::sync::OnceLock<VideoBackBufferAllowed_103_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VideoBackBufferAllowed_103_get() -> &'static bool {
    &VideoBackBufferAllowed_103.get_or_init(|| unsafe { __static_init_VideoBackBufferAllowed_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VideoBackBufferAllowed_103_get_mut() -> &'static mut bool {
    let cell = VideoBackBufferAllowed_103.get_or_init(|| unsafe { __static_init_VideoBackBufferAllowed_103() });
    &mut (*(cell as *const VideoBackBufferAllowed_103_SyncCell<bool> as *mut VideoBackBufferAllowed_103_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpawnedFromWChat_27_SyncCell<T>(T);
impl<T> std::ops::Deref for SpawnedFromWChat_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpawnedFromWChat_27_SyncCell<T> {}
unsafe impl<T> Send for SpawnedFromWChat_27_SyncCell<T> {}

unsafe fn __static_init_SpawnedFromWChat_27() -> SpawnedFromWChat_27_SyncCell<bool> {
    SpawnedFromWChat_27_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static SpawnedFromWChat_27: std::sync::OnceLock<SpawnedFromWChat_27_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_27_get() -> &'static bool {
    &SpawnedFromWChat_27.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_27_get_mut() -> &'static mut bool {
    let cell = SpawnedFromWChat_27.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_27() });
    &mut (*(cell as *const SpawnedFromWChat_27_SyncCell<bool> as *mut SpawnedFromWChat_27_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProgEndCalled_104_SyncCell<T>(T);
impl<T> std::ops::Deref for ProgEndCalled_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProgEndCalled_104_SyncCell<T> {}
unsafe impl<T> Send for ProgEndCalled_104_SyncCell<T> {}

unsafe fn __static_init_ProgEndCalled_104() -> ProgEndCalled_104_SyncCell<bool> {
    ProgEndCalled_104_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static ProgEndCalled_104: std::sync::OnceLock<ProgEndCalled_104_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_104_get() -> &'static bool {
    &ProgEndCalled_104.get_or_init(|| unsafe { __static_init_ProgEndCalled_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_104_get_mut() -> &'static mut bool {
    let cell = ProgEndCalled_104.get_or_init(|| unsafe { __static_init_ProgEndCalled_104() });
    &mut (*(cell as *const ProgEndCalled_104_SyncCell<bool> as *mut ProgEndCalled_104_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProgramInstance_105_SyncCell<T>(T);
impl<T> std::ops::Deref for ProgramInstance_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProgramInstance_105_SyncCell<T> {}
unsafe impl<T> Send for ProgramInstance_105_SyncCell<T> {}

unsafe fn __static_init_ProgramInstance_105() -> ProgramInstance_105_SyncCell<*mut c_void> {
    ProgramInstance_105_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static ProgramInstance_105: std::sync::OnceLock<ProgramInstance_105_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProgramInstance_105_get() -> &'static *mut c_void {
    &ProgramInstance_105.get_or_init(|| unsafe { __static_init_ProgramInstance_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProgramInstance_105_get_mut() -> &'static mut *mut c_void {
    let cell = ProgramInstance_105.get_or_init(|| unsafe { __static_init_ProgramInstance_105() });
    &mut (*(cell as *const ProgramInstance_105_SyncCell<*mut c_void> as *mut ProgramInstance_105_SyncCell<*mut c_void>)).0
}
pub unsafe fn DllMain_106(
    mut instance: *mut c_void,
    mut fdwReason: u32,
    mut lpvReserved: *mut c_void,
) -> i32 {
    lpvReserved;
    'switch: {
        match { fdwReason } {
            __v if __v == 1_u32 => {
                (*ProgramInstance_105_get_mut()) = instance;
                break 'switch;
            }
            __v if __v == 0_u32 => {
                if !(*WindowsTimer_11_get_mut()).is_null() {
                    {
                        let mut __p = (*WindowsTimer_11_get_mut());
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*WindowsTimer_11_get_mut()) =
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
pub unsafe fn DLL_Startup_107(mut command_line_in: *const c_char) -> i32 {
    (*RunningAsDLL_25_get_mut()) = true;
    let mut command_show: i32 = 0;
    let mut instance: *mut c_void =
        (*ProgramInstance_105_get_mut());
    let mut command_line: [c_char; 1024] = [(0 as c_char); 1024];
    (unsafe { cnc_strcpy(command_line.as_mut_ptr(), command_line_in) });
    (unsafe { CCDebugString_67(c"C&C95 - Starting up.\n".as_ptr()) });
    (*SpawnedFromWChat_27_get_mut()) = false;
    if ((*CC95AlreadyRunning_26_get_mut()) != 0) {
        let mut ccwindow: *mut c_void = std::ptr::null_mut();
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
        (unsafe { cnc_printf_plain(c"Insufficient RAM available.\n".as_ptr()) });
        return (1);
    }
    let mut argc: i32 = 0_i32;
    let mut command_scan: u32 = 0_u32;
    let mut command_char: c_char = (0 as c_char);
    let mut argv: [*mut c_char; 20] = [std::ptr::null_mut(); 20];
    let mut path_to_exe: [c_char; 280] = [(0 as c_char); 280];
    (*ProgramInstance_105_get_mut()) = instance;
    (unsafe {
        GetModuleFileName_77(
            instance,
            (&mut path_to_exe[(0) as usize] as *mut c_char),
            280_u32,
        )
    });
    argc = 1;
    argv[(0) as usize] = (&mut path_to_exe[(0) as usize] as *mut c_char);
    command_scan = 0_u32;
    let mut __do_while = true;
    'loop_: while __do_while
        || ((((command_char as i32) != (0)) && ((command_char as i32) != (13))) && ((argc) < (20)))
    {
        __do_while = false;
        let mut __do_while = true;
        'loop__13: while __do_while || ((command_char as i32) == ((' ' as c_char) as i32)) {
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
            'loop__14: while __do_while
                || ((((in_quotes) || ((command_char as i32) != ((' ' as c_char) as i32)))
                    && ((command_char as i32) != (0)))
                    && ((command_char as i32) != (13)))
            {
                __do_while = false;
                command_char = (*(command_line
                    .as_mut_ptr()
                    .offset((command_scan.postfix_inc()) as isize)));
                if ((command_char as i32) == (('\"' as c_char) as i32)) {
                    in_quotes = !(in_quotes);
                }
            }
            (*(command_line
                .as_mut_ptr()
                .offset((command_scan) as isize)
                .offset(-((1) as isize)))) = (0 as c_char);
        }
    }
    if (unsafe { Parse_Command_Line_60(argc, argv.as_mut_ptr()) }) {
        (*WindowsTimer_11_get_mut()) = {
            let mut __p: *mut WinTimerClass = Box::leak(Box::new(std::mem::zeroed()));
            WinTimerClass::construct_1(__p, 60, 0);
            __p
        };
        let mut cfile: RawFileClass = std::mem::zeroed();
    RawFileClass::construct_1(&raw mut cfile, c"CONQUER.INI".as_ptr());
        if (unsafe { Detect_MMX_Availability_91() }) {
            (*MMXAvailable_19_get_mut()) = true;
        }
        (unsafe { Check_Use_Compressed_Shapes_65() });
        if ((unsafe { Disk_Space_Available_61() }) < (4194304)) {
            let mut reply: i32 = (unsafe {
                MessageBox_75 ( std::ptr::null_mut() , c"Warning - you are critically low on free disk space for virtual memory and save games. Do you want to play C&C anyway?" .as_ptr() , c"Command & Conquer" .as_ptr() , ( ( ( ( 32 ) | ( 4 ) ) ) as u32 ) , )
            });
            if ((reply) == (7)) {
                if !(*WindowsTimer_11_get_mut()).is_null() {
                    {
                        let mut __p = (*WindowsTimer_11_get_mut());
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                return (1);
            }
        }
        if (unsafe { RawFileClass::Is_Available(&raw mut cfile) }) {
            let mut cdata: *mut c_char =
                ((unsafe { Load_Alloc_Data_93(&mut cfile) }) as *mut c_char);
            (unsafe {
                Read_Private_Config_Struct_66(
                    cdata,
                    (&raw mut (*NewConfig_3_get_mut())
                        as *mut NewConfigType),
                )
            });
            {
                let mut __p = cdata;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            (unsafe { Read_Setup_Options_108((&mut cfile as *mut RawFileClass)) });
            (unsafe { CCDebugString_67(c"C&C95 - Creating main window.\n".as_ptr()) });
            (unsafe {
                Create_Main_Window_62(
                    instance,
                    command_show,
                    (*ScreenWidth_21_get_mut()),
                    (*ScreenHeight_22_get_mut()),
                )
            });
            (unsafe { CCDebugString_67(c"C&C95 - Initialising audio.\n".as_ptr()) });
            (*SoundOn_28_get_mut()) = (unsafe {
                Audio_Init_63(
                    (*MainWindow_23_get_mut()),
                    16,
                    false,
                    ((11025) * (2)),
                    0,
                )
            });
            (*Palette_18_get_mut()) =
                ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            let mut video_success: i32 = 0;
            (unsafe { CCDebugString_67(c"C&C95 - Setting video mode.\n".as_ptr()) });
            if ((*ScreenHeight_22_get_mut()) == (400)) {
                if (unsafe {
                    Set_Video_Mode_64(
                        (*MainWindow_23_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
                        8,
                    )
                }) {
                    video_success = 1;
                } else {
                    if (unsafe {
                        Set_Video_Mode_64(
                            (*MainWindow_23_get_mut()),
                            (*ScreenWidth_21_get_mut()),
                            480,
                            8,
                        )
                    }) {
                        video_success = 1;
                        (*ScreenHeight_22_get_mut()) = 480;
                    }
                }
            } else {
                if (unsafe {
                    Set_Video_Mode_64(
                        (*MainWindow_23_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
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
                        (*MainWindow_23_get_mut()),
                        (unsafe { Text_String_81(733) }).cast_const(),
                        c"Command & Conquer".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                if !(*WindowsTimer_11_get_mut()).is_null() {
                    {
                        let mut __p = (*WindowsTimer_11_get_mut());
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                if !(*Palette_18_get_mut()).is_null() {
                    {
                        let mut __p = (*Palette_18_get_mut());
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<u8>(),
                            )))
                        }
                    };
                }
                return (1);
            }
            (unsafe { CCDebugString_67(c"C&C95 - Initialising video surfaces.\n".as_ptr()) });
            if ((*ScreenWidth_21_get_mut()) == (320)) {
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*VisiblePage_12_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*ModeXBuff_16_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
                        std::ptr::null_mut(),
                        0,
                        (((GBCEnum_GBC_VISIBLE as i32) | (GBCEnum_GBC_VIDEOMEM as i32)) as GBCEnum),
                    )
                });
            } else {
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*VisiblePage_12_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Init(
                        &raw mut (*HiddenPage_13_get_mut()),
                        (*ScreenWidth_21_get_mut()),
                        (*ScreenHeight_22_get_mut()),
                        std::ptr::null_mut(),
                        0,
                        ((0) as GBCEnum),
                    )
                });
            }
            (*ScreenHeight_22_get_mut()) = 1536;
            if ((unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*VisiblePage_12_get_mut()),
                )
            }) == (480))
            {
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*SeenBuff_14_get_mut()),
                        (&raw mut (*VisiblePage_12_get_mut())
                            as *mut GraphicBufferClass),
                        0,
                        40,
                        1536,
                        1536,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*HidPage_15_get_mut()),
                        (&raw mut (*HiddenPage_13_get_mut())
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
                        &raw mut (*SeenBuff_14_get_mut()),
                        (&raw mut (*VisiblePage_12_get_mut())
                            as *mut GraphicBufferClass),
                        0,
                        0,
                        1536,
                        1536,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*HidPage_15_get_mut()),
                        (&raw mut (*HiddenPage_13_get_mut())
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
                    &raw mut (*Options_7_get_mut()),
                )
            });
            (unsafe { CCDebugString_67(c"C&C95 - Setting palette.\n".as_ptr()) });
            (*WindowList_33_get_mut())[(0) as usize]
                [(0) as usize] = ((unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            }) >> (3));
            (*WindowList_33_get_mut())[(0) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            });
            (*Memory_Error_34_get_mut()) =
                (Some(Memory_Error_Handler_58));
            (unsafe { CCDebugString_67(c"C&C95 - Entering MMX detection.\n".as_ptr()) });
            if (*MMXAvailable_19_get_mut()) {
                (unsafe { Init_MMX_92() });
            }
            (unsafe { CCDebugString_67(c"C&C95 - Creating mouse class.\n".as_ptr()) });
            (*WWMouse_10_get_mut()) = {
                let mut __p: *mut WWMouseClass = Box::leak(Box::new(std::mem::zeroed()));
                WWMouseClass::construct_1(
                    __p,
                    (&raw mut (*SeenBuff_14_get_mut())
                        as *mut GraphicBufferClass),
                    32,
                    32,
                );
                __p
            };
            (*MouseInstalled_29_get_mut()) = 1;
            (unsafe { CCDebugString_67(c"C&C95 - Reading CONQUER.INI.\n".as_ptr()) });
            let mut buffer: *mut c_char =
                ((unsafe { Alloc_79(64000_u32, MemType_MEM_NORMAL) }) as *mut c_char);
            (unsafe {
                let _size: i32 = (unsafe { RawFileClass::Size(&raw mut cfile) });
                RawFileClass::Read(&raw mut cfile, (buffer as *mut c_void), _size)
            });
            (*buffer.offset((unsafe { RawFileClass::Size(&raw mut cfile) }) as isize)) =
                ('\0' as c_char);
            let mut tempbuff: [c_char; 5] = [(0 as c_char); 5];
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
                || (*SpawnedFromWChat_27_get_mut())
            {
                (*Special_6_get_mut()).IsFromInstall =
                    (false as i32);
            } else {
                (*Special_6_get_mut()).IsFromInstall =
                    (true as i32);
            }
            (*SlowPalette_31_get_mut()) = ((unsafe {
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
                let _buffer: *const c_void = (buffer as *const c_void);
                let _size: i32 = ((cnc_strlen((buffer).cast_const())) as i32);
                RawFileClass::Write(&raw mut cfile, _buffer, _size)
            });
            (unsafe { Free_74((buffer as *mut c_void)) });
            (unsafe {
                CCDebugString_67(
                    c"C&C95 - Checking availability of C&CSPAWN.INI packet from WChat.\n".as_ptr(),
                )
            });
            if (unsafe {
                DDEServerClass::Get_MPlayer_Game_Info(
                    &raw mut (*DDEServer_17_get_mut()),
                )
            }) {
                (unsafe { CCDebugString_67(c"C&C95 - C&CSPAWN.INI packet available.\n".as_ptr()) });
                (unsafe { Check_From_WChat_69(std::ptr::null_mut()) });
            } else {
                (unsafe {
                    CCDebugString_67(c"C&C95 - C&CSPAWN.INI packet not arrived yet.\n".as_ptr())
                });
            }
            if ((*Special_6_get_mut()).IsFromInstall != 0) {
                (*BreakoutAllowed_30_get_mut()) = false;
            }
            (*Memory_Error_Exit_35_get_mut()) =
                Some(Print_Error_End_Exit_109);
            (unsafe { CCDebugString_67(c"C&C95 - Entering main game.\n".as_ptr()) });
            (unsafe { Main_Game_68(argc, argv.as_mut_ptr()) });
            if (*RunningAsDLL_25_get_mut()) {
                return (0);
            }
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*VisiblePage_12_get_mut()),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_13_get_mut()),
                )
            });
            (*Memory_Error_Exit_35_get_mut()) =
                Some(Print_Error_Exit_110);
            (unsafe { CCDebugString_67(c"C&C95 - About to exit.\n".as_ptr()) });
            (*ReadyToQuit_24_get_mut()) = true;
            (unsafe {
                PostMessage_76(
                    (*MainWindow_23_get_mut()),
                    2_u32,
                    0_u32,
                    0_i64,
                )
            });
            let mut __do_while = true;
            'loop_: while __do_while
                || (((*ReadyToQuit_24_get_mut()) as i32)
                    == (1))
            {
                __do_while = false;
                (unsafe { Keyboard::Check() });
            }
            (unsafe { CCDebugString_67(c"C&C95 - Returned from final message loop.\n".as_ptr()) });
            return (0);
        } else {
            cnc_puts(c"Run SETUP program first.".as_ptr());
            cnc_puts(c"\n".as_ptr());
            (unsafe {
                Keyboard::Get(&raw mut (*Kbd_9_get_mut()))
            });
        }
        if !(*WindowsTimer_11_get_mut()).is_null() {
            {
                let mut __p = (*WindowsTimer_11_get_mut());
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*WindowsTimer_11_get_mut()) =
                std::ptr::null_mut();
        }
        if !(*Palette_18_get_mut()).is_null() {
            {
                let mut __p = (*Palette_18_get_mut());
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
            (*Palette_18_get_mut()) = std::ptr::null_mut();
        }
    }
    return (0);
}
pub unsafe fn Prog_End_111(mut why: *const c_char, mut fatal: bool) {
    (unsafe { GlyphX_Debug_Print_70(c"Prog_End()".as_ptr()) });
    if !(why).is_null() {
        (unsafe { GlyphX_Debug_Print_70(why) });
    }
    if fatal {
        std::ptr::null_mut::<i32>().write(0);
    }
    if (((*GameToPlay_40_get_mut()) as i32)
        == (GameEnum_GAME_MODEM as i32))
        || (((*GameToPlay_40_get_mut()) as i32)
            == (GameEnum_GAME_NULL_MODEM as i32))
    {}
    (unsafe { CCDebugString_67(c"C&C95 - About to call Sound_End.\n".as_ptr()) });
    (unsafe { Sound_End_71() });
    (unsafe { CCDebugString_67(c"C&C95 - Returned from Sound_End.\n".as_ptr()) });
    if !(*WWMouse_10_get_mut()).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting mouse object.\n".as_ptr()) });
        {
            let mut __p = (*WWMouse_10_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*WWMouse_10_get_mut()) = std::ptr::null_mut();
    }
    if !(*WindowsTimer_11_get_mut()).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting windows timer.\n".as_ptr()) });
        {
            let mut __p = (*WindowsTimer_11_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*WindowsTimer_11_get_mut()) = std::ptr::null_mut();
    }
    if !(*Palette_18_get_mut()).is_null() {
        (unsafe { CCDebugString_67(c"C&C95 - Deleting palette object.\n".as_ptr()) });
        {
            let mut __p = (*Palette_18_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
        (*Palette_18_get_mut()) = std::ptr::null_mut();
    }
    (*ProgEndCalled_104_get_mut()) = true;
}
pub unsafe fn Delete_Swap_Files_112() {}
pub unsafe fn Print_Error_End_Exit_109(mut string: *mut c_char) {
    (unsafe { cnc_printf_s(c"%s\n".as_ptr(), string) });
    (unsafe { Get_Key_87() });
    (unsafe { Prog_End_111(std::ptr::null(), false) });
    (unsafe { cnc_printf_s(c"%s\n".as_ptr(), string) });
    if !(*RunningAsDLL_25_get_mut()) {
        cpp2rust_exit(1);
    }
}
pub unsafe fn Print_Error_Exit_110(mut string: *mut c_char) {
    (unsafe { cnc_printf_s(c"%s\n".as_ptr(), string) });
    if !(*RunningAsDLL_25_get_mut()) {
        cpp2rust_exit(1);
    }
}
pub unsafe fn Read_Setup_Options_108(mut config_file: *mut RawFileClass) {
    let mut buffer: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { RawFileClass::Size(&raw mut (*config_file)) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if (unsafe { RawFileClass::Is_Available(&raw mut (*config_file)) }) {
        (unsafe {
            let _size: i32 = (unsafe { RawFileClass::Size(&raw mut (*config_file)) });
            RawFileClass::Read(
                &raw mut (*config_file),
                (buffer as *mut c_void),
                _size,
            )
        });
        (*VideoBackBufferAllowed_103_get_mut()) = ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"VideoBackBuffer".as_ptr(), 1, buffer)
        }) != 0);
        (*AllowHardwareBlitFills_32_get_mut()) = ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"HardwareFills".as_ptr(), 1, buffer)
        }) != 0);
        (*ScreenHeight_22_get_mut()) = if ((unsafe {
            WWGetPrivateProfileInt_99(c"Options".as_ptr(), c"Resolution".as_ptr(), 0, buffer)
        }) != 0)
        {
            1536
        } else {
            1536
        };
        (*IsV107_20_get_mut()) = ((unsafe {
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
                        &raw mut (*Ipx_8_get_mut()),
                        socket,
                    )
                });
            }
        }
        let mut netbuf: [c_char; 512] = [(0 as c_char); 512];
        {
            let mut __tmp_0 = { (netbuf.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[c_char; 512]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        let mut netptr: *mut c_char = (unsafe {
            let _retbuffer: *mut c_char = netbuf.as_mut_ptr();
            let _retbuffer_size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
            WWGetPrivateProfileString_98(
                c"Options".as_ptr(),
                c"DestNet".as_ptr(),
                std::ptr::null(),
                _retbuffer,
                _retbuffer_size,
                buffer,
            )
        });
        if (!(netptr).is_null()) && (cnc_strlen((netbuf.as_mut_ptr()).cast_const()) != 0) {
            let mut net: [u8; 4] = <[u8; 4]>::default();
            let mut node: [u8; 6] = <[u8; 6]>::default();
            let mut i: i32 = 0;
            let mut p: *mut c_char =
                (unsafe { strtok_113(netbuf.as_mut_ptr(), c".".as_ptr()) });
            let mut x: i32 = 0_i32;
            'loop_: while !(p).is_null() {
                (unsafe { cnc_sscanf_hex(p.cast_const(), &mut x) });
                if ((i) < (4)) {
                    net[(i) as usize] = ((x as c_char) as u8);
                } else {
                    node[((i) - (4)) as usize] = ((x as c_char) as u8);
                }
                i.postfix_inc();
                p = (unsafe { strtok_113(std::ptr::null_mut(), c".".as_ptr()) });
            }
            if ((i) >= (4)) {
                (*IsBridge_4_get_mut()) = 1;
                {
                    let mut __tmp_1 = { (node.as_mut_ptr() as *mut c_void) };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 255 as u8;
                    }
                    __tmp_1
                };
                (*BridgeNet_5_get_mut()) = {
                    let mut __v: IPXAddressClass = std::mem::zeroed();
                    IPXAddressClass::construct_1(&raw mut __v, net.as_mut_ptr(), node.as_mut_ptr());
                    __v
                };
            }
        }
    }
    {
        let mut __p = buffer;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<c_char>(),
            )))
        }
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    *StubRecord_2_get();
    *StubRamFreeValue_41_get();
    *StubParseResult_42_get();
    *StubDiskFreeValue_43_get();
    *StubConfigAvailable_1_get();
    *StubAudioResult_44_get();
    *StubDDEGameInfo_45_get();
    *StubVideoResults_46_get();
    *StubVideoResultCount_47_get();
    *StubVideoResultIndex_48_get();
    *StubExePath_49_get();
    *StubMMXResult_50_get();
    *StubFindWindowResult_51_get();
    *StubRawData_52_get();
    *StubRawLen_53_get();
    *StubMessageBoxResult_54_get();
    *NewConfig_3_get();
    *Special_6_get();
    *IsBridge_4_get();
    *BridgeNet_5_get();
    *Palette_18_get();
    *MMXAvailable_19_get();
    *IsV107_20_get();
    *CC95AlreadyRunning_26_get();
    *Options_7_get();
    *Ipx_8_get();
    *Kbd_9_get();
    *WWMouse_10_get();
    *WindowsTimer_11_get();
    *VisiblePage_12_get();
    *HiddenPage_13_get();
    *SeenBuff_14_get();
    *HidPage_15_get();
    *ModeXBuff_16_get();
    *DDEServer_17_get();
    *ScreenWidth_21_get();
    *ScreenHeight_22_get();
    *MainWindow_23_get();
    *ReadyToQuit_24_get();
    *RunningAsDLL_25_get();
    *SoundOn_28_get();
    *MouseInstalled_29_get();
    *BreakoutAllowed_30_get();
    *SlowPalette_31_get();
    *AllowHardwareBlitFills_32_get();
    *WindowList_33_get();
    *Memory_Error_34_get();
    *Memory_Error_Exit_35_get();
    *GameToPlay_40_get();
    *WinTimer_102_get();
    *VideoBackBufferAllowed_103_get();
    *SpawnedFromWChat_27_get();
    *ProgEndCalled_104_get();
    *ProgramInstance_105_get();
}

/// `exit()` lowering: the shipped unit exits when not running as a DLL.
pub unsafe fn cpp2rust_exit(code: i32) {
    std::process::exit(code);
}

/// `strstr` has no libcshim spelling in this crate's closure.
pub unsafe fn cnc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    unsafe {
        if haystack.is_null() || needle.is_null() {
            return std::ptr::null_mut();
        }
        let needle_bytes = std::ffi::CStr::from_ptr(needle).to_bytes();
        if needle_bytes.is_empty() {
            return haystack as *mut c_char;
        }
        let mut cursor = haystack;
        while *cursor != 0 {
            let mut i = 0;
            while i < needle_bytes.len() && *cursor.add(i) as u8 == needle_bytes[i] {
                i += 1;
            }
            if i == needle_bytes.len() {
                return cursor as *mut c_char;
            }
            cursor = cursor.add(1);
        }
        std::ptr::null_mut()
    }
}

/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_113(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
        let mut cursor = if s.is_null() { CNC_STRTOK_SAVE } else { s };
        if cursor.is_null() || delim.is_null() {
            return std::ptr::null_mut();
        }
        let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
        let is_delim = |c: u8| delimiters.contains(&c);
        while *cursor != 0 && is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
            return std::ptr::null_mut();
        }
        let token = cursor;
        while *cursor != 0 && !is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
        } else {
            *cursor = 0;
            CNC_STRTOK_SAVE = cursor.add(1);
        }
        token
    }
}

/// `sscanf(s, "%x", out)`: one unsigned-hex conversion.
pub unsafe fn cnc_sscanf_hex(s: *const c_char, out: *mut i32) {
    unsafe {
        let mut cursor = s;
        while *cursor == 32 || (*cursor as u8) == 9 || (*cursor as u8) == 10 {
            cursor = cursor.add(1);
        }
        let mut value: u32 = 0;
        let mut any = false;
        if *cursor as u8 == b'0' && (*cursor.add(1) as u8 == b'x' || *cursor.add(1) as u8 == b'X') {
            cursor = cursor.add(2);
        }
        loop {
            let c = *cursor as u8;
            let digit = if (b'0'..=b'9').contains(&c) {
                (c - b'0') as u32
            } else if (b'a'..=b'f').contains(&c) {
                (c - b'a' + 10) as u32
            } else if (b'A'..=b'F').contains(&c) {
                (c - b'A' + 10) as u32
            } else {
                break;
            };
            value = value * 16 + digit;
            any = true;
            cursor = cursor.add(1);
        }
        if any && !out.is_null() {
            *out = value as i32;
        }
    }
}

extern "C" {
    fn printf(fmt: *const c_char, ...) -> i32;
    fn puts(s: *const c_char) -> i32;
}

/// The one plain-format `printf` the shipped unit reaches.
pub unsafe fn cnc_printf_plain(fmt: *const c_char) {
    unsafe {
        printf(fmt);
    }
}

/// `printf("%s\n", string)`, the form both error exits use.
pub unsafe fn cnc_printf_s(fmt: *const c_char, string: *const c_char) {
    unsafe {
        printf(fmt, string);
    }
}

/// `puts` on the C heap's own stdio.
pub unsafe fn cnc_puts(s: *const c_char) {
    unsafe {
        puts(s);
    }
}

/// `malloc` lowering used by the translated Alloc/new[]/Load_Alloc_Data.
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void {
    unsafe { cnc_malloc(size) }
}

/// `strncasecmp` with ASCII case folding, bounded by `n`.
pub unsafe fn strncasecmp_96(a: *const c_char, b: *const c_char, n: usize) -> i32 {
    unsafe {
        let mut i = 0usize;
        while i < n {
            let ca = *a.add(i) as u8;
            let cb = *b.add(i) as u8;
            let fa = if (b'A'..=b'Z').contains(&ca) { ca + 32 } else { ca };
            let fb = if (b'A'..=b'Z').contains(&cb) { cb + 32 } else { cb };
            if fa != fb {
                return fa as i32 - fb as i32;
            }
            if ca == 0 {
                return 0;
            }
            i += 1;
        }
        0
    }
}

/// `snprintf` for the two percent-s pairs sites the profile writer reaches.
pub unsafe fn cnc_snprintf(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg0: *const c_char,
    arg1: *const c_char,
) -> i32 {
    unsafe {
        if dst.is_null() || size == 0 {
            return 0;
        }
        let args: [*const c_char; 2] = [arg0, arg1];
        let mut used = 0usize;
        let mut written = 0usize;
        let mut cursor = fmt;
        while *cursor != 0 {
            let ch = *cursor;
            cursor = cursor.add(1);
            if ch == b'%' as c_char {
                let conv = *cursor;
                if conv != 0 {
                    cursor = cursor.add(1);
                }
                if conv == b's' as c_char {
                    let s = args[used.min(1)];
                    used += 1;
                    let mut sc = s;
                    while !sc.is_null() && *sc != 0 {
                        if written + 1 < size {
                            *dst.add(written) = *sc;
                            written += 1;
                        }
                        sc = sc.add(1);
                    }
                    continue;
                }
                if conv == b'%' as c_char {
                    if written + 1 < size {
                        *dst.add(written) = b'%' as c_char;
                        written += 1;
                    }
                    continue;
                }
                continue;
            }
            if written + 1 < size {
                *dst.add(written) = ch;
                written += 1;
            }
        }
        *dst.add(written) = 0;
        written as i32
    }
}
