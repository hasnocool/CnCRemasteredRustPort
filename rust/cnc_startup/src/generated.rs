use std::ffi::{c_char, c_void};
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
pub struct INIClass {}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub IsLibrary: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();
                (*StubRecord_2_get_mut()).KeyboardNews.postfix_inc();
                __v
            }
        }
    }
}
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
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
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
pub struct MFCD {}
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
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub AllowSolo: i32,
    pub IsBridge: i32,
    pub BridgeNet: IPXAddressClass,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsFromInstall: i32,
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
struct StubRamFreeValue_40_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRamFreeValue_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRamFreeValue_40_SyncCell<T> {}
unsafe impl<T> Send for StubRamFreeValue_40_SyncCell<T> {}

unsafe fn __static_init_StubRamFreeValue_40() -> StubRamFreeValue_40_SyncCell<i64> {
    StubRamFreeValue_40_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static StubRamFreeValue_40: std::sync::OnceLock<StubRamFreeValue_40_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRamFreeValue_40_get() -> &'static i64 {
    &StubRamFreeValue_40.get_or_init(|| unsafe { __static_init_StubRamFreeValue_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRamFreeValue_40_get_mut() -> &'static mut i64 {
    let cell = StubRamFreeValue_40.get_or_init(|| unsafe { __static_init_StubRamFreeValue_40() });
    &mut (*(cell as *const StubRamFreeValue_40_SyncCell<i64> as *mut StubRamFreeValue_40_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubParseResult_41_SyncCell<T>(T);
impl<T> std::ops::Deref for StubParseResult_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubParseResult_41_SyncCell<T> {}
unsafe impl<T> Send for StubParseResult_41_SyncCell<T> {}

unsafe fn __static_init_StubParseResult_41() -> StubParseResult_41_SyncCell<bool> {
    StubParseResult_41_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static StubParseResult_41: std::sync::OnceLock<StubParseResult_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubParseResult_41_get() -> &'static bool {
    &StubParseResult_41.get_or_init(|| unsafe { __static_init_StubParseResult_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubParseResult_41_get_mut() -> &'static mut bool {
    let cell = StubParseResult_41.get_or_init(|| unsafe { __static_init_StubParseResult_41() });
    &mut (*(cell as *const StubParseResult_41_SyncCell<bool> as *mut StubParseResult_41_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDiskFreeValue_42_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDiskFreeValue_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDiskFreeValue_42_SyncCell<T> {}
unsafe impl<T> Send for StubDiskFreeValue_42_SyncCell<T> {}

unsafe fn __static_init_StubDiskFreeValue_42() -> StubDiskFreeValue_42_SyncCell<i64> {
    StubDiskFreeValue_42_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static StubDiskFreeValue_42: std::sync::OnceLock<StubDiskFreeValue_42_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDiskFreeValue_42_get() -> &'static i64 {
    &StubDiskFreeValue_42.get_or_init(|| unsafe { __static_init_StubDiskFreeValue_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDiskFreeValue_42_get_mut() -> &'static mut i64 {
    let cell = StubDiskFreeValue_42.get_or_init(|| unsafe { __static_init_StubDiskFreeValue_42() });
    &mut (*(cell as *const StubDiskFreeValue_42_SyncCell<i64> as *mut StubDiskFreeValue_42_SyncCell<i64>)).0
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
struct StubAudioResult_43_SyncCell<T>(T);
impl<T> std::ops::Deref for StubAudioResult_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubAudioResult_43_SyncCell<T> {}
unsafe impl<T> Send for StubAudioResult_43_SyncCell<T> {}

unsafe fn __static_init_StubAudioResult_43() -> StubAudioResult_43_SyncCell<bool> {
    StubAudioResult_43_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static StubAudioResult_43: std::sync::OnceLock<StubAudioResult_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubAudioResult_43_get() -> &'static bool {
    &StubAudioResult_43.get_or_init(|| unsafe { __static_init_StubAudioResult_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubAudioResult_43_get_mut() -> &'static mut bool {
    let cell = StubAudioResult_43.get_or_init(|| unsafe { __static_init_StubAudioResult_43() });
    &mut (*(cell as *const StubAudioResult_43_SyncCell<bool> as *mut StubAudioResult_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDDEGameInfo_44_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDDEGameInfo_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDDEGameInfo_44_SyncCell<T> {}
unsafe impl<T> Send for StubDDEGameInfo_44_SyncCell<T> {}

unsafe fn __static_init_StubDDEGameInfo_44() -> StubDDEGameInfo_44_SyncCell<bool> {
    StubDDEGameInfo_44_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static StubDDEGameInfo_44: std::sync::OnceLock<StubDDEGameInfo_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDDEGameInfo_44_get() -> &'static bool {
    &StubDDEGameInfo_44.get_or_init(|| unsafe { __static_init_StubDDEGameInfo_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDDEGameInfo_44_get_mut() -> &'static mut bool {
    let cell = StubDDEGameInfo_44.get_or_init(|| unsafe { __static_init_StubDDEGameInfo_44() });
    &mut (*(cell as *const StubDDEGameInfo_44_SyncCell<bool> as *mut StubDDEGameInfo_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResults_45_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResults_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResults_45_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResults_45_SyncCell<T> {}

unsafe fn __static_init_StubVideoResults_45() -> StubVideoResults_45_SyncCell<[i32; 8]> {
    StubVideoResults_45_SyncCell(unsafe {  [0_i32; 8] 
    })
}

/// The static, initialised exactly once.
pub static StubVideoResults_45: std::sync::OnceLock<StubVideoResults_45_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResults_45_get() -> &'static [i32; 8] {
    &StubVideoResults_45.get_or_init(|| unsafe { __static_init_StubVideoResults_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResults_45_get_mut() -> &'static mut [i32; 8] {
    let cell = StubVideoResults_45.get_or_init(|| unsafe { __static_init_StubVideoResults_45() });
    &mut (*(cell as *const StubVideoResults_45_SyncCell<[i32; 8]> as *mut StubVideoResults_45_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResultCount_46_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResultCount_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResultCount_46_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResultCount_46_SyncCell<T> {}

unsafe fn __static_init_StubVideoResultCount_46() -> StubVideoResultCount_46_SyncCell<i32> {
    StubVideoResultCount_46_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubVideoResultCount_46: std::sync::OnceLock<StubVideoResultCount_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultCount_46_get() -> &'static i32 {
    &StubVideoResultCount_46.get_or_init(|| unsafe { __static_init_StubVideoResultCount_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultCount_46_get_mut() -> &'static mut i32 {
    let cell = StubVideoResultCount_46.get_or_init(|| unsafe { __static_init_StubVideoResultCount_46() });
    &mut (*(cell as *const StubVideoResultCount_46_SyncCell<i32> as *mut StubVideoResultCount_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVideoResultIndex_47_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVideoResultIndex_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVideoResultIndex_47_SyncCell<T> {}
unsafe impl<T> Send for StubVideoResultIndex_47_SyncCell<T> {}

unsafe fn __static_init_StubVideoResultIndex_47() -> StubVideoResultIndex_47_SyncCell<i32> {
    StubVideoResultIndex_47_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubVideoResultIndex_47: std::sync::OnceLock<StubVideoResultIndex_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultIndex_47_get() -> &'static i32 {
    &StubVideoResultIndex_47.get_or_init(|| unsafe { __static_init_StubVideoResultIndex_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVideoResultIndex_47_get_mut() -> &'static mut i32 {
    let cell = StubVideoResultIndex_47.get_or_init(|| unsafe { __static_init_StubVideoResultIndex_47() });
    &mut (*(cell as *const StubVideoResultIndex_47_SyncCell<i32> as *mut StubVideoResultIndex_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExePath_48_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExePath_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExePath_48_SyncCell<T> {}
unsafe impl<T> Send for StubExePath_48_SyncCell<T> {}

unsafe fn __static_init_StubExePath_48() -> StubExePath_48_SyncCell<[c_char; 256]> {
    StubExePath_48_SyncCell(unsafe {  [(0 as c_char); 256] 
    })
}

/// The static, initialised exactly once.
pub static StubExePath_48: std::sync::OnceLock<StubExePath_48_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExePath_48_get() -> &'static [c_char; 256] {
    &StubExePath_48.get_or_init(|| unsafe { __static_init_StubExePath_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExePath_48_get_mut() -> &'static mut [c_char; 256] {
    let cell = StubExePath_48.get_or_init(|| unsafe { __static_init_StubExePath_48() });
    &mut (*(cell as *const StubExePath_48_SyncCell<[c_char; 256]> as *mut StubExePath_48_SyncCell<[c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RedAlertINI_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RedAlertINI_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RedAlertINI_3_SyncCell<T> {}
unsafe impl<T> Send for RedAlertINI_3_SyncCell<T> {}

unsafe fn __static_init_RedAlertINI_3() -> RedAlertINI_3_SyncCell<[c_char; 260]> {
    RedAlertINI_3_SyncCell(unsafe {  [(0 as c_char); 260] 
    })
}

/// The static, initialised exactly once.
pub static RedAlertINI_3: std::sync::OnceLock<RedAlertINI_3_SyncCell<[c_char; 260]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RedAlertINI_3_get() -> &'static [c_char; 260] {
    &RedAlertINI_3.get_or_init(|| unsafe { __static_init_RedAlertINI_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RedAlertINI_3_get_mut() -> &'static mut [c_char; 260] {
    let cell = RedAlertINI_3.get_or_init(|| unsafe { __static_init_RedAlertINI_3() });
    &mut (*(cell as *const RedAlertINI_3_SyncCell<[c_char; 260]> as *mut RedAlertINI_3_SyncCell<[c_char; 260]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewConfig_4_SyncCell<T>(T);
impl<T> std::ops::Deref for NewConfig_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewConfig_4_SyncCell<T> {}
unsafe impl<T> Send for NewConfig_4_SyncCell<T> {}

unsafe fn __static_init_NewConfig_4() -> NewConfig_4_SyncCell<NewConfigType> {
    NewConfig_4_SyncCell(unsafe {  <NewConfigType>::default() 
    })
}

/// The static, initialised exactly once.
pub static NewConfig_4: std::sync::OnceLock<NewConfig_4_SyncCell<NewConfigType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_4_get() -> &'static NewConfigType {
    &NewConfig_4.get_or_init(|| unsafe { __static_init_NewConfig_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_4_get_mut() -> &'static mut NewConfigType {
    let cell = NewConfig_4.get_or_init(|| unsafe { __static_init_NewConfig_4() });
    &mut (*(cell as *const NewConfig_4_SyncCell<NewConfigType> as *mut NewConfig_4_SyncCell<NewConfigType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_5_SyncCell<T> {}
unsafe impl<T> Send for Session_5_SyncCell<T> {}

unsafe fn __static_init_Session_5() -> Session_5_SyncCell<SessionClass> {
    Session_5_SyncCell(unsafe { 
    {
        let mut __v: SessionClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_5: std::sync::OnceLock<Session_5_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_5_get() -> &'static SessionClass {
    &Session_5.get_or_init(|| unsafe { __static_init_Session_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_5_get_mut() -> &'static mut SessionClass {
    let cell = Session_5.get_or_init(|| unsafe { __static_init_Session_5() });
    &mut (*(cell as *const Session_5_SyncCell<SessionClass> as *mut Session_5_SyncCell<SessionClass>)).0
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
struct Keyboard_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_9_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_9_SyncCell<T> {}

unsafe fn __static_init_Keyboard_9() -> Keyboard_9_SyncCell<*mut KeyboardClass> {
    Keyboard_9_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Keyboard_9: std::sync::OnceLock<Keyboard_9_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_9_get() -> &'static *mut KeyboardClass {
    &Keyboard_9.get_or_init(|| unsafe { __static_init_Keyboard_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_9_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_9.get_or_init(|| unsafe { __static_init_Keyboard_9() });
    &mut (*(cell as *const Keyboard_9_SyncCell<*mut KeyboardClass> as *mut Keyboard_9_SyncCell<*mut KeyboardClass>)).0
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
struct BlackPalette_17_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_17_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_17_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_17() -> BlackPalette_17_SyncCell<PaletteClass> {
    BlackPalette_17_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_17: std::sync::OnceLock<BlackPalette_17_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_17_get() -> &'static PaletteClass {
    &BlackPalette_17.get_or_init(|| unsafe { __static_init_BlackPalette_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_17_get_mut() -> &'static mut PaletteClass {
    let cell = BlackPalette_17.get_or_init(|| unsafe { __static_init_BlackPalette_17() });
    &mut (*(cell as *const BlackPalette_17_SyncCell<PaletteClass> as *mut BlackPalette_17_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_18_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_18_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_18_SyncCell<T> {}

unsafe fn __static_init_DDEServer_18() -> DDEServer_18_SyncCell<DDEServerClass> {
    DDEServer_18_SyncCell(unsafe { 
        {
            let mut __v: DDEServerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DDEServer_18: std::sync::OnceLock<DDEServer_18_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_18_get() -> &'static DDEServerClass {
    &DDEServer_18.get_or_init(|| unsafe { __static_init_DDEServer_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_18_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_18.get_or_init(|| unsafe { __static_init_DDEServer_18() });
    &mut (*(cell as *const DDEServer_18_SyncCell<DDEServerClass> as *mut DDEServer_18_SyncCell<DDEServerClass>)).0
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
struct _ShapeBuffer_20_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_20_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_20_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_20() -> _ShapeBuffer_20_SyncCell<*mut u8> {
    _ShapeBuffer_20_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_20: std::sync::OnceLock<_ShapeBuffer_20_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_20_get() -> &'static *mut u8 {
    &_ShapeBuffer_20.get_or_init(|| unsafe { __static_init__ShapeBuffer_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_20_get_mut() -> &'static mut *mut u8 {
    let cell = _ShapeBuffer_20.get_or_init(|| unsafe { __static_init__ShapeBuffer_20() });
    &mut (*(cell as *const _ShapeBuffer_20_SyncCell<*mut u8> as *mut _ShapeBuffer_20_SyncCell<*mut u8>)).0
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

unsafe fn __static_init_ReadyToQuit_24() -> ReadyToQuit_24_SyncCell<i32> {
    ReadyToQuit_24_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ReadyToQuit_24: std::sync::OnceLock<ReadyToQuit_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_24_get() -> &'static i32 {
    &ReadyToQuit_24.get_or_init(|| unsafe { __static_init_ReadyToQuit_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_24_get_mut() -> &'static mut i32 {
    let cell = ReadyToQuit_24.get_or_init(|| unsafe { __static_init_ReadyToQuit_24() });
    &mut (*(cell as *const ReadyToQuit_24_SyncCell<i32> as *mut ReadyToQuit_24_SyncCell<i32>)).0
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
struct RunningFromEditor_26_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningFromEditor_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningFromEditor_26_SyncCell<T> {}
unsafe impl<T> Send for RunningFromEditor_26_SyncCell<T> {}

unsafe fn __static_init_RunningFromEditor_26() -> RunningFromEditor_26_SyncCell<bool> {
    RunningFromEditor_26_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningFromEditor_26: std::sync::OnceLock<RunningFromEditor_26_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_26_get() -> &'static bool {
    &RunningFromEditor_26.get_or_init(|| unsafe { __static_init_RunningFromEditor_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_26_get_mut() -> &'static mut bool {
    let cell = RunningFromEditor_26.get_or_init(|| unsafe { __static_init_RunningFromEditor_26() });
    &mut (*(cell as *const RunningFromEditor_26_SyncCell<bool> as *mut RunningFromEditor_26_SyncCell<bool>)).0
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BigShapeBufferStart_36_SyncCell<T>(T);
impl<T> std::ops::Deref for BigShapeBufferStart_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BigShapeBufferStart_36_SyncCell<T> {}
unsafe impl<T> Send for BigShapeBufferStart_36_SyncCell<T> {}

unsafe fn __static_init_BigShapeBufferStart_36() -> BigShapeBufferStart_36_SyncCell<*mut c_char> {
    BigShapeBufferStart_36_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BigShapeBufferStart_36: std::sync::OnceLock<BigShapeBufferStart_36_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_36_get() -> &'static *mut c_char {
    &BigShapeBufferStart_36.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_36_get_mut() -> &'static mut *mut c_char {
    let cell = BigShapeBufferStart_36.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_36() });
    &mut (*(cell as *const BigShapeBufferStart_36_SyncCell<*mut c_char> as *mut BigShapeBufferStart_36_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferStart_37_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferStart_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferStart_37_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferStart_37_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferStart_37() -> TheaterShapeBufferStart_37_SyncCell<*mut c_char> {
    TheaterShapeBufferStart_37_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferStart_37: std::sync::OnceLock<TheaterShapeBufferStart_37_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_37_get() -> &'static *mut c_char {
    &TheaterShapeBufferStart_37.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_37_get_mut() -> &'static mut *mut c_char {
    let cell = TheaterShapeBufferStart_37.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_37() });
    &mut (*(cell as *const TheaterShapeBufferStart_37_SyncCell<*mut c_char> as *mut TheaterShapeBufferStart_37_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseBigShapeBuffer_38_SyncCell<T>(T);
impl<T> std::ops::Deref for UseBigShapeBuffer_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseBigShapeBuffer_38_SyncCell<T> {}
unsafe impl<T> Send for UseBigShapeBuffer_38_SyncCell<T> {}

unsafe fn __static_init_UseBigShapeBuffer_38() -> UseBigShapeBuffer_38_SyncCell<i32> {
    UseBigShapeBuffer_38_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static UseBigShapeBuffer_38: std::sync::OnceLock<UseBigShapeBuffer_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_38_get() -> &'static i32 {
    &UseBigShapeBuffer_38.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_38_get_mut() -> &'static mut i32 {
    let cell = UseBigShapeBuffer_38.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_38() });
    &mut (*(cell as *const UseBigShapeBuffer_38_SyncCell<i32> as *mut UseBigShapeBuffer_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_39_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_39_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_39_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_39() -> IsTheaterShape_39_SyncCell<bool> {
    IsTheaterShape_39_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_39: std::sync::OnceLock<IsTheaterShape_39_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_39_get() -> &'static bool {
    &IsTheaterShape_39.get_or_init(|| unsafe { __static_init_IsTheaterShape_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_39_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_39.get_or_init(|| unsafe { __static_init_IsTheaterShape_39() });
    &mut (*(cell as *const IsTheaterShape_39_SyncCell<bool> as *mut IsTheaterShape_39_SyncCell<bool>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StubINIEntry {
    pub Section: [c_char; 64],
    pub Entry: [c_char; 64],
    pub Value: [c_char; 256],
}
impl Default for StubINIEntry {
    fn default() -> Self {
        unsafe {
            StubINIEntry {
                Section: [(0 as c_char); 64],
                Entry: [(0 as c_char); 64],
                Value: [(0 as c_char); 256],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubINITable_49_SyncCell<T>(T);
impl<T> std::ops::Deref for StubINITable_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubINITable_49_SyncCell<T> {}
unsafe impl<T> Send for StubINITable_49_SyncCell<T> {}

unsafe fn __static_init_StubINITable_49() -> StubINITable_49_SyncCell<[StubINIEntry; 64]> {
    StubINITable_49_SyncCell(unsafe {  [<StubINIEntry>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static StubINITable_49: std::sync::OnceLock<StubINITable_49_SyncCell<[StubINIEntry; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubINITable_49_get() -> &'static [StubINIEntry; 64] {
    &StubINITable_49.get_or_init(|| unsafe { __static_init_StubINITable_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubINITable_49_get_mut() -> &'static mut [StubINIEntry; 64] {
    let cell = StubINITable_49.get_or_init(|| unsafe { __static_init_StubINITable_49() });
    &mut (*(cell as *const StubINITable_49_SyncCell<[StubINIEntry; 64]> as *mut StubINITable_49_SyncCell<[StubINIEntry; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubINICount_50_SyncCell<T>(T);
impl<T> std::ops::Deref for StubINICount_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubINICount_50_SyncCell<T> {}
unsafe impl<T> Send for StubINICount_50_SyncCell<T> {}

unsafe fn __static_init_StubINICount_50() -> StubINICount_50_SyncCell<i32> {
    StubINICount_50_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubINICount_50: std::sync::OnceLock<StubINICount_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubINICount_50_get() -> &'static i32 {
    &StubINICount_50.get_or_init(|| unsafe { __static_init_StubINICount_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubINICount_50_get_mut() -> &'static mut i32 {
    let cell = StubINICount_50.get_or_init(|| unsafe { __static_init_StubINICount_50() });
    &mut (*(cell as *const StubINICount_50_SyncCell<i32> as *mut StubINICount_50_SyncCell<i32>)).0
}
pub unsafe fn stub_copy_0(mut dst: *mut c_char, mut src: *const c_char, mut size: u32) {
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
            } as c_char);
            if (!(src).is_null()) && (((*src.offset((i) as isize)) as i32) == (0)) {
                return;
            }
        }
        i.postfix_inc();
    }
    (*dst.offset(((size).wrapping_sub(1_u32)) as isize)) = (0 as c_char);
}
pub unsafe fn Stub_INI_Clear_51() {
    (*StubINICount_50_get_mut()) = 0;
}
pub unsafe fn Stub_INI_Set_52(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut value: *const c_char,
) {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (*StubINICount_50_get_mut())) {
        'for_body: {
            if ((cnc_strcmp(
                ((*StubINITable_49_get_mut())[(i) as usize]
                    .Section
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
                && ((cnc_strcmp(
                    ((*StubINITable_49_get_mut())
                        [(i) as usize]
                        .Entry
                        .as_mut_ptr())
                    .cast_const(),
                    entry,
                )) == (0))
            {
                (unsafe {
                    let _dst: *mut c_char =
                        (*StubINITable_49_get_mut())
                            [(i) as usize]
                            .Value
                            .as_mut_ptr();
                    let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
                    stub_copy_0(_dst, value, _size)
                });
                return;
            }
        }
        i.postfix_inc();
    }
    if ((*StubINICount_50_get_mut()) < (64)) {
        (unsafe {
            let _dst: *mut c_char =
                (*StubINITable_49_get_mut())
                    [(*StubINICount_50_get_mut()) as usize]
                    .Section
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
            stub_copy_0(_dst, section, _size)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*StubINITable_49_get_mut())
                    [(*StubINICount_50_get_mut()) as usize]
                    .Entry
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
            stub_copy_0(_dst, entry, _size)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*StubINITable_49_get_mut())
                    [(*StubINICount_50_get_mut()) as usize]
                    .Value
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
            stub_copy_0(_dst, value, _size)
        });
        (*StubINICount_50_get_mut()).postfix_inc();
    }
}
pub unsafe fn stub_ini_find_53(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> *const c_char {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (*StubINICount_50_get_mut())) {
        'for_body: {
            if ((cnc_strcmp(
                ((*StubINITable_49_get_mut())[(i) as usize]
                    .Section
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
                && ((cnc_strcmp(
                    ((*StubINITable_49_get_mut())
                        [(i) as usize]
                        .Entry
                        .as_mut_ptr())
                    .cast_const(),
                    entry,
                )) == (0))
            {
                return ((*StubINITable_49_get_mut())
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
    (*StubVideoResultCount_46_get_mut()) =
        if ((count) < (8)) { count } else { 8 };
    (*StubVideoResultIndex_47_get_mut()) = 0;
    i = 0;
    'loop_: while ((i) < (*StubVideoResultCount_46_get_mut()))
    {
        'for_body: {
            (*StubVideoResults_45_get_mut())[(i) as usize] =
                (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_Reset_55() {
    {
        let mut byte_0 = ((&raw mut (*StubRecord_2_get_mut())
            as *mut StartupStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<StartupStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*StubRecord_2_get_mut())
            as *mut StartupStubRecord) as *mut c_void)
    };
    (*StubRamFreeValue_40_get_mut()) = 20000000_i64;
    (*StubParseResult_41_get_mut()) = true;
    (*StubDiskFreeValue_42_get_mut()) = 20000000_i64;
    (*StubConfigAvailable_1_get_mut()) = true;
    (*StubAudioResult_43_get_mut()) = true;
    (*StubDDEGameInfo_44_get_mut()) = false;
    (*StubVideoResultCount_46_get_mut()) = 0;
    (*StubVideoResultIndex_47_get_mut()) = 0;
    (unsafe {
        cnc_strcpy(
            (*StubExePath_48_get_mut()).as_mut_ptr(),
            c"C:\\REDALERT.EXE".as_ptr(),
        )
    });
    (unsafe { Stub_INI_Clear_51() });
}
pub unsafe fn Memory_Error_Handler_57() {
    (*StubRecord_2_get_mut())
        .GlyphXPrintCalls
        .postfix_inc();
}

impl INIClass {
pub unsafe fn Load_2(this: *mut Self, file: *mut RawFileClass) -> bool {
        (*StubRecord_2_get_mut())
            .IniLoads
            .postfix_inc();
        return true;
    }
pub unsafe fn Load_3(this: *mut Self, file: *mut FileClass) -> bool {
        (*StubRecord_2_get_mut())
            .IniLoads
            .postfix_inc();
        return true;
    }
pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut value: *const c_char = (unsafe { stub_ini_find_53(section, entry) });
        if (value).is_null() {
            return defvalue;
        }
        return ((cnc_strcmp(value, c"true".as_ptr())) == (0))
            || ((cnc_strcmp(value, c"1".as_ptr())) == (0));
    }
pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut value: *const c_char = (unsafe { stub_ini_find_53(section, entry) });
        if (value).is_null() {
            return defvalue;
        }
        return (unsafe { cnc_atoi(value) });
    }
pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
        mut buffer: *mut c_char,
        mut size: u32,
    ) -> bool {
        let mut value: *const c_char = (unsafe { stub_ini_find_53(section, entry) });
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
pub unsafe fn Put_Bool(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: bool,
    ) {
        (*StubRecord_2_get_mut())
            .IniPutBools
            .postfix_inc();
        (*StubRecord_2_get_mut()).LastPutBoolValue =
            if value { 1 } else { 0 };
        (unsafe {
            let _dst: *mut c_char =
                (*StubRecord_2_get_mut())
                    .LastPutBoolSection
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
            stub_copy_0(_dst, section, _size)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*StubRecord_2_get_mut())
                    .LastPutBoolEntry
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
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
pub unsafe fn Save_8(this: *mut Self, file: *mut RawFileClass) -> bool {
        (*StubRecord_2_get_mut())
            .IniSaves
            .postfix_inc();
        return true;
    }
pub unsafe fn Save_9(this: *mut Self, file: *mut FileClass) -> bool {
        (*StubRecord_2_get_mut())
            .IniSaves
            .postfix_inc();
        return true;
    }
}

impl KeyboardClass {
pub unsafe fn Get(this: *mut Self) -> i32 {
        (*StubRecord_2_get_mut())
            .KeyboardGets
            .postfix_inc();
        return 0;
    }
pub unsafe fn Check(this: *mut Self) {
        (*StubRecord_2_get_mut())
            .KeyboardChecks
            .postfix_inc();
        (*ReadyToQuit_24_get_mut()) = 0;
    }
pub unsafe fn Clear(this: *mut Self) {}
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

impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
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
        return (*StubDDEGameInfo_44_get_mut());
    }
}
impl MFCD {
    pub unsafe fn Free_All() {
        (*StubRecord_2_get_mut())
            .MFCDFreeAllCalls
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
pub unsafe fn Ram_Free_59(mut type_: i32) -> i64 {
    (*StubRecord_2_get_mut())
        .RamFreeCalls
        .postfix_inc();
    return (*StubRamFreeValue_40_get_mut());
}
pub unsafe fn Parse_Command_Line_60(mut argc: i32, mut argv: *mut *mut c_char) -> bool {
    (*StubRecord_2_get_mut())
        .ParseCalls
        .postfix_inc();
    return (*StubParseResult_41_get_mut());
}
pub unsafe fn Disk_Space_Available_61() -> i64 {
    (*StubRecord_2_get_mut())
        .DiskCalls
        .postfix_inc();
    return (*StubDiskFreeValue_42_get_mut());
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
    return (*StubAudioResult_43_get_mut());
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
    if ((*StubVideoResultIndex_47_get_mut())
        < (*StubVideoResultCount_46_get_mut()))
    {
        let mut result: i32 = (*StubVideoResults_45_get_mut())
            [(*StubVideoResultIndex_47_get_mut()) as usize];
        (*StubVideoResultIndex_47_get_mut()).postfix_inc();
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
    file: *mut FileClass,
    mut config: *mut NewConfigType,
) -> bool {
    (*StubRecord_2_get_mut())
        .ConfigReadCalls
        .postfix_inc();
    return true;
}
pub unsafe fn Main_Game_67(mut argc: i32, mut argv: *mut *mut c_char) {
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
pub unsafe fn Check_From_WChat_68(mut file: *mut c_char) {
    (*StubRecord_2_get_mut())
        .CheckWChatCalls
        .postfix_inc();
}
pub unsafe fn GlyphX_Debug_Print_69(mut text: *const c_char) {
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
pub unsafe fn Sound_End_70() {
    (*StubRecord_2_get_mut())
        .SoundEndCalls
        .postfix_inc();
}
pub unsafe fn Free_Heaps_71() {
    (*StubRecord_2_get_mut())
        .FreeHeapsCalls
        .postfix_inc();
}
pub unsafe fn DLL_Shutdown_72() {
    (*StubRecord_2_get_mut())
        .DLLShutdownCalls
        .postfix_inc();
}
pub unsafe fn Free_73(mut ptr: *mut c_void) {
    cnc_free(ptr);
}
pub unsafe fn MessageBox_74(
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
    return 1;
}
pub unsafe fn PostMessage_75(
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
pub unsafe fn GetModuleFileName_76(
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
            ((*StubExePath_48_get_mut()).as_mut_ptr())
                .cast_const(),
            _size,
        )
    });
    if (!(buffer).is_null()) && (size != 0) {
        (unsafe {
            stub_copy_0(
                buffer,
                ((*StubExePath_48_get_mut()).as_mut_ptr())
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
pub unsafe fn getch_77() -> i32 {
    return 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProgramInstance_79_SyncCell<T>(T);
impl<T> std::ops::Deref for ProgramInstance_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProgramInstance_79_SyncCell<T> {}
unsafe impl<T> Send for ProgramInstance_79_SyncCell<T> {}

unsafe fn __static_init_ProgramInstance_79() -> ProgramInstance_79_SyncCell<*mut c_void> {
    ProgramInstance_79_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ProgramInstance_79: std::sync::OnceLock<ProgramInstance_79_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProgramInstance_79_get() -> &'static *mut c_void {
    &ProgramInstance_79.get_or_init(|| unsafe { __static_init_ProgramInstance_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProgramInstance_79_get_mut() -> &'static mut *mut c_void {
    let cell = ProgramInstance_79.get_or_init(|| unsafe { __static_init_ProgramInstance_79() });
    &mut (*(cell as *const ProgramInstance_79_SyncCell<*mut c_void> as *mut ProgramInstance_79_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VideoBackBufferAllowed_80_SyncCell<T>(T);
impl<T> std::ops::Deref for VideoBackBufferAllowed_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VideoBackBufferAllowed_80_SyncCell<T> {}
unsafe impl<T> Send for VideoBackBufferAllowed_80_SyncCell<T> {}

unsafe fn __static_init_VideoBackBufferAllowed_80() -> VideoBackBufferAllowed_80_SyncCell<bool> {
    VideoBackBufferAllowed_80_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static VideoBackBufferAllowed_80: std::sync::OnceLock<VideoBackBufferAllowed_80_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VideoBackBufferAllowed_80_get() -> &'static bool {
    &VideoBackBufferAllowed_80.get_or_init(|| unsafe { __static_init_VideoBackBufferAllowed_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VideoBackBufferAllowed_80_get_mut() -> &'static mut bool {
    let cell = VideoBackBufferAllowed_80.get_or_init(|| unsafe { __static_init_VideoBackBufferAllowed_80() });
    &mut (*(cell as *const VideoBackBufferAllowed_80_SyncCell<bool> as *mut VideoBackBufferAllowed_80_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProgEndCalled_81_SyncCell<T>(T);
impl<T> std::ops::Deref for ProgEndCalled_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProgEndCalled_81_SyncCell<T> {}
unsafe impl<T> Send for ProgEndCalled_81_SyncCell<T> {}

unsafe fn __static_init_ProgEndCalled_81() -> ProgEndCalled_81_SyncCell<bool> {
    ProgEndCalled_81_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ProgEndCalled_81: std::sync::OnceLock<ProgEndCalled_81_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_81_get() -> &'static bool {
    &ProgEndCalled_81.get_or_init(|| unsafe { __static_init_ProgEndCalled_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProgEndCalled_81_get_mut() -> &'static mut bool {
    let cell = ProgEndCalled_81.get_or_init(|| unsafe { __static_init_ProgEndCalled_81() });
    &mut (*(cell as *const ProgEndCalled_81_SyncCell<bool> as *mut ProgEndCalled_81_SyncCell<bool>)).0
}
pub unsafe fn DllMain_82(
    mut instance: *mut c_void,
    mut fdwReason: u32,
    mut lpvReserved: *mut c_void,
) -> i32 {
    lpvReserved;
    'switch: {
        match { fdwReason } {
            __v if __v == 1_u32 => {
                (*ProgramInstance_79_get_mut()) = instance;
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
                (unsafe { MFCD::Free_All() });
                if !(*BigShapeBufferStart_36_get_mut())
                    .is_null()
                {
                    (unsafe {
                        Free_73(
                            ((*BigShapeBufferStart_36_get_mut()) as *mut c_void),
                        )
                    });
                    (*BigShapeBufferStart_36_get_mut()) =
                        std::ptr::null_mut();
                }
                if !(*TheaterShapeBufferStart_37_get_mut())
                    .is_null()
                {
                    (unsafe {
                        Free_73(
                            ((*TheaterShapeBufferStart_37_get_mut()) as *mut c_void),
                        )
                    });
                    (*TheaterShapeBufferStart_37_get_mut()) =
                        std::ptr::null_mut();
                }
                if !(*_ShapeBuffer_20_get_mut()).is_null() {
                    {
                        let mut __p = (*_ShapeBuffer_20_get_mut());
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<u8>(),
                            )))
                        }
                    };
                    (*_ShapeBuffer_20_get_mut()) =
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
pub unsafe fn DLL_Startup_83(mut command_line_in: *const c_char) -> i32 {
    (*RunningAsDLL_25_get_mut()) = true;
    let mut command_show: i32 = 0;
    let mut instance: *mut c_void =
        (*ProgramInstance_79_get_mut());
    let mut command_line: [c_char; 1024] = [(0 as c_char); 1024];
    (unsafe { cnc_strcpy(command_line.as_mut_ptr(), command_line_in) });
    (*SpawnedFromWChat_27_get_mut()) = false;
    if ((unsafe { Ram_Free_59(0) }) < (7000000_i64)) {
        (unsafe { cnc_printf_plain(c"Insufficient RAM available.\n".as_ptr()) });
        return (1);
    }
    if (!((cnc_strstr(command_line.as_mut_ptr(), c"f:\\projects\\c&c0".as_ptr())).is_null()))
        || (!((cnc_strstr(command_line.as_mut_ptr(), c"F:\\PROJECTS\\C&C0".as_ptr())).is_null()))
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
    let mut command_char: c_char = (0 as c_char);
    let mut argv: [*mut c_char; 20] = [std::ptr::null_mut(); 20];
    let mut path_to_exe: [c_char; 132] = [(0 as c_char); 132];
    (*ProgramInstance_79_get_mut()) = instance;
    (unsafe {
        GetModuleFileName_76(
            instance,
            (&mut path_to_exe[(0) as usize] as *mut c_char),
            132_u32,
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
        'loop__2: while __do_while || ((command_char as i32) == ((' ' as c_char) as i32)) {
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
            'loop__3: while __do_while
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
        let mut red_alert_file_path: *mut c_char = std::ptr::null_mut();
        if (*RunningFromEditor_26_get_mut()) {
            red_alert_file_path =
                (*RedAlertINI_3_get_mut()).as_mut_ptr();
        } else {
            red_alert_file_path = (c"REDALERT.INI".as_ptr()).cast_mut();
        }
        let mut cfile: RawFileClass = std::mem::zeroed();
    RawFileClass::construct_1(&raw mut cfile, (red_alert_file_path).cast_const());
        (*Keyboard_9_get_mut()) = {
            let mut __p: *mut KeyboardClass = Box::leak(Box::new(KeyboardClass::default()));
            __p
        };
        (unsafe { Check_Use_Compressed_Shapes_65() });
        if ((unsafe { Disk_Space_Available_61() }) < (8388608_i64)) {}
        if (unsafe { RawFileClass::Is_Available(&raw mut cfile) }) {
            (unsafe {
                Read_Private_Config_Struct_66(
                    (&raw mut cfile as *mut FileClass),
                    (&raw mut (*NewConfig_4_get_mut())
                        as *mut NewConfigType),
                )
            });
            (unsafe { Read_Setup_Options_84((&mut cfile as *mut RawFileClass)) });
            (unsafe {
                Create_Main_Window_62(
                    instance,
                    command_show,
                    (*ScreenWidth_21_get_mut()),
                    (*ScreenHeight_22_get_mut()),
                )
            });
            (*SoundOn_28_get_mut()) = (unsafe {
                Audio_Init_63(
                    (*MainWindow_23_get_mut()),
                    16,
                    false,
                    ((11025) * (2)),
                    0,
                )
            });
            let mut video_success: i32 = 0;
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
                (unsafe {
                    MessageBox_74(
                        (*MainWindow_23_get_mut()),
                        c"Error - Unable to set the video mode.".as_ptr(),
                        c"Red Alert".as_ptr(),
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
                return (1);
            }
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
            (*ScreenHeight_22_get_mut()) = 3072;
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
                        3072,
                        3072,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*HidPage_15_get_mut()),
                        (&raw mut (*HiddenPage_13_get_mut())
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
                        &raw mut (*SeenBuff_14_get_mut()),
                        (&raw mut (*VisiblePage_12_get_mut())
                            as *mut GraphicBufferClass),
                        0,
                        0,
                        3072,
                        3072,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Attach(
                        &raw mut (*HidPage_15_get_mut()),
                        (&raw mut (*HiddenPage_13_get_mut())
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
                    &raw mut (*Options_7_get_mut()),
                )
            });
            (*Memory_Error_34_get_mut()) =
                (Some(Memory_Error_Handler_57));
            (*WindowList_33_get_mut())[(0) as usize]
                [(0) as usize] = (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            });
            (*WindowList_33_get_mut())[(0) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            });
            (*WindowList_33_get_mut())[(5) as usize]
                [(0) as usize] = (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            });
            (*WindowList_33_get_mut())[(5) as usize]
                [(1) as usize] = (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*SeenBuff_14_get_mut()),
                )
            });
            if !(*RunningFromEditor_26_get_mut()) {
                (*WWMouse_10_get_mut()) = {
                    let mut __p: *mut WWMouseClass = Box::leak(Box::new(std::mem::zeroed()));
                    WWMouseClass::construct_1(
                        __p,
                        (&raw mut (*SeenBuff_14_get_mut())
                            as *mut GraphicBufferClass),
                        48,
                        48,
                    );
                    __p
                };
                (*MouseInstalled_29_get_mut()) = 1;
            }
            let mut ini: INIClass = std::mem::zeroed();
            (unsafe { INIClass::Load_2(&raw mut ini, &mut cfile) });
            if ((!((*Special_6_get_mut()).IsFromInstall != 0))
                && (((*Session_5_get_mut()).Type as i32)
                    != (GameEnum_GAME_TEN as i32)))
                && (((*Session_5_get_mut()).Type as i32)
                    != (GameEnum_GAME_MPATH as i32))
            {
                (*Special_6_get_mut()).IsFromInstall = ((unsafe {
                    INIClass::Get_Bool(&raw mut ini, c"Intro".as_ptr(), c"PlayIntro".as_ptr(), true)
                })
                    as i32);
            }
            (*SlowPalette_31_get_mut()) = (unsafe {
                INIClass::Get_Bool(
                    &raw mut ini,
                    c"Options".as_ptr(),
                    c"SlowPalette".as_ptr(),
                    false,
                )
            });
            if ((*Special_6_get_mut()).IsFromInstall != 0) {
                (*BreakoutAllowed_30_get_mut()) = true;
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
                    &raw mut (*DDEServer_18_get_mut()),
                )
            }) {
                (unsafe { Check_From_WChat_68(std::ptr::null_mut()) });
            } else {
            }
            if ((*Special_6_get_mut()).IsFromInstall != 0) {
                (*BreakoutAllowed_30_get_mut()) = true;
            }
            (*Memory_Error_Exit_35_get_mut()) =
                Some(Print_Error_End_Exit_85);
            (unsafe { Main_Game_67(argc, argv.as_mut_ptr()) });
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
                Some(Print_Error_Exit_86);
            (*ReadyToQuit_24_get_mut()) = 1;
            (unsafe {
                PostMessage_75(
                    (*MainWindow_23_get_mut()),
                    2_u32,
                    0_u32,
                    0_i64,
                )
            });
            let mut __do_while = true;
            'loop_: while __do_while
                || ((*ReadyToQuit_24_get_mut()) == (1))
            {
                __do_while = false;
                (unsafe {
                    KeyboardClass::Check(
                        &raw mut (*(*Keyboard_9_get_mut())),
                    )
                });
            }
            return (0);
        } else {
            if !(*RunningFromEditor_26_get_mut()) {
                cnc_puts(c"Run SETUP program first.\n".as_ptr());
                (unsafe {
                    KeyboardClass::Get(
                        &raw mut (*(*Keyboard_9_get_mut())),
                    )
                });
            }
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
    }
    return (0);
}
pub unsafe fn InitDDraw_87() -> bool {
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut (*VisiblePage_12_get_mut()),
            (*ScreenWidth_21_get_mut()),
            (*ScreenHeight_22_get_mut()),
            std::ptr::null_mut(),
            0,
            (((GBCEnum_GBC_VISIBLE as i32) | (GBCEnum_GBC_VIDEOMEM as i32)) as GBCEnum),
        )
    });
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut (*HiddenPage_13_get_mut()),
            (*ScreenWidth_21_get_mut()),
            (*ScreenHeight_22_get_mut()),
            std::ptr::null_mut(),
            0,
            (GBCEnum_GBC_VIDEOMEM as GBCEnum),
        )
    });
    (unsafe {
        GraphicBufferClass::Attach_DD_Surface(
            &raw mut (*VisiblePage_12_get_mut()),
            (&raw mut (*HiddenPage_13_get_mut())
                as *mut GraphicBufferClass),
        )
    });
    (unsafe {
        GraphicBufferClass::Attach(
            &raw mut (*SeenBuff_14_get_mut()),
            (&raw mut (*VisiblePage_12_get_mut())
                as *mut GraphicBufferClass),
            0,
            0,
            3072,
            3072,
        )
    });
    (unsafe {
        GraphicBufferClass::Attach(
            &raw mut (*HidPage_15_get_mut()),
            (&raw mut (*HiddenPage_13_get_mut())
                as *mut GraphicBufferClass),
            0,
            0,
            3072,
            3072,
        )
    });
    return true;
}
pub unsafe fn Prog_End_88(mut why: *const c_char, mut fatal: bool) {
    (unsafe { GlyphX_Debug_Print_69(c"Prog_End()".as_ptr()) });
    if !(why).is_null() {
        (unsafe { GlyphX_Debug_Print_69(why) });
    }
    if fatal {
        std::ptr::null_mut::<i32>().write(0);
    }
    if (((*Session_5_get_mut()).Type as i32)
        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        return;
    }
    (unsafe { Sound_End_70() });
    if !(*WWMouse_10_get_mut()).is_null() {
        {
            let mut __p = (*WWMouse_10_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*WWMouse_10_get_mut()) = std::ptr::null_mut();
    }
    if !(*WindowsTimer_11_get_mut()).is_null() {
        {
            let mut __p = (*WindowsTimer_11_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*WindowsTimer_11_get_mut()) = std::ptr::null_mut();
    }
    (*ProgEndCalled_81_get_mut()) = true;
}
pub unsafe fn Print_Error_End_Exit_85(mut string: *mut c_char) {
    (unsafe { Prog_End_88((string).cast_const(), true) });
    (unsafe { cnc_printf_s(c"%s\n".as_ptr(), string) });
    if !(*RunningAsDLL_25_get_mut()) {
        cpp2rust_exit(1);
    }
}
pub unsafe fn Print_Error_Exit_86(mut string: *mut c_char) {
    (unsafe { GlyphX_Debug_Print_69((string).cast_const()) });
    (unsafe { cnc_printf_s(c"%s\n".as_ptr(), string) });
    if !(*RunningAsDLL_25_get_mut()) {
        cpp2rust_exit(1);
    }
}
pub unsafe fn Emergency_Exit_89(mut code: i32) {
    if (*RunningAsDLL_25_get_mut()) {
        return;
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
    (unsafe {
        PaletteClass::Set(
            &raw mut (*BlackPalette_17_get_mut()),
        )
    });
    (*Memory_Error_Exit_35_get_mut()) =
        Some(Print_Error_Exit_86);
    (*ReadyToQuit_24_get_mut()) = 3;
    (unsafe {
        PostMessage_75(
            (*MainWindow_23_get_mut()),
            2_u32,
            0_u32,
            0_i64,
        )
    });
    let mut __do_while = true;
    'loop_: while __do_while
        || ((*ReadyToQuit_24_get_mut()) == (3))
    {
        __do_while = false;
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*Keyboard_9_get_mut())),
            )
        });
    }
    cpp2rust_exit(code);
}
pub unsafe fn Read_Setup_Options_84(mut config_file: *mut RawFileClass) {
    if (unsafe { RawFileClass::Is_Available(&raw mut (*config_file)) }) {
        let mut ini: INIClass = std::mem::zeroed();
        (unsafe { INIClass::Load_2(&raw mut ini, &mut (*config_file)) });
        (*VideoBackBufferAllowed_80_get_mut()) = (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                c"Options".as_ptr(),
                c"VideoBackBuffer".as_ptr(),
                true,
            )
        });
        (*AllowHardwareBlitFills_32_get_mut()) = (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                c"Options".as_ptr(),
                c"HardwareFills".as_ptr(),
                true,
            )
        });
        (*ScreenHeight_22_get_mut()) = if (unsafe {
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
        let mut netptr: *mut c_char = netbuf.as_mut_ptr();
        let mut found: bool = (unsafe {
            let _buffer: *mut c_char = netbuf.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 512]>() as u32);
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
            && (cnc_strlen((netbuf.as_mut_ptr()).cast_const()) != 0)
        {
            let mut net: [u8; 4] = <[u8; 4]>::default();
            let mut node: [u8; 6] = <[u8; 6]>::default();
            let mut i: i32 = 0;
            let mut p: *mut c_char =
                (unsafe { strtok_90(netbuf.as_mut_ptr(), c".".as_ptr()) });
            let mut x: i32 = 0_i32;
            'loop_: while !((p).is_null()) {
                (unsafe { cnc_sscanf_hex(p.cast_const(), &mut x) });
                if ((i) < (4)) {
                    net[(i) as usize] = ((x as c_char) as u8);
                } else {
                    node[((i) - (4)) as usize] = ((x as c_char) as u8);
                }
                i.postfix_inc();
                p = (unsafe { strtok_90(std::ptr::null_mut(), c".".as_ptr()) });
            }
            if ((i) >= (4)) {
                (*Session_5_get_mut()).IsBridge = 1;
                {
                    let mut __tmp_1 = { (node.as_mut_ptr() as *mut c_void) };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 255 as u8;
                    }
                    __tmp_1
                };
                (*Session_5_get_mut()).BridgeNet = {
                    let mut __v: IPXAddressClass = std::mem::zeroed();
                    IPXAddressClass::construct_1(&raw mut __v, net.as_mut_ptr(), node.as_mut_ptr());
                    __v
                };
            }
        }
    }
}
pub unsafe fn Get_OS_Version_92() {}
pub unsafe fn __cpp2rust_init_globals() {
    *StubRecord_2_get();
    *StubRamFreeValue_40_get();
    *StubParseResult_41_get();
    *StubDiskFreeValue_42_get();
    *StubConfigAvailable_1_get();
    *StubAudioResult_43_get();
    *StubDDEGameInfo_44_get();
    *StubVideoResults_45_get();
    *StubVideoResultCount_46_get();
    *StubVideoResultIndex_47_get();
    *StubExePath_48_get();
    *RedAlertINI_3_get();
    *NewConfig_4_get();
    *Session_5_get();
    *Special_6_get();
    *Options_7_get();
    *Ipx_8_get();
    *Keyboard_9_get();
    *WWMouse_10_get();
    *WindowsTimer_11_get();
    *VisiblePage_12_get();
    *HiddenPage_13_get();
    *SeenBuff_14_get();
    *HidPage_15_get();
    *ModeXBuff_16_get();
    *BlackPalette_17_get();
    *DDEServer_18_get();
    *AllSurfaces_19_get();
    *_ShapeBuffer_20_get();
    *ScreenWidth_21_get();
    *ScreenHeight_22_get();
    *MainWindow_23_get();
    *ReadyToQuit_24_get();
    *RunningAsDLL_25_get();
    *RunningFromEditor_26_get();
    *SpawnedFromWChat_27_get();
    *SoundOn_28_get();
    *MouseInstalled_29_get();
    *BreakoutAllowed_30_get();
    *SlowPalette_31_get();
    *AllowHardwareBlitFills_32_get();
    *WindowList_33_get();
    *Memory_Error_34_get();
    *Memory_Error_Exit_35_get();
    *BigShapeBufferStart_36_get();
    *TheaterShapeBufferStart_37_get();
    *UseBigShapeBuffer_38_get();
    *IsTheaterShape_39_get();
    *StubINITable_49_get();
    *StubINICount_50_get();
    *ProgramInstance_79_get();
    *VideoBackBufferAllowed_80_get();
    *ProgEndCalled_81_get();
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
pub unsafe fn strtok_90(s: *mut c_char, delim: *const c_char) -> *mut c_char {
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
