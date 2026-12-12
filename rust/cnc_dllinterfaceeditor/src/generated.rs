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
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ScenarioPlayerEnum = c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GREECE: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_USSR: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 6;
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
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type WindowListIndex = u32;
pub const WindowListIndex_WINDOWX: WindowListIndex = 0;
pub const WindowListIndex_WINDOWY: WindowListIndex = 1;
pub const WindowListIndex_WINDOWWIDTH: WindowListIndex = 2;
pub const WindowListIndex_WINDOWHEIGHT: WindowListIndex = 3;
pub const WindowListIndex_WINDOWFCOL: WindowListIndex = 4;
pub const WindowListIndex_WINDOWBCOL: WindowListIndex = 5;
pub const WindowListIndex_WINDOWCURSORX: WindowListIndex = 6;
pub const WindowListIndex_WINDOWCURSORY: WindowListIndex = 7;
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
        (*Stub_CCFileCtorCount_12_get_mut()).postfix_inc();
        (*Stub_CCFileLastName_13_get_mut())[(0) as usize] =
            (0 as c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_CCFileLastName_13_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
        }
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*Stub_CCFileIsAvailableCount_16_get_mut())
            .postfix_inc();
        return ((*Stub_CCFileAvailable_15_get_mut()) != (0));
    }
pub unsafe fn Clear_Search_Drives() {
        (*Stub_ClearSearchDrivesCount_17_get_mut())
            .postfix_inc();
    }
pub unsafe fn Reset_Raw_Path() {
        (*Stub_ResetRawPathCount_18_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Search_Drives(mut path: *mut c_char) {
        (*Stub_SetSearchDrivesCount_19_get_mut())
            .postfix_inc();
        (*Stub_SetSearchDrivesLast_20_get_mut())
            [(0) as usize] = (0 as c_char);
        if !(path).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_SetSearchDrivesLast_20_get_mut())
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
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {
    pub Filename: *const c_char,
}
impl MFCD {
pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const c_char,
        mut key: *const u32,
    ) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*Stub_MFCDCtorCount_29_get_mut()).postfix_inc();
        (*Stub_MFCDLastCtor_30_get_mut())[(0) as usize] =
            (0 as c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_MFCDLastCtor_30_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
        }
    }
pub unsafe fn Cache(this: *mut Self) -> bool {
        (*Stub_MFCDCacheCount_31_get_mut()).postfix_inc();
        return true;
    }
