use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileClass {
    pub FileName: [c_char; 256],
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).FileName).write([(0 as c_char); 256]);
        (*this).FileName[(0) as usize] = ('\0' as c_char);
        if !(filename).is_null() {
            (unsafe {
                cnc_sprintf((*this).FileName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((filename))]))
            });
        }
    }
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
    pub FileName: [c_char; 256],
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (unsafe { FileClass::construct_1(this as *mut FileClass, filename) });
        (*record_0_get_mut())
            .RawFileCtorCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastRawFileName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str(((*this).FileName.as_mut_ptr()))]))
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct INIClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub IsPressed: bool,
    pub OnOff: i32,
}
impl GadgetClass {
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {}
pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
pub unsafe fn Get_Color_Scheme() -> i32 {
        return 0;
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_0_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_0_get_mut()).InputPos)
            < ((*record_0_get_mut()).InputSeqLen))
        {
            return (*record_0_get_mut()).InputSeq
                [((*record_0_get_mut())
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*record_0_get_mut())
            .AddTailCalls
            .postfix_inc();
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn stricmp(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub IsPressed: bool,
    pub OnOff: i32,
    pub ButtonId: i32,
    pub TextId: i32,
    pub TextHash: i64,
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).TextHash).write(0_i64);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*record_0_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*record_0_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ListClass {
    pub IsPressed: bool,
    pub OnOff: i32,
    pub ButtonId: i32,
    pub SelectedIndex: i32,
    pub ItemCount: i32,
    pub LastItem: [c_char; 128],
}
impl ListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).ItemCount).write(0);
        (&raw mut (*this).LastItem).write([(0 as c_char); 128]);
        (*this).LastItem[(0) as usize] = ('\0' as c_char);
        (*record_0_get_mut())
            .ListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return (*this).SelectedIndex;
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_0_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*this).ItemCount.postfix_inc();
        (unsafe {
            cnc_sprintf((*this).LastItem.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(item).is_null() {
                    item
                } else {
                    c"".as_ptr()
                }))]))
        });
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastItem
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(item).is_null() {
                    item
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: bool,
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
pub struct MpgsetStubRecord {
    pub IniLoadResult: i32,
    pub IniDeviceValue: [c_char; 256],
    pub IniGetStringCalls: i32,
    pub LastGetSection: [c_char; 64],
    pub LastGetKey: [c_char; 64],
    pub IniPutStringCalls: i32,
    pub LastPutSection: [c_char; 64],
    pub LastPutKey: [c_char; 64],
    pub LastPutValue: [c_char; 256],
    pub IniSaveCalls: i32,
    pub LoadTitleCalls: i32,
    pub DialogBoxCalls: i32,
    pub LastBoxX: i32,
    pub LastBoxY: i32,
    pub LastBoxW: i32,
    pub LastBoxH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaption: [c_char; 64],
    pub FancyCalls: i32,
    pub LastFancyText: i32,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyFore: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub KeyboardClearCalls: i32,
    pub SetLogicPageCalls: i32,
    pub MFCDCalls: i32,
    pub LastMFCDName: [c_char; 64],
    pub CallBackCalls: i32,
    pub ThemeFadeCalls: i32,
    pub QueueSongCalls: i32,
    pub LastSong: i32,
    pub VisibleClearCalls: i32,
    pub PaletteSetCalls: i32,
    pub InputCalls: i32,
    pub InputSeq: [i32; 16],
    pub InputSeqLen: i32,
    pub InputPos: i32,
    pub RawFileCtorCalls: i32,
    pub LastRawFileName: [c_char; 256],
    pub TextButtonCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastItem: [c_char; 128],
    pub FlagListRedrawCalls: i32,
}
impl Default for MpgsetStubRecord {
    fn default() -> Self {
        unsafe {
            MpgsetStubRecord {
                IniLoadResult: 0_i32,
                IniDeviceValue: [(0 as c_char); 256],
                IniGetStringCalls: 0_i32,
                LastGetSection: [(0 as c_char); 64],
                LastGetKey: [(0 as c_char); 64],
                IniPutStringCalls: 0_i32,
                LastPutSection: [(0 as c_char); 64],
                LastPutKey: [(0 as c_char); 64],
                LastPutValue: [(0 as c_char); 256],
                IniSaveCalls: 0_i32,
                LoadTitleCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                LastBoxX: 0_i32,
                LastBoxY: 0_i32,
                LastBoxW: 0_i32,
                LastBoxH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaption: [(0 as c_char); 64],
                FancyCalls: 0_i32,
                LastFancyText: 0_i32,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyFore: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                KeyboardClearCalls: 0_i32,
                SetLogicPageCalls: 0_i32,
                MFCDCalls: 0_i32,
                LastMFCDName: [(0 as c_char); 64],
                CallBackCalls: 0_i32,
                ThemeFadeCalls: 0_i32,
                QueueSongCalls: 0_i32,
                LastSong: 0_i32,
                VisibleClearCalls: 0_i32,
                PaletteSetCalls: 0_i32,
                InputCalls: 0_i32,
                InputSeq: [0_i32; 16],
                InputSeqLen: 0_i32,
                InputPos: 0_i32,
                RawFileCtorCalls: 0_i32,
                LastRawFileName: [(0 as c_char); 256],
                TextButtonCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastItem: [(0 as c_char); 128],
                FlagListRedrawCalls: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_0_SyncCell<T>(T);
impl<T> std::ops::Deref for record_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_0_SyncCell<T> {}
unsafe impl<T> Send for record_0_SyncCell<T> {}

unsafe fn __static_init_record_0() -> record_0_SyncCell<MpgsetStubRecord> {
    record_0_SyncCell(unsafe {  <MpgsetStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_0: std::sync::OnceLock<record_0_SyncCell<MpgsetStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_0_get() -> &'static MpgsetStubRecord {
    &record_0.get_or_init(|| unsafe { __static_init_record_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_0_get_mut() -> &'static mut MpgsetStubRecord {
    let cell = record_0.get_or_init(|| unsafe { __static_init_record_0() });
    &mut (*(cell as *const record_0_SyncCell<MpgsetStubRecord> as *mut record_0_SyncCell<MpgsetStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_10_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_10_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_10_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_10() -> KeyboardInstance_10_SyncCell<KeyboardClass> {
    KeyboardInstance_10_SyncCell(unsafe {  <KeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_10: std::sync::OnceLock<KeyboardInstance_10_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_10_get() -> &'static KeyboardClass {
    &KeyboardInstance_10.get_or_init(|| unsafe { __static_init_KeyboardInstance_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_10_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_10.get_or_init(|| unsafe { __static_init_KeyboardInstance_10() });
    &mut (*(cell as *const KeyboardInstance_10_SyncCell<KeyboardClass> as *mut KeyboardInstance_10_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_11_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_11_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_11_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_11() -> SeenBuffStorage_11_SyncCell<[c_char; 8]> {
    SeenBuffStorage_11_SyncCell(unsafe {  [(0 as c_char); 8] 
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_11: std::sync::OnceLock<SeenBuffStorage_11_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_11_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_11.get_or_init(|| unsafe { __static_init_SeenBuffStorage_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_11_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_11.get_or_init(|| unsafe { __static_init_SeenBuffStorage_11() });
    &mut (*(cell as *const SeenBuffStorage_11_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_11_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_4_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_4_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_4_SyncCell<T> {}

unsafe fn __static_init_CCPalette_4() -> CCPalette_4_SyncCell<PaletteClass> {
    CCPalette_4_SyncCell(unsafe {  <PaletteClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static CCPalette_4: std::sync::OnceLock<CCPalette_4_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_4_get() -> &'static PaletteClass {
    &CCPalette_4.get_or_init(|| unsafe { __static_init_CCPalette_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_4_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_4.get_or_init(|| unsafe { __static_init_CCPalette_4() });
    &mut (*(cell as *const CCPalette_4_SyncCell<PaletteClass> as *mut CCPalette_4_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_5_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_5_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_5_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_5() -> VisiblePage_5_SyncCell<GraphicBufferClass> {
    VisiblePage_5_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_5: std::sync::OnceLock<VisiblePage_5_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_5_get() -> &'static GraphicBufferClass {
    &VisiblePage_5.get_or_init(|| unsafe { __static_init_VisiblePage_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_5_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_5.get_or_init(|| unsafe { __static_init_VisiblePage_5() });
    &mut (*(cell as *const VisiblePage_5_SyncCell<GraphicBufferClass> as *mut VisiblePage_5_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_6_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_6_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_6_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_6() -> SeenBuff_6_SyncCell<*mut c_void> {
    SeenBuff_6_SyncCell(unsafe { 
        ((*SeenBuffStorage_11_get_mut()).as_mut_ptr()
            as *mut c_void)
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_6: std::sync::OnceLock<SeenBuff_6_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_6_get() -> &'static *mut c_void {
    &SeenBuff_6.get_or_init(|| unsafe { __static_init_SeenBuff_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_6_get_mut() -> &'static mut *mut c_void {
    let cell = SeenBuff_6.get_or_init(|| unsafe { __static_init_SeenBuff_6() });
    &mut (*(cell as *const SeenBuff_6_SyncCell<*mut c_void> as *mut SeenBuff_6_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_7_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_7_SyncCell<T> {}

unsafe fn __static_init_Keyboard_7() -> Keyboard_7_SyncCell<*mut KeyboardClass> {
    Keyboard_7_SyncCell(unsafe { 
        (&raw mut (*KeyboardInstance_10_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_7: std::sync::OnceLock<Keyboard_7_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get() -> &'static *mut KeyboardClass {
    &Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() });
    &mut (*(cell as *const Keyboard_7_SyncCell<*mut KeyboardClass> as *mut Keyboard_7_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_8_SyncCell<T> {}
unsafe impl<T> Send for Theme_8_SyncCell<T> {}

unsafe fn __static_init_Theme_8() -> Theme_8_SyncCell<ThemeClass> {
    Theme_8_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_8: std::sync::OnceLock<Theme_8_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_8_get() -> &'static ThemeClass {
    &Theme_8.get_or_init(|| unsafe { __static_init_Theme_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_8_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_8.get_or_init(|| unsafe { __static_init_Theme_8() });
    &mut (*(cell as *const Theme_8_SyncCell<ThemeClass> as *mut Theme_8_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_9_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_9_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_9_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_9() -> AllSurfaces_9_SyncCell<AllSurfacesClass> {
    AllSurfaces_9_SyncCell(unsafe { 
        {
            let mut __v: AllSurfacesClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_9: std::sync::OnceLock<AllSurfaces_9_SyncCell<AllSurfacesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_9_get() -> &'static AllSurfacesClass {
    &AllSurfaces_9.get_or_init(|| unsafe { __static_init_AllSurfaces_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_9_get_mut() -> &'static mut AllSurfacesClass {
    let cell = AllSurfaces_9.get_or_init(|| unsafe { __static_init_AllSurfaces_9() });
    &mut (*(cell as *const AllSurfaces_9_SyncCell<AllSurfacesClass> as *mut AllSurfaces_9_SyncCell<AllSurfacesClass>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl INIClass {
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        return (((*record_0_get_mut()).IniLoadResult) != (0));
    }
pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: *const c_char,
        mut buffer: *mut c_char,
        mut size: u32,
    ) {
        (*record_0_get_mut())
            .IniGetStringCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastGetSection
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(section).is_null() {
                    section
                } else {
                    c"".as_ptr()
                }))]))
        });
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastGetKey
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(key).is_null() { key } else { c"".as_ptr() }))]))
        });
        if (!(buffer).is_null()) && ((size) > (0_u32)) {
            let mut src: *const c_char =
                if ((*record_0_get_mut()).IniDeviceValue
                    [(0) as usize]
                    != 0)
                {
                    ((*record_0_get_mut())
                        .IniDeviceValue
                        .as_mut_ptr())
                    .cast_const()
                } else {
                    (if !(def).is_null() { def } else { c"".as_ptr() })
                };
            (unsafe {
                cnc_sprintf(buffer as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((src))]))
            });
        }
    }
pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut value: *const c_char,
    ) {
        (*record_0_get_mut())
            .IniPutStringCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastPutSection
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(section).is_null() {
                    section
                } else {
                    c"".as_ptr()
                }))]))
        });
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastPutKey
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(key).is_null() { key } else { c"".as_ptr() }))]))
        });
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastPutValue
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(value).is_null() {
                    value
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) {
        (*record_0_get_mut())
            .IniSaveCalls
            .postfix_inc();
    }
}

impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*record_0_get_mut())
            .MFCDCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastMFCDName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                }))]))
        });
        return ((*SeenBuffStorage_11_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*record_0_get_mut())
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_0_get_mut())
            .VisibleClearCalls
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_0_get_mut())
            .KeyboardClearCalls
            .postfix_inc();
    }
}
impl ThemeClass {
pub unsafe fn Fade_Out(this: *mut Self) {
        (*record_0_get_mut())
            .ThemeFadeCalls
            .postfix_inc();
    }
pub unsafe fn Queue_Song(this: *mut Self, mut theme: i32) {
        (*record_0_get_mut())
            .QueueSongCalls
            .postfix_inc();
        (*record_0_get_mut()).LastSong = theme;
    }
}

pub unsafe fn Set_Logic_Page(mut page: *mut c_void) -> *mut c_void {
    (*record_0_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
    return (*SeenBuff_6_get_mut());
}
pub unsafe fn Fancy_Text_Print(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*record_0_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_0_get_mut()).LastFancyText = text;
    (*record_0_get_mut()).LastFancyX = x;
    (*record_0_get_mut()).LastFancyY = y;
    (*record_0_get_mut()).LastFancyFore = fore;
    (*record_0_get_mut()).LastFancyBack = back;
    (*record_0_get_mut()).LastFancyFlags = flags;
}
pub unsafe fn Dialog_Box(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_0_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_0_get_mut()).LastBoxX = x;
    (*record_0_get_mut()).LastBoxY = y;
    (*record_0_get_mut()).LastBoxW = w;
    (*record_0_get_mut()).LastBoxH = h;
}
pub unsafe fn Draw_Caption(mut text: *const c_char, mut x: i32, mut y: i32, mut w: i32) {
    (*record_0_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (unsafe {
        cnc_sprintf((*record_0_get_mut())
                .LastCaption
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn Load_Title_Page(mut forced: bool) {
    (*record_0_get_mut())
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse() {
    (*record_0_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_0_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_0_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn CNC_MPGSET_Record_Get() -> *mut MpgsetStubRecord {
    return (&raw mut (*record_0_get_mut())
        as *mut MpgsetStubRecord);
}
pub unsafe fn CNC_MPGSET_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_0_get_mut())
            as *mut MpgsetStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MpgsetStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_0_get_mut())
            as *mut MpgsetStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*AllSurfaces_9_get_mut())
            as *mut AllSurfacesClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<AllSurfacesClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*AllSurfaces_9_get_mut())
            as *mut AllSurfacesClass) as *mut c_void)
    };
}
pub unsafe fn CNC_MPGSET_IniLoad_Set(mut result: i32) {
    (*record_0_get_mut()).IniLoadResult = result;
}
pub unsafe fn CNC_MPGSET_IniDevice_Set(mut value: *const c_char) {
    (*record_0_get_mut()).IniDeviceValue[(0) as usize] =
        ('\0' as c_char);
    if !(value).is_null() {
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .IniDeviceValue
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((value))]))
        });
    }
}
pub unsafe fn CNC_MPGSET_Input_Set(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*record_0_get_mut()).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*record_0_get_mut()).InputSeqLen))
        {
            (*record_0_get_mut()).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MPGSET_Input_Clear() {
    (*record_0_get_mut()).InputSeqLen = 0;
    (*record_0_get_mut()).InputPos = 0;
}
pub unsafe fn CNC_MPGSET_Surfaces_Set(mut value: i32) {
    (*AllSurfaces_9_get_mut()).SurfacesRestored =
        ((value) != (0));
}
#[repr(C)]
#[derive(Clone)]
pub struct MPGSettings {
    pub mDeviceName: *mut c_char,
}
impl MPGSettings {
pub unsafe fn construct_1(this: *mut Self, mut deviceName: *const c_char) {
        (&raw mut (*this).mDeviceName).write(std::ptr::null_mut());
        (unsafe { MPGSettings::SetDeviceName(this, deviceName) });
    }
pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).mDeviceName).write(std::ptr::null_mut());
        let mut ini: INIClass = <INIClass>::default();
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        let mut device: *mut c_char = std::ptr::null_mut();
        buffer[(0) as usize] = ('\0' as c_char);
        if (unsafe { INIClass::Load(&raw mut ini, file) }) {
            (unsafe {
                let _buffer: *mut c_char = buffer.as_mut_ptr();
                let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
                INIClass::Get_String(
                    &raw mut ini,
                    c"MovieSettings".as_ptr(),
                    c"Device".as_ptr(),
                    c"Default".as_ptr(),
                    _buffer,
                    _size,
                )
            });
        }
        if ((cnc_strlen((buffer.as_mut_ptr()).cast_const())) != (0_usize))
            && ((unsafe { stricmp((buffer.as_mut_ptr()).cast_const(), c"Default".as_ptr()) })
                != (0))
        {}
        (unsafe { MPGSettings::SetDeviceName(this, (device).cast_const()) });
    }
pub unsafe fn GetDeviceName(this: *const Self) -> *const c_char {
        return ((*this).mDeviceName).cast_const();
    }
pub unsafe fn SetDeviceName(this: *mut Self, mut deviceName: *const c_char) {
        if !((*this).mDeviceName).is_null() {
            cnc_free(((*this).mDeviceName as *mut c_void));
        }
        (*this).mDeviceName = std::ptr::null_mut();
        if !(deviceName).is_null() {
            (*this).mDeviceName = cnc_strdup(deviceName);
        }
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut ini: INIClass = <INIClass>::default();
        if (unsafe { INIClass::Load(&raw mut ini, file) }) {
            let mut device: *const c_char =
                (unsafe { MPGSettings::GetDeviceName((this).cast_const()) });
            if !(device).is_null() {
                (unsafe {
                    INIClass::Put_String(
                        &raw mut ini,
                        c"MovieSettings".as_ptr(),
                        c"Device".as_ptr(),
                        device,
                    )
                });
            } else {
                (unsafe {
                    INIClass::Put_String(
                        &raw mut ini,
                        c"MovieSettings".as_ptr(),
                        c"Device".as_ptr(),
                        c"Default".as_ptr(),
                    )
                });
            }
            (unsafe { INIClass::Save(&raw mut ini, file) });
            return true;
        }
        return false;
    }
pub unsafe fn Dialog(this: *mut Self) {
        let mut d_dialog_w: i32 = ((200) * (2));
        let mut d_dialog_h: i32 = ((100) * (2));
        let mut d_dialog_x: i32 = ((((320) * (2)) - (d_dialog_w)) / (2));
        let mut d_dialog_y: i32 = ((70) * (2));
        let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
        let mut d_txt6_h: i32 = ((7) * (2));
        let mut d_margin: i32 = ((7) * (2));
        let mut d_okay_w: i32 = ((40) * (2));
        let mut d_okay_h: i32 = ((9) * (2));
        let mut d_okay_x: i32 = (((d_dialog_x) + (d_margin)) + (20));
        let mut d_okay_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_okay_h) + (20)));
        let mut d_test_w: i32 = ((40) * (2));
        let mut d_test_h: i32 = ((9) * (2));
        let mut d_test_x: i32 = ((d_dialog_cx) - ((d_test_w) / (2)));
        let mut d_test_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_test_h) + (20)));
        let mut d_cancel_w: i32 = ((40) * (2));
        let mut d_cancel_h: i32 = ((9) * (2));
        let mut d_cancel_x: i32 =
            (((d_dialog_x) + (d_dialog_w)) - (((d_cancel_w) + (d_margin)) + (20)));
        let mut d_cancel_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_cancel_h) + (20)));
        let mut d_method_w: i32 = ((165) * (2));
        let mut d_method_h: i32 = ((50) * (2));
        let mut d_method_x: i32 = ((d_dialog_cx) - ((d_method_w) / (2)));
        let mut d_method_y: i32 = ((d_dialog_y) + (40));
        let mut num_of_buttons: i32 = (anon_27_NUM_OF_BUTTONS as i32);
        let mut input: i32 = 0_i32;
        let mut process: bool = false;
        let mut display: RedrawType = 0_u32;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 4] = [std::ptr::null_mut(); 4];
        let mut i: i32 = 0_i32;
        let mut origDevice: *mut c_char = std::ptr::null_mut();
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        let mut okaybtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okaybtn, 
                (anon_27_BUTTON_OKAY as i32),
                100,
                4,
                d_okay_x,
                d_okay_y,
                d_okay_w,
                d_okay_h
            );
        let mut testbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut testbtn, 
                (anon_27_BUTTON_TEST as i32),
                c"Test".as_ptr(),
                4,
                d_test_x,
                d_test_y,
                d_test_w,
                d_test_h
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_27_BUTTON_CANCEL as i32),
                101,
                4,
                d_cancel_x,
                d_cancel_y,
                d_cancel_w,
                d_cancel_h
            );
        let mut method: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut method, 
                (anon_27_BUTTON_METHOD as i32),
                d_method_x,
                d_method_y,
                d_method_w,
                d_method_h,
                2,
                (unsafe { MFCD::Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_6_get_mut()))
        });
        commands = (&raw mut okaybtn as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut testbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut method as *mut GadgetClass, &mut (*commands)) });
        curbutton = 0;
        buttons[(0) as usize] = (&mut okaybtn as *mut TextButtonClass);
        buttons[(1) as usize] = (&mut testbtn as *mut TextButtonClass);
        buttons[(2) as usize] = (&mut cancelbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Turn_On(buttons[(curbutton) as usize] as *mut GadgetClass) });
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*Keyboard_7_get_mut())),
            )
        });
        (unsafe {
            Fancy_Text_Print(
                102,
                0,
                0,
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                0,
                ((1) | (2)),
            )
        });
        (unsafe { ListClass::Add_Item(&raw mut method, c"DirectX Media (Default)".as_ptr()) });
        (unsafe { ListClass::Set_Selected_Index(&raw mut method, 0) });
        if !(unsafe { MPGSettings::GetDeviceName((this).cast_const()) }).is_null() {
            origDevice = cnc_strdup(
                (unsafe { MPGSettings::GetDeviceName((this).cast_const()) }),
            );
        }
        display = RedrawType_REDRAW_ALL;
        process = true;
        pressed = false;
        'loop_: while process {
            if (*AllSurfaces_9_get_mut()).SurfacesRestored {
                (*AllSurfaces_9_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe { Load_Title_Page(true) });
                    (unsafe {
                        PaletteClass::Set(
                            &raw mut (*CCPalette_4_get_mut()),
                        )
                    });
                    (unsafe { Dialog_Box(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                    (unsafe {
                        Draw_Caption(
                            c"Movie Settings".as_ptr(),
                            d_dialog_x,
                            d_dialog_y,
                            d_dialog_w,
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_27_BUTTON_OKAY as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_OKAY as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_27_BUTTON_TEST as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_TEST as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_27_BUTTON_CANCEL as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_CANCEL as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == 38 => {
                        (unsafe {
                            GadgetClass::Turn_Off(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        curbutton.postfix_dec();
                        if ((curbutton) < (0)) {
                            curbutton = ((num_of_buttons) - (1));
                        }
                        (unsafe {
                            GadgetClass::Turn_On(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        break 'switch;
                    }
                    __v if __v == 40 => {
                        (unsafe {
                            GadgetClass::Turn_Off(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        curbutton.postfix_inc();
                        if ((curbutton) > ((num_of_buttons) - (1))) {
                            curbutton = 0;
                        }
                        (unsafe {
                            GadgetClass::Turn_On(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass)
                        });
                        break 'switch;
                    }
                    __v if __v == 13 => {
                        selection = ((curbutton) + (anon_27_BUTTON_OKAY as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                (unsafe { GadgetClass::Turn_Off(buttons[(curbutton) as usize] as *mut GadgetClass) });
                (unsafe { GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass) });
                curbutton = ((selection) - (anon_27_BUTTON_OKAY as i32));
                (unsafe { GadgetClass::Turn_On(buttons[(curbutton) as usize] as *mut GadgetClass) });
                (*buttons[(curbutton) as usize]).IsPressed = true;
                (unsafe { GadgetClass::Draw_Me(buttons[(curbutton) as usize] as *mut GadgetClass, true) });
                'switch: {
                    match { selection } {
                        __v if __v == ((anon_27_BUTTON_TEST) as i32) => {
                            (*buttons[(curbutton) as usize]).IsPressed = false;
                            if ((unsafe { ListClass::Current_Index(&raw mut method) }) == (0)) {
                                (unsafe { MPGSettings::SetDeviceName(this, std::ptr::null()) });
                            } else {
                                i = (unsafe { ListClass::Current_Index(&raw mut method) });
                            }
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*Theme_8_get_mut()),
                                )
                            });
                            (unsafe { Hide_Mouse() });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*VisiblePage_5_get_mut()),
                                )
                            });
                            (unsafe {
                                KeyboardClass::Clear(
                                    &raw mut (*(*Keyboard_7_get_mut())),
                                )
                            });
                            (unsafe { Show_Mouse() });
                            (unsafe {
                                ThemeClass::Queue_Song(
                                    &raw mut (*Theme_8_get_mut()),
                                    1,
                                )
                            });
                            display = RedrawType_REDRAW_ALL;
                            (unsafe {
                                GadgetClass::Turn_Off(buttons[(curbutton) as usize] as *mut GadgetClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(buttons[(curbutton) as usize] as *mut GadgetClass,
                                )
                            });
                            (unsafe { GadgetClass::Turn_On(buttons[(0) as usize] as *mut GadgetClass) });
                            curbutton = 0;
                            break 'switch;
                        }
                        __v if __v == ((anon_27_BUTTON_OKAY) as i32) => {
                            process = false;
                            if ((unsafe { ListClass::Current_Index(&raw mut method) }) == (0)) {
                                (unsafe { MPGSettings::SetDeviceName(this, std::ptr::null()) });
                            } else {
                                i = (unsafe { ListClass::Current_Index(&raw mut method) });
                            }
                            {
                                let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut file, c"REDALERT.INI".as_ptr());
                                (unsafe { MPGSettings::Save(this, &raw mut file as *mut FileClass) });
                            }
                            break 'switch;
                        }
                        __v if __v == ((anon_27_BUTTON_CANCEL) as i32) => {
                            process = false;
                            (unsafe {
                                MPGSettings::SetDeviceName(this, (origDevice).cast_const())
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
        if !(origDevice).is_null() {
            cnc_free((origDevice as *mut c_void));
        }
    }
}

pub type anon_27 = u32;
pub const anon_27_BUTTON_OKAY: anon_27 = 100;
pub const anon_27_BUTTON_TEST: anon_27 = 101;
pub const anon_27_BUTTON_CANCEL: anon_27 = 102;
pub const anon_27_BUTTON_METHOD: anon_27 = 103;
pub const anon_27_NUM_OF_BUTTONS: anon_27 = 4;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
pub unsafe fn __cpp2rust_init_globals() {
    *record_0_get();
    *KeyboardInstance_10_get();
    *SeenBuffStorage_11_get();
    *CCPalette_4_get();
    *VisiblePage_5_get();
    *SeenBuff_6_get();
    *Keyboard_7_get();
    *Theme_8_get();
    *AllSurfaces_9_get();
}
