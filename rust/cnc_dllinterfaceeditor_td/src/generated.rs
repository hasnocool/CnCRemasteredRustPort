use std::ffi::{c_char, c_void};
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
pub type ScenarioPlayerEnum = c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NOD: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type WindowListIndex = u32;
pub const WindowListIndex_WINDOWX: WindowListIndex = 0;
pub const WindowListIndex_WINDOWY: WindowListIndex = 1;
pub const WindowListIndex_WINDOWWIDTH: WindowListIndex = 2;
pub const WindowListIndex_WINDOWHEIGHT: WindowListIndex = 3;
pub const WindowListIndex_WINDOWFCOL: WindowListIndex = 4;
pub const WindowListIndex_WINDOWBCOL: WindowListIndex = 5;
pub const WindowListIndex_WINDOWCURSORX: WindowListIndex = 6;
pub const WindowListIndex_WINDOWCURSORY: WindowListIndex = 7;
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagSAFEARRAYBOUND {
    pub lLbound: i32,
    pub cElements: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagSAFEARRAY {
    pub vt: u16,
    pub dims: u32,
    pub cElements: u32,
    pub data: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Filename: *const c_char,
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*Stub_CCFileCtorCount_24_get_mut()).postfix_inc();
        (*Stub_CCFileLastName_25_get_mut())[(0) as usize] =
            (0 as c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_CCFileLastName_25_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
        }
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*Stub_CCFileIsAvailableCount_28_get_mut())
            .postfix_inc();
        return ((*Stub_CCFileAvailable_27_get_mut()) != (0));
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        (*Stub_FileReadCount_35_get_mut()).postfix_inc();
        (*Stub_FileReadLastSize_36_get_mut()) = size;
        let mut n: i32 =
            if ((*Stub_FileReadLen_34_get_mut()) < (size)) {
                (*Stub_FileReadLen_34_get_mut())
            } else {
                size
            };
        if ((n) > (0)) && (!(buffer).is_null()) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*Stub_FileReadData_33_get_mut())
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_0,
                    )
                }
                buffer
            };
        }
        return n;
    }
pub unsafe fn Clear_Search_Drives() {
        (*Stub_ClearSearchDrivesCount_29_get_mut())
            .postfix_inc();
    }
pub unsafe fn Reset_Raw_Path() {
        (*Stub_ResetRawPathCount_30_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Search_Drives(mut path: *mut c_char) {
        (*Stub_SetSearchDrivesCount_31_get_mut())
            .postfix_inc();
        (*Stub_SetSearchDrivesLast_32_get_mut())
            [(0) as usize] = (0 as c_char);
        if !(path).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_SetSearchDrivesLast_32_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, (path).cast_const(), ___n)
            });
        }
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
pub struct MixFileClass {
    pub Filename: *const c_char,
}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*Stub_MixFileCtorCount_37_get_mut()).postfix_inc();
        (*Stub_MixFileLastCtor_38_get_mut())[(0) as usize] =
            (0 as c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_MixFileLastCtor_38_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
        }
    }