pub unsafe fn Free(mut filename: *const c_char) -> bool {
        (*Stub_MFCDFreeCount_32_get_mut()).postfix_inc();
        let mut used: usize = cnc_strlen(
            ((*Stub_MFCDFreeLog_33_get_mut()).as_mut_ptr())
                .cast_const(),
        );
        if (!(filename).is_null())
            && ((((used).wrapping_add(cnc_strlen(filename))).wrapping_add(2_usize))
                < (::std::mem::size_of::<[c_char; 4096]>()))
        {
            (unsafe {
                crate::cnc_editor_strcat(
                    (*Stub_MFCDFreeLog_33_get_mut())
                        .as_mut_ptr(),
                    filename,
                )
            });
            (unsafe {
                crate::cnc_editor_strcat(
                    (*Stub_MFCDFreeLog_33_get_mut())
                        .as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
        }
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
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub Theater: i32,
    pub ScenarioName: [c_char; 512],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();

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
        (*Stub_DrawStampCount_48_get_mut()).postfix_inc();
        (*Stub_DrawStampLastIcon_49_get_mut()) = icon;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub Colors: [RGBClass; 256],
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            PaletteClass {
                Colors: [<RGBClass>::default(); 256],
            }
        }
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
struct FastKey_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_1_SyncCell<T> {}
unsafe impl<T> Send for FastKey_1_SyncCell<T> {}

unsafe fn __static_init_FastKey_1() -> FastKey_1_SyncCell<u32> {
    FastKey_1_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static FastKey_1: std::sync::OnceLock<FastKey_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_1_get() -> &'static u32 {
    &FastKey_1.get_or_init(|| unsafe { __static_init_FastKey_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_1_get_mut() -> &'static mut u32 {
    let cell = FastKey_1.get_or_init(|| unsafe { __static_init_FastKey_1() });
    &mut (*(cell as *const FastKey_1_SyncCell<u32> as *mut FastKey_1_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningFromEditor_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningFromEditor_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningFromEditor_2_SyncCell<T> {}
unsafe impl<T> Send for RunningFromEditor_2_SyncCell<T> {}

unsafe fn __static_init_RunningFromEditor_2() -> RunningFromEditor_2_SyncCell<bool> {
    RunningFromEditor_2_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningFromEditor_2: std::sync::OnceLock<RunningFromEditor_2_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_2_get() -> &'static bool {
    &RunningFromEditor_2.get_or_init(|| unsafe { __static_init_RunningFromEditor_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_2_get_mut() -> &'static mut bool {
    let cell = RunningFromEditor_2.get_or_init(|| unsafe { __static_init_RunningFromEditor_2() });
    &mut (*(cell as *const RunningFromEditor_2_SyncCell<bool> as *mut RunningFromEditor_2_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_3_SyncCell<T> {}
unsafe impl<T> Send for Whom_3_SyncCell<T> {}

unsafe fn __static_init_Whom_3() -> Whom_3_SyncCell<HousesType> {
    Whom_3_SyncCell(unsafe {  HousesType_HOUSE_NONE
    })
}

/// The static, initialised exactly once.
pub static Whom_3: std::sync::OnceLock<Whom_3_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_3_get() -> &'static HousesType {
    &Whom_3.get_or_init(|| unsafe { __static_init_Whom_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_3_get_mut() -> &'static mut HousesType {
    let cell = Whom_3.get_or_init(|| unsafe { __static_init_Whom_3() });
    &mut (*(cell as *const Whom_3_SyncCell<HousesType> as *mut Whom_3_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_4_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_4_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_4_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_4() -> BuildLevel_4_SyncCell<i32> {
    BuildLevel_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_4: std::sync::OnceLock<BuildLevel_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_4_get() -> &'static i32 {
    &BuildLevel_4.get_or_init(|| unsafe { __static_init_BuildLevel_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_4_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_4.get_or_init(|| unsafe { __static_init_BuildLevel_4() });
    &mut (*(cell as *const BuildLevel_4_SyncCell<i32> as *mut BuildLevel_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewINIFormat_5_SyncCell<T>(T);
impl<T> std::ops::Deref for NewINIFormat_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewINIFormat_5_SyncCell<T> {}
unsafe impl<T> Send for NewINIFormat_5_SyncCell<T> {}

unsafe fn __static_init_NewINIFormat_5() -> NewINIFormat_5_SyncCell<i32> {
    NewINIFormat_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static NewINIFormat_5: std::sync::OnceLock<NewINIFormat_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_5_get() -> &'static i32 {
    &NewINIFormat_5.get_or_init(|| unsafe { __static_init_NewINIFormat_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_5_get_mut() -> &'static mut i32 {
    let cell = NewINIFormat_5.get_or_init(|| unsafe { __static_init_NewINIFormat_5() });
    &mut (*(cell as *const NewINIFormat_5_SyncCell<i32> as *mut NewINIFormat_5_SyncCell<i32>)).0
}
pub unsafe fn XY_Cell_54(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (127)) << (7)) | ((x) & (127))) as i16);
}
pub unsafe fn Cell_X_55(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (127));
}
pub unsafe fn Cell_Y_56(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (7)) & (127));
}
pub unsafe fn editor_stricmp_57(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub unsafe fn editor_strnlen_58(mut s: *const c_char, mut maxlen: usize) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((n) < (maxlen)) && (((*s.offset((n) as isize)) as i32) != (0)) {
        n.postfix_inc();
    }
    return n;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayCreateCount_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayCreateCount_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayCreateCount_6_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayCreateCount_6_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayCreateCount_6() -> Stub_SafeArrayCreateCount_6_SyncCell<i32> {
    Stub_SafeArrayCreateCount_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayCreateCount_6: std::sync::OnceLock<Stub_SafeArrayCreateCount_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_6_get() -> &'static i32 {
    &Stub_SafeArrayCreateCount_6.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayCreateCount_6_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayCreateCount_6.get_or_init(|| unsafe { __static_init_Stub_SafeArrayCreateCount_6() });
    &mut (*(cell as *const Stub_SafeArrayCreateCount_6_SyncCell<i32> as *mut Stub_SafeArrayCreateCount_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastVT_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastVT_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastVT_7_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastVT_7_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastVT_7() -> Stub_SafeArrayLastVT_7_SyncCell<i32> {
    Stub_SafeArrayLastVT_7_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastVT_7: std::sync::OnceLock<Stub_SafeArrayLastVT_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_7_get() -> &'static i32 {
    &Stub_SafeArrayLastVT_7.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastVT_7_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayLastVT_7.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastVT_7() });
    &mut (*(cell as *const Stub_SafeArrayLastVT_7_SyncCell<i32> as *mut Stub_SafeArrayLastVT_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayLastElements_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayLastElements_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayLastElements_8_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayLastElements_8_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayLastElements_8() -> Stub_SafeArrayLastElements_8_SyncCell<u32> {
    Stub_SafeArrayLastElements_8_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayLastElements_8: std::sync::OnceLock<Stub_SafeArrayLastElements_8_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_8_get() -> &'static u32 {
    &Stub_SafeArrayLastElements_8.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayLastElements_8_get_mut() -> &'static mut u32 {
    let cell = Stub_SafeArrayLastElements_8.get_or_init(|| unsafe { __static_init_Stub_SafeArrayLastElements_8() });
    &mut (*(cell as *const Stub_SafeArrayLastElements_8_SyncCell<u32> as *mut Stub_SafeArrayLastElements_8_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayAccessCount_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayAccessCount_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayAccessCount_9_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayAccessCount_9_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayAccessCount_9() -> Stub_SafeArrayAccessCount_9_SyncCell<i32> {
    Stub_SafeArrayAccessCount_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayAccessCount_9: std::sync::OnceLock<Stub_SafeArrayAccessCount_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_9_get() -> &'static i32 {
    &Stub_SafeArrayAccessCount_9.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayAccessCount_9_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayAccessCount_9.get_or_init(|| unsafe { __static_init_Stub_SafeArrayAccessCount_9() });
    &mut (*(cell as *const Stub_SafeArrayAccessCount_9_SyncCell<i32> as *mut Stub_SafeArrayAccessCount_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayUnaccessCount_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayUnaccessCount_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayUnaccessCount_10_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayUnaccessCount_10_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayUnaccessCount_10() -> Stub_SafeArrayUnaccessCount_10_SyncCell<i32> {
    Stub_SafeArrayUnaccessCount_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayUnaccessCount_10: std::sync::OnceLock<Stub_SafeArrayUnaccessCount_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_10_get() -> &'static i32 {
    &Stub_SafeArrayUnaccessCount_10.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayUnaccessCount_10_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayUnaccessCount_10.get_or_init(|| unsafe { __static_init_Stub_SafeArrayUnaccessCount_10() });
    &mut (*(cell as *const Stub_SafeArrayUnaccessCount_10_SyncCell<i32> as *mut Stub_SafeArrayUnaccessCount_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SafeArrayFailAccess_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SafeArrayFailAccess_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SafeArrayFailAccess_11_SyncCell<T> {}
unsafe impl<T> Send for Stub_SafeArrayFailAccess_11_SyncCell<T> {}

unsafe fn __static_init_Stub_SafeArrayFailAccess_11() -> Stub_SafeArrayFailAccess_11_SyncCell<i32> {
    Stub_SafeArrayFailAccess_11_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SafeArrayFailAccess_11: std::sync::OnceLock<Stub_SafeArrayFailAccess_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_11_get() -> &'static i32 {
    &Stub_SafeArrayFailAccess_11.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SafeArrayFailAccess_11_get_mut() -> &'static mut i32 {
    let cell = Stub_SafeArrayFailAccess_11.get_or_init(|| unsafe { __static_init_Stub_SafeArrayFailAccess_11() });
    &mut (*(cell as *const Stub_SafeArrayFailAccess_11_SyncCell<i32> as *mut Stub_SafeArrayFailAccess_11_SyncCell<i32>)).0
}
pub unsafe fn SafeArrayCreate_59(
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
    (*Stub_SafeArrayCreateCount_6_get_mut()).postfix_inc();
    (*Stub_SafeArrayLastVT_7_get_mut()) = (vt as i32);
    (*Stub_SafeArrayLastElements_8_get_mut()) = elems;
    return arr;
}
pub unsafe fn SafeArrayAccessData_60(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut c_void,
) -> i32 {
    (*Stub_SafeArrayAccessCount_9_get_mut()).postfix_inc();
    if ((*Stub_SafeArrayFailAccess_11_get_mut()) != 0) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_61(mut psa: *mut tagSAFEARRAY) -> i32 {
    (*Stub_SafeArrayUnaccessCount_10_get_mut()).postfix_inc();
    return 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileCtorCount_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileCtorCount_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileCtorCount_12_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileCtorCount_12_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileCtorCount_12() -> Stub_CCFileCtorCount_12_SyncCell<i32> {
    Stub_CCFileCtorCount_12_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileCtorCount_12: std::sync::OnceLock<Stub_CCFileCtorCount_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_12_get() -> &'static i32 {
    &Stub_CCFileCtorCount_12.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileCtorCount_12_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileCtorCount_12.get_or_init(|| unsafe { __static_init_Stub_CCFileCtorCount_12() });
    &mut (*(cell as *const Stub_CCFileCtorCount_12_SyncCell<i32> as *mut Stub_CCFileCtorCount_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileLastName_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileLastName_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileLastName_13_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileLastName_13_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileLastName_13() -> Stub_CCFileLastName_13_SyncCell<[c_char; 512]> {
    Stub_CCFileLastName_13_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileLastName_13: std::sync::OnceLock<Stub_CCFileLastName_13_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileLastName_13_get() -> &'static [c_char; 512] {
    &Stub_CCFileLastName_13.get_or_init(|| unsafe { __static_init_Stub_CCFileLastName_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileLastName_13_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_CCFileLastName_13.get_or_init(|| unsafe { __static_init_Stub_CCFileLastName_13() });
    &mut (*(cell as *const Stub_CCFileLastName_13_SyncCell<[c_char; 512]> as *mut Stub_CCFileLastName_13_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileAvailable_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileAvailable_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileAvailable_15_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileAvailable_15_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileAvailable_15() -> Stub_CCFileAvailable_15_SyncCell<i32> {
    Stub_CCFileAvailable_15_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileAvailable_15: std::sync::OnceLock<Stub_CCFileAvailable_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileAvailable_15_get() -> &'static i32 {
    &Stub_CCFileAvailable_15.get_or_init(|| unsafe { __static_init_Stub_CCFileAvailable_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileAvailable_15_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileAvailable_15.get_or_init(|| unsafe { __static_init_Stub_CCFileAvailable_15() });
    &mut (*(cell as *const Stub_CCFileAvailable_15_SyncCell<i32> as *mut Stub_CCFileAvailable_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CCFileIsAvailableCount_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CCFileIsAvailableCount_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CCFileIsAvailableCount_16_SyncCell<T> {}
unsafe impl<T> Send for Stub_CCFileIsAvailableCount_16_SyncCell<T> {}

unsafe fn __static_init_Stub_CCFileIsAvailableCount_16() -> Stub_CCFileIsAvailableCount_16_SyncCell<i32> {
    Stub_CCFileIsAvailableCount_16_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_CCFileIsAvailableCount_16: std::sync::OnceLock<Stub_CCFileIsAvailableCount_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileIsAvailableCount_16_get() -> &'static i32 {
    &Stub_CCFileIsAvailableCount_16.get_or_init(|| unsafe { __static_init_Stub_CCFileIsAvailableCount_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CCFileIsAvailableCount_16_get_mut() -> &'static mut i32 {
    let cell = Stub_CCFileIsAvailableCount_16.get_or_init(|| unsafe { __static_init_Stub_CCFileIsAvailableCount_16() });
    &mut (*(cell as *const Stub_CCFileIsAvailableCount_16_SyncCell<i32> as *mut Stub_CCFileIsAvailableCount_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ClearSearchDrivesCount_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ClearSearchDrivesCount_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ClearSearchDrivesCount_17_SyncCell<T> {}
unsafe impl<T> Send for Stub_ClearSearchDrivesCount_17_SyncCell<T> {}

unsafe fn __static_init_Stub_ClearSearchDrivesCount_17() -> Stub_ClearSearchDrivesCount_17_SyncCell<i32> {
    Stub_ClearSearchDrivesCount_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ClearSearchDrivesCount_17: std::sync::OnceLock<Stub_ClearSearchDrivesCount_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_17_get() -> &'static i32 {
    &Stub_ClearSearchDrivesCount_17.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ClearSearchDrivesCount_17_get_mut() -> &'static mut i32 {
    let cell = Stub_ClearSearchDrivesCount_17.get_or_init(|| unsafe { __static_init_Stub_ClearSearchDrivesCount_17() });
    &mut (*(cell as *const Stub_ClearSearchDrivesCount_17_SyncCell<i32> as *mut Stub_ClearSearchDrivesCount_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ResetRawPathCount_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ResetRawPathCount_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ResetRawPathCount_18_SyncCell<T> {}
unsafe impl<T> Send for Stub_ResetRawPathCount_18_SyncCell<T> {}

unsafe fn __static_init_Stub_ResetRawPathCount_18() -> Stub_ResetRawPathCount_18_SyncCell<i32> {
    Stub_ResetRawPathCount_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ResetRawPathCount_18: std::sync::OnceLock<Stub_ResetRawPathCount_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_18_get() -> &'static i32 {
    &Stub_ResetRawPathCount_18.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetRawPathCount_18_get_mut() -> &'static mut i32 {
    let cell = Stub_ResetRawPathCount_18.get_or_init(|| unsafe { __static_init_Stub_ResetRawPathCount_18() });
    &mut (*(cell as *const Stub_ResetRawPathCount_18_SyncCell<i32> as *mut Stub_ResetRawPathCount_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesCount_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesCount_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesCount_19_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesCount_19_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesCount_19() -> Stub_SetSearchDrivesCount_19_SyncCell<i32> {
    Stub_SetSearchDrivesCount_19_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesCount_19: std::sync::OnceLock<Stub_SetSearchDrivesCount_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_19_get() -> &'static i32 {
    &Stub_SetSearchDrivesCount_19.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesCount_19_get_mut() -> &'static mut i32 {
    let cell = Stub_SetSearchDrivesCount_19.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesCount_19() });
    &mut (*(cell as *const Stub_SetSearchDrivesCount_19_SyncCell<i32> as *mut Stub_SetSearchDrivesCount_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetSearchDrivesLast_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetSearchDrivesLast_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetSearchDrivesLast_20_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetSearchDrivesLast_20_SyncCell<T> {}

unsafe fn __static_init_Stub_SetSearchDrivesLast_20() -> Stub_SetSearchDrivesLast_20_SyncCell<[c_char; 512]> {
    Stub_SetSearchDrivesLast_20_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_SetSearchDrivesLast_20: std::sync::OnceLock<Stub_SetSearchDrivesLast_20_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_20_get() -> &'static [c_char; 512] {
    &Stub_SetSearchDrivesLast_20.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetSearchDrivesLast_20_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_SetSearchDrivesLast_20.get_or_init(|| unsafe { __static_init_Stub_SetSearchDrivesLast_20() });
    &mut (*(cell as *const Stub_SetSearchDrivesLast_20_SyncCell<[c_char; 512]> as *mut Stub_SetSearchDrivesLast_20_SyncCell<[c_char; 512]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INILoadResult_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INILoadResult_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INILoadResult_21_SyncCell<T> {}
unsafe impl<T> Send for Stub_INILoadResult_21_SyncCell<T> {}

unsafe fn __static_init_Stub_INILoadResult_21() -> Stub_INILoadResult_21_SyncCell<i32> {
    Stub_INILoadResult_21_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static Stub_INILoadResult_21: std::sync::OnceLock<Stub_INILoadResult_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadResult_21_get() -> &'static i32 {
    &Stub_INILoadResult_21.get_or_init(|| unsafe { __static_init_Stub_INILoadResult_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadResult_21_get_mut() -> &'static mut i32 {
    let cell = Stub_INILoadResult_21.get_or_init(|| unsafe { __static_init_Stub_INILoadResult_21() });
    &mut (*(cell as *const Stub_INILoadResult_21_SyncCell<i32> as *mut Stub_INILoadResult_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INIGetIntValue_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INIGetIntValue_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INIGetIntValue_22_SyncCell<T> {}
unsafe impl<T> Send for Stub_INIGetIntValue_22_SyncCell<T> {}

unsafe fn __static_init_Stub_INIGetIntValue_22() -> Stub_INIGetIntValue_22_SyncCell<i32> {
    Stub_INIGetIntValue_22_SyncCell(unsafe {  -999_i32
    })
}

/// The static, initialised exactly once.
pub static Stub_INIGetIntValue_22: std::sync::OnceLock<Stub_INIGetIntValue_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntValue_22_get() -> &'static i32 {
    &Stub_INIGetIntValue_22.get_or_init(|| unsafe { __static_init_Stub_INIGetIntValue_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntValue_22_get_mut() -> &'static mut i32 {
    let cell = Stub_INIGetIntValue_22.get_or_init(|| unsafe { __static_init_Stub_INIGetIntValue_22() });
    &mut (*(cell as *const Stub_INIGetIntValue_22_SyncCell<i32> as *mut Stub_INIGetIntValue_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INILoadCount_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INILoadCount_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INILoadCount_23_SyncCell<T> {}
unsafe impl<T> Send for Stub_INILoadCount_23_SyncCell<T> {}

unsafe fn __static_init_Stub_INILoadCount_23() -> Stub_INILoadCount_23_SyncCell<i32> {
    Stub_INILoadCount_23_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_INILoadCount_23: std::sync::OnceLock<Stub_INILoadCount_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadCount_23_get() -> &'static i32 {
    &Stub_INILoadCount_23.get_or_init(|| unsafe { __static_init_Stub_INILoadCount_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadCount_23_get_mut() -> &'static mut i32 {
    let cell = Stub_INILoadCount_23.get_or_init(|| unsafe { __static_init_Stub_INILoadCount_23() });
    &mut (*(cell as *const Stub_INILoadCount_23_SyncCell<i32> as *mut Stub_INILoadCount_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INIGetIntCount_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INIGetIntCount_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INIGetIntCount_24_SyncCell<T> {}
unsafe impl<T> Send for Stub_INIGetIntCount_24_SyncCell<T> {}

unsafe fn __static_init_Stub_INIGetIntCount_24() -> Stub_INIGetIntCount_24_SyncCell<i32> {
    Stub_INIGetIntCount_24_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_INIGetIntCount_24: std::sync::OnceLock<Stub_INIGetIntCount_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntCount_24_get() -> &'static i32 {
    &Stub_INIGetIntCount_24.get_or_init(|| unsafe { __static_init_Stub_INIGetIntCount_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntCount_24_get_mut() -> &'static mut i32 {
    let cell = Stub_INIGetIntCount_24.get_or_init(|| unsafe { __static_init_Stub_INIGetIntCount_24() });
    &mut (*(cell as *const Stub_INIGetIntCount_24_SyncCell<i32> as *mut Stub_INIGetIntCount_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INILoadLastFile_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INILoadLastFile_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INILoadLastFile_25_SyncCell<T> {}
unsafe impl<T> Send for Stub_INILoadLastFile_25_SyncCell<T> {}

unsafe fn __static_init_Stub_INILoadLastFile_25() -> Stub_INILoadLastFile_25_SyncCell<[c_char; 512]> {
    Stub_INILoadLastFile_25_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_INILoadLastFile_25: std::sync::OnceLock<Stub_INILoadLastFile_25_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadLastFile_25_get() -> &'static [c_char; 512] {
    &Stub_INILoadLastFile_25.get_or_init(|| unsafe { __static_init_Stub_INILoadLastFile_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INILoadLastFile_25_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_INILoadLastFile_25.get_or_init(|| unsafe { __static_init_Stub_INILoadLastFile_25() });
    &mut (*(cell as *const Stub_INILoadLastFile_25_SyncCell<[c_char; 512]> as *mut Stub_INILoadLastFile_25_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INIGetIntLastSection_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INIGetIntLastSection_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INIGetIntLastSection_26_SyncCell<T> {}
unsafe impl<T> Send for Stub_INIGetIntLastSection_26_SyncCell<T> {}

unsafe fn __static_init_Stub_INIGetIntLastSection_26() -> Stub_INIGetIntLastSection_26_SyncCell<[c_char; 64]> {
    Stub_INIGetIntLastSection_26_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static Stub_INIGetIntLastSection_26: std::sync::OnceLock<Stub_INIGetIntLastSection_26_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastSection_26_get() -> &'static [c_char; 64] {
    &Stub_INIGetIntLastSection_26.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastSection_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastSection_26_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_INIGetIntLastSection_26.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastSection_26() });
    &mut (*(cell as *const Stub_INIGetIntLastSection_26_SyncCell<[c_char; 64]> as *mut Stub_INIGetIntLastSection_26_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INIGetIntLastKey_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INIGetIntLastKey_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INIGetIntLastKey_27_SyncCell<T> {}
unsafe impl<T> Send for Stub_INIGetIntLastKey_27_SyncCell<T> {}

unsafe fn __static_init_Stub_INIGetIntLastKey_27() -> Stub_INIGetIntLastKey_27_SyncCell<[c_char; 64]> {
    Stub_INIGetIntLastKey_27_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static Stub_INIGetIntLastKey_27: std::sync::OnceLock<Stub_INIGetIntLastKey_27_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastKey_27_get() -> &'static [c_char; 64] {
    &Stub_INIGetIntLastKey_27.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastKey_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastKey_27_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_INIGetIntLastKey_27.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastKey_27() });
    &mut (*(cell as *const Stub_INIGetIntLastKey_27_SyncCell<[c_char; 64]> as *mut Stub_INIGetIntLastKey_27_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_INIGetIntLastDef_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_INIGetIntLastDef_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_INIGetIntLastDef_28_SyncCell<T> {}
unsafe impl<T> Send for Stub_INIGetIntLastDef_28_SyncCell<T> {}

unsafe fn __static_init_Stub_INIGetIntLastDef_28() -> Stub_INIGetIntLastDef_28_SyncCell<i32> {
    Stub_INIGetIntLastDef_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_INIGetIntLastDef_28: std::sync::OnceLock<Stub_INIGetIntLastDef_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastDef_28_get() -> &'static i32 {
    &Stub_INIGetIntLastDef_28.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastDef_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_INIGetIntLastDef_28_get_mut() -> &'static mut i32 {
    let cell = Stub_INIGetIntLastDef_28.get_or_init(|| unsafe { __static_init_Stub_INIGetIntLastDef_28() });
    &mut (*(cell as *const Stub_INIGetIntLastDef_28_SyncCell<i32> as *mut Stub_INIGetIntLastDef_28_SyncCell<i32>)).0
}
impl CCINIClass {
pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass, mut system: bool) -> i32 {
        (*Stub_INILoadCount_23_get_mut()).postfix_inc();
        (*Stub_INILoadLastFile_25_get_mut())[(0) as usize] =
            (0 as c_char);
        if !((*file).Filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_INILoadLastFile_25_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, (*file).Filename, ___n)
            });
        }
        return (*Stub_INILoadResult_21_get_mut());
    }
pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: i32,
    ) -> i32 {
        (*Stub_INIGetIntCount_24_get_mut()).postfix_inc();
        (*Stub_INIGetIntLastSection_26_get_mut())
            [(0) as usize] = (0 as c_char);
        (*Stub_INIGetIntLastKey_27_get_mut())[(0) as usize] =
            (0 as c_char);
        if !(section).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_INIGetIntLastSection_26_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, section, ___n)
            });
        }
        if !(key).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Stub_INIGetIntLastKey_27_get_mut())
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, key, ___n)
            });
        }
        (*Stub_INIGetIntLastDef_28_get_mut()) = def;
        return if ((*Stub_INIGetIntValue_22_get_mut())
            == (-999_i32))
        {
            def
        } else {
            (*Stub_INIGetIntValue_22_get_mut())
        };
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MFCDCtorCount_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MFCDCtorCount_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MFCDCtorCount_29_SyncCell<T> {}
unsafe impl<T> Send for Stub_MFCDCtorCount_29_SyncCell<T> {}

unsafe fn __static_init_Stub_MFCDCtorCount_29() -> Stub_MFCDCtorCount_29_SyncCell<i32> {
    Stub_MFCDCtorCount_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MFCDCtorCount_29: std::sync::OnceLock<Stub_MFCDCtorCount_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDCtorCount_29_get() -> &'static i32 {
    &Stub_MFCDCtorCount_29.get_or_init(|| unsafe { __static_init_Stub_MFCDCtorCount_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDCtorCount_29_get_mut() -> &'static mut i32 {
    let cell = Stub_MFCDCtorCount_29.get_or_init(|| unsafe { __static_init_Stub_MFCDCtorCount_29() });
    &mut (*(cell as *const Stub_MFCDCtorCount_29_SyncCell<i32> as *mut Stub_MFCDCtorCount_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MFCDCacheCount_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MFCDCacheCount_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MFCDCacheCount_31_SyncCell<T> {}
unsafe impl<T> Send for Stub_MFCDCacheCount_31_SyncCell<T> {}

unsafe fn __static_init_Stub_MFCDCacheCount_31() -> Stub_MFCDCacheCount_31_SyncCell<i32> {
    Stub_MFCDCacheCount_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MFCDCacheCount_31: std::sync::OnceLock<Stub_MFCDCacheCount_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDCacheCount_31_get() -> &'static i32 {
    &Stub_MFCDCacheCount_31.get_or_init(|| unsafe { __static_init_Stub_MFCDCacheCount_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDCacheCount_31_get_mut() -> &'static mut i32 {
    let cell = Stub_MFCDCacheCount_31.get_or_init(|| unsafe { __static_init_Stub_MFCDCacheCount_31() });
    &mut (*(cell as *const Stub_MFCDCacheCount_31_SyncCell<i32> as *mut Stub_MFCDCacheCount_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MFCDFreeCount_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MFCDFreeCount_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MFCDFreeCount_32_SyncCell<T> {}
unsafe impl<T> Send for Stub_MFCDFreeCount_32_SyncCell<T> {}

unsafe fn __static_init_Stub_MFCDFreeCount_32() -> Stub_MFCDFreeCount_32_SyncCell<i32> {
    Stub_MFCDFreeCount_32_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MFCDFreeCount_32: std::sync::OnceLock<Stub_MFCDFreeCount_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDFreeCount_32_get() -> &'static i32 {
    &Stub_MFCDFreeCount_32.get_or_init(|| unsafe { __static_init_Stub_MFCDFreeCount_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDFreeCount_32_get_mut() -> &'static mut i32 {
    let cell = Stub_MFCDFreeCount_32.get_or_init(|| unsafe { __static_init_Stub_MFCDFreeCount_32() });
    &mut (*(cell as *const Stub_MFCDFreeCount_32_SyncCell<i32> as *mut Stub_MFCDFreeCount_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MFCDLastCtor_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MFCDLastCtor_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MFCDLastCtor_30_SyncCell<T> {}
unsafe impl<T> Send for Stub_MFCDLastCtor_30_SyncCell<T> {}

unsafe fn __static_init_Stub_MFCDLastCtor_30() -> Stub_MFCDLastCtor_30_SyncCell<[c_char; 64]> {
    Stub_MFCDLastCtor_30_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static Stub_MFCDLastCtor_30: std::sync::OnceLock<Stub_MFCDLastCtor_30_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDLastCtor_30_get() -> &'static [c_char; 64] {
    &Stub_MFCDLastCtor_30.get_or_init(|| unsafe { __static_init_Stub_MFCDLastCtor_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDLastCtor_30_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_MFCDLastCtor_30.get_or_init(|| unsafe { __static_init_Stub_MFCDLastCtor_30() });
    &mut (*(cell as *const Stub_MFCDLastCtor_30_SyncCell<[c_char; 64]> as *mut Stub_MFCDLastCtor_30_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MFCDFreeLog_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MFCDFreeLog_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MFCDFreeLog_33_SyncCell<T> {}
unsafe impl<T> Send for Stub_MFCDFreeLog_33_SyncCell<T> {}

unsafe fn __static_init_Stub_MFCDFreeLog_33() -> Stub_MFCDFreeLog_33_SyncCell<[c_char; 4096]> {
    Stub_MFCDFreeLog_33_SyncCell(unsafe {  [(0 as c_char); 4096]
    })
}

/// The static, initialised exactly once.
pub static Stub_MFCDFreeLog_33: std::sync::OnceLock<Stub_MFCDFreeLog_33_SyncCell<[c_char; 4096]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDFreeLog_33_get() -> &'static [c_char; 4096] {
    &Stub_MFCDFreeLog_33.get_or_init(|| unsafe { __static_init_Stub_MFCDFreeLog_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MFCDFreeLog_33_get_mut() -> &'static mut [c_char; 4096] {
    let cell = Stub_MFCDFreeLog_33.get_or_init(|| unsafe { __static_init_Stub_MFCDFreeLog_33() });
    &mut (*(cell as *const Stub_MFCDFreeLog_33_SyncCell<[c_char; 4096]> as *mut Stub_MFCDFreeLog_33_SyncCell<[c_char; 4096]>)).0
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
struct Stub_TemplateInstance_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateInstance_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateInstance_34_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateInstance_34_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateInstance_34() -> Stub_TemplateInstance_34_SyncCell<TemplateTypeClass> {
    Stub_TemplateInstance_34_SyncCell(unsafe {  <TemplateTypeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateInstance_34: std::sync::OnceLock<Stub_TemplateInstance_34_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateInstance_34_get() -> &'static TemplateTypeClass {
    &Stub_TemplateInstance_34.get_or_init(|| unsafe { __static_init_Stub_TemplateInstance_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateInstance_34_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Stub_TemplateInstance_34.get_or_init(|| unsafe { __static_init_Stub_TemplateInstance_34() });
    &mut (*(cell as *const Stub_TemplateInstance_34_SyncCell<TemplateTypeClass> as *mut Stub_TemplateInstance_34_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TemplateRefCount_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateRefCount_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateRefCount_35_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateRefCount_35_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateRefCount_35() -> Stub_TemplateRefCount_35_SyncCell<i32> {
    Stub_TemplateRefCount_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateRefCount_35: std::sync::OnceLock<Stub_TemplateRefCount_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateRefCount_35_get() -> &'static i32 {
    &Stub_TemplateRefCount_35.get_or_init(|| unsafe { __static_init_Stub_TemplateRefCount_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateRefCount_35_get_mut() -> &'static mut i32 {
    let cell = Stub_TemplateRefCount_35.get_or_init(|| unsafe { __static_init_Stub_TemplateRefCount_35() });
    &mut (*(cell as *const Stub_TemplateRefCount_35_SyncCell<i32> as *mut Stub_TemplateRefCount_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TemplateLastIndex_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TemplateLastIndex_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TemplateLastIndex_36_SyncCell<T> {}
unsafe impl<T> Send for Stub_TemplateLastIndex_36_SyncCell<T> {}

unsafe fn __static_init_Stub_TemplateLastIndex_36() -> Stub_TemplateLastIndex_36_SyncCell<i32> {
    Stub_TemplateLastIndex_36_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_TemplateLastIndex_36: std::sync::OnceLock<Stub_TemplateLastIndex_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateLastIndex_36_get() -> &'static i32 {
    &Stub_TemplateLastIndex_36.get_or_init(|| unsafe { __static_init_Stub_TemplateLastIndex_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TemplateLastIndex_36_get_mut() -> &'static mut i32 {
    let cell = Stub_TemplateLastIndex_36.get_or_init(|| unsafe { __static_init_Stub_TemplateLastIndex_36() });
    &mut (*(cell as *const Stub_TemplateLastIndex_36_SyncCell<i32> as *mut Stub_TemplateLastIndex_36_SyncCell<i32>)).0
}
impl TemplateTypeClass {
pub unsafe fn As_Reference(mut index: i32) -> *const TemplateTypeClass {
        (*Stub_TemplateRefCount_35_get_mut()).postfix_inc();
        (*Stub_TemplateLastIndex_36_get_mut()) = index;
        return &(*Stub_TemplateInstance_34_get_mut());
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
struct Map_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_37_SyncCell<T> {}
unsafe impl<T> Send for Map_37_SyncCell<T> {}

unsafe fn __static_init_Map_37() -> Map_37_SyncCell<MapClass> {
    Map_37_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_37: std::sync::OnceLock<Map_37_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_37_get() -> &'static MapClass {
    &Map_37.get_or_init(|| unsafe { __static_init_Map_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_37_get_mut() -> &'static mut MapClass {
    let cell = Map_37.get_or_init(|| unsafe { __static_init_Map_37() });
    &mut (*(cell as *const Map_37_SyncCell<MapClass> as *mut Map_37_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapOneTimeCount_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapOneTimeCount_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapOneTimeCount_38_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapOneTimeCount_38_SyncCell<T> {}

unsafe fn __static_init_Stub_MapOneTimeCount_38() -> Stub_MapOneTimeCount_38_SyncCell<i32> {
    Stub_MapOneTimeCount_38_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapOneTimeCount_38: std::sync::OnceLock<Stub_MapOneTimeCount_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapOneTimeCount_38_get() -> &'static i32 {
    &Stub_MapOneTimeCount_38.get_or_init(|| unsafe { __static_init_Stub_MapOneTimeCount_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapOneTimeCount_38_get_mut() -> &'static mut i32 {
    let cell = Stub_MapOneTimeCount_38.get_or_init(|| unsafe { __static_init_Stub_MapOneTimeCount_38() });
    &mut (*(cell as *const Stub_MapOneTimeCount_38_SyncCell<i32> as *mut Stub_MapOneTimeCount_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapInitClearCount_39_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapInitClearCount_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapInitClearCount_39_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapInitClearCount_39_SyncCell<T> {}

unsafe fn __static_init_Stub_MapInitClearCount_39() -> Stub_MapInitClearCount_39_SyncCell<i32> {
    Stub_MapInitClearCount_39_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapInitClearCount_39: std::sync::OnceLock<Stub_MapInitClearCount_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapInitClearCount_39_get() -> &'static i32 {
    &Stub_MapInitClearCount_39.get_or_init(|| unsafe { __static_init_Stub_MapInitClearCount_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapInitClearCount_39_get_mut() -> &'static mut i32 {
    let cell = Stub_MapInitClearCount_39.get_or_init(|| unsafe { __static_init_Stub_MapInitClearCount_39() });
    &mut (*(cell as *const Stub_MapInitClearCount_39_SyncCell<i32> as *mut Stub_MapInitClearCount_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MapReadINICount_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MapReadINICount_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MapReadINICount_40_SyncCell<T> {}
unsafe impl<T> Send for Stub_MapReadINICount_40_SyncCell<T> {}

unsafe fn __static_init_Stub_MapReadINICount_40() -> Stub_MapReadINICount_40_SyncCell<i32> {
    Stub_MapReadINICount_40_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_MapReadINICount_40: std::sync::OnceLock<Stub_MapReadINICount_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINICount_40_get() -> &'static i32 {
    &Stub_MapReadINICount_40.get_or_init(|| unsafe { __static_init_Stub_MapReadINICount_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MapReadINICount_40_get_mut() -> &'static mut i32 {
    let cell = Stub_MapReadINICount_40.get_or_init(|| unsafe { __static_init_Stub_MapReadINICount_40() });
    &mut (*(cell as *const Stub_MapReadINICount_40_SyncCell<i32> as *mut Stub_MapReadINICount_40_SyncCell<i32>)).0
}
impl MapClass {
pub unsafe fn One_Time(this: *mut Self) {
        (*Stub_MapOneTimeCount_38_get_mut()).postfix_inc();
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (*Stub_MapInitClearCount_39_get_mut()).postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*Stub_MapReadINICount_40_get_mut()).postfix_inc();
    }
pub unsafe fn Ensure_Cells(this: *mut Self) -> *mut CellClass {
        if !(!((*this).Cells).is_null()) {
            (*this).Cells =
                ((crate::cnc_editor_calloc(16384_usize, ::std::mem::size_of::<CellClass>()))
                    as *mut CellClass);
        }
        return (*this).Cells;
    }
pub unsafe fn operator_index_5(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell as u16) as isize));
    }
pub unsafe fn operator_index_6(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell) as isize));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_41_SyncCell<T> {}
unsafe impl<T> Send for Scen_41_SyncCell<T> {}

unsafe fn __static_init_Scen_41() -> Scen_41_SyncCell<ScenarioClass> {
    Scen_41_SyncCell(unsafe {
    {
        let mut __v: ScenarioClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_41: std::sync::OnceLock<Scen_41_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_41_get() -> &'static ScenarioClass {
    &Scen_41.get_or_init(|| unsafe { __static_init_Scen_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_41_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_41.get_or_init(|| unsafe { __static_init_Scen_41() });
    &mut (*(cell as *const Scen_41_SyncCell<ScenarioClass> as *mut Scen_41_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenSetNameCount_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenSetNameCount_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenSetNameCount_42_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenSetNameCount_42_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenSetNameCount_42() -> Stub_ScenSetNameCount_42_SyncCell<i32> {
    Stub_ScenSetNameCount_42_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenSetNameCount_42: std::sync::OnceLock<Stub_ScenSetNameCount_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameCount_42_get() -> &'static i32 {
    &Stub_ScenSetNameCount_42.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameCount_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameCount_42_get_mut() -> &'static mut i32 {
    let cell = Stub_ScenSetNameCount_42.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameCount_42() });
    &mut (*(cell as *const Stub_ScenSetNameCount_42_SyncCell<i32> as *mut Stub_ScenSetNameCount_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenSetNameLastScenario_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenSetNameLastScenario_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenSetNameLastScenario_43_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenSetNameLastScenario_43_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenSetNameLastScenario_43() -> Stub_ScenSetNameLastScenario_43_SyncCell<i32> {
    Stub_ScenSetNameLastScenario_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenSetNameLastScenario_43: std::sync::OnceLock<Stub_ScenSetNameLastScenario_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastScenario_43_get() -> &'static i32 {
    &Stub_ScenSetNameLastScenario_43.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastScenario_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastScenario_43_get_mut() -> &'static mut i32 {
    let cell = Stub_ScenSetNameLastScenario_43.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastScenario_43() });
    &mut (*(cell as *const Stub_ScenSetNameLastScenario_43_SyncCell<i32> as *mut Stub_ScenSetNameLastScenario_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenSetNameLastPlayer_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenSetNameLastPlayer_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenSetNameLastPlayer_44_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenSetNameLastPlayer_44_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenSetNameLastPlayer_44() -> Stub_ScenSetNameLastPlayer_44_SyncCell<i32> {
    Stub_ScenSetNameLastPlayer_44_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenSetNameLastPlayer_44: std::sync::OnceLock<Stub_ScenSetNameLastPlayer_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastPlayer_44_get() -> &'static i32 {
    &Stub_ScenSetNameLastPlayer_44.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastPlayer_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastPlayer_44_get_mut() -> &'static mut i32 {
    let cell = Stub_ScenSetNameLastPlayer_44.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastPlayer_44() });
    &mut (*(cell as *const Stub_ScenSetNameLastPlayer_44_SyncCell<i32> as *mut Stub_ScenSetNameLastPlayer_44_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenSetNameLastDir_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenSetNameLastDir_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenSetNameLastDir_45_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenSetNameLastDir_45_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenSetNameLastDir_45() -> Stub_ScenSetNameLastDir_45_SyncCell<i32> {
    Stub_ScenSetNameLastDir_45_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenSetNameLastDir_45: std::sync::OnceLock<Stub_ScenSetNameLastDir_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastDir_45_get() -> &'static i32 {
    &Stub_ScenSetNameLastDir_45.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastDir_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastDir_45_get_mut() -> &'static mut i32 {
    let cell = Stub_ScenSetNameLastDir_45.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastDir_45() });
    &mut (*(cell as *const Stub_ScenSetNameLastDir_45_SyncCell<i32> as *mut Stub_ScenSetNameLastDir_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenSetNameLastVar_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenSetNameLastVar_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenSetNameLastVar_46_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenSetNameLastVar_46_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenSetNameLastVar_46() -> Stub_ScenSetNameLastVar_46_SyncCell<i32> {
    Stub_ScenSetNameLastVar_46_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenSetNameLastVar_46: std::sync::OnceLock<Stub_ScenSetNameLastVar_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastVar_46_get() -> &'static i32 {
    &Stub_ScenSetNameLastVar_46.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastVar_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenSetNameLastVar_46_get_mut() -> &'static mut i32 {
    let cell = Stub_ScenSetNameLastVar_46.get_or_init(|| unsafe { __static_init_Stub_ScenSetNameLastVar_46() });
    &mut (*(cell as *const Stub_ScenSetNameLastVar_46_SyncCell<i32> as *mut Stub_ScenSetNameLastVar_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ScenNameScript_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ScenNameScript_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ScenNameScript_47_SyncCell<T> {}
unsafe impl<T> Send for Stub_ScenNameScript_47_SyncCell<T> {}

unsafe fn __static_init_Stub_ScenNameScript_47() -> Stub_ScenNameScript_47_SyncCell<[c_char; 512]> {
    Stub_ScenNameScript_47_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_ScenNameScript_47: std::sync::OnceLock<Stub_ScenNameScript_47_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenNameScript_47_get() -> &'static [c_char; 512] {
    &Stub_ScenNameScript_47.get_or_init(|| unsafe { __static_init_Stub_ScenNameScript_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ScenNameScript_47_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_ScenNameScript_47.get_or_init(|| unsafe { __static_init_Stub_ScenNameScript_47() });
    &mut (*(cell as *const Stub_ScenNameScript_47_SyncCell<[c_char; 512]> as *mut Stub_ScenNameScript_47_SyncCell<[c_char; 512]>)).0
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(
        this: *mut Self,
        mut scenario: i32,
        mut player: ScenarioPlayerEnum,
        mut dir: ScenarioDirEnum,
        mut var: ScenarioVarEnum,
    ) {
        (*Stub_ScenSetNameCount_42_get_mut()).postfix_inc();
        (*Stub_ScenSetNameLastScenario_43_get_mut()) =
            scenario;
        (*Stub_ScenSetNameLastPlayer_44_get_mut()) =
            (player as i32);
        (*Stub_ScenSetNameLastDir_45_get_mut()) = (dir as i32);
        (*Stub_ScenSetNameLastVar_46_get_mut()) = (var as i32);
        (unsafe {
            let ___dest: *mut c_char = (*this).ScenarioName.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                ((*Stub_ScenNameScript_47_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ___n,
            )
        });
        (*this).ScenarioName
            [((::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawStampCount_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawStampCount_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawStampCount_48_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawStampCount_48_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawStampCount_48() -> Stub_DrawStampCount_48_SyncCell<i32> {
    Stub_DrawStampCount_48_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawStampCount_48: std::sync::OnceLock<Stub_DrawStampCount_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampCount_48_get() -> &'static i32 {
    &Stub_DrawStampCount_48.get_or_init(|| unsafe { __static_init_Stub_DrawStampCount_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampCount_48_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawStampCount_48.get_or_init(|| unsafe { __static_init_Stub_DrawStampCount_48() });
    &mut (*(cell as *const Stub_DrawStampCount_48_SyncCell<i32> as *mut Stub_DrawStampCount_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawStampLastIcon_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawStampLastIcon_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawStampLastIcon_49_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawStampLastIcon_49_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawStampLastIcon_49() -> Stub_DrawStampLastIcon_49_SyncCell<i32> {
    Stub_DrawStampLastIcon_49_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawStampLastIcon_49: std::sync::OnceLock<Stub_DrawStampLastIcon_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampLastIcon_49_get() -> &'static i32 {
    &Stub_DrawStampLastIcon_49.get_or_init(|| unsafe { __static_init_Stub_DrawStampLastIcon_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawStampLastIcon_49_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawStampLastIcon_49.get_or_init(|| unsafe { __static_init_Stub_DrawStampLastIcon_49() });
    &mut (*(cell as *const Stub_DrawStampLastIcon_49_SyncCell<i32> as *mut Stub_DrawStampLastIcon_49_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_50_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_50_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_50_SyncCell<T> {}

unsafe fn __static_init_GamePalette_50() -> GamePalette_50_SyncCell<PaletteClass> {
    GamePalette_50_SyncCell(unsafe {  <PaletteClass>::default()
    })
}

/// The static, initialised exactly once.
pub static GamePalette_50: std::sync::OnceLock<GamePalette_50_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_50_get() -> &'static PaletteClass {
    &GamePalette_50.get_or_init(|| unsafe { __static_init_GamePalette_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_50_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_50.get_or_init(|| unsafe { __static_init_GamePalette_50() });
    &mut (*(cell as *const GamePalette_50_SyncCell<PaletteClass> as *mut GamePalette_50_SyncCell<PaletteClass>)).0
}
impl RGBClass {
pub unsafe fn Red_Component(this: *const Self) -> i32 {
        return ((((*this).Red as i32) << (2)) | (((*this).Red as i32) >> (6)));
    }
pub unsafe fn Green_Component(this: *const Self) -> i32 {
        return ((((*this).Green as i32) << (2)) | (((*this).Green as i32) >> (6)));
    }
pub unsafe fn Blue_Component(this: *const Self) -> i32 {
        return ((((*this).Blue as i32) << (2)) | (((*this).Blue as i32) >> (6)));
    }
}

impl PaletteClass {
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut RGBClass {
        return &mut (*this).Colors[(index) as usize];
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DLLStartupCount_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DLLStartupCount_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DLLStartupCount_51_SyncCell<T> {}
unsafe impl<T> Send for Stub_DLLStartupCount_51_SyncCell<T> {}

unsafe fn __static_init_Stub_DLLStartupCount_51() -> Stub_DLLStartupCount_51_SyncCell<i32> {
    Stub_DLLStartupCount_51_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DLLStartupCount_51: std::sync::OnceLock<Stub_DLLStartupCount_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupCount_51_get() -> &'static i32 {
    &Stub_DLLStartupCount_51.get_or_init(|| unsafe { __static_init_Stub_DLLStartupCount_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupCount_51_get_mut() -> &'static mut i32 {
    let cell = Stub_DLLStartupCount_51.get_or_init(|| unsafe { __static_init_Stub_DLLStartupCount_51() });
    &mut (*(cell as *const Stub_DLLStartupCount_51_SyncCell<i32> as *mut Stub_DLLStartupCount_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DLLStartupLast_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DLLStartupLast_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DLLStartupLast_52_SyncCell<T> {}
unsafe impl<T> Send for Stub_DLLStartupLast_52_SyncCell<T> {}

unsafe fn __static_init_Stub_DLLStartupLast_52() -> Stub_DLLStartupLast_52_SyncCell<[c_char; 512]> {
    Stub_DLLStartupLast_52_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static Stub_DLLStartupLast_52: std::sync::OnceLock<Stub_DLLStartupLast_52_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupLast_52_get() -> &'static [c_char; 512] {
    &Stub_DLLStartupLast_52.get_or_init(|| unsafe { __static_init_Stub_DLLStartupLast_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupLast_52_get_mut() -> &'static mut [c_char; 512] {
    let cell = Stub_DLLStartupLast_52.get_or_init(|| unsafe { __static_init_Stub_DLLStartupLast_52() });
    &mut (*(cell as *const Stub_DLLStartupLast_52_SyncCell<[c_char; 512]> as *mut Stub_DLLStartupLast_52_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DLLStartupResult_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DLLStartupResult_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DLLStartupResult_53_SyncCell<T> {}
unsafe impl<T> Send for Stub_DLLStartupResult_53_SyncCell<T> {}

unsafe fn __static_init_Stub_DLLStartupResult_53() -> Stub_DLLStartupResult_53_SyncCell<i32> {
    Stub_DLLStartupResult_53_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_DLLStartupResult_53: std::sync::OnceLock<Stub_DLLStartupResult_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupResult_53_get() -> &'static i32 {
    &Stub_DLLStartupResult_53.get_or_init(|| unsafe { __static_init_Stub_DLLStartupResult_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DLLStartupResult_53_get_mut() -> &'static mut i32 {
    let cell = Stub_DLLStartupResult_53.get_or_init(|| unsafe { __static_init_Stub_DLLStartupResult_53() });
    &mut (*(cell as *const Stub_DLLStartupResult_53_SyncCell<i32> as *mut Stub_DLLStartupResult_53_SyncCell<i32>)).0
}
pub unsafe fn DLL_Startup_64(mut command_line: *const c_char) -> i32 {
    (*Stub_DLLStartupCount_51_get_mut()).postfix_inc();
    (*Stub_DLLStartupLast_52_get_mut())[(0) as usize] =
        (0 as c_char);
    if !(command_line).is_null() {
        (unsafe {
            let ___dest: *mut c_char =
                (*Stub_DLLStartupLast_52_get_mut())
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, command_line, ___n)
        });
    }
    return (*Stub_DLLStartupResult_53_get_mut());
}
pub unsafe fn Stub_ResetRecorders_65() {
    (*Stub_SafeArrayCreateCount_6_get_mut()) = 0;
    (*Stub_SafeArrayLastVT_7_get_mut()) = 0;
    (*Stub_SafeArrayLastElements_8_get_mut()) = 0_u32;
    (*Stub_SafeArrayAccessCount_9_get_mut()) = 0;
    (*Stub_SafeArrayUnaccessCount_10_get_mut()) = 0;
    (*Stub_CCFileCtorCount_12_get_mut()) = 0;
    (*Stub_CCFileLastName_13_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_CCFileIsAvailableCount_16_get_mut()) = 0;
    (*Stub_ClearSearchDrivesCount_17_get_mut()) = 0;
    (*Stub_ResetRawPathCount_18_get_mut()) = 0;
    (*Stub_SetSearchDrivesCount_19_get_mut()) = 0;
    (*Stub_SetSearchDrivesLast_20_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_INILoadCount_23_get_mut()) = 0;
    (*Stub_INIGetIntCount_24_get_mut()) = 0;
    (*Stub_INILoadLastFile_25_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_INIGetIntLastSection_26_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_INIGetIntLastKey_27_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_INIGetIntLastDef_28_get_mut()) = 0;
    (*Stub_MFCDCtorCount_29_get_mut()) = 0;
    (*Stub_MFCDCacheCount_31_get_mut()) = 0;
    (*Stub_MFCDFreeCount_32_get_mut()) = 0;
    (*Stub_MFCDLastCtor_30_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_MFCDFreeLog_33_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_TemplateRefCount_35_get_mut()) = 0;
    (*Stub_TemplateLastIndex_36_get_mut()) = 0;
    (*Stub_MapOneTimeCount_38_get_mut()) = 0;
    (*Stub_MapInitClearCount_39_get_mut()) = 0;
    (*Stub_MapReadINICount_40_get_mut()) = 0;
    (*Stub_ScenSetNameCount_42_get_mut()) = 0;
    (*Stub_DrawStampCount_48_get_mut()) = 0;
    (*Stub_DrawStampLastIcon_49_get_mut()) = 0;
    (*Stub_DLLStartupCount_51_get_mut()) = 0;
    (*Stub_DLLStartupLast_52_get_mut())[(0) as usize] =
        (0 as c_char);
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
struct EditorMapINIBuffer_66_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorMapINIBuffer_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorMapINIBuffer_66_SyncCell<T> {}
unsafe impl<T> Send for EditorMapINIBuffer_66_SyncCell<T> {}

unsafe fn __static_init_EditorMapINIBuffer_66() -> EditorMapINIBuffer_66_SyncCell<[c_char; 131072]> {
    EditorMapINIBuffer_66_SyncCell(unsafe {  [(0 as c_char); 131072]
    })
}

/// The static, initialised exactly once.
pub static EditorMapINIBuffer_66: std::sync::OnceLock<EditorMapINIBuffer_66_SyncCell<[c_char; 131072]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorMapINIBuffer_66_get() -> &'static [c_char; 131072] {
    &EditorMapINIBuffer_66.get_or_init(|| unsafe { __static_init_EditorMapINIBuffer_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorMapINIBuffer_66_get_mut() -> &'static mut [c_char; 131072] {
    let cell = EditorMapINIBuffer_66.get_or_init(|| unsafe { __static_init_EditorMapINIBuffer_66() });
    &mut (*(cell as *const EditorMapINIBuffer_66_SyncCell<[c_char; 131072]> as *mut EditorMapINIBuffer_66_SyncCell<[c_char; 131072]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorMapInitialized_67_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorMapInitialized_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorMapInitialized_67_SyncCell<T> {}
unsafe impl<T> Send for EditorMapInitialized_67_SyncCell<T> {}

unsafe fn __static_init_EditorMapInitialized_67() -> EditorMapInitialized_67_SyncCell<bool> {
    EditorMapInitialized_67_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static EditorMapInitialized_67: std::sync::OnceLock<EditorMapInitialized_67_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorMapInitialized_67_get() -> &'static bool {
    &EditorMapInitialized_67.get_or_init(|| unsafe { __static_init_EditorMapInitialized_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorMapInitialized_67_get_mut() -> &'static mut bool {
    let cell = EditorMapInitialized_67.get_or_init(|| unsafe { __static_init_EditorMapInitialized_67() });
    &mut (*(cell as *const EditorMapInitialized_67_SyncCell<bool> as *mut EditorMapInitialized_67_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EDITOR_COMMMAND_SUCCESS_68_SyncCell<T>(T);
impl<T> std::ops::Deref for EDITOR_COMMMAND_SUCCESS_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EDITOR_COMMMAND_SUCCESS_68_SyncCell<T> {}
unsafe impl<T> Send for EDITOR_COMMMAND_SUCCESS_68_SyncCell<T> {}

unsafe fn __static_init_EDITOR_COMMMAND_SUCCESS_68() -> EDITOR_COMMMAND_SUCCESS_68_SyncCell<i32> {
    EDITOR_COMMMAND_SUCCESS_68_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static EDITOR_COMMMAND_SUCCESS_68: std::sync::OnceLock<EDITOR_COMMMAND_SUCCESS_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_SUCCESS_68_get() -> &'static i32 {
    &EDITOR_COMMMAND_SUCCESS_68.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_SUCCESS_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_SUCCESS_68_get_mut() -> &'static mut i32 {
    let cell = EDITOR_COMMMAND_SUCCESS_68.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_SUCCESS_68() });
    &mut (*(cell as *const EDITOR_COMMMAND_SUCCESS_68_SyncCell<i32> as *mut EDITOR_COMMMAND_SUCCESS_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EDITOR_COMMMAND_FAILURE_69_SyncCell<T>(T);
impl<T> std::ops::Deref for EDITOR_COMMMAND_FAILURE_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EDITOR_COMMMAND_FAILURE_69_SyncCell<T> {}
unsafe impl<T> Send for EDITOR_COMMMAND_FAILURE_69_SyncCell<T> {}

unsafe fn __static_init_EDITOR_COMMMAND_FAILURE_69() -> EDITOR_COMMMAND_FAILURE_69_SyncCell<i32> {
    EDITOR_COMMMAND_FAILURE_69_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static EDITOR_COMMMAND_FAILURE_69: std::sync::OnceLock<EDITOR_COMMMAND_FAILURE_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_FAILURE_69_get() -> &'static i32 {
    &EDITOR_COMMMAND_FAILURE_69.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_FAILURE_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EDITOR_COMMMAND_FAILURE_69_get_mut() -> &'static mut i32 {
    let cell = EDITOR_COMMMAND_FAILURE_69.get_or_init(|| unsafe { __static_init_EDITOR_COMMMAND_FAILURE_69() });
    &mut (*(cell as *const EDITOR_COMMMAND_FAILURE_69_SyncCell<i32> as *mut EDITOR_COMMMAND_FAILURE_69_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CD1Path_70_SyncCell<T>(T);
impl<T> std::ops::Deref for CD1Path_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CD1Path_70_SyncCell<T> {}
unsafe impl<T> Send for CD1Path_70_SyncCell<T> {}

unsafe fn __static_init_CD1Path_70() -> CD1Path_70_SyncCell<*const c_char> {
    CD1Path_70_SyncCell(unsafe {  c"\\RED_ALERT\\CD1\\".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static CD1Path_70: std::sync::OnceLock<CD1Path_70_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CD1Path_70_get() -> &'static *const c_char {
    &CD1Path_70.get_or_init(|| unsafe { __static_init_CD1Path_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CD1Path_70_get_mut() -> &'static mut *const c_char {
    let cell = CD1Path_70.get_or_init(|| unsafe { __static_init_CD1Path_70() });
    &mut (*(cell as *const CD1Path_70_SyncCell<*const c_char> as *mut CD1Path_70_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CD2Path_71_SyncCell<T>(T);
impl<T> std::ops::Deref for CD2Path_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CD2Path_71_SyncCell<T> {}
unsafe impl<T> Send for CD2Path_71_SyncCell<T> {}

unsafe fn __static_init_CD2Path_71() -> CD2Path_71_SyncCell<*const c_char> {
    CD2Path_71_SyncCell(unsafe {  c"\\RED_ALERT\\COUNTERSTRIKE\\".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static CD2Path_71: std::sync::OnceLock<CD2Path_71_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CD2Path_71_get() -> &'static *const c_char {
    &CD2Path_71.get_or_init(|| unsafe { __static_init_CD2Path_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CD2Path_71_get_mut() -> &'static mut *const c_char {
    let cell = CD2Path_71.get_or_init(|| unsafe { __static_init_CD2Path_71() });
    &mut (*(cell as *const CD2Path_71_SyncCell<*const c_char> as *mut CD2Path_71_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CD3Path_72_SyncCell<T>(T);
impl<T> std::ops::Deref for CD3Path_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CD3Path_72_SyncCell<T> {}
unsafe impl<T> Send for CD3Path_72_SyncCell<T> {}

unsafe fn __static_init_CD3Path_72() -> CD3Path_72_SyncCell<*const c_char> {
    CD3Path_72_SyncCell(unsafe {  c"\\RED_ALERT\\AFTERMATH\\".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static CD3Path_72: std::sync::OnceLock<CD3Path_72_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CD3Path_72_get() -> &'static *const c_char {
    &CD3Path_72.get_or_init(|| unsafe { __static_init_CD3Path_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CD3Path_72_get_mut() -> &'static mut *const c_char {
    let cell = CD3Path_72.get_or_init(|| unsafe { __static_init_CD3Path_72() });
    &mut (*(cell as *const CD3Path_72_SyncCell<*const c_char> as *mut CD3Path_72_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RedAlertINI_73_SyncCell<T>(T);
impl<T> std::ops::Deref for RedAlertINI_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RedAlertINI_73_SyncCell<T> {}
unsafe impl<T> Send for RedAlertINI_73_SyncCell<T> {}

unsafe fn __static_init_RedAlertINI_73() -> RedAlertINI_73_SyncCell<[c_char; 260]> {
    RedAlertINI_73_SyncCell(unsafe {  [(0 as c_char); 260]
    })
}

/// The static, initialised exactly once.
pub static RedAlertINI_73: std::sync::OnceLock<RedAlertINI_73_SyncCell<[c_char; 260]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RedAlertINI_73_get() -> &'static [c_char; 260] {
    &RedAlertINI_73.get_or_init(|| unsafe { __static_init_RedAlertINI_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RedAlertINI_73_get_mut() -> &'static mut [c_char; 260] {
    let cell = RedAlertINI_73.get_or_init(|| unsafe { __static_init_RedAlertINI_73() });
    &mut (*(cell as *const RedAlertINI_73_SyncCell<[c_char; 260]> as *mut RedAlertINI_73_SyncCell<[c_char; 260]>)).0
}
pub unsafe fn CNC_Editor_Startup_74() -> i32 {
    (*RunningFromEditor_2_get_mut()) = true;
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Cleanup_75() -> i32 {
    return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
}
pub unsafe fn CNC_Editor_Load_Mix_Files_76() {
    let mut MixFileNames: [*const c_char; 15] = [
        c"MAIN.MIX".as_ptr(),
        c"REDALERT.MIX".as_ptr(),
        c"EXPAND2.MIX".as_ptr(),
        c"EXPAND.MIX".as_ptr(),
        c"HIRES1.MIX".as_ptr(),
        c"GENERAL.MIX".as_ptr(),
        c"LOCAL.MIX".as_ptr(),
        c"HIRES.MIX".as_ptr(),
        c"NCHIRES.MIX".as_ptr(),
        c"CONQUER.MIX".as_ptr(),
        c"RUSSIAN.MIX".as_ptr(),
        c"ALLIES.MIX".as_ptr(),
        c"SNOW.MIX".as_ptr(),
        c"TEMPERAT.MIX".as_ptr(),
        c"INTERIOR.MIX".as_ptr(),
    ];
    let mut count: i32 = (((::std::mem::size_of::<[*const c_char; 15]>() as usize)
        .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
        as i32);
    {
        let mut i: i32 = ((count) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                (unsafe { MFCD::Free(MixFileNames[(i) as usize]) });
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut file: *mut MFCD = {
                    let __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                    MFCD::construct(
                        __p,
                        MixFileNames[(i) as usize],
                        (&raw mut (*FastKey_1_get_mut())
                            as *mut u32)
                            .cast_const(),
                    );
                    __p
                };
                (unsafe { MFCD::Cache(&raw mut (*file)) });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_77(
    mut cncdata_directory: *mut c_char,
    mut CD: i32,
    content_directory: *mut [c_char; 260],
) {
    'switch: {
        match { CD } {
            __v if __v == 2 => {
                (unsafe {
                    cnc_sprintf(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(cncdata_directory),
                            CrtArg::Str(*CD2Path_71_get_mut()),
                        ]),
                    )
                });
                break 'switch;
            }
            __v if __v == 3 => {
                (unsafe {
                    cnc_sprintf(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(cncdata_directory),
                            CrtArg::Str(*CD3Path_72_get_mut()),
                        ]),
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe {
                    cnc_sprintf(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(cncdata_directory),
                            CrtArg::Str(*CD1Path_70_get_mut()),
                        ]),
                    )
                });
                break 'switch;
            }
        }
    };
    (unsafe {
        cnc_sprintf(
            (*RedAlertINI_73_get_mut()).as_mut_ptr(),
            c"%sREDALERT.INI".as_ptr(),
            Box::new([CrtArg::Str((*content_directory).as_mut_ptr())]),
        )
    });
    if ((cnc_strlen(((*content_directory).as_mut_ptr()).cast_const())) != (0_usize)) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        let mut dll_dir: *mut c_char =
            cnc_strdup(((*content_directory).as_mut_ptr()).cast_const());
        (unsafe { CCFileClass::Set_Search_Drives(dll_dir) });
        cnc_free((dll_dir as *mut c_void));
    }
}
pub unsafe fn CNC_Editor_Load_Map_79(
    mut cncdata_directory: *mut c_char,
    mut house_name: *mut c_char,
    mut scenario_index: i32,
    mut east_west: *mut c_char,
    mut variant: *mut c_char,
) -> i32 {
    (unsafe { CNC_Editor_Clear_Map_80() });
    let mut scen_player: ScenarioPlayerEnum = (0 as c_char);
    let mut CD: i32 = 1;
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"SPAIN".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_SPAIN;
        (*Whom_3_get_mut()) = HousesType_HOUSE_GOOD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"GREECE".as_ptr()) }) == (0))
        || ((unsafe { editor_stricmp_57((house_name).cast_const(), c"ALLY".as_ptr()) }) == (0))
    {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_GREECE;
        (*Whom_3_get_mut()) = HousesType_HOUSE_GOOD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"USSR".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_USSR;
        (*Whom_3_get_mut()) = HousesType_HOUSE_BAD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"MULTI".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        (*Whom_3_get_mut()) = HousesType_HOUSE_MULTI1;
        if ((scenario_index) >= (25)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"JAPAN".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_JP;
        (*Whom_3_get_mut()) = HousesType_HOUSE_JP;
    }
    let mut content_directory: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(cncdata_directory, CD, &mut content_directory)
    });
    let mut command_line: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([CrtArg::Str(content_directory.as_mut_ptr())]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
    (*Scen_41_get_mut()).Scenario = scenario_index;
    let mut scen_dir: ScenarioDirEnum = (0 as c_char);
    (*BuildLevel_4_get_mut()) = 7;
    if ((unsafe { editor_stricmp_57((east_west).cast_const(), c"w".as_ptr()) }) == (0)) {
        scen_dir = ScenarioDirEnum_SCEN_DIR_WEST;
    } else {
        scen_dir = ScenarioDirEnum_SCEN_DIR_EAST;
    }
    let mut variant_enum: ScenarioVarEnum = (0 as c_char);
    if ((unsafe { editor_stricmp_57((variant).cast_const(), c"b".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_B;
    } else if ((unsafe { editor_stricmp_57((variant).cast_const(), c"c".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_C;
    } else if ((unsafe { editor_stricmp_57((variant).cast_const(), c"d".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_D;
    } else {
        variant_enum = ScenarioVarEnum_SCEN_VAR_A;
    }
    (unsafe {
        let _scenario: i32 = (*Scen_41_get_mut()).Scenario;
        ScenarioClass::Set_Scenario_Name(
            &raw mut (*Scen_41_get_mut()),
            _scenario,
            scen_player,
            scen_dir,
            variant_enum,
        )
    });
    return (unsafe { LoadScenario_81() });
}
pub unsafe fn CNC_Editor_Load_Map_By_Scenario_Name_82(
    mut cncdata_directory: *mut c_char,
    mut scenario_name: *mut c_char,
) -> i32 {
    let mut CD: i32 = 3;
    if ((unsafe { editor_strnlen_58((scenario_name).cast_const(), 260_usize) }) >= (3_usize))
        && ((((*scenario_name.offset((2) as isize)) as i32) == (('a' as c_char) as i32))
            || (((*scenario_name.offset((2) as isize)) as i32) == (('A' as c_char) as i32)))
    {
        CD = 2;
    }
    (unsafe { CNC_Editor_Clear_Map_80() });
    let mut content_directory: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(cncdata_directory, CD, &mut content_directory)
    });
    let mut command_line: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([CrtArg::Str(content_directory.as_mut_ptr())]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
    (unsafe {
        crate::cnc_editor_snprintf_s(
            (*Scen_41_get_mut())
                .ScenarioName
                .as_mut_ptr() as *mut c_char,
            (((256) + (256)) as usize) as usize,
            c"%s.ini".as_ptr() as *const c_char,
            (scenario_name),
        )
    });
    return (unsafe { LoadScenario_81() });
}
pub unsafe fn LoadScenario_81() -> i32 {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file,
            ((*Scen_41_get_mut())
                .ScenarioName
                .as_mut_ptr())
            .cast_const()
        );
    if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
    }
    let mut ini: CCINIClass = <CCINIClass>::default();
    let mut result: i32 = (unsafe { CCINIClass::Load(&raw mut ini, &mut file, true) });
    if ((result) == (0)) {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
    }
    if ((result) == (2)) {
        if (((*Scen_41_get_mut()).ScenarioName[(2) as usize]
            as i32)
            != (('M' as c_char) as i32))
            || (((*Scen_41_get_mut()).Scenario) >= (25))
        {
            return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
        }
    }
    let BASIC: *const c_char = c"Basic".as_ptr();
    (*NewINIFormat_5_get_mut()) =
        (unsafe { CCINIClass::Get_Int(&raw mut ini, BASIC, c"NewINIFormat".as_ptr(), 0) });
    (unsafe {
        MapClass::One_Time(&raw mut (*Map_37_get_mut()))
    });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*Map_37_get_mut()),
            &mut ini,
        )
    });
    (*EditorMapInitialized_67_get_mut()) = true;
    return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
}
pub unsafe fn CNC_Editor_Clear_Map_80() -> i32 {
    if (*EditorMapInitialized_67_get_mut()) {
        (unsafe {
            MapClass::Init_Clear(&raw mut (*Map_37_get_mut()))
        });
        (*EditorMapInitialized_67_get_mut()) = false;
        return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
    } else {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
    }
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Get_Map_Stats_83(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    if (*EditorMapInitialized_67_get_mut()) {
        (*map_width) =
            (((*Map_37_get_mut()).MapCellWidth) + (1));
        (*map_height) =
            (((*Map_37_get_mut()).MapCellHeight) + (1));
        (*theater) = (*Scen_41_get_mut()).Theater;
        return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
    }
    (*map_width) = -1_i32;
    (*map_height) = -1_i32;
    (*theater) = -1_i32;
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Get_Cell_Data_By_Index_84(
    mut cell_index: i32,
    mut cell_name: *mut c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    let mut index: i16 = (cell_index as i16);
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_5(
            &raw mut (*Map_37_get_mut()),
            index,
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
        return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
    }
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Get_Cell_Data_85(
    mut x: i32,
    mut y: i32,
    mut cell_name: *mut c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    if !(*EditorMapInitialized_67_get_mut()) {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
    }
    let mut map_cell_x: i32 = (*Map_37_get_mut()).MapCellX;
    let mut map_cell_y: i32 = (*Map_37_get_mut()).MapCellY;
    let mut map_cell_width: i32 =
        (*Map_37_get_mut()).MapCellWidth;
    let mut map_cell_height: i32 =
        (*Map_37_get_mut()).MapCellHeight;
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
    let mut cell: i16 = (unsafe { XY_Cell_54(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    return (unsafe {
        CNC_Editor_Get_Cell_Data_By_Index_84(
            (cell as i32),
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    });
}
pub unsafe fn CNC_Editor_Get_Cell_Texture_Buffer_86(
    mut x: i32,
    mut y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    let mut map_cell_x: i32 = (*Map_37_get_mut()).MapCellX;
    let mut map_cell_y: i32 = (*Map_37_get_mut()).MapCellY;
    let mut map_cell_width: i32 =
        (*Map_37_get_mut()).MapCellWidth;
    let mut map_cell_height: i32 =
        (*Map_37_get_mut()).MapCellHeight;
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
    let mut cell: i16 = (unsafe { XY_Cell_54(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_5(
            &raw mut (*Map_37_get_mut()),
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
            (unsafe { SafeArrayCreate_59(17_u16, 1_u32, (&mut Bound as *mut tagSAFEARRAYBOUND)) });
        let mut out_buffer: *mut u8 = std::ptr::null_mut();
        let mut hr: i32 = (unsafe {
            SafeArrayAccessData_60(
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
                                    let mut palette_index: i32 = ((*pallete_index_ptr) as i32);
                                    (*out_buffer_ptr.offset((0) as isize)) = ((unsafe {
                                        RGBClass::Red_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*GamePalette_50_get_mut()),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                    (*out_buffer_ptr.offset((1) as isize)) = ((unsafe {
                                        RGBClass::Green_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*GamePalette_50_get_mut()),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                    (*out_buffer_ptr.offset((2) as isize)) = ((unsafe {
                                        RGBClass::Blue_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*GamePalette_50_get_mut()),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                }
                                x.prefix_inc();
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (unsafe { SafeArrayUnaccessData_61((*out_texture_array)) });
            return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
        }
    }
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Get_Template_Data_87(
    mut template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    if ((template_type_index) >= (401)) || ((template_type_index) == (65535)) {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
    }
    let template_type: *const TemplateTypeClass =
        (unsafe { TemplateTypeClass::As_Reference((template_type_index as i32)) });
    if (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*template_type)) }).is_null() {
        return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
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
        (unsafe { SafeArrayCreate_59(3_u16, 1_u32, (&mut bounds as *mut tagSAFEARRAYBOUND)) });
    let mut pData: *mut i32 = std::ptr::null_mut();
    let mut hr: i32 = (unsafe {
        SafeArrayAccessData_60(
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
                    let mut x: i32 = (unsafe { Cell_X_55(cell) });
                    let mut y: i32 = (unsafe { Cell_Y_56(cell) });
                    (*pData.offset(((i) * (2)) as isize)) = x;
                    (*pData.offset((((i) * (2)) + (1)) as isize)) = y;
                }
                i.postfix_inc();
            }
        }
        (unsafe { SafeArrayUnaccessData_61((*template_points)) });
        return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
    }
    return (*EDITOR_COMMMAND_FAILURE_69_get_mut());
}
pub unsafe fn CNC_Editor_Get_Scenario_Names_88(mut cncdata_directory: *mut c_char) -> i32 {
    let mut content_directory: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(
            cncdata_directory,
            (false as i32),
            &mut content_directory,
        )
    });
    let mut command_line: [c_char; 260] = [(0 as c_char); 260];
    (unsafe {
        cnc_sprintf(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([CrtArg::Str(content_directory.as_mut_ptr())]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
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
    let mut variant_ids: [c_char; 26] = [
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
    let variant_count: i32 = (((::std::mem::size_of::<[c_char; 26]>() as usize)
        .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
        as i32);
    let min_scenario_index: i32 = 1;
    let max_scenario_index: i32 = 99;
    let mut scenario_name: [c_char; 512] = [(0 as c_char); 512];
    let mut file_name: [c_char; 512] = [(0 as c_char); 512];
    let mut names_file: *mut c_void =
        cnc_fopen(c"d:\\RA_Disk2.txt".as_ptr(), c"w+".as_ptr());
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
                                                        (unsafe {
                                                            crate::cnc_editor_fprintf_s(
                                                                names_file as *mut c_void,
                                                                c"%s\n".as_ptr()
                                                                    as *const c_char,
                                                                (scenario_name.as_mut_ptr()),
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
    return (*EDITOR_COMMMAND_SUCCESS_68_get_mut());
}
pub unsafe fn __cpp2rust_init_globals() {
    *WindowList_0_get();
    *FastKey_1_get();
    *RunningFromEditor_2_get();
    *Whom_3_get();
    *BuildLevel_4_get();
    *NewINIFormat_5_get();
    *Stub_SafeArrayCreateCount_6_get();
    *Stub_SafeArrayLastVT_7_get();
    *Stub_SafeArrayLastElements_8_get();
    *Stub_SafeArrayAccessCount_9_get();
    *Stub_SafeArrayUnaccessCount_10_get();
    *Stub_SafeArrayFailAccess_11_get();
    *Stub_CCFileCtorCount_12_get();
    *Stub_CCFileLastName_13_get();
    *Stub_CCFileAvailable_15_get();
    *Stub_CCFileIsAvailableCount_16_get();
    *Stub_ClearSearchDrivesCount_17_get();
    *Stub_ResetRawPathCount_18_get();
    *Stub_SetSearchDrivesCount_19_get();
    *Stub_SetSearchDrivesLast_20_get();
    *Stub_INILoadResult_21_get();
    *Stub_INIGetIntValue_22_get();
    *Stub_INILoadCount_23_get();
    *Stub_INIGetIntCount_24_get();
    *Stub_INILoadLastFile_25_get();
    *Stub_INIGetIntLastSection_26_get();
    *Stub_INIGetIntLastKey_27_get();
    *Stub_INIGetIntLastDef_28_get();
    *Stub_MFCDCtorCount_29_get();
    *Stub_MFCDCacheCount_31_get();
    *Stub_MFCDFreeCount_32_get();
    *Stub_MFCDLastCtor_30_get();
    *Stub_MFCDFreeLog_33_get();
    *Stub_TemplateInstance_34_get();
    *Stub_TemplateRefCount_35_get();
    *Stub_TemplateLastIndex_36_get();
    *Map_37_get();
    *Stub_MapOneTimeCount_38_get();
    *Stub_MapInitClearCount_39_get();
    *Stub_MapReadINICount_40_get();
    *Scen_41_get();
    *Stub_ScenSetNameCount_42_get();
    *Stub_ScenSetNameLastScenario_43_get();
    *Stub_ScenSetNameLastPlayer_44_get();
    *Stub_ScenSetNameLastDir_45_get();
    *Stub_ScenSetNameLastVar_46_get();
    *Stub_ScenNameScript_47_get();
    *Stub_DrawStampCount_48_get();
    *Stub_DrawStampLastIcon_49_get();
    *GamePalette_50_get();
    *Stub_DLLStartupCount_51_get();
    *Stub_DLLStartupLast_52_get();
    *Stub_DLLStartupResult_53_get();
    *EditorMapINIBuffer_66_get();
    *EditorMapInitialized_67_get();
    *EDITOR_COMMMAND_SUCCESS_68_get();
    *EDITOR_COMMMAND_FAILURE_69_get();
    *CD1Path_70_get();
    *CD2Path_71_get();
    *CD3Path_72_get();
    *RedAlertINI_73_get();
}