pub unsafe fn Free(mut filename: *const c_char) -> bool {
        (*Stub_MixFileFreeCount_43_get_mut()).postfix_inc();
        let mut used: usize = cnc_strlen(
            ((*Stub_MixFileFreeLog_44_get_mut()).as_mut_ptr())
                .cast_const(),
        );
        if (!(filename).is_null())
            && ((((used).wrapping_add(cnc_strlen(filename))).wrapping_add(2_usize))
                < (::std::mem::size_of::<[c_char; 4096]>()))
        {
            (unsafe {
                crate::cnc_editor_strcat(
                    (*Stub_MixFileFreeLog_44_get_mut())
                        .as_mut_ptr(),
                    filename,
                )
            });
            (unsafe {
                crate::cnc_editor_strcat(
                    (*Stub_MixFileFreeLog_44_get_mut())
                        .as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
        }
        return true;
    }
pub unsafe fn Cache(mut filename: *const c_char) -> bool {
        (*Stub_MixFileCacheCount_42_get_mut()).postfix_inc();
        return true;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub TType: i32,
    pub Stub_HasTemplateInfo: bool,
    pub Stub_TemplateName: [c_char; 16],
    pub Stub_TemplateIcon: i32,
    pub Stub_ImageData: *mut c_void,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
    pub Stub_ImageData: *mut c_void,
    pub Stub_OccupyList: *const i16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub Theater: i32,
    pub Cells: *mut CellClass,
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
}
impl GraphicBufferClass {
pub unsafe fn construct(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (*this).Width = width;
        (*this).Height = height;
        (*this).Buffer = ((crate::cnc_editor_calloc(
            ((if (((width) * (height)) > (0)) {
                ((width) * (height))
            } else {
                1
            }) as usize),
            1_usize,
        )) as *mut u8);
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer as *mut c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Buffer: *mut GraphicBufferClass,
    pub XPos: i32,
    pub YPos: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
pub unsafe fn construct(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (*this).Buffer = buffer;
        (*this).XPos = x;
        (*this).YPos = y;
        (*this).Width = width;
        (*this).Height = height;
    }
pub unsafe fn Draw_Stamp(
        this: *mut Self,
        mut icondata: *mut c_void,
        mut icon: i32,
        mut x: i32,
        mut y: i32,
        mut remap: *mut c_void,
        mut window: i32,
    ) {
        (*Stub_DrawStampCount_71_get_mut()).postfix_inc();
        (*Stub_DrawStampLastIcon_72_get_mut()) = icon;
        if (!((*this).Buffer).is_null()) && (!((*(*this).Buffer).Buffer).is_null()) {
            let mut total: i32 = (((*(*this).Buffer).Width) * ((*(*this).Buffer).Height));
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (total)) {
                    'for_body: {
                        (*(*(*this).Buffer).Buffer.offset((i) as isize)) =
                            (((((((icon) * (7)) + ((i) * (3))) + (x)) + (y)) & (255)) as u8);
                    }
                    i.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Get_XAdd(this: *const Self) -> i32 {
        return if !((*this).Buffer).is_null() {
            (((*(*this).Buffer).Width) - ((*this).Width))
        } else {
            0
        };
    }
pub unsafe fn Get_XPos(this: *const Self) -> i32 {
        return (*this).XPos;
    }
pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (*this).YPos;
    }
pub unsafe fn Get_Graphic_Buffer(this: *const Self) -> *mut GraphicBufferClass {
        return (*this).Buffer;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_0_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_0_SyncCell<T> {}
unsafe impl<T> Send for WindowList_0_SyncCell<T> {}

unsafe fn __static_init_WindowList_0() -> WindowList_0_SyncCell<[[i32; 8]; 16]> {
    WindowList_0_SyncCell(unsafe {  [[0_i32; 8]; 16]
    })
}

/// The static, initialised exactly once.
pub static WindowList_0: std::sync::OnceLock<WindowList_0_SyncCell<[[i32; 8]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_0_get() -> &'static [[i32; 8]; 16] {
    &WindowList_0.get_or_init(|| unsafe { __static_init_WindowList_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_0_get_mut() -> &'static mut [[i32; 8]; 16] {
    let cell = WindowList_0.get_or_init(|| unsafe { __static_init_WindowList_0() });
    &mut (*(cell as *const WindowList_0_SyncCell<[[i32; 8]; 16]> as *mut WindowList_0_SyncCell<[[i32; 8]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_1_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_1_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_1_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_1() -> BlackPalette_1_SyncCell<*mut u8> {
    BlackPalette_1_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_1: std::sync::OnceLock<BlackPalette_1_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_1_get() -> &'static *mut u8 {
    &BlackPalette_1.get_or_init(|| unsafe { __static_init_BlackPalette_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_1_get_mut() -> &'static mut *mut u8 {
    let cell = BlackPalette_1.get_or_init(|| unsafe { __static_init_BlackPalette_1() });
    &mut (*(cell as *const BlackPalette_1_SyncCell<*mut u8> as *mut BlackPalette_1_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_2_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_2_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_2_SyncCell<T> {}

unsafe fn __static_init_GamePalette_2() -> GamePalette_2_SyncCell<*mut u8> {
    GamePalette_2_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static GamePalette_2: std::sync::OnceLock<GamePalette_2_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_2_get() -> &'static *mut u8 {
    &GamePalette_2.get_or_init(|| unsafe { __static_init_GamePalette_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_2_get_mut() -> &'static mut *mut u8 {
    let cell = GamePalette_2.get_or_init(|| unsafe { __static_init_GamePalette_2() });
    &mut (*(cell as *const GamePalette_2_SyncCell<*mut u8> as *mut GamePalette_2_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_3_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_3_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_3_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_3() -> OriginalPalette_3_SyncCell<*mut u8> {
    OriginalPalette_3_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_3: std::sync::OnceLock<OriginalPalette_3_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_3_get() -> &'static *mut u8 {
    &OriginalPalette_3.get_or_init(|| unsafe { __static_init_OriginalPalette_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_3_get_mut() -> &'static mut *mut u8 {
    let cell = OriginalPalette_3.get_or_init(|| unsafe { __static_init_OriginalPalette_3() });
    &mut (*(cell as *const OriginalPalette_3_SyncCell<*mut u8> as *mut OriginalPalette_3_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_4_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_4_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_4_SyncCell<T> {}

unsafe fn __static_init_WhitePalette_4() -> WhitePalette_4_SyncCell<*mut u8> {
    WhitePalette_4_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_4: std::sync::OnceLock<WhitePalette_4_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_4_get() -> &'static *mut u8 {
    &WhitePalette_4.get_or_init(|| unsafe { __static_init_WhitePalette_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_4_get_mut() -> &'static mut *mut u8 {
    let cell = WhitePalette_4.get_or_init(|| unsafe { __static_init_WhitePalette_4() });
    &mut (*(cell as *const WhitePalette_4_SyncCell<*mut u8> as *mut WhitePalette_4_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_5_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_5_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_5_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_5() -> ScenPlayer_5_SyncCell<ScenarioPlayerEnum> {
    ScenPlayer_5_SyncCell(unsafe {  ScenarioPlayerEnum_SCEN_PLAYER_NONE
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_5: std::sync::OnceLock<ScenPlayer_5_SyncCell<ScenarioPlayerEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_5_get() -> &'static ScenarioPlayerEnum {
    &ScenPlayer_5.get_or_init(|| unsafe { __static_init_ScenPlayer_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_5_get_mut() -> &'static mut ScenarioPlayerEnum {
    let cell = ScenPlayer_5.get_or_init(|| unsafe { __static_init_ScenPlayer_5() });
    &mut (*(cell as *const ScenPlayer_5_SyncCell<ScenarioPlayerEnum> as *mut ScenPlayer_5_SyncCell<ScenarioPlayerEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_6_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_6_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_6_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_6() -> GameToPlay_6_SyncCell<GameEnum> {
    GameToPlay_6_SyncCell(unsafe {  GameEnum_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_6: std::sync::OnceLock<GameToPlay_6_SyncCell<GameEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_6_get() -> &'static GameEnum {
    &GameToPlay_6.get_or_init(|| unsafe { __static_init_GameToPlay_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_6_get_mut() -> &'static mut GameEnum {
    let cell = GameToPlay_6.get_or_init(|| unsafe { __static_init_GameToPlay_6() });
    &mut (*(cell as *const GameToPlay_6_SyncCell<GameEnum> as *mut GameToPlay_6_SyncCell<GameEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_7_SyncCell<T> {}
unsafe impl<T> Send for Scenario_7_SyncCell<T> {}

unsafe fn __static_init_Scenario_7() -> Scenario_7_SyncCell<u32> {
    Scenario_7_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Scenario_7: std::sync::OnceLock<Scenario_7_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_7_get() -> &'static u32 {
    &Scenario_7.get_or_init(|| unsafe { __static_init_Scenario_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_7_get_mut() -> &'static mut u32 {
    let cell = Scenario_7.get_or_init(|| unsafe { __static_init_Scenario_7() });
    &mut (*(cell as *const Scenario_7_SyncCell<u32> as *mut Scenario_7_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenDir_8_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenDir_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenDir_8_SyncCell<T> {}
unsafe impl<T> Send for ScenDir_8_SyncCell<T> {}

unsafe fn __static_init_ScenDir_8() -> ScenDir_8_SyncCell<ScenarioDirEnum> {
    ScenDir_8_SyncCell(unsafe {  ScenarioDirEnum_SCEN_DIR_NONE
    })
}

/// The static, initialised exactly once.
pub static ScenDir_8: std::sync::OnceLock<ScenDir_8_SyncCell<ScenarioDirEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_8_get() -> &'static ScenarioDirEnum {
    &ScenDir_8.get_or_init(|| unsafe { __static_init_ScenDir_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_8_get_mut() -> &'static mut ScenarioDirEnum {
    let cell = ScenDir_8.get_or_init(|| unsafe { __static_init_ScenDir_8() });
    &mut (*(cell as *const ScenDir_8_SyncCell<ScenarioDirEnum> as *mut ScenDir_8_SyncCell<ScenarioDirEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_9_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_9_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_9_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_9() -> ScenarioName_9_SyncCell<[c_char; 512]> {
    ScenarioName_9_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_9: std::sync::OnceLock<ScenarioName_9_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_9_get() -> &'static [c_char; 512] {
    &ScenarioName_9.get_or_init(|| unsafe { __static_init_ScenarioName_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_9_get_mut() -> &'static mut [c_char; 512] {
    let cell = ScenarioName_9.get_or_init(|| unsafe { __static_init_ScenarioName_9() });
    &mut (*(cell as *const ScenarioName_9_SyncCell<[c_char; 512]> as *mut ScenarioName_9_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioCRC_10_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioCRC_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioCRC_10_SyncCell<T> {}
unsafe impl<T> Send for ScenarioCRC_10_SyncCell<T> {}

unsafe fn __static_init_ScenarioCRC_10() -> ScenarioCRC_10_SyncCell<u32> {
    ScenarioCRC_10_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static ScenarioCRC_10: std::sync::OnceLock<ScenarioCRC_10_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_10_get() -> &'static u32 {
    &ScenarioCRC_10.get_or_init(|| unsafe { __static_init_ScenarioCRC_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_10_get_mut() -> &'static mut u32 {
    let cell = ScenarioCRC_10.get_or_init(|| unsafe { __static_init_ScenarioCRC_10() });
    &mut (*(cell as *const ScenarioCRC_10_SyncCell<u32> as *mut ScenarioCRC_10_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_11_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_11_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_11_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_11() -> BuildLevel_11_SyncCell<i32> {
    BuildLevel_11_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_11: std::sync::OnceLock<BuildLevel_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_11_get() -> &'static i32 {
    &BuildLevel_11.get_or_init(|| unsafe { __static_init_BuildLevel_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_11_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_11.get_or_init(|| unsafe { __static_init_BuildLevel_11() });
    &mut (*(cell as *const BuildLevel_11_SyncCell<i32> as *mut BuildLevel_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IntroMovie_12_SyncCell<T>(T);
impl<T> std::ops::Deref for IntroMovie_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IntroMovie_12_SyncCell<T> {}
unsafe impl<T> Send for IntroMovie_12_SyncCell<T> {}

unsafe fn __static_init_IntroMovie_12() -> IntroMovie_12_SyncCell<[c_char; 512]> {
    IntroMovie_12_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static IntroMovie_12: std::sync::OnceLock<IntroMovie_12_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_12_get() -> &'static [c_char; 512] {
    &IntroMovie_12.get_or_init(|| unsafe { __static_init_IntroMovie_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_12_get_mut() -> &'static mut [c_char; 512] {
    let cell = IntroMovie_12.get_or_init(|| unsafe { __static_init_IntroMovie_12() });
    &mut (*(cell as *const IntroMovie_12_SyncCell<[c_char; 512]> as *mut IntroMovie_12_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionMovie_13_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionMovie_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionMovie_13_SyncCell<T> {}
unsafe impl<T> Send for ActionMovie_13_SyncCell<T> {}

unsafe fn __static_init_ActionMovie_13() -> ActionMovie_13_SyncCell<[c_char; 512]> {
    ActionMovie_13_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static ActionMovie_13: std::sync::OnceLock<ActionMovie_13_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_13_get() -> &'static [c_char; 512] {
    &ActionMovie_13.get_or_init(|| unsafe { __static_init_ActionMovie_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_13_get_mut() -> &'static mut [c_char; 512] {
    let cell = ActionMovie_13.get_or_init(|| unsafe { __static_init_ActionMovie_13() });
    &mut (*(cell as *const ActionMovie_13_SyncCell<[c_char; 512]> as *mut ActionMovie_13_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BriefMovie_14_SyncCell<T>(T);
impl<T> std::ops::Deref for BriefMovie_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BriefMovie_14_SyncCell<T> {}
unsafe impl<T> Send for BriefMovie_14_SyncCell<T> {}

unsafe fn __static_init_BriefMovie_14() -> BriefMovie_14_SyncCell<[c_char; 512]> {
    BriefMovie_14_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static BriefMovie_14: std::sync::OnceLock<BriefMovie_14_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_14_get() -> &'static [c_char; 512] {
    &BriefMovie_14.get_or_init(|| unsafe { __static_init_BriefMovie_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_14_get_mut() -> &'static mut [c_char; 512] {
    let cell = BriefMovie_14.get_or_init(|| unsafe { __static_init_BriefMovie_14() });
    &mut (*(cell as *const BriefMovie_14_SyncCell<[c_char; 512]> as *mut BriefMovie_14_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie_15_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie_15_SyncCell<T> {}
unsafe impl<T> Send for WinMovie_15_SyncCell<T> {}

unsafe fn __static_init_WinMovie_15() -> WinMovie_15_SyncCell<[c_char; 512]> {
    WinMovie_15_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static WinMovie_15: std::sync::OnceLock<WinMovie_15_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_15_get() -> &'static [c_char; 512] {
    &WinMovie_15.get_or_init(|| unsafe { __static_init_WinMovie_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_15_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie_15.get_or_init(|| unsafe { __static_init_WinMovie_15() });
    &mut (*(cell as *const WinMovie_15_SyncCell<[c_char; 512]> as *mut WinMovie_15_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LoseMovie_16_SyncCell<T>(T);
impl<T> std::ops::Deref for LoseMovie_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LoseMovie_16_SyncCell<T> {}
unsafe impl<T> Send for LoseMovie_16_SyncCell<T> {}

unsafe fn __static_init_LoseMovie_16() -> LoseMovie_16_SyncCell<[c_char; 512]> {
    LoseMovie_16_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static LoseMovie_16: std::sync::OnceLock<LoseMovie_16_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_16_get() -> &'static [c_char; 512] {
    &LoseMovie_16.get_or_init(|| unsafe { __static_init_LoseMovie_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_16_get_mut() -> &'static mut [c_char; 512] {
    let cell = LoseMovie_16.get_or_init(|| unsafe { __static_init_LoseMovie_16() });
    &mut (*(cell as *const LoseMovie_16_SyncCell<[c_char; 512]> as *mut LoseMovie_16_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MovieThemeName_17_SyncCell<T>(T);
impl<T> std::ops::Deref for MovieThemeName_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MovieThemeName_17_SyncCell<T> {}
unsafe impl<T> Send for MovieThemeName_17_SyncCell<T> {}

unsafe fn __static_init_MovieThemeName_17() -> MovieThemeName_17_SyncCell<[c_char; 512]> {
    MovieThemeName_17_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static MovieThemeName_17: std::sync::OnceLock<MovieThemeName_17_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MovieThemeName_17_get() -> &'static [c_char; 512] {
    &MovieThemeName_17.get_or_init(|| unsafe { __static_init_MovieThemeName_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MovieThemeName_17_get_mut() -> &'static mut [c_char; 512] {
    let cell = MovieThemeName_17.get_or_init(|| unsafe { __static_init_MovieThemeName_17() });
    &mut (*(cell as *const MovieThemeName_17_SyncCell<[c_char; 512]> as *mut MovieThemeName_17_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn XY_Cell_73(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn Cell_X_74(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_75(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn editor_stricmp_76(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a) as u8);
        let mut cb: u8 = ((*b) as u8);
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = ((((ca as i32) - (('A' as c_char) as i32)) + (('a' as c_char) as i32))
                as u8);
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = ((((cb as i32) - (('A' as c_char) as i32)) + (('a' as c_char) as i32))
                as u8);
        }
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        if ((ca as i32) == (0)) {
            return 0;
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn editor_strnlen_77(mut s: *const c_char, mut maxlen: usize) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((n) < (maxlen)) && (((*s.offset((n) as isize)) as i32) != (0)) {
        n.postfix_inc();
    }
    return n;
}
pub unsafe fn operator_new_arr_78(mut size: usize, mut flags: i32) -> *mut c_void {
    let mut p: *mut c_void = cnc_malloc(size);
    if (((flags) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let mut byte_0 = p as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return p;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayCreateCount_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayCreateCount_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayCreateCount_18_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayCreateCount_18_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayCreateCount_18() -> Stub_SafeArrayCreateCount_18_SyncCell<i32> {
    Stub_SafeArrayCreateCount_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayCreateCount_18: std::sync::OnceLock<Stub_SafeArrayCreateCount_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_18_get() -> &'static i32 {
    &Stub_SafeArrayCreateCount_18.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_18_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayCreateCount_18.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_18() });
    &mut (*(cell as *const Stub_SafeArrayCreateCount_18_SyncCell<i32> as *mut Stub_SafeArrayCreateCount_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastVT_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastVT_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastVT_19_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastVT_19_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastVT_19() -> Stub_SafeArrayLastVT_19_SyncCell<i32> {
    Stub_SafeArrayLastVT_19_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastVT_19: std::sync::OnceLock<Stub_SafeArrayLastVT_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_19_get() -> &'static i32 {
    &Stub_SafeArrayLastVT_19.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_19_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayLastVT_19.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_19() });
    &mut (*(cell as *const Stub_SafeArrayLastVT_19_SyncCell<i32> as *mut Stub_SafeArrayLastVT_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastElements_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastElements_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastElements_20_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastElements_20_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastElements_20() -> Stub_SafeArrayLastElements_20_SyncCell<u32> {
    Stub_SafeArrayLastElements_20_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastElements_20: std::sync::OnceLock<Stub_SafeArrayLastElements_20_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_20_get() -> &'static u32 {
    &Stub_SafeArrayLastElements_20.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_20_get_mut() -> &'static mut u32 {
    let cell = Stub_SafeArrayLastElements_20.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_20() });
    &mut (*(cell as *const Stub_SafeArrayLastElements_20_SyncCell<u32> as *mut Stub_SafeArrayLastElements_20_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayAccessCount_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayAccessCount_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayAccessCount_21_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayAccessCount_21_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayAccessCount_21() -> Stub_SafeArrayAccessCount_21_SyncCell<i32> {
    Stub_SafeArrayAccessCount_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayAccessCount_21: std::sync::OnceLock<Stub_SafeArrayAccessCount_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_21_get() -> &'static i32 {
    &Stub_SafeArrayAccessCount_21.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_21_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayAccessCount_21.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_21() });
    &mut (*(cell as *const Stub_SafeArrayAccessCount_21_SyncCell<i32> as *mut Stub_SafeArrayAccessCount_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayUnaccessCount_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayUnaccessCount_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayUnaccessCount_22_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayUnaccessCount_22_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayUnaccessCount_22() -> Stub_SafeArrayUnaccessCount_22_SyncCell<i32> {
    Stub_SafeArrayUnaccessCount_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayUnaccessCount_22: std::sync::OnceLock<Stub_SafeArrayUnaccessCount_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_22_get() -> &'static i32 {
    &Stub_SafeArrayUnaccessCount_22.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_22_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayUnaccessCount_22.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_22() });
    &mut (*(cell as *const Stub_SafeArrayUnaccessCount_22_SyncCell<i32> as *mut Stub_SafeArrayUnaccessCount_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayFailAccess_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayFailAccess_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayFailAccess_23_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayFailAccess_23_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayFailAccess_23() -> Stub_SafeArrayFailAccess_23_SyncCell<i32> {
    Stub_SafeArrayFailAccess_23_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayFailAccess_23: std::sync::OnceLock<Stub_SafeArrayFailAccess_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_23_get() -> &'static i32 {
    &Stub_SafeArrayFailAccess_23.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_23_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayFailAccess_23.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_23() });
    &mut (*(cell as *const Stub_SafeArrayFailAccess_23_SyncCell<i32> as *mut Stub_SafeArrayFailAccess_23_SyncCell<i32>)).0
}
pub unsafe fn SafeArrayCreate_79(
    mut vt: u16,
    mut dims: u32,
    mut bounds: *mut tagSAFEARRAYBOUND,
) -> *mut tagSAFEARRAY {
    let mut arr: *mut tagSAFEARRAY =
        ((cnc_malloc(::std::mem::size_of::<tagSAFEARRAY>())) as *mut tagSAFEARRAY);
    let mut elems: u32 = if (((dims) > (0_u32)) && (!(bounds).is_null())) {
        (*bounds.offset((0) as isize)).cElements
    } else {
        0_u32
    };
    let mut elemsize: u32 = (if ((vt as i32) == (3)) {
        ::std::mem::size_of::<i32>()
    } else {
        1_usize
    } as u32);
    (*arr).vt = vt;
    (*arr).dims = dims;
    (*arr).cElements = elems;
    (*arr).data = crate::cnc_editor_calloc(
        (if ((elems) > (0_u32)) { elems } else { 1_u32 } as usize),
        (elemsize as usize),
    );
    (*Stub_SafeArrayCreateCount_18_get_mut()).postfix_inc();
    (*Stub_SafeArrayLastVT_19_get_mut()) = (vt as i32);
    (*Stub_SafeArrayLastElements_20_get_mut()) = elems;
    return arr;
}
pub unsafe fn SafeArrayAccessData_80(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut c_void,
) -> i32 {
    (*Stub_SafeArrayAccessCount_21_get_mut()).postfix_inc();
    if ((*Stub_SafeArrayFailAccess_23_get_mut()) != 0) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_81(mut psa: *mut tagSAFEARRAY) -> i32 {
    (*Stub_SafeArrayUnaccessCount_22_get_mut()).postfix_inc();
    return 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileCtorCount_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileCtorCount_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileCtorCount_24_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileCtorCount_24_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileCtorCount_24() -> Stub_CCFileCtorCount_24_SyncCell<i32> {
    Stub_CCFileCtorCount_24_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileCtorCount_24: std::sync::OnceLock<Stub_CCFileCtorCount_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_24_get() -> &'static i32 {
    &Stub_CCFileCtorCount_24.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_24_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileCtorCount_24.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_24() });
    &mut (*(cell as *const Stub_CCFileCtorCount_24_SyncCell<i32> as *mut Stub_CCFileCtorCount_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileLastName_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileLastName_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileLastName_25_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileLastName_25_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileLastName_25() -> Stub_CCFileLastName_25_SyncCell<[c_char; 512]> {
    Stub_CCFileLastName_25_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileLastName_25: std::sync::OnceLock<Stub_CCFileLastName_25_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileLastName_25_get() -> &'static [c_char; 512] {
    &Stub_CCFileLastName_25.get_or_init(|| unsafe { __static_init_Stub_CCFileLastName_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileLastName_25_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_CCFileLastName_25.get_or_init(|| unsafe { __static_init_Stub_CCFileLastName_25() });
    &mut (*(cell as *const Stub_CCFileLastName_25_SyncCell<[c_char; 512]> as *mut Stub_CCFileLastName_25_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileAvailable_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileAvailable_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileAvailable_27_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileAvailable_27_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileAvailable_27() -> Stub_CCFileAvailable_27_SyncCell<i32> {
    Stub_CCFileAvailable_27_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileAvailable_27: std::sync::OnceLock<Stub_CCFileAvailable_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileAvailable_27_get() -> &'static i32 {
    &Stub_CCFileAvailable_27.get_or_init(|| unsafe { __static_init_Stub_CCFileAvailable_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileAvailable_27_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileAvailable_27.get_or_init(|| unsafe { __static_init_Stub_CCFileAvailable_27() });
    &mut (*(cell as *const Stub_CCFileAvailable_27_SyncCell<i32> as *mut Stub_CCFileAvailable_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileIsAvailableCount_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileIsAvailableCount_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileIsAvailableCount_28_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileIsAvailableCount_28_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileIsAvailableCount_28() -> Stub_CCFileIsAvailableCount_28_SyncCell<i32> {
    Stub_CCFileIsAvailableCount_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileIsAvailableCount_28: std::sync::OnceLock<Stub_CCFileIsAvailableCount_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileIsAvailableCount_28_get() -> &'static i32 {
    &Stub_CCFileIsAvailableCount_28.get_or_init(|| unsafe { __static_init_Stub_CCFileIsAvailableCount_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileIsAvailableCount_28_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileIsAvailableCount_28.get_or_init(|| unsafe { __static_init_Stub_CCFileIsAvailableCount_28() });
    &mut (*(cell as *const Stub_CCFileIsAvailableCount_28_SyncCell<i32> as *mut Stub_CCFileIsAvailableCount_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ClearSearchDrivesCount_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ClearSearchDrivesCount_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ClearSearchDrivesCount_29_SyncCell<T> {}
unsafe impl<T> Send for Stub_ClearSearchDrivesCount_29_SyncCell<T> {}

unsafe fn __static_init_Stub_ClearSearchDrivesCount_29() -> Stub_ClearSearchDrivesCount_29_SyncCell<i32> {
    Stub_ClearSearchDrivesCount_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ClearSearchDrivesCount_29: std::sync::OnceLock<Stub_ClearSearchDrivesCount_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_29_get() -> &'static i32 {
    &Stub_ClearSearchDrivesCount_29.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_29_get_mut() -> &'static mut i32 {
    let cell = Stub_ClearSearchDrivesCount_29.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_29() });
    &mut (*(cell as *const Stub_ClearSearchDrivesCount_29_SyncCell<i32> as *mut Stub_ClearSearchDrivesCount_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ResetRawPathCount_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ResetRawPathCount_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ResetRawPathCount_30_SyncCell<T> {}
unsafe impl<T> Send for Stub_ResetRawPathCount_30_SyncCell<T> {}

unsafe fn __static_init_Stub_ResetRawPathCount_30() -> Stub_ResetRawPathCount_30_SyncCell<i32> {
    Stub_ResetRawPathCount_30_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ResetRawPathCount_30: std::sync::OnceLock<Stub_ResetRawPathCount_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_30_get() -> &'static i32 {
    &Stub_ResetRawPathCount_30.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_30_get_mut() -> &'static mut i32 {
    let cell = Stub_ResetRawPathCount_30.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_30() });
    &mut (*(cell as *const Stub_ResetRawPathCount_30_SyncCell<i32> as *mut Stub_ResetRawPathCount_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesCount_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesCount_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesCount_31_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesCount_31_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesCount_31() -> Stub_SetSearchDrivesCount_31_SyncCell<i32> {
    Stub_SetSearchDrivesCount_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesCount_31: std::sync::OnceLock<Stub_SetSearchDrivesCount_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_31_get() -> &'static i32 {
    &Stub_SetSearchDrivesCount_31.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_31_get_mut() -> &'static mut i32 {
    let cell = Stub_SetSearchDrivesCount_31.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_31() });
    &mut (*(cell as *const Stub_SetSearchDrivesCount_31_SyncCell<i32> as *mut Stub_SetSearchDrivesCount_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesLast_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesLast_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesLast_32_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesLast_32_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesLast_32() -> Stub_SetSearchDrivesLast_32_SyncCell<[c_char; 512]> {
    Stub_SetSearchDrivesLast_32_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesLast_32: std::sync::OnceLock<Stub_SetSearchDrivesLast_32_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_32_get() -> &'static [c_char; 512] {
    &Stub_SetSearchDrivesLast_32.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_32_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_SetSearchDrivesLast_32.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_32() });
    &mut (*(cell as *const Stub_SetSearchDrivesLast_32_SyncCell<[c_char; 512]> as *mut Stub_SetSearchDrivesLast_32_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FileReadData_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FileReadData_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FileReadData_33_SyncCell<T> {}
unsafe impl<T> Send for Stub_FileReadData_33_SyncCell<T> {}

unsafe fn __static_init_Stub_FileReadData_33() -> Stub_FileReadData_33_SyncCell<[c_char; 4096]> {
    Stub_FileReadData_33_SyncCell(unsafe {  [(0 as c_char); 4096]
    })
}

/// The static, initialised exactly once.
pub static Stub_FileReadData_33: std::sync::OnceLock<Stub_FileReadData_33_SyncCell<[c_char; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadData_33_get() -> &'static [c_char; 4096] {
    &Stub_FileReadData_33.get_or_init(|| unsafe { __static_init_Stub_FileReadData_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadData_33_get_mut() -> &'static mut [c_char; 4096] {
    let cell = Stub_FileReadData_33.get_or_init(|| unsafe { __static_init_Stub_FileReadData_33() });
    &mut (*(cell as *const Stub_FileReadData_33_SyncCell<[c_char; 4096]> as *mut Stub_FileReadData_33_SyncCell<[c_char; 4096]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FileReadLen_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FileReadLen_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FileReadLen_34_SyncCell<T> {}
unsafe impl<T> Send for Stub_FileReadLen_34_SyncCell<T> {}

unsafe fn __static_init_Stub_FileReadLen_34() -> Stub_FileReadLen_34_SyncCell<i32> {
    Stub_FileReadLen_34_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_FileReadLen_34: std::sync::OnceLock<Stub_FileReadLen_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadLen_34_get() -> &'static i32 {
    &Stub_FileReadLen_34.get_or_init(|| unsafe { __static_init_Stub_FileReadLen_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadLen_34_get_mut() -> &'static mut i32 {
    let cell = Stub_FileReadLen_34.get_or_init(|| unsafe { __static_init_Stub_FileReadLen_34() });
    &mut (*(cell as *const Stub_FileReadLen_34_SyncCell<i32> as *mut Stub_FileReadLen_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FileReadCount_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FileReadCount_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FileReadCount_35_SyncCell<T> {}
unsafe impl<T> Send for Stub_FileReadCount_35_SyncCell<T> {}

unsafe fn __static_init_Stub_FileReadCount_35() -> Stub_FileReadCount_35_SyncCell<i32> {
    Stub_FileReadCount_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_FileReadCount_35: std::sync::OnceLock<Stub_FileReadCount_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadCount_35_get() -> &'static i32 {
    &Stub_FileReadCount_35.get_or_init(|| unsafe { __static_init_Stub_FileReadCount_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadCount_35_get_mut() -> &'static mut i32 {
    let cell = Stub_FileReadCount_35.get_or_init(|| unsafe { __static_init_Stub_FileReadCount_35() });
    &mut (*(cell as *const Stub_FileReadCount_35_SyncCell<i32> as *mut Stub_FileReadCount_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FileReadLastSize_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FileReadLastSize_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FileReadLastSize_36_SyncCell<T> {}
unsafe impl<T> Send for Stub_FileReadLastSize_36_SyncCell<T> {}

unsafe fn __static_init_Stub_FileReadLastSize_36() -> Stub_FileReadLastSize_36_SyncCell<i32> {
    Stub_FileReadLastSize_36_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_FileReadLastSize_36: std::sync::OnceLock<Stub_FileReadLastSize_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadLastSize_36_get() -> &'static i32 {
    &Stub_FileReadLastSize_36.get_or_init(|| unsafe { __static_init_Stub_FileReadLastSize_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FileReadLastSize_36_get_mut() -> &'static mut i32 {
    let cell = Stub_FileReadLastSize_36.get_or_init(|| unsafe { __static_init_Stub_FileReadLastSize_36() });
    &mut (*(cell as *const Stub_FileReadLastSize_36_SyncCell<i32> as *mut Stub_FileReadLastSize_36_SyncCell<i32>)).0
}

pub unsafe fn Stub_SetFileReadData_82(mut data: *const c_char, mut len: i32) {
    let mut n: i32 = if ((len) < (::std::mem::size_of::<[c_char; 4096]>() as i32)) {
        len
    } else {
        (::std::mem::size_of::<[c_char; 4096]>() as i32)
    };
    if ((n) > (0)) && (!(data).is_null()) {
        {
            let mut __tmp_1 = { (data as *const c_void) };
            let mut __tmp_2 = { (n as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_1,
                    ((*Stub_FileReadData_33_get_mut())
                        .as_mut_ptr() as *mut c_void),
                    __tmp_2,
                )
            }
            ((*Stub_FileReadData_33_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
    }
    (*Stub_FileReadLen_34_get_mut()) = n;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterData_39_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterData_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterData_39_SyncCell<T> {}
unsafe impl<T> Send for TheaterData_39_SyncCell<T> {}

unsafe fn __static_init_TheaterData_39() -> TheaterData_39_SyncCell<*mut MixFileClass> {
    TheaterData_39_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TheaterData_39: std::sync::OnceLock<TheaterData_39_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_39_get() -> &'static *mut MixFileClass {
    &TheaterData_39.get_or_init(|| unsafe { __static_init_TheaterData_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_39_get_mut() -> &'static mut *mut MixFileClass {
    let cell = TheaterData_39.get_or_init(|| unsafe { __static_init_TheaterData_39() });
    &mut (*(cell as *const TheaterData_39_SyncCell<*mut MixFileClass> as *mut TheaterData_39_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LowTheaterData_40_SyncCell<T>(T);
impl<T> std::ops::Deref for LowTheaterData_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LowTheaterData_40_SyncCell<T> {}
unsafe impl<T> Send for LowTheaterData_40_SyncCell<T> {}

unsafe fn __static_init_LowTheaterData_40() -> LowTheaterData_40_SyncCell<*mut MixFileClass> {
    LowTheaterData_40_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LowTheaterData_40: std::sync::OnceLock<LowTheaterData_40_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LowTheaterData_40_get() -> &'static *mut MixFileClass {
    &LowTheaterData_40.get_or_init(|| unsafe { __static_init_LowTheaterData_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LowTheaterData_40_get_mut() -> &'static mut *mut MixFileClass {
    let cell = LowTheaterData_40.get_or_init(|| unsafe { __static_init_LowTheaterData_40() });
    &mut (*(cell as *const LowTheaterData_40_SyncCell<*mut MixFileClass> as *mut LowTheaterData_40_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterIcons_41_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterIcons_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterIcons_41_SyncCell<T> {}
unsafe impl<T> Send for TheaterIcons_41_SyncCell<T> {}

unsafe fn __static_init_TheaterIcons_41() -> TheaterIcons_41_SyncCell<*mut MixFileClass> {
    TheaterIcons_41_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TheaterIcons_41: std::sync::OnceLock<TheaterIcons_41_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterIcons_41_get() -> &'static *mut MixFileClass {
    &TheaterIcons_41.get_or_init(|| unsafe { __static_init_TheaterIcons_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterIcons_41_get_mut() -> &'static mut *mut MixFileClass {
    let cell = TheaterIcons_41.get_or_init(|| unsafe { __static_init_TheaterIcons_41() });
    &mut (*(cell as *const TheaterIcons_41_SyncCell<*mut MixFileClass> as *mut TheaterIcons_41_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileCtorCount_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileCtorCount_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileCtorCount_37_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileCtorCount_37_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileCtorCount_37() -> Stub_MixFileCtorCount_37_SyncCell<i32> {
    Stub_MixFileCtorCount_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileCtorCount_37: std::sync::OnceLock<Stub_MixFileCtorCount_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCtorCount_37_get() -> &'static i32 {
    &Stub_MixFileCtorCount_37.get_or_init(|| unsafe { __static_init_Stub_MixFileCtorCount_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCtorCount_37_get_mut() -> &'static mut i32 {
    let cell = Stub_MixFileCtorCount_37.get_or_init(|| unsafe { __static_init_Stub_MixFileCtorCount_37() });
    &mut (*(cell as *const Stub_MixFileCtorCount_37_SyncCell<i32> as *mut Stub_MixFileCtorCount_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileCacheCount_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileCacheCount_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileCacheCount_42_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileCacheCount_42_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileCacheCount_42() -> Stub_MixFileCacheCount_42_SyncCell<i32> {
    Stub_MixFileCacheCount_42_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileCacheCount_42: std::sync::OnceLock<Stub_MixFileCacheCount_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCacheCount_42_get() -> &'static i32 {
    &Stub_MixFileCacheCount_42.get_or_init(|| unsafe { __static_init_Stub_MixFileCacheCount_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileCacheCount_42_get_mut() -> &'static mut i32 {
    let cell = Stub_MixFileCacheCount_42.get_or_init(|| unsafe { __static_init_Stub_MixFileCacheCount_42() });
    &mut (*(cell as *const Stub_MixFileCacheCount_42_SyncCell<i32> as *mut Stub_MixFileCacheCount_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileFreeCount_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileFreeCount_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileFreeCount_43_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileFreeCount_43_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileFreeCount_43() -> Stub_MixFileFreeCount_43_SyncCell<i32> {
    Stub_MixFileFreeCount_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileFreeCount_43: std::sync::OnceLock<Stub_MixFileFreeCount_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileFreeCount_43_get() -> &'static i32 {
    &Stub_MixFileFreeCount_43.get_or_init(|| unsafe { __static_init_Stub_MixFileFreeCount_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileFreeCount_43_get_mut() -> &'static mut i32 {
    let cell = Stub_MixFileFreeCount_43.get_or_init(|| unsafe { __static_init_Stub_MixFileFreeCount_43() });
    &mut (*(cell as *const Stub_MixFileFreeCount_43_SyncCell<i32> as *mut Stub_MixFileFreeCount_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileLastCtor_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileLastCtor_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileLastCtor_38_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileLastCtor_38_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileLastCtor_38() -> Stub_MixFileLastCtor_38_SyncCell<[c_char; 64]> {
    Stub_MixFileLastCtor_38_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileLastCtor_38: std::sync::OnceLock<Stub_MixFileLastCtor_38_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileLastCtor_38_get() -> &'static [c_char; 64] {
    &Stub_MixFileLastCtor_38.get_or_init(|| unsafe { __static_init_Stub_MixFileLastCtor_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileLastCtor_38_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_MixFileLastCtor_38.get_or_init(|| unsafe { __static_init_Stub_MixFileLastCtor_38() });
    &mut (*(cell as *const Stub_MixFileLastCtor_38_SyncCell<[c_char; 64]> as *mut Stub_MixFileLastCtor_38_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MixFileFreeLog_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MixFileFreeLog_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MixFileFreeLog_44_SyncCell<T> {}
unsafe impl<T> Send for Stub_MixFileFreeLog_44_SyncCell<T> {}

unsafe fn __static_init_Stub_MixFileFreeLog_44() -> Stub_MixFileFreeLog_44_SyncCell<[c_char; 4096]> {
    Stub_MixFileFreeLog_44_SyncCell(unsafe {  [(0 as c_char); 4096]
    })
}

/// The static, initialised exactly once.
pub static Stub_MixFileFreeLog_44: std::sync::OnceLock<Stub_MixFileFreeLog_44_SyncCell<[c_char; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileFreeLog_44_get() -> &'static [c_char; 4096] {
    &Stub_MixFileFreeLog_44.get_or_init(|| unsafe { __static_init_Stub_MixFileFreeLog_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MixFileFreeLog_44_get_mut() -> &'static mut [c_char; 4096] {
    let cell = Stub_MixFileFreeLog_44.get_or_init(|| unsafe { __static_init_Stub_MixFileFreeLog_44() });
    &mut (*(cell as *const Stub_MixFileFreeLog_44_SyncCell<[c_char; 4096]> as *mut Stub_MixFileFreeLog_44_SyncCell<[c_char; 4096]>)).0
}

impl CellClass {
    pub unsafe fn Get_Template_Info(
        this: *mut Self,
        mut template_name: *mut c_char,
        icon: *mut i32,
        image_data: *mut *mut c_void,
    ) -> bool {
        if !((*this).Stub_HasTemplateInfo) {
            return false;
        }
        (unsafe {
            cnc_strcpy(
                template_name,
                ((*this).Stub_TemplateName.as_mut_ptr()).cast_const(),
            )
        });
        (*icon) = (*this).Stub_TemplateIcon;
        (*image_data) = (*this).Stub_ImageData;
        return true;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TemplateInstance_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateInstance_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateInstance_45_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateInstance_45_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateInstance_45() -> Stub_TemplateInstance_45_SyncCell<TemplateTypeClass> {
    Stub_TemplateInstance_45_SyncCell(unsafe {  <TemplateTypeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateInstance_45: std::sync::OnceLock<Stub_TemplateInstance_45_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateInstance_45_get() -> &'static TemplateTypeClass {
    &Stub_TemplateInstance_45.get_or_init(|| unsafe { __static_init_Stub_TemplateInstance_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateInstance_45_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Stub_TemplateInstance_45.get_or_init(|| unsafe { __static_init_Stub_TemplateInstance_45() });
    &mut (*(cell as *const Stub_TemplateInstance_45_SyncCell<TemplateTypeClass> as *mut Stub_TemplateInstance_45_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TemplateRefCount_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateRefCount_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateRefCount_46_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateRefCount_46_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateRefCount_46() -> Stub_TemplateRefCount_46_SyncCell<i32> {
    Stub_TemplateRefCount_46_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateRefCount_46: std::sync::OnceLock<Stub_TemplateRefCount_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateRefCount_46_get() -> &'static i32 {
    &Stub_TemplateRefCount_46.get_or_init(|| unsafe { __static_init_Stub_TemplateRefCount_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateRefCount_46_get_mut() -> &'static mut i32 {
    let cell = Stub_TemplateRefCount_46.get_or_init(|| unsafe { __static_init_Stub_TemplateRefCount_46() });
    &mut (*(cell as *const Stub_TemplateRefCount_46_SyncCell<i32> as *mut Stub_TemplateRefCount_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TemplateLastIndex_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateLastIndex_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateLastIndex_47_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateLastIndex_47_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateLastIndex_47() -> Stub_TemplateLastIndex_47_SyncCell<i32> {
    Stub_TemplateLastIndex_47_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateLastIndex_47: std::sync::OnceLock<Stub_TemplateLastIndex_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateLastIndex_47_get() -> &'static i32 {
    &Stub_TemplateLastIndex_47.get_or_init(|| unsafe { __static_init_Stub_TemplateLastIndex_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateLastIndex_47_get_mut() -> &'static mut i32 {
    let cell = Stub_TemplateLastIndex_47.get_or_init(|| unsafe { __static_init_Stub_TemplateLastIndex_47() });
    &mut (*(cell as *const Stub_TemplateLastIndex_47_SyncCell<i32> as *mut Stub_TemplateLastIndex_47_SyncCell<i32>)).0
}
impl TemplateTypeClass {
pub unsafe fn As_Reference(mut index: i32) -> *const TemplateTypeClass {
        (*Stub_TemplateRefCount_46_get_mut()).postfix_inc();
        (*Stub_TemplateLastIndex_47_get_mut()) = index;
        return &(*Stub_TemplateInstance_45_get_mut());
    }
pub unsafe fn Get_Image_Data(this: *const Self) -> *mut c_void {
        return (*this).Stub_ImageData;
    }
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*this).Stub_OccupyList;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_48_SyncCell<T> {}
unsafe impl<T> Send for Map_48_SyncCell<T> {}

unsafe fn __static_init_Map_48() -> Map_48_SyncCell<MapClass> {
    Map_48_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_48: std::sync::OnceLock<Map_48_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_48_get() -> &'static MapClass {
    &Map_48.get_or_init(|| unsafe { __static_init_Map_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_48_get_mut() -> &'static mut MapClass {
    let cell = Map_48.get_or_init(|| unsafe { __static_init_Map_48() });
    &mut (*(cell as *const Map_48_SyncCell<MapClass> as *mut Map_48_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapOneTimeEditorCount_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapOneTimeEditorCount_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapOneTimeEditorCount_49_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapOneTimeEditorCount_49_SyncCell<T> {}

unsafe fn __static_init_Stub_MapOneTimeEditorCount_49() -> Stub_MapOneTimeEditorCount_49_SyncCell<i32> {
    Stub_MapOneTimeEditorCount_49_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapOneTimeEditorCount_49: std::sync::OnceLock<Stub_MapOneTimeEditorCount_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapOneTimeEditorCount_49_get() -> &'static i32 {
    &Stub_MapOneTimeEditorCount_49.get_or_init(|| unsafe { __static_init_Stub_MapOneTimeEditorCount_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapOneTimeEditorCount_49_get_mut() -> &'static mut i32 {
    let cell = Stub_MapOneTimeEditorCount_49.get_or_init(|| unsafe { __static_init_Stub_MapOneTimeEditorCount_49() });
    &mut (*(cell as *const Stub_MapOneTimeEditorCount_49_SyncCell<i32> as *mut Stub_MapOneTimeEditorCount_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapInitClearCount_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapInitClearCount_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapInitClearCount_50_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapInitClearCount_50_SyncCell<T> {}

unsafe fn __static_init_Stub_MapInitClearCount_50() -> Stub_MapInitClearCount_50_SyncCell<i32> {
    Stub_MapInitClearCount_50_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapInitClearCount_50: std::sync::OnceLock<Stub_MapInitClearCount_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapInitClearCount_50_get() -> &'static i32 {
    &Stub_MapInitClearCount_50.get_or_init(|| unsafe { __static_init_Stub_MapInitClearCount_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapInitClearCount_50_get_mut() -> &'static mut i32 {
    let cell = Stub_MapInitClearCount_50.get_or_init(|| unsafe { __static_init_Stub_MapInitClearCount_50() });
    &mut (*(cell as *const Stub_MapInitClearCount_50_SyncCell<i32> as *mut Stub_MapInitClearCount_50_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadINICount_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadINICount_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadINICount_51_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadINICount_51_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadINICount_51() -> Stub_MapReadINICount_51_SyncCell<i32> {
    Stub_MapReadINICount_51_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadINICount_51: std::sync::OnceLock<Stub_MapReadINICount_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINICount_51_get() -> &'static i32 {
    &Stub_MapReadINICount_51.get_or_init(|| unsafe { __static_init_Stub_MapReadINICount_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINICount_51_get_mut() -> &'static mut i32 {
    let cell = Stub_MapReadINICount_51.get_or_init(|| unsafe { __static_init_Stub_MapReadINICount_51() });
    &mut (*(cell as *const Stub_MapReadINICount_51_SyncCell<i32> as *mut Stub_MapReadINICount_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadINIChecksum_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadINIChecksum_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadINIChecksum_52_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadINIChecksum_52_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadINIChecksum_52() -> Stub_MapReadINIChecksum_52_SyncCell<u32> {
    Stub_MapReadINIChecksum_52_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadINIChecksum_52: std::sync::OnceLock<Stub_MapReadINIChecksum_52_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINIChecksum_52_get() -> &'static u32 {
    &Stub_MapReadINIChecksum_52.get_or_init(|| unsafe { __static_init_Stub_MapReadINIChecksum_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINIChecksum_52_get_mut() -> &'static mut u32 {
    let cell = Stub_MapReadINIChecksum_52.get_or_init(|| unsafe { __static_init_Stub_MapReadINIChecksum_52() });
    &mut (*(cell as *const Stub_MapReadINIChecksum_52_SyncCell<u32> as *mut Stub_MapReadINIChecksum_52_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadBinaryCount_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadBinaryCount_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadBinaryCount_53_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadBinaryCount_53_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadBinaryCount_53() -> Stub_MapReadBinaryCount_53_SyncCell<i32> {
    Stub_MapReadBinaryCount_53_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadBinaryCount_53: std::sync::OnceLock<Stub_MapReadBinaryCount_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryCount_53_get() -> &'static i32 {
    &Stub_MapReadBinaryCount_53.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryCount_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryCount_53_get_mut() -> &'static mut i32 {
    let cell = Stub_MapReadBinaryCount_53.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryCount_53() });
    &mut (*(cell as *const Stub_MapReadBinaryCount_53_SyncCell<i32> as *mut Stub_MapReadBinaryCount_53_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadBinaryOK_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadBinaryOK_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadBinaryOK_54_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadBinaryOK_54_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadBinaryOK_54() -> Stub_MapReadBinaryOK_54_SyncCell<i32> {
    Stub_MapReadBinaryOK_54_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadBinaryOK_54: std::sync::OnceLock<Stub_MapReadBinaryOK_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryOK_54_get() -> &'static i32 {
    &Stub_MapReadBinaryOK_54.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryOK_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryOK_54_get_mut() -> &'static mut i32 {
    let cell = Stub_MapReadBinaryOK_54.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryOK_54() });
    &mut (*(cell as *const Stub_MapReadBinaryOK_54_SyncCell<i32> as *mut Stub_MapReadBinaryOK_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadBinaryCRC_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadBinaryCRC_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadBinaryCRC_55_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadBinaryCRC_55_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadBinaryCRC_55() -> Stub_MapReadBinaryCRC_55_SyncCell<u32> {
    Stub_MapReadBinaryCRC_55_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadBinaryCRC_55: std::sync::OnceLock<Stub_MapReadBinaryCRC_55_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryCRC_55_get() -> &'static u32 {
    &Stub_MapReadBinaryCRC_55.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryCRC_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryCRC_55_get_mut() -> &'static mut u32 {
    let cell = Stub_MapReadBinaryCRC_55.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryCRC_55() });
    &mut (*(cell as *const Stub_MapReadBinaryCRC_55_SyncCell<u32> as *mut Stub_MapReadBinaryCRC_55_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadBinaryLastRoot_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadBinaryLastRoot_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadBinaryLastRoot_56_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadBinaryLastRoot_56_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadBinaryLastRoot_56() -> Stub_MapReadBinaryLastRoot_56_SyncCell<[c_char; 512]> {
    Stub_MapReadBinaryLastRoot_56_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadBinaryLastRoot_56: std::sync::OnceLock<Stub_MapReadBinaryLastRoot_56_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryLastRoot_56_get() -> &'static [c_char; 512] {
    &Stub_MapReadBinaryLastRoot_56.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryLastRoot_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadBinaryLastRoot_56_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_MapReadBinaryLastRoot_56.get_or_init(|| unsafe { __static_init_Stub_MapReadBinaryLastRoot_56() });
    &mut (*(cell as *const Stub_MapReadBinaryLastRoot_56_SyncCell<[c_char; 512]> as *mut Stub_MapReadBinaryLastRoot_56_SyncCell<[c_char; 512]>)).0
}
impl MapClass {
pub unsafe fn One_Time_Editor(this: *mut Self) {
        (*Stub_MapOneTimeEditorCount_49_get_mut())
            .postfix_inc();
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (*Stub_MapInitClearCount_50_get_mut()).postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut c_char) {
        (*Stub_MapReadINICount_51_get_mut()).postfix_inc();
        let mut sum: u32 = 0_u32;
        if !(ini).is_null() {
            {
                let mut i: i32 = 0;
                'loop_: while ((i as i64) < (131072_i64))
                    && (((*ini.offset((i) as isize)) as i32) != (0))
                {
                    'for_body: {
                        sum = (sum).wrapping_add((((*ini.offset((i) as isize)) as u8) as u32));
                    }
                    i.postfix_inc();
                }
            }
        }
        (*Stub_MapReadINIChecksum_52_get_mut()) = sum;
    }
pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *const c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*Stub_MapReadBinaryCount_53_get_mut()).postfix_inc();
        (*Stub_MapReadBinaryLastRoot_56_get_mut())
            [(0) as usize] = (0 as c_char);
        if !(root).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_MapReadBinaryLastRoot_56_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, root, ___n)
            });
        }
        if !(crc).is_null() {
            (*crc) = (*Stub_MapReadBinaryCRC_55_get_mut());
        }
        return ((*Stub_MapReadBinaryOK_54_get_mut()) != (0));
    }
pub unsafe fn Ensure_Cells(this: *mut Self) -> *mut CellClass {
        if !(!((*this).Cells).is_null()) {
            (*this).Cells =
                ((crate::cnc_editor_calloc(16384_usize, ::std::mem::size_of::<CellClass>()))
                    as *mut CellClass);
        }
        return (*this).Cells;
    }
pub unsafe fn operator_index_6(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell as u16) as isize));
    }
pub unsafe fn operator_index_7(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell) as isize));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetScenarioNameCount_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetScenarioNameCount_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetScenarioNameCount_57_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetScenarioNameCount_57_SyncCell<T> {}

unsafe fn __static_init_Stub_SetScenarioNameCount_57() -> Stub_SetScenarioNameCount_57_SyncCell<i32> {
    Stub_SetScenarioNameCount_57_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetScenarioNameCount_57: std::sync::OnceLock<Stub_SetScenarioNameCount_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameCount_57_get() -> &'static i32 {
    &Stub_SetScenarioNameCount_57.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameCount_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameCount_57_get_mut() -> &'static mut i32 {
    let cell = Stub_SetScenarioNameCount_57.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameCount_57() });
    &mut (*(cell as *const Stub_SetScenarioNameCount_57_SyncCell<i32> as *mut Stub_SetScenarioNameCount_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetScenarioNameLastScenario_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetScenarioNameLastScenario_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetScenarioNameLastScenario_58_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetScenarioNameLastScenario_58_SyncCell<T> {}

unsafe fn __static_init_Stub_SetScenarioNameLastScenario_58() -> Stub_SetScenarioNameLastScenario_58_SyncCell<i32> {
    Stub_SetScenarioNameLastScenario_58_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetScenarioNameLastScenario_58: std::sync::OnceLock<Stub_SetScenarioNameLastScenario_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastScenario_58_get() -> &'static i32 {
    &Stub_SetScenarioNameLastScenario_58.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastScenario_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastScenario_58_get_mut() -> &'static mut i32 {
    let cell = Stub_SetScenarioNameLastScenario_58.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastScenario_58() });
    &mut (*(cell as *const Stub_SetScenarioNameLastScenario_58_SyncCell<i32> as *mut Stub_SetScenarioNameLastScenario_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetScenarioNameLastPlayer_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetScenarioNameLastPlayer_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetScenarioNameLastPlayer_59_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetScenarioNameLastPlayer_59_SyncCell<T> {}

unsafe fn __static_init_Stub_SetScenarioNameLastPlayer_59() -> Stub_SetScenarioNameLastPlayer_59_SyncCell<i32> {
    Stub_SetScenarioNameLastPlayer_59_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetScenarioNameLastPlayer_59: std::sync::OnceLock<Stub_SetScenarioNameLastPlayer_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastPlayer_59_get() -> &'static i32 {
    &Stub_SetScenarioNameLastPlayer_59.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastPlayer_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastPlayer_59_get_mut() -> &'static mut i32 {
    let cell = Stub_SetScenarioNameLastPlayer_59.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastPlayer_59() });
    &mut (*(cell as *const Stub_SetScenarioNameLastPlayer_59_SyncCell<i32> as *mut Stub_SetScenarioNameLastPlayer_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetScenarioNameLastDir_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetScenarioNameLastDir_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetScenarioNameLastDir_60_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetScenarioNameLastDir_60_SyncCell<T> {}

unsafe fn __static_init_Stub_SetScenarioNameLastDir_60() -> Stub_SetScenarioNameLastDir_60_SyncCell<i32> {
    Stub_SetScenarioNameLastDir_60_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetScenarioNameLastDir_60: std::sync::OnceLock<Stub_SetScenarioNameLastDir_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastDir_60_get() -> &'static i32 {
    &Stub_SetScenarioNameLastDir_60.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastDir_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastDir_60_get_mut() -> &'static mut i32 {
    let cell = Stub_SetScenarioNameLastDir_60.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastDir_60() });
    &mut (*(cell as *const Stub_SetScenarioNameLastDir_60_SyncCell<i32> as *mut Stub_SetScenarioNameLastDir_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetScenarioNameLastVar_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetScenarioNameLastVar_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetScenarioNameLastVar_61_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetScenarioNameLastVar_61_SyncCell<T> {}

unsafe fn __static_init_Stub_SetScenarioNameLastVar_61() -> Stub_SetScenarioNameLastVar_61_SyncCell<i32> {
    Stub_SetScenarioNameLastVar_61_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetScenarioNameLastVar_61: std::sync::OnceLock<Stub_SetScenarioNameLastVar_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastVar_61_get() -> &'static i32 {
    &Stub_SetScenarioNameLastVar_61.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastVar_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetScenarioNameLastVar_61_get_mut() -> &'static mut i32 {
    let cell = Stub_SetScenarioNameLastVar_61.get_or_init(|| unsafe { __static_init_Stub_SetScenarioNameLastVar_61() });
    &mut (*(cell as *const Stub_SetScenarioNameLastVar_61_SyncCell<i32> as *mut Stub_SetScenarioNameLastVar_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenarioNameScript_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenarioNameScript_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenarioNameScript_62_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenarioNameScript_62_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenarioNameScript_62() -> Stub_ScenarioNameScript_62_SyncCell<[c_char; 512]> {
    Stub_ScenarioNameScript_62_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenarioNameScript_62: std::sync::OnceLock<Stub_ScenarioNameScript_62_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenarioNameScript_62_get() -> &'static [c_char; 512] {
    &Stub_ScenarioNameScript_62.get_or_init(|| unsafe { __static_init_Stub_ScenarioNameScript_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenarioNameScript_62_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_ScenarioNameScript_62.get_or_init(|| unsafe { __static_init_Stub_ScenarioNameScript_62() });
    &mut (*(cell as *const Stub_ScenarioNameScript_62_SyncCell<[c_char; 512]> as *mut Stub_ScenarioNameScript_62_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Set_Scenario_Name_85(
    mut name: *mut c_char,
    mut scenario: i32,
    mut player: ScenarioPlayerEnum,
    mut dir: ScenarioDirEnum,
    mut var: ScenarioVarEnum,
) {
    (*Stub_SetScenarioNameCount_57_get_mut()).postfix_inc();
    (*Stub_SetScenarioNameLastScenario_58_get_mut()) =
        scenario;
    (*Stub_SetScenarioNameLastPlayer_59_get_mut()) =
        (player as i32);
    (*Stub_SetScenarioNameLastDir_60_get_mut()) = (dir as i32);
    (*Stub_SetScenarioNameLastVar_61_get_mut()) = (var as i32);
    if !(name).is_null() {
        (unsafe {
            cnc_strncpy(
                name,
                ((*Stub_ScenarioNameScript_62_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((((256) + (256)) - (1)) as usize),
            )
        });
        (*name.offset((((256) + (256)) - (1)) as isize)) = (0 as c_char);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetPaletteCount_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetPaletteCount_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetPaletteCount_63_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetPaletteCount_63_SyncCell<T> {}

unsafe fn __static_init_Stub_SetPaletteCount_63() -> Stub_SetPaletteCount_63_SyncCell<i32> {
    Stub_SetPaletteCount_63_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetPaletteCount_63: std::sync::OnceLock<Stub_SetPaletteCount_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCount_63_get() -> &'static i32 {
    &Stub_SetPaletteCount_63.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCount_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCount_63_get_mut() -> &'static mut i32 {
    let cell = Stub_SetPaletteCount_63.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCount_63() });
    &mut (*(cell as *const Stub_SetPaletteCount_63_SyncCell<i32> as *mut Stub_SetPaletteCount_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetPaletteLast_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetPaletteLast_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetPaletteLast_64_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetPaletteLast_64_SyncCell<T> {}

unsafe fn __static_init_Stub_SetPaletteLast_64() -> Stub_SetPaletteLast_64_SyncCell<*mut c_void> {
    Stub_SetPaletteLast_64_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Stub_SetPaletteLast_64: std::sync::OnceLock<Stub_SetPaletteLast_64_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteLast_64_get() -> &'static *mut c_void {
    &Stub_SetPaletteLast_64.get_or_init(|| unsafe { __static_init_Stub_SetPaletteLast_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteLast_64_get_mut() -> &'static mut *mut c_void {
    let cell = Stub_SetPaletteLast_64.get_or_init(|| unsafe { __static_init_Stub_SetPaletteLast_64() });
    &mut (*(cell as *const Stub_SetPaletteLast_64_SyncCell<*mut c_void> as *mut Stub_SetPaletteLast_64_SyncCell<*mut c_void>)).0
}
pub unsafe fn Set_Palette_86(mut palette: *mut u8) {
    (*Stub_SetPaletteCount_63_get_mut()).postfix_inc();
    (*Stub_SetPaletteLast_64_get_mut()) =
        (palette as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetShapeBufferCount_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetShapeBufferCount_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetShapeBufferCount_65_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetShapeBufferCount_65_SyncCell<T> {}

unsafe fn __static_init_Stub_SetShapeBufferCount_65() -> Stub_SetShapeBufferCount_65_SyncCell<i32> {
    Stub_SetShapeBufferCount_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetShapeBufferCount_65: std::sync::OnceLock<Stub_SetShapeBufferCount_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetShapeBufferCount_65_get() -> &'static i32 {
    &Stub_SetShapeBufferCount_65.get_or_init(|| unsafe { __static_init_Stub_SetShapeBufferCount_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetShapeBufferCount_65_get_mut() -> &'static mut i32 {
    let cell = Stub_SetShapeBufferCount_65.get_or_init(|| unsafe { __static_init_Stub_SetShapeBufferCount_65() });
    &mut (*(cell as *const Stub_SetShapeBufferCount_65_SyncCell<i32> as *mut Stub_SetShapeBufferCount_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetShapeBufferLastSize_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetShapeBufferLastSize_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetShapeBufferLastSize_66_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetShapeBufferLastSize_66_SyncCell<T> {}

unsafe fn __static_init_Stub_SetShapeBufferLastSize_66() -> Stub_SetShapeBufferLastSize_66_SyncCell<i32> {
    Stub_SetShapeBufferLastSize_66_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetShapeBufferLastSize_66: std::sync::OnceLock<Stub_SetShapeBufferLastSize_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetShapeBufferLastSize_66_get() -> &'static i32 {
    &Stub_SetShapeBufferLastSize_66.get_or_init(|| unsafe { __static_init_Stub_SetShapeBufferLastSize_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetShapeBufferLastSize_66_get_mut() -> &'static mut i32 {
    let cell = Stub_SetShapeBufferLastSize_66.get_or_init(|| unsafe { __static_init_Stub_SetShapeBufferLastSize_66() });
    &mut (*(cell as *const Stub_SetShapeBufferLastSize_66_SyncCell<i32> as *mut Stub_SetShapeBufferLastSize_66_SyncCell<i32>)).0
}
pub unsafe fn Set_Shape_Buffer_87(mut buffer: *mut u8, mut size: i32) {
    (*Stub_SetShapeBufferCount_65_get_mut()).postfix_inc();
    (*Stub_SetShapeBufferLastSize_66_get_mut()) = size;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadMoviesCount_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadMoviesCount_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadMoviesCount_67_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadMoviesCount_67_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadMoviesCount_67() -> Stub_ReadMoviesCount_67_SyncCell<i32> {
    Stub_ReadMoviesCount_67_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadMoviesCount_67: std::sync::OnceLock<Stub_ReadMoviesCount_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesCount_67_get() -> &'static i32 {
    &Stub_ReadMoviesCount_67.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesCount_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesCount_67_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadMoviesCount_67.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesCount_67() });
    &mut (*(cell as *const Stub_ReadMoviesCount_67_SyncCell<i32> as *mut Stub_ReadMoviesCount_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadMoviesOK_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadMoviesOK_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadMoviesOK_68_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadMoviesOK_68_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadMoviesOK_68() -> Stub_ReadMoviesOK_68_SyncCell<i32> {
    Stub_ReadMoviesOK_68_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadMoviesOK_68: std::sync::OnceLock<Stub_ReadMoviesOK_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesOK_68_get() -> &'static i32 {
    &Stub_ReadMoviesOK_68.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesOK_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesOK_68_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadMoviesOK_68.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesOK_68() });
    &mut (*(cell as *const Stub_ReadMoviesOK_68_SyncCell<i32> as *mut Stub_ReadMoviesOK_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadMoviesLastRoot_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadMoviesLastRoot_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadMoviesLastRoot_69_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadMoviesLastRoot_69_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadMoviesLastRoot_69() -> Stub_ReadMoviesLastRoot_69_SyncCell<[c_char; 512]> {
    Stub_ReadMoviesLastRoot_69_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadMoviesLastRoot_69: std::sync::OnceLock<Stub_ReadMoviesLastRoot_69_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesLastRoot_69_get() -> &'static [c_char; 512] {
    &Stub_ReadMoviesLastRoot_69.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesLastRoot_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesLastRoot_69_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_ReadMoviesLastRoot_69.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesLastRoot_69() });
    &mut (*(cell as *const Stub_ReadMoviesLastRoot_69_SyncCell<[c_char; 512]> as *mut Stub_ReadMoviesLastRoot_69_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadMoviesLastFresh_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadMoviesLastFresh_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadMoviesLastFresh_70_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadMoviesLastFresh_70_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadMoviesLastFresh_70() -> Stub_ReadMoviesLastFresh_70_SyncCell<i32> {
    Stub_ReadMoviesLastFresh_70_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadMoviesLastFresh_70: std::sync::OnceLock<Stub_ReadMoviesLastFresh_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesLastFresh_70_get() -> &'static i32 {
    &Stub_ReadMoviesLastFresh_70.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesLastFresh_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadMoviesLastFresh_70_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadMoviesLastFresh_70.get_or_init(|| unsafe { __static_init_Stub_ReadMoviesLastFresh_70() });
    &mut (*(cell as *const Stub_ReadMoviesLastFresh_70_SyncCell<i32> as *mut Stub_ReadMoviesLastFresh_70_SyncCell<i32>)).0
}
pub unsafe fn Read_Movies_From_Scenario_Ini_88(
    mut root: *mut c_char,
    mut fresh: bool,
) -> bool {
    (*Stub_ReadMoviesCount_67_get_mut()).postfix_inc();
    (*Stub_ReadMoviesLastRoot_69_get_mut())[(0) as usize] =
        (0 as c_char);
    if !(root).is_null() {
        (unsafe {
            let ___dest: *mut c_char =
                (*Stub_ReadMoviesLastRoot_69_get_mut())
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, (root).cast_const(), ___n)
        });
    }
    (*Stub_ReadMoviesLastFresh_70_get_mut()) =
        if fresh { 1 } else { 0 };
    return ((*Stub_ReadMoviesOK_68_get_mut()) != (0));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawStampCount_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawStampCount_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawStampCount_71_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawStampCount_71_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawStampCount_71() -> Stub_DrawStampCount_71_SyncCell<i32> {
    Stub_DrawStampCount_71_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawStampCount_71: std::sync::OnceLock<Stub_DrawStampCount_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampCount_71_get() -> &'static i32 {
    &Stub_DrawStampCount_71.get_or_init(|| unsafe { __static_init_Stub_DrawStampCount_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampCount_71_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawStampCount_71.get_or_init(|| unsafe { __static_init_Stub_DrawStampCount_71() });
    &mut (*(cell as *const Stub_DrawStampCount_71_SyncCell<i32> as *mut Stub_DrawStampCount_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawStampLastIcon_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawStampLastIcon_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawStampLastIcon_72_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawStampLastIcon_72_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawStampLastIcon_72() -> Stub_DrawStampLastIcon_72_SyncCell<i32> {
    Stub_DrawStampLastIcon_72_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawStampLastIcon_72: std::sync::OnceLock<Stub_DrawStampLastIcon_72_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampLastIcon_72_get() -> &'static i32 {
    &Stub_DrawStampLastIcon_72.get_or_init(|| unsafe { __static_init_Stub_DrawStampLastIcon_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampLastIcon_72_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawStampLastIcon_72.get_or_init(|| unsafe { __static_init_Stub_DrawStampLastIcon_72() });
    &mut (*(cell as *const Stub_DrawStampLastIcon_72_SyncCell<i32> as *mut Stub_DrawStampLastIcon_72_SyncCell<i32>)).0
}

pub unsafe fn Stub_SetPaletteByte_89(mut index: u32, mut value: u8) {
    if !(!(*GamePalette_2_get_mut()).is_null()) {
        (*GamePalette_2_get_mut()) =
            ((crate::cnc_editor_calloc(768_usize, 1_usize)) as *mut u8);
    }
    if ((index) < (768_u32)) {
        (*(*GamePalette_2_get_mut())
            .offset((index) as isize)) = value;
    }
}
pub unsafe fn Stub_ZeroPalette_90() {
    if !(!(*GamePalette_2_get_mut()).is_null()) {
        (*GamePalette_2_get_mut()) =
            ((crate::cnc_editor_calloc(768_usize, 1_usize)) as *mut u8);
    }
    {
        let mut __tmp_3 = {
            ((*GamePalette_2_get_mut()) as *mut c_void)
        };
        let mut byte_0 = __tmp_3 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_3
    };
}
pub unsafe fn Stub_ResetRecorders_91() {
    (*Stub_SafeArrayCreateCount_18_get_mut()) = 0;
    (*Stub_SafeArrayLastVT_19_get_mut()) = 0;
    (*Stub_SafeArrayLastElements_20_get_mut()) = 0_u32;
    (*Stub_SafeArrayAccessCount_21_get_mut()) = 0;
    (*Stub_SafeArrayUnaccessCount_22_get_mut()) = 0;
    (*Stub_CCFileCtorCount_24_get_mut()) = 0;
    (*Stub_CCFileLastName_25_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_CCFileIsAvailableCount_28_get_mut()) = 0;
    (*Stub_ClearSearchDrivesCount_29_get_mut()) = 0;
    (*Stub_ResetRawPathCount_30_get_mut()) = 0;
    (*Stub_SetSearchDrivesCount_31_get_mut()) = 0;
    (*Stub_SetSearchDrivesLast_32_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_FileReadCount_35_get_mut()) = 0;
    (*Stub_FileReadLastSize_36_get_mut()) = 0;
    (*Stub_MixFileCtorCount_37_get_mut()) = 0;
    (*Stub_MixFileCacheCount_42_get_mut()) = 0;
    (*Stub_MixFileFreeCount_43_get_mut()) = 0;
    (*Stub_MixFileLastCtor_38_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_MixFileFreeLog_44_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_TemplateRefCount_46_get_mut()) = 0;
    (*Stub_TemplateLastIndex_47_get_mut()) = 0;
    (*Stub_MapOneTimeEditorCount_49_get_mut()) = 0;
    (*Stub_MapInitClearCount_50_get_mut()) = 0;
    (*Stub_MapReadINICount_51_get_mut()) = 0;
    (*Stub_MapReadINIChecksum_52_get_mut()) = 0_u32;
    (*Stub_MapReadBinaryCount_53_get_mut()) = 0;
    (*Stub_MapReadBinaryLastRoot_56_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_SetScenarioNameCount_57_get_mut()) = 0;
    (*Stub_SetPaletteCount_63_get_mut()) = 0;
    (*Stub_SetPaletteLast_64_get_mut()) = std::ptr::null_mut();
    (*Stub_SetShapeBufferCount_65_get_mut()) = 0;
    (*Stub_SetShapeBufferLastSize_66_get_mut()) = 0;
    (*Stub_ReadMoviesCount_67_get_mut()) = 0;
    (*Stub_ReadMoviesLastRoot_69_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_ReadMoviesLastFresh_70_get_mut()) = 0;
    (*Stub_DrawStampCount_71_get_mut()) = 0;
    (*Stub_DrawStampLastIcon_72_get_mut()) = 0;
}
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
struct EditorMapINIBuffer_92_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorMapINIBuffer_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorMapINIBuffer_92_SyncCell<T> {}
unsafe impl<T> Send for EditorMapINIBuffer_92_SyncCell<T> {}

unsafe fn __static_init_EditorMapINIBuffer_92() -> EditorMapINIBuffer_92_SyncCell<[c_char; 131072]> {
    EditorMapINIBuffer_92_SyncCell(unsafe {  [(0 as c_char); 131072]
    })
}

/// The static, initialised exactly once.
pub static EditorMapINIBuffer_92: std::sync::OnceLock<EditorMapINIBuffer_92_SyncCell<[c_char; 131072]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorMapINIBuffer_92_get() -> &'static [c_char; 131072] {
    &EditorMapINIBuffer_92.get_or_init(|| unsafe { __static_init_EditorMapINIBuffer_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorMapINIBuffer_92_get_mut() -> &'static mut [c_char; 131072] {
    let cell = EditorMapINIBuffer_92.get_or_init(|| unsafe { __static_init_EditorMapINIBuffer_92() });
    &mut (*(cell as *const EditorMapINIBuffer_92_SyncCell<[c_char; 131072]> as *mut EditorMapINIBuffer_92_SyncCell<[c_char; 131072]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorMapInitialized_93_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorMapInitialized_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorMapInitialized_93_SyncCell<T> {}
unsafe impl<T> Send for EditorMapInitialized_93_SyncCell<T> {}

unsafe fn __static_init_EditorMapInitialized_93() -> EditorMapInitialized_93_SyncCell<bool> {
    EditorMapInitialized_93_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static EditorMapInitialized_93: std::sync::OnceLock<EditorMapInitialized_93_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorMapInitialized_93_get() -> &'static bool {
    &EditorMapInitialized_93.get_or_init(|| unsafe { __static_init_EditorMapInitialized_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorMapInitialized_93_get_mut() -> &'static mut bool {
    let cell = EditorMapInitialized_93.get_or_init(|| unsafe { __static_init_EditorMapInitialized_93() });
    &mut (*(cell as *const EditorMapInitialized_93_SyncCell<bool> as *mut EditorMapInitialized_93_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EDITOR_COMMMAND_SUCCESS_94_SyncCell<T>(T);
impl<T> std::ops::Deref for EDITOR_COMMMAND_SUCCESS_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EDITOR_COMMMAND_SUCCESS_94_SyncCell<T> {}
unsafe impl<T> Send for EDITOR_COMMMAND_SUCCESS_94_SyncCell<T> {}

unsafe fn __static_init_EDITOR_COMMMAND_SUCCESS_94() -> EDITOR_COMMMAND_SUCCESS_94_SyncCell<i32> {
    EDITOR_COMMMAND_SUCCESS_94_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static EDITOR_COMMMAND_SUCCESS_94: std::sync::OnceLock<EDITOR_COMMMAND_SUCCESS_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_SUCCESS_94_get() -> &'static i32 {
    &EDITOR_COMMMAND_SUCCESS_94.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_SUCCESS_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_SUCCESS_94_get_mut() -> &'static mut i32 {
    let cell = EDITOR_COMMMAND_SUCCESS_94.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_SUCCESS_94() });
    &mut (*(cell as *const EDITOR_COMMMAND_SUCCESS_94_SyncCell<i32> as *mut EDITOR_COMMMAND_SUCCESS_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EDITOR_COMMMAND_FAILURE_95_SyncCell<T>(T);
impl<T> std::ops::Deref for EDITOR_COMMMAND_FAILURE_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EDITOR_COMMMAND_FAILURE_95_SyncCell<T> {}
unsafe impl<T> Send for EDITOR_COMMMAND_FAILURE_95_SyncCell<T> {}

unsafe fn __static_init_EDITOR_COMMMAND_FAILURE_95() -> EDITOR_COMMMAND_FAILURE_95_SyncCell<i32> {
    EDITOR_COMMMAND_FAILURE_95_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static EDITOR_COMMMAND_FAILURE_95: std::sync::OnceLock<EDITOR_COMMMAND_FAILURE_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_FAILURE_95_get() -> &'static i32 {
    &EDITOR_COMMMAND_FAILURE_95.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_FAILURE_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_FAILURE_95_get_mut() -> &'static mut i32 {
    let cell = EDITOR_COMMMAND_FAILURE_95.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_FAILURE_95() });
    &mut (*(cell as *const EDITOR_COMMMAND_FAILURE_95_SyncCell<i32> as *mut EDITOR_COMMMAND_FAILURE_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MixFileNames_96_SyncCell<T>(T);
impl<T> std::ops::Deref for MixFileNames_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MixFileNames_96_SyncCell<T> {}
unsafe impl<T> Send for MixFileNames_96_SyncCell<T> {}

unsafe fn __static_init_MixFileNames_96() -> MixFileNames_96_SyncCell<[*const c_char; 6]> {
    MixFileNames_96_SyncCell(unsafe {
        [
            c"GENERAL.MIX".as_ptr(),
            c"SC-000.MIX".as_ptr(),
            c"SC-001.MIX".as_ptr(),
            c"DESERT.MIX".as_ptr(),
            c"TEMPERAT.MIX".as_ptr(),
            c"WINTER.MIX".as_ptr(),
        ]

    })
}

/// The static, initialised exactly once.
pub static MixFileNames_96: std::sync::OnceLock<MixFileNames_96_SyncCell<[*const c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MixFileNames_96_get() -> &'static [*const c_char; 6] {
    &MixFileNames_96.get_or_init(|| unsafe { __static_init_MixFileNames_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MixFileNames_96_get_mut() -> &'static mut [*const c_char; 6] {
    let cell = MixFileNames_96.get_or_init(|| unsafe { __static_init_MixFileNames_96() });
    &mut (*(cell as *const MixFileNames_96_SyncCell<[*const c_char; 6]> as *mut MixFileNames_96_SyncCell<[*const c_char; 6]>)).0
}
pub unsafe fn CNC_Editor_Startup_97() -> i32 {
    (*BlackPalette_1_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*GamePalette_2_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*OriginalPalette_3_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    (*WhitePalette_4_get_mut()) =
        ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..768_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    {
        let mut __tmp_0 = {
            ((*WhitePalette_4_get_mut())
                as *mut c_void)
        };
        let mut byte_0 = __tmp_0 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 63 as u8;
        }
        __tmp_0
    };
    (unsafe { Set_Palette_86((*GamePalette_2_get_mut())) });
    (*TheaterData_39_get_mut()) = std::ptr::null_mut();
    (*TheaterIcons_41_get_mut()) = std::ptr::null_mut();
    (*LowTheaterData_40_get_mut()) = std::ptr::null_mut();
    return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
}
pub unsafe fn CNC_Editor_Cleanup_98() -> i32 {
    if !(*BlackPalette_1_get_mut()).is_null() {
        {
            let mut __p = (*BlackPalette_1_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*GamePalette_2_get_mut()).is_null() {
        {
            let mut __p = (*GamePalette_2_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*OriginalPalette_3_get_mut()).is_null() {
        {
            let mut __p = (*OriginalPalette_3_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*WhitePalette_4_get_mut()).is_null() {
        {
            let mut __p = (*WhitePalette_4_get_mut());
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
}
pub unsafe fn CNC_Editor_Load_Mix_Files_99() {
    let mut count: i32 = (((::std::mem::size_of::<[*const c_char; 6]>() as usize)
        .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
        as i32);
    {
        let mut i: i32 = ((count) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                (unsafe {
                    MixFileClass::Free(
                        (*MixFileNames_96_get_mut())
                            [(i) as usize],
                    )
                });
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
                    MixFileClass::construct(
                        __p,
                        (*MixFileNames_96_get_mut())
                            [(i) as usize],
                    );
                    __p
                };
                (unsafe {
                    MixFileClass::Cache(
                        (*MixFileNames_96_get_mut())
                            [(i) as usize],
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_100(
    mut cncdata_directory: *mut c_char,
    mut cd_directory: *mut c_char,
) {
    let mut content_directory: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            content_directory.as_mut_ptr(),
            c"%s\\TIBERIAN_DAWN\\%s\\".as_ptr(),
            Box::new([CrtArg::Str(cncdata_directory), CrtArg::Str(cd_directory)]),
        )
    });
    if ((cnc_strlen((content_directory.as_mut_ptr()).cast_const())) != (0_usize)) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        let mut dll_dir: *mut c_char =
            cnc_strdup((content_directory.as_mut_ptr()).cast_const());
        (unsafe { CCFileClass::Set_Search_Drives(dll_dir) });
        cnc_free((dll_dir as *mut c_void));
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_102(
    mut cncdata_directory: *mut c_char,
    mut CD_index: i32,
) {
    let mut cd_name: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            cd_name.as_mut_ptr(),
            c"CD%i".as_ptr(),
            Box::new([(CD_index).into()]),
        )
    });
    (unsafe { CNC_Editor_Setup_Content_Directory_100(cncdata_directory, cd_name.as_mut_ptr()) });
}
pub unsafe fn CNC_Editor_Load_Map_103(
    mut cncdata_directory: *mut c_char,
    mut house_name: *mut c_char,
    mut scenario_index: i32,
    mut east_west: *mut c_char,
    mut variant: *mut c_char,
) -> i32 {
    (unsafe { CNC_Editor_Clear_Map_104() });
    let mut CD: i32 = 1;
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"GDI".as_ptr()) }) == (0)) {
        (*ScenPlayer_5_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_GDI;
        (*GameToPlay_6_get_mut()) = GameEnum_GAME_NORMAL;
        if ((scenario_index) == (30)) || ((scenario_index) == (90)) {
            CD = 5;
        } else if ((scenario_index) >= (60)) && ((scenario_index) <= (72)) {
            CD = 4;
        } else if ((scenario_index) >= (20)) && ((scenario_index) < (60)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"NOD".as_ptr()) }) == (0)) {
        (*ScenPlayer_5_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_NOD;
        (*GameToPlay_6_get_mut()) = GameEnum_GAME_NORMAL;
        CD = 2;
        if ((scenario_index) == (81)) || ((scenario_index) == (22)) {
            CD = 5;
            if ((scenario_index) == (81)) {
                scenario_index = 21;
            }
        } else if ((scenario_index) >= (60)) && ((scenario_index) <= (61)) {
            CD = 4;
        } else if ((scenario_index) >= (20)) && ((scenario_index) < (60)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"MULTI".as_ptr()) }) == (0)) {
        (*ScenPlayer_5_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        (*GameToPlay_6_get_mut()) =
            GameEnum_GAME_GLYPHX_MULTIPLAYER;
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"JUR".as_ptr()) }) == (0)) {
        (*ScenPlayer_5_get_mut()) =
            ScenarioPlayerEnum_SCEN_PLAYER_JP;
        (*GameToPlay_6_get_mut()) = GameEnum_GAME_NORMAL;
    }
    'switch: {
        match { CD } {
            __v if __v == 4 => {
                (unsafe {
                    CNC_Editor_Setup_Content_Directory_100(
                        cncdata_directory,
                        (c"CONSOLE_1".as_ptr()).cast_mut(),
                    )
                });
                break 'switch;
            }
            __v if __v == 5 => {
                (unsafe {
                    CNC_Editor_Setup_Content_Directory_100(
                        cncdata_directory,
                        (c"CONSOLE_2".as_ptr()).cast_mut(),
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe { CNC_Editor_Setup_Content_Directory_102(cncdata_directory, CD) });
                break 'switch;
            }
        }
    };
    (unsafe { CNC_Editor_Load_Mix_Files_99() });
    (*Scenario_7_get_mut()) = (scenario_index as u32);
    (*BuildLevel_11_get_mut()) = 7;
    if ((unsafe { editor_stricmp_76((east_west).cast_const(), c"w".as_ptr()) }) == (0)) {
        (*ScenDir_8_get_mut()) = ScenarioDirEnum_SCEN_DIR_WEST;
    } else {
        (*ScenDir_8_get_mut()) = ScenarioDirEnum_SCEN_DIR_EAST;
    }
    let mut variant_enum: ScenarioVarEnum = (0 as c_char);
    if ((unsafe { editor_stricmp_76((variant).cast_const(), c"b".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_B;
    } else if ((unsafe { editor_stricmp_76((variant).cast_const(), c"c".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_C;
    } else if ((unsafe { editor_stricmp_76((variant).cast_const(), c"d".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_D;
    } else {
        variant_enum = ScenarioVarEnum_SCEN_VAR_A;
    }
    (unsafe {
        Set_Scenario_Name_85(
            (*ScenarioName_9_get_mut()).as_mut_ptr(),
            ((*Scenario_7_get_mut()) as i32),
            (*ScenPlayer_5_get_mut()),
            (*ScenDir_8_get_mut()),
            variant_enum,
        )
    });
    let mut fname: [c_char; 512] = [(0 as c_char); 512];
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([
                CrtArg::Str((*ScenarioName_9_get_mut()).as_mut_ptr()),
            ]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (fname.as_mut_ptr()).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    } else {
        {
            let mut byte_0 = ((*EditorMapINIBuffer_92_get_mut())
                .as_mut_ptr() as *mut c_void) as *mut u8;
            for offset in 0..131072_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*EditorMapINIBuffer_92_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                ((*EditorMapINIBuffer_92_get_mut())
                    .as_mut_ptr() as *mut c_void),
                (((131072_i64) - (1_i64)) as i32),
            )
        });
    }
    (unsafe {
        MapClass::One_Time_Editor(&raw mut (*Map_48_get_mut()))
    });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*Map_48_get_mut()),
            (*EditorMapINIBuffer_92_get_mut()).as_mut_ptr(),
        )
    });
    if (unsafe {
        MapClass::Read_Binary(
            &raw mut (*Map_48_get_mut()),
            ((*ScenarioName_9_get_mut()).as_mut_ptr())
                .cast_const(),
            (&raw mut (*ScenarioCRC_10_get_mut()) as *mut u32),
        )
    }) {
        (*EditorMapInitialized_93_get_mut()) = true;
        return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
    } else {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_Editor_Load_Map_By_Scenario_Name_105(
    mut cncdata_directory: *mut c_char,
    mut scenario_name: *mut c_char,
) -> i32 {
    return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
}
pub unsafe fn CNC_Editor_Clear_Map_104() -> i32 {
    if (*EditorMapInitialized_93_get_mut()) {
        (unsafe {
            MapClass::Init_Clear(&raw mut (*Map_48_get_mut()))
        });
        let mut count: i32 = (((::std::mem::size_of::<[*const c_char; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
            as i32);
        {
            let mut i: i32 = ((count) - (1));
            'loop_: while ((i) >= (0)) {
                'for_body: {
                    (unsafe {
                        MixFileClass::Free(
                            (*MixFileNames_96_get_mut())
                                [(i) as usize],
                        )
                    });
                }
                i.prefix_dec();
            }
        }
        (*EditorMapInitialized_93_get_mut()) = false;
        (*TheaterData_39_get_mut()) = std::ptr::null_mut();
        (*TheaterIcons_41_get_mut()) = std::ptr::null_mut();
        return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
    } else {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_Editor_Get_Map_Stats_106(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    if (*EditorMapInitialized_93_get_mut()) {
        (*map_width) =
            (((*Map_48_get_mut()).MapCellWidth) + (1));
        (*map_height) =
            (((*Map_48_get_mut()).MapCellHeight) + (1));
        (*theater) = (*Map_48_get_mut()).Theater;
        return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
    }
    (*map_width) = -1_i32;
    (*map_height) = -1_i32;
    (*theater) = -1_i32;
    return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
}
pub unsafe fn CNC_Editor_Get_Cell_Data_By_Index_107(
    mut cell_index: i32,
    mut cell_name: *mut c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_7(
            &raw mut (*Map_48_get_mut()),
            cell_index,
        )
    })) as *mut CellClass);
    (*cell_name.offset((0) as isize)) = (0 as c_char);
    let mut icon: i32 = 0;
    let mut image_data: *mut c_void = std::ptr::null_mut();
    let mut template_name: [c_char; 10] = [(0 as c_char); 10];
    if (unsafe {
        CellClass::Get_Template_Info(
            &raw mut (*cellptr),
            template_name.as_mut_ptr(),
            &mut icon,
            &mut image_data,
        )
    }) {
        (unsafe {
            crate::cnc_editor_snprintf_sd(
                cell_name as *mut c_char,
                (cell_name_size as usize) as usize,
                c"%s-%04d".as_ptr() as *const c_char,
                (template_name.as_mut_ptr()),
                (icon),
            )
        });
        (*template_type) = (*cellptr).TType;
        (*template_icon_index) = icon;
        return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
    }
    return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
}
pub unsafe fn CNC_Editor_Get_Cell_Data_108(
    mut x: i32,
    mut y: i32,
    mut cell_name: *mut c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    if !(*EditorMapInitialized_93_get_mut()) {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    }
    let mut map_cell_x: i32 = (*Map_48_get_mut()).MapCellX;
    let mut map_cell_y: i32 = (*Map_48_get_mut()).MapCellY;
    let mut map_cell_width: i32 =
        (*Map_48_get_mut()).MapCellWidth;
    let mut map_cell_height: i32 =
        (*Map_48_get_mut()).MapCellHeight;
    if ((map_cell_x) > (0)) {
        map_cell_x.postfix_dec();
        map_cell_width.postfix_inc();
    }
    if ((map_cell_width) < (128)) {
        map_cell_width.postfix_inc();
    }
    if ((map_cell_y) > (0)) {
        map_cell_y.postfix_dec();
        map_cell_height.postfix_inc();
    }
    if ((map_cell_height) < (128)) {
        map_cell_height.postfix_inc();
    }
    let mut cell: i16 = (unsafe { XY_Cell_73(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    return (unsafe {
        CNC_Editor_Get_Cell_Data_By_Index_107(
            (cell as i32),
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    });
}
pub unsafe fn CNC_Editor_Get_Cell_Texture_Buffer_109(
    mut x: i32,
    mut y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    let mut map_cell_x: i32 = (*Map_48_get_mut()).MapCellX;
    let mut map_cell_y: i32 = (*Map_48_get_mut()).MapCellY;
    let mut map_cell_width: i32 =
        (*Map_48_get_mut()).MapCellWidth;
    let mut map_cell_height: i32 =
        (*Map_48_get_mut()).MapCellHeight;
    if ((map_cell_x) > (0)) {
        map_cell_x.postfix_dec();
        map_cell_width.postfix_inc();
    }
    if ((map_cell_width) < (128)) {
        map_cell_width.postfix_inc();
    }
    if ((map_cell_y) > (0)) {
        map_cell_y.postfix_dec();
        map_cell_height.postfix_inc();
    }
    if ((map_cell_height) < (128)) {
        map_cell_height.postfix_inc();
    }
    let mut cell: i16 = (unsafe { XY_Cell_73(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_6(
            &raw mut (*Map_48_get_mut()),
            cell,
        )
    })) as *mut CellClass);
    let mut cell_name: [c_char; 260] = [(0 as c_char); 260];
    let mut icon: i32 = 0;
    let mut image_data: *mut c_void = std::ptr::null_mut();
    if (unsafe {
        CellClass::Get_Template_Info(
            &raw mut (*cellptr),
            cell_name.as_mut_ptr(),
            &mut icon,
            &mut image_data,
        )
    }) {
        let mut temp_gbuffer: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct(&raw mut temp_gbuffer, 24, 24);
        let mut temp_viewport: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct(&raw mut temp_viewport, (&mut temp_gbuffer as *mut GraphicBufferClass), 0, 0, 24, 24);
        (*WindowList_0_get_mut())
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWX) as usize] = 0;
        (*WindowList_0_get_mut())
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWY) as usize] = 0;
        (*WindowList_0_get_mut())
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWWIDTH) as usize] =
            24;
        (*WindowList_0_get_mut())
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWHEIGHT) as usize] =
            24;
        (unsafe {
            GraphicViewPortClass::Draw_Stamp(
                &raw mut temp_viewport,
                image_data,
                icon,
                0,
                0,
                std::ptr::null_mut(),
                (WindowNumberType_WINDOW_CUSTOM as i32),
            )
        });
        (*out_width) = (unsafe { GraphicViewPortClass::Get_Width(&raw const temp_viewport) });
        (*out_height) = (unsafe { GraphicViewPortClass::Get_Height(&raw const temp_viewport) });
        let COLOR_SIZE: i32 = 3;
        let mut Bound: tagSAFEARRAYBOUND = <tagSAFEARRAYBOUND>::default();
        Bound.lLbound = 0;
        Bound.cElements = ((((*out_width) * (*out_height)) * (COLOR_SIZE)) as u32);
        (*out_texture_array) =
            (unsafe { SafeArrayCreate_79(17_u16, 1_u32, (&mut Bound as *mut tagSAFEARRAYBOUND)) });
        let mut out_buffer: *mut u8 = std::ptr::null_mut();
        let mut hr: i32 = (unsafe {
            SafeArrayAccessData_80(
                (*out_texture_array),
                ((&mut out_buffer as *mut *mut u8) as *mut *mut c_void),
            )
        });
        if ((hr) >= (0)) {
            let mut Graphic_Buffer: *mut GraphicBufferClass =
                (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw const temp_viewport) });
            let mut VP_Scan_Line: i32 =
                ((unsafe { GraphicViewPortClass::Get_Width(&raw const temp_viewport) })
                    + (unsafe { GraphicViewPortClass::Get_XAdd(&raw const temp_viewport) }));
            let mut start_ptr: *mut c_char = std::ptr::null_mut();
            start_ptr = ((unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*Graphic_Buffer)) })
                as *mut c_char);
            start_ptr = (start_ptr).wrapping_add(
                (((unsafe { GraphicViewPortClass::Get_YPos(&raw const temp_viewport) })
                    * (VP_Scan_Line))
                    + (unsafe { GraphicViewPortClass::Get_XPos(&raw const temp_viewport) }))
                    as usize,
            );
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (*out_height)) {
                    'for_body: {
                        let mut scanline_ptr: *mut u8 =
                            (start_ptr as *mut u8).offset(((y) * (VP_Scan_Line)) as isize);
                        let mut out_buffer_y_ptr: *mut u8 =
                            out_buffer.offset((((y) * (*out_width)) * (COLOR_SIZE)) as isize);
                        {
                            let mut x: i32 = 0;
                            'loop__2: while ((x) < (*out_width)) {
                                'for_body_2: {
                                    let mut pallete_index_ptr: *mut u8 =
                                        scanline_ptr.offset((x) as isize);
                                    let mut out_buffer_ptr: *mut u8 =
                                        out_buffer_y_ptr.offset(((x) * (COLOR_SIZE)) as isize);
                                    let mut red_palette_index: i32 =
                                        (((*pallete_index_ptr) as i32) * (COLOR_SIZE));
                                    (*out_buffer_ptr.offset((0) as isize)) =
                                        ((((*(*GamePalette_2_get_mut())
                                        .offset((red_palette_index) as isize))
                                            as i32)
                                            << (2)) as u8);
                                    (*out_buffer_ptr.offset((1) as isize)) =
                                        ((((*(*GamePalette_2_get_mut())
                                        .offset(((red_palette_index) + (1)) as isize))
                                            as i32)
                                            << (2)) as u8);
                                    (*out_buffer_ptr.offset((2) as isize)) =
                                        ((((*(*GamePalette_2_get_mut())
                                        .offset(((red_palette_index) + (2)) as isize))
                                            as i32)
                                            << (2)) as u8);
                                }
                                x.prefix_inc();
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (unsafe { SafeArrayUnaccessData_81((*out_texture_array)) });
            return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
        }
    }
    return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
}
pub unsafe fn CNC_Editor_Get_Template_Data_110(
    mut template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    if ((template_type_index) >= (216)) || ((template_type_index) == (255)) {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    }
    let template_type: *const TemplateTypeClass =
        (unsafe { TemplateTypeClass::As_Reference((template_type_index as i32)) });
    if (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*template_type)) }).is_null() {
        return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
    }
    let mut occupy_list: *const i16 =
        (unsafe { TemplateTypeClass::Occupy_List(&raw const (*template_type)) });
    let mut counter: *const i16 = occupy_list;
    'loop_: while (!(counter).is_null()) && (((*counter) as i32) != (32767)) {
        counter.postfix_inc();
    }
    let mut occupy_list_size: i32 = ((((counter as usize - occupy_list as usize)
        / ::std::mem::size_of::<i16>()) as i64) as i32);
    let mut bounds: tagSAFEARRAYBOUND = <tagSAFEARRAYBOUND>::default();
    bounds.lLbound = 0;
    bounds.cElements = (((occupy_list_size) * (2)) as u32);
    (*template_points) =
        (unsafe { SafeArrayCreate_79(3_u16, 1_u32, (&mut bounds as *mut tagSAFEARRAYBOUND)) });
    let mut pData: *mut i32 = std::ptr::null_mut();
    let mut hr: i32 = (unsafe {
        SafeArrayAccessData_80(
            (*template_points),
            ((&mut pData as *mut *mut i32) as *mut *mut c_void),
        )
    });
    if ((hr) >= (0)) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (occupy_list_size)) {
                'for_body: {
                    let mut cell: i16 = (*occupy_list.offset((i) as isize));
                    let mut x: i32 = (unsafe { Cell_X_74(cell) });
                    let mut y: i32 = (unsafe { Cell_Y_75(cell) });
                    (*pData.offset(((i) * (2)) as isize)) = x;
                    (*pData.offset((((i) * (2)) + (1)) as isize)) = y;
                }
                i.postfix_inc();
            }
        }
        (unsafe { SafeArrayUnaccessData_81((*template_points)) });
        return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
    }
    return (*EDITOR_COMMMAND_FAILURE_95_get_mut());
}
pub unsafe fn CNC_Editor_Get_Scenario_Names_111(
    mut cncdata_directory: *mut c_char,
    mut CD: i32,
) -> i32 {
    let mut read_buffer: [u8; 131072] = [0_u8; 131072];
    (unsafe { Set_Shape_Buffer_87(read_buffer.as_mut_ptr(), 131072_i32) });
    let mut team_ids: [c_char; 26] = [
        ('a' as c_char),
        ('b' as c_char),
        ('c' as c_char),
        ('d' as c_char),
        ('e' as c_char),
        ('f' as c_char),
        ('g' as c_char),
        ('h' as c_char),
        ('i' as c_char),
        ('j' as c_char),
        ('k' as c_char),
        ('l' as c_char),
        ('m' as c_char),
        ('n' as c_char),
        ('o' as c_char),
        ('p' as c_char),
        ('q' as c_char),
        ('r' as c_char),
        ('s' as c_char),
        ('t' as c_char),
        ('u' as c_char),
        ('v' as c_char),
        ('w' as c_char),
        ('x' as c_char),
        ('y' as c_char),
        ('z' as c_char),
    ];
    let team_count: i32 = (((::std::mem::size_of::<[c_char; 26]>() as usize)
        .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
        as i32);
    let mut direction_ids: [c_char; 2] = [('e' as c_char), ('w' as c_char)];
    let direction_count: i32 = (((::std::mem::size_of::<[c_char; 2]>() as usize)
        .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
        as i32);
    let mut variant_ids: [c_char; 4] = [
        ('a' as c_char),
        ('b' as c_char),
        ('c' as c_char),
        ('d' as c_char),
    ];
    let variant_count: i32 = (((::std::mem::size_of::<[c_char; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
        as i32);
    let min_scenario_index: i32 = 1;
    let max_scenario_index: i32 = 99;
    let mut scenario_name: [c_char; 512] = [(0 as c_char); 512];
    let mut file_name: [c_char; 512] = [(0 as c_char); 512];
    (unsafe { CNC_Editor_Setup_Content_Directory_102(cncdata_directory, CD) });
    (unsafe { CNC_Editor_Load_Mix_Files_99() });
    let mut output_file_name: [c_char; 256] = [(0 as c_char); 256];
    (unsafe {
        crate::cnc_editor_snprintf_d(
            output_file_name.as_mut_ptr() as *mut c_char,
            256_usize as usize,
            c"d:\\TD_Disk%d_Names.txt".as_ptr() as *const c_char,
            (CD),
        )
    });
    let mut names_file: *mut c_void =
        cnc_fopen((output_file_name.as_mut_ptr()).cast_const(), c"w+".as_ptr());
    {
        let mut team_index: i32 = 0;
        'loop_: while ((team_index) < (team_count)) {
            'for_body: {
                {
                    let mut scenario_index: i32 = min_scenario_index;
                    'loop__3: while ((scenario_index) <= (max_scenario_index)) {
                        'for_body_3: {
                            {
                                let mut direction_index: i32 = 0;
                                'loop__4: while ((direction_index) < (direction_count)) {
                                    'for_body_4: {
                                        {
                                            let mut variant_index: i32 = 0;
                                            'loop__5: while ((variant_index) < (variant_count)) {
                                                'for_body_5: {
                                                    (unsafe {
                                                        cnc_sprintf(
                                                            scenario_name.as_mut_ptr(),
                                                            c"sc%c%.2d%c%c".as_ptr(),
                                                            Box::new([
                                                                (team_ids[(team_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                                (scenario_index).into(),
                                                                (direction_ids
                                                                    [(direction_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                                (variant_ids
                                                                    [(variant_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                            ]),
                                                        )
                                                    });
                                                    (unsafe {
                                                        cnc_sprintf(
                                                            file_name.as_mut_ptr(),
                                                            c"%s.INI".as_ptr(),
                                                            Box::new([CrtArg::Str(scenario_name.as_mut_ptr())]),
                                                        )
                                                    });
                                                    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file,
                                                            (file_name.as_mut_ptr()).cast_const()
                                                        );
                                                    if (unsafe {
                                                        CCFileClass::Is_Available(&raw mut file)
                                                    }) {
                                                        if (unsafe {
                                                            Read_Movies_From_Scenario_Ini_88(
                                                                scenario_name.as_mut_ptr(),
                                                                false,
                                                            )
                                                        }) {
                                                            (unsafe {
                                                                crate::cnc_editor_fprintf_ss( names_file as *mut c_void , c"------------------%s-------------- %s \n" .as_ptr() as *const c_char , ( scenario_name .as_mut_ptr() ) , ( (*MovieThemeName_17_get_mut()) .as_mut_ptr() ) , )
                                                            });
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*IntroMovie_12_get_mut()) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    crate::cnc_editor_fprintf_s( names_file as *mut c_void , c"<IntroMovieName network=\"client\">%s</IntroMovieName>\n" .as_ptr() as *const c_char , ( (*IntroMovie_12_get_mut()) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*BriefMovie_14_get_mut()) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    crate::cnc_editor_fprintf_s( names_file as *mut c_void , c"<BriefMovieName network=\"client\">%s</BriefMovieName>\n" .as_ptr() as *const c_char , ( (*BriefMovie_14_get_mut()) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*ActionMovie_13_get_mut()) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    crate::cnc_editor_fprintf_s( names_file as *mut c_void , c"<ActionMovieName network=\"client\">%s</ActionMovieName>\n" .as_ptr() as *const c_char , ( (*ActionMovie_13_get_mut()) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*WinMovie_15_get_mut()) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    crate::cnc_editor_fprintf_s( names_file as *mut c_void , c"<WinMovieName network=\"client\">%s</WinMovieName>\n" .as_ptr() as *const c_char , ( (*WinMovie_15_get_mut()) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                        }
                                                        (unsafe {
                                                            crate::cnc_editor_fprintf_0(
                                                                names_file as *mut c_void,
                                                                c"\n".as_ptr()
                                                                    as *const c_char,
                                                            )
                                                        });
                                                    }
                                                }
                                                variant_index.postfix_inc();
                                            }
                                        }
                                    }
                                    direction_index.postfix_inc();
                                }
                            }
                        }
                        scenario_index.prefix_inc();
                    }
                }
            }
            team_index.postfix_inc();
        }
    }
    cnc_fclose(names_file);
    return (*EDITOR_COMMMAND_SUCCESS_94_get_mut());
}
pub unsafe fn __cpp2rust_init_globals() {
    *WindowList_0_get();
    *BlackPalette_1_get();
    *GamePalette_2_get();
    *OriginalPalette_3_get();
    *WhitePalette_4_get();
    *ScenPlayer_5_get();
    *GameToPlay_6_get();
    *Scenario_7_get();
    *ScenDir_8_get();
    *ScenarioName_9_get();
    *ScenarioCRC_10_get();
    *BuildLevel_11_get();
    *IntroMovie_12_get();
    *ActionMovie_13_get();
    *BriefMovie_14_get();
    *WinMovie_15_get();
    *LoseMovie_16_get();
    *MovieThemeName_17_get();
    *Stub_SafeArrayCreateCount_18_get();
    *Stub_SafeArrayLastVT_19_get();
    *Stub_SafeArrayLastElements_20_get();
    *Stub_SafeArrayAccessCount_21_get();
    *Stub_SafeArrayUnaccessCount_22_get();
    *Stub_SafeArrayFailAccess_23_get();
    *Stub_CCFileCtorCount_24_get();
    *Stub_CCFileLastName_25_get();
    *Stub_CCFileAvailable_27_get();
    *Stub_CCFileIsAvailableCount_28_get();
    *Stub_ClearSearchDrivesCount_29_get();
    *Stub_ResetRawPathCount_30_get();
    *Stub_SetSearchDrivesCount_31_get();
    *Stub_SetSearchDrivesLast_32_get();
    *Stub_FileReadData_33_get();
    *Stub_FileReadLen_34_get();
    *Stub_FileReadCount_35_get();
    *Stub_FileReadLastSize_36_get();
    *TheaterData_39_get();
    *LowTheaterData_40_get();
    *TheaterIcons_41_get();
    *Stub_MixFileCtorCount_37_get();
    *Stub_MixFileCacheCount_42_get();
    *Stub_MixFileFreeCount_43_get();
    *Stub_MixFileLastCtor_38_get();
    *Stub_MixFileFreeLog_44_get();
    *Stub_TemplateInstance_45_get();
    *Stub_TemplateRefCount_46_get();
    *Stub_TemplateLastIndex_47_get();
    *Map_48_get();
    *Stub_MapOneTimeEditorCount_49_get();
    *Stub_MapInitClearCount_50_get();
    *Stub_MapReadINICount_51_get();
    *Stub_MapReadINIChecksum_52_get();
    *Stub_MapReadBinaryCount_53_get();
    *Stub_MapReadBinaryOK_54_get();
    *Stub_MapReadBinaryCRC_55_get();
    *Stub_MapReadBinaryLastRoot_56_get();
    *Stub_SetScenarioNameCount_57_get();
    *Stub_SetScenarioNameLastScenario_58_get();
    *Stub_SetScenarioNameLastPlayer_59_get();
    *Stub_SetScenarioNameLastDir_60_get();
    *Stub_SetScenarioNameLastVar_61_get();
    *Stub_ScenarioNameScript_62_get();
    *Stub_SetPaletteCount_63_get();
    *Stub_SetPaletteLast_64_get();
    *Stub_SetShapeBufferCount_65_get();
    *Stub_SetShapeBufferLastSize_66_get();
    *Stub_ReadMoviesCount_67_get();
    *Stub_ReadMoviesOK_68_get();
    *Stub_ReadMoviesLastRoot_69_get();
    *Stub_ReadMoviesLastFresh_70_get();
    *Stub_DrawStampCount_71_get();
    *Stub_DrawStampLastIcon_72_get();
    *EditorMapINIBuffer_92_get();
    *EditorMapInitialized_93_get();
    *EDITOR_COMMMAND_SUCCESS_94_get();
    *EDITOR_COMMMAND_FAILURE_95_get();
    *MixFileNames_96_get();
}
