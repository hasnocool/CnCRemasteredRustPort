use std::ffi::{c_char, c_void};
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
pub unsafe fn MAX_0(mut a: u16, mut b: u16) -> u16 {
    return if ((b as i32) > (a as i32)) { b } else { a };
}
pub type anon_1 = u32;
pub const anon_1_WINDOWX: anon_1 = 0;
pub const anon_1_WINDOWY: anon_1 = 1;
pub const anon_1_WINDOWWIDTH: anon_1 = 2;
pub const anon_1_WINDOWHEIGHT: anon_1 = 3;
pub const anon_1_WINDOWFCOL: anon_1 = 4;
pub const anon_1_WINDOWBCOL: anon_1 = 5;
pub const anon_1_WINDOWCURSORX: anon_1 = 6;
pub const anon_1_WINDOWCURSORY: anon_1 = 7;
pub const anon_1_WINDOWMAX: anon_1 = 8;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub StubId: i32,
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_2_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_2_SyncCell<T> {}
unsafe impl<T> Send for WindowList_2_SyncCell<T> {}

unsafe fn __static_init_WindowList_2() -> WindowList_2_SyncCell<[[i32; 9]; 16]> {
    WindowList_2_SyncCell(unsafe {  [[0_i32; 9]; 16]
    })
}

/// The static, initialised exactly once.
pub static WindowList_2: std::sync::OnceLock<WindowList_2_SyncCell<[[i32; 9]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_2_get() -> &'static [[i32; 9]; 16] {
    &WindowList_2.get_or_init(|| unsafe { __static_init_WindowList_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_2_get_mut() -> &'static mut [[i32; 9]; 16] {
    let cell = WindowList_2.get_or_init(|| unsafe { __static_init_WindowList_2() });
    &mut (*(cell as *const WindowList_2_SyncCell<[[i32; 9]; 16]> as *mut WindowList_2_SyncCell<[[i32; 9]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidth_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidth_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidth_3_SyncCell<T> {}
unsafe impl<T> Send for FontWidth_3_SyncCell<T> {}

unsafe fn __static_init_FontWidth_3() -> FontWidth_3_SyncCell<c_char> {
    FontWidth_3_SyncCell(unsafe {  (8 as c_char)
    })
}

/// The static, initialised exactly once.
pub static FontWidth_3: std::sync::OnceLock<FontWidth_3_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_3_get() -> &'static c_char {
    &FontWidth_3.get_or_init(|| unsafe { __static_init_FontWidth_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_3_get_mut() -> &'static mut c_char {
    let cell = FontWidth_3.get_or_init(|| unsafe { __static_init_FontWidth_3() });
    &mut (*(cell as *const FontWidth_3_SyncCell<c_char> as *mut FontWidth_3_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_4_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_4_SyncCell<T> {}

unsafe fn __static_init_FontHeight_4() -> FontHeight_4_SyncCell<c_char> {
    FontHeight_4_SyncCell(unsafe {  (8 as c_char)
    })
}

/// The static, initialised exactly once.
pub static FontHeight_4: std::sync::OnceLock<FontHeight_4_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get() -> &'static c_char {
    &FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get_mut() -> &'static mut c_char {
    let cell = FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() });
    &mut (*(cell as *const FontHeight_4_SyncCell<c_char> as *mut FontHeight_4_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_5_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_5_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_5() -> FontXSpacing_5_SyncCell<i32> {
    FontXSpacing_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_5: std::sync::OnceLock<FontXSpacing_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_5_get() -> &'static i32 {
    &FontXSpacing_5.get_or_init(|| unsafe { __static_init_FontXSpacing_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_5_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_5.get_or_init(|| unsafe { __static_init_FontXSpacing_5() });
    &mut (*(cell as *const FontXSpacing_5_SyncCell<i32> as *mut FontXSpacing_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_6_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_6_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_6_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_6() -> FontYSpacing_6_SyncCell<i32> {
    FontYSpacing_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_6: std::sync::OnceLock<FontYSpacing_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_6_get() -> &'static i32 {
    &FontYSpacing_6.get_or_init(|| unsafe { __static_init_FontYSpacing_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_6_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_6.get_or_init(|| unsafe { __static_init_FontYSpacing_6() });
    &mut (*(cell as *const FontYSpacing_6_SyncCell<i32> as *mut FontYSpacing_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidthBlockPtr_7_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidthBlockPtr_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidthBlockPtr_7_SyncCell<T> {}
unsafe impl<T> Send for FontWidthBlockPtr_7_SyncCell<T> {}

unsafe fn __static_init_FontWidthBlockPtr_7() -> FontWidthBlockPtr_7_SyncCell<*mut c_char> {
    FontWidthBlockPtr_7_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static FontWidthBlockPtr_7: std::sync::OnceLock<FontWidthBlockPtr_7_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_7_get() -> &'static *mut c_char {
    &FontWidthBlockPtr_7.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_7_get_mut() -> &'static mut *mut c_char {
    let cell = FontWidthBlockPtr_7.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_7() });
    &mut (*(cell as *const FontWidthBlockPtr_7_SyncCell<*mut c_char> as *mut FontWidthBlockPtr_7_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Common_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Common_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Common_8_SyncCell<T> {}
unsafe impl<T> Send for Common_8_SyncCell<T> {}

unsafe fn __static_init_Common_8() -> Common_8_SyncCell<[c_char; 16]> {
    Common_8_SyncCell(unsafe {
        [
            (' ' as c_char),
            ('e' as c_char),
            ('t' as c_char),
            ('a' as c_char),
            ('i' as c_char),
            ('n' as c_char),
            ('o' as c_char),
            ('s' as c_char),
            ('r' as c_char),
            ('l' as c_char),
            ('h' as c_char),
            ('c' as c_char),
            ('d' as c_char),
            ('u' as c_char),
            ('p' as c_char),
            ('m' as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static Common_8: std::sync::OnceLock<Common_8_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Common_8_get() -> &'static [c_char; 16] {
    &Common_8.get_or_init(|| unsafe { __static_init_Common_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Common_8_get_mut() -> &'static mut [c_char; 16] {
    let cell = Common_8.get_or_init(|| unsafe { __static_init_Common_8() });
    &mut (*(cell as *const Common_8_SyncCell<[c_char; 16]> as *mut Common_8_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Dipthong_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Dipthong_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Dipthong_9_SyncCell<T> {}
unsafe impl<T> Send for Dipthong_9_SyncCell<T> {}

unsafe fn __static_init_Dipthong_9() -> Dipthong_9_SyncCell<[[c_char; 8]; 16]> {
    Dipthong_9_SyncCell(unsafe {
        [
            [
                ('t' as c_char),
                ('a' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
                (' ' as c_char),
                ('w' as c_char),
                ('b' as c_char),
            ],
            [
                (' ' as c_char),
                ('r' as c_char),
                ('n' as c_char),
                ('s' as c_char),
                ('d' as c_char),
                ('a' as c_char),
                ('l' as c_char),
                ('m' as c_char),
            ],
            [
                ('h' as c_char),
                (' ' as c_char),
                ('i' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('s' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('c' as c_char),
                (' ' as c_char),
                ('s' as c_char),
                ('y' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('t' as c_char),
                ('c' as c_char),
                ('l' as c_char),
                ('o' as c_char),
                ('e' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('d' as c_char),
                ('t' as c_char),
                ('g' as c_char),
                ('e' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                (' ' as c_char),
                ('u' as c_char),
                ('f' as c_char),
                ('m' as c_char),
                ('s' as c_char),
                ('w' as c_char),
            ],
            [
                (' ' as c_char),
                ('t' as c_char),
                ('e' as c_char),
                ('p' as c_char),
                ('.' as c_char),
                ('i' as c_char),
                ('c' as c_char),
                ('a' as c_char),
            ],
            [
                ('e' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                ('d' as c_char),
                ('u' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('y' as c_char),
                ('o' as c_char),
                ('d' as c_char),
            ],
            [
                ('e' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('t' as c_char),
                ('r' as c_char),
                ('u' as c_char),
            ],
            [
                ('e' as c_char),
                ('t' as c_char),
                ('o' as c_char),
                ('a' as c_char),
                ('k' as c_char),
                ('h' as c_char),
                ('l' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('u' as c_char),
                (',' as c_char),
                ('.' as c_char),
                ('o' as c_char),
                ('a' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('r' as c_char),
                ('c' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('i' as c_char),
            ],
            [
                ('l' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('t' as c_char),
                ('p' as c_char),
            ],
            [
                ('e' as c_char),
                ('a' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('p' as c_char),
                (' ' as c_char),
                ('b' as c_char),
                ('m' as c_char),
            ],
        ]

    })
}

/// The static, initialised exactly once.
pub static Dipthong_9: std::sync::OnceLock<Dipthong_9_SyncCell<[[c_char; 8]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_9_get() -> &'static [[c_char; 8]; 16] {
    &Dipthong_9.get_or_init(|| unsafe { __static_init_Dipthong_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_9_get_mut() -> &'static mut [[c_char; 8]; 16] {
    let cell = Dipthong_9.get_or_init(|| unsafe { __static_init_Dipthong_9() });
    &mut (*(cell as *const Dipthong_9_SyncCell<[[c_char; 8]; 16]> as *mut Dipthong_9_SyncCell<[[c_char; 8]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_10_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_10_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_10_SyncCell<T> {}

unsafe fn __static_init_LogicPage_10() -> LogicPage_10_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_10_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LogicPage_10: std::sync::OnceLock<LogicPage_10_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_10_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_10.get_or_init(|| unsafe { __static_init_LogicPage_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_10_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_10.get_or_init(|| unsafe { __static_init_LogicPage_10() });
    &mut (*(cell as *const LogicPage_10_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_10_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintCalls_26_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintCalls_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintCalls_26_SyncCell<T> {}
unsafe impl<T> Send for PrintCalls_26_SyncCell<T> {}

unsafe fn __static_init_PrintCalls_26() -> PrintCalls_26_SyncCell<i32> {
    PrintCalls_26_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PrintCalls_26: std::sync::OnceLock<PrintCalls_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintCalls_26_get() -> &'static i32 {
    &PrintCalls_26.get_or_init(|| unsafe { __static_init_PrintCalls_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintCalls_26_get_mut() -> &'static mut i32 {
    let cell = PrintCalls_26.get_or_init(|| unsafe { __static_init_PrintCalls_26() });
    &mut (*(cell as *const PrintCalls_26_SyncCell<i32> as *mut PrintCalls_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintText_27_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintText_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintText_27_SyncCell<T> {}
unsafe impl<T> Send for PrintText_27_SyncCell<T> {}

unsafe fn __static_init_PrintText_27() -> PrintText_27_SyncCell<[c_char; 512]> {
    PrintText_27_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static PrintText_27: std::sync::OnceLock<PrintText_27_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintText_27_get() -> &'static [c_char; 512] {
    &PrintText_27.get_or_init(|| unsafe { __static_init_PrintText_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintText_27_get_mut() -> &'static mut [c_char; 512] {
    let cell = PrintText_27.get_or_init(|| unsafe { __static_init_PrintText_27() });
    &mut (*(cell as *const PrintText_27_SyncCell<[c_char; 512]> as *mut PrintText_27_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintX_28_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintX_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintX_28_SyncCell<T> {}
unsafe impl<T> Send for PrintX_28_SyncCell<T> {}

unsafe fn __static_init_PrintX_28() -> PrintX_28_SyncCell<i32> {
    PrintX_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PrintX_28: std::sync::OnceLock<PrintX_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintX_28_get() -> &'static i32 {
    &PrintX_28.get_or_init(|| unsafe { __static_init_PrintX_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintX_28_get_mut() -> &'static mut i32 {
    let cell = PrintX_28.get_or_init(|| unsafe { __static_init_PrintX_28() });
    &mut (*(cell as *const PrintX_28_SyncCell<i32> as *mut PrintX_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintY_29_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintY_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintY_29_SyncCell<T> {}
unsafe impl<T> Send for PrintY_29_SyncCell<T> {}

unsafe fn __static_init_PrintY_29() -> PrintY_29_SyncCell<i32> {
    PrintY_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PrintY_29: std::sync::OnceLock<PrintY_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintY_29_get() -> &'static i32 {
    &PrintY_29.get_or_init(|| unsafe { __static_init_PrintY_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintY_29_get_mut() -> &'static mut i32 {
    let cell = PrintY_29.get_or_init(|| unsafe { __static_init_PrintY_29() });
    &mut (*(cell as *const PrintY_29_SyncCell<i32> as *mut PrintY_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintF_30_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintF_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintF_30_SyncCell<T> {}
unsafe impl<T> Send for PrintF_30_SyncCell<T> {}

unsafe fn __static_init_PrintF_30() -> PrintF_30_SyncCell<i32> {
    PrintF_30_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PrintF_30: std::sync::OnceLock<PrintF_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintF_30_get() -> &'static i32 {
    &PrintF_30.get_or_init(|| unsafe { __static_init_PrintF_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintF_30_get_mut() -> &'static mut i32 {
    let cell = PrintF_30.get_or_init(|| unsafe { __static_init_PrintF_30() });
    &mut (*(cell as *const PrintF_30_SyncCell<i32> as *mut PrintF_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PrintB_31_SyncCell<T>(T);
impl<T> std::ops::Deref for PrintB_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PrintB_31_SyncCell<T> {}
unsafe impl<T> Send for PrintB_31_SyncCell<T> {}

unsafe fn __static_init_PrintB_31() -> PrintB_31_SyncCell<i32> {
    PrintB_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PrintB_31: std::sync::OnceLock<PrintB_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PrintB_31_get() -> &'static i32 {
    &PrintB_31.get_or_init(|| unsafe { __static_init_PrintB_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PrintB_31_get_mut() -> &'static mut i32 {
    let cell = PrintB_31.get_or_init(|| unsafe { __static_init_PrintB_31() });
    &mut (*(cell as *const PrintB_31_SyncCell<i32> as *mut PrintB_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillCalls_32_SyncCell<T>(T);
impl<T> std::ops::Deref for FillCalls_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillCalls_32_SyncCell<T> {}
unsafe impl<T> Send for FillCalls_32_SyncCell<T> {}

unsafe fn __static_init_FillCalls_32() -> FillCalls_32_SyncCell<i32> {
    FillCalls_32_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillCalls_32: std::sync::OnceLock<FillCalls_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillCalls_32_get() -> &'static i32 {
    &FillCalls_32.get_or_init(|| unsafe { __static_init_FillCalls_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillCalls_32_get_mut() -> &'static mut i32 {
    let cell = FillCalls_32.get_or_init(|| unsafe { __static_init_FillCalls_32() });
    &mut (*(cell as *const FillCalls_32_SyncCell<i32> as *mut FillCalls_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillX1_33_SyncCell<T>(T);
impl<T> std::ops::Deref for FillX1_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillX1_33_SyncCell<T> {}
unsafe impl<T> Send for FillX1_33_SyncCell<T> {}

unsafe fn __static_init_FillX1_33() -> FillX1_33_SyncCell<i32> {
    FillX1_33_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillX1_33: std::sync::OnceLock<FillX1_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillX1_33_get() -> &'static i32 {
    &FillX1_33.get_or_init(|| unsafe { __static_init_FillX1_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillX1_33_get_mut() -> &'static mut i32 {
    let cell = FillX1_33.get_or_init(|| unsafe { __static_init_FillX1_33() });
    &mut (*(cell as *const FillX1_33_SyncCell<i32> as *mut FillX1_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillY1_34_SyncCell<T>(T);
impl<T> std::ops::Deref for FillY1_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillY1_34_SyncCell<T> {}
unsafe impl<T> Send for FillY1_34_SyncCell<T> {}

unsafe fn __static_init_FillY1_34() -> FillY1_34_SyncCell<i32> {
    FillY1_34_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillY1_34: std::sync::OnceLock<FillY1_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillY1_34_get() -> &'static i32 {
    &FillY1_34.get_or_init(|| unsafe { __static_init_FillY1_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillY1_34_get_mut() -> &'static mut i32 {
    let cell = FillY1_34.get_or_init(|| unsafe { __static_init_FillY1_34() });
    &mut (*(cell as *const FillY1_34_SyncCell<i32> as *mut FillY1_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillX2_35_SyncCell<T>(T);
impl<T> std::ops::Deref for FillX2_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillX2_35_SyncCell<T> {}
unsafe impl<T> Send for FillX2_35_SyncCell<T> {}

unsafe fn __static_init_FillX2_35() -> FillX2_35_SyncCell<i32> {
    FillX2_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillX2_35: std::sync::OnceLock<FillX2_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillX2_35_get() -> &'static i32 {
    &FillX2_35.get_or_init(|| unsafe { __static_init_FillX2_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillX2_35_get_mut() -> &'static mut i32 {
    let cell = FillX2_35.get_or_init(|| unsafe { __static_init_FillX2_35() });
    &mut (*(cell as *const FillX2_35_SyncCell<i32> as *mut FillX2_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillY2_36_SyncCell<T>(T);
impl<T> std::ops::Deref for FillY2_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillY2_36_SyncCell<T> {}
unsafe impl<T> Send for FillY2_36_SyncCell<T> {}

unsafe fn __static_init_FillY2_36() -> FillY2_36_SyncCell<i32> {
    FillY2_36_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillY2_36: std::sync::OnceLock<FillY2_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillY2_36_get() -> &'static i32 {
    &FillY2_36.get_or_init(|| unsafe { __static_init_FillY2_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillY2_36_get_mut() -> &'static mut i32 {
    let cell = FillY2_36.get_or_init(|| unsafe { __static_init_FillY2_36() });
    &mut (*(cell as *const FillY2_36_SyncCell<i32> as *mut FillY2_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FillColor_37_SyncCell<T>(T);
impl<T> std::ops::Deref for FillColor_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FillColor_37_SyncCell<T> {}
unsafe impl<T> Send for FillColor_37_SyncCell<T> {}

unsafe fn __static_init_FillColor_37() -> FillColor_37_SyncCell<i32> {
    FillColor_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FillColor_37: std::sync::OnceLock<FillColor_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FillColor_37_get() -> &'static i32 {
    &FillColor_37.get_or_init(|| unsafe { __static_init_FillColor_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FillColor_37_get_mut() -> &'static mut i32 {
    let cell = FillColor_37.get_or_init(|| unsafe { __static_init_FillColor_37() });
    &mut (*(cell as *const FillColor_37_SyncCell<i32> as *mut FillColor_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlitCalls_38_SyncCell<T>(T);
impl<T> std::ops::Deref for BlitCalls_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlitCalls_38_SyncCell<T> {}
unsafe impl<T> Send for BlitCalls_38_SyncCell<T> {}

unsafe fn __static_init_BlitCalls_38() -> BlitCalls_38_SyncCell<i32> {
    BlitCalls_38_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BlitCalls_38: std::sync::OnceLock<BlitCalls_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlitCalls_38_get() -> &'static i32 {
    &BlitCalls_38.get_or_init(|| unsafe { __static_init_BlitCalls_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlitCalls_38_get_mut() -> &'static mut i32 {
    let cell = BlitCalls_38.get_or_init(|| unsafe { __static_init_BlitCalls_38() });
    &mut (*(cell as *const BlitCalls_38_SyncCell<i32> as *mut BlitCalls_38_SyncCell<i32>)).0
}
impl GraphicViewPortClass {
pub unsafe fn Print(
        this: *mut Self,
        mut string: *const c_char,
        mut x_pixel: i32,
        mut y_pixel: i32,
        mut fcolor: i32,
        mut bcolor: i32,
    ) -> u32 {
        (*PrintCalls_26_get_mut()).postfix_inc();
        (unsafe {
            let ___dest: *mut c_char =
                (*PrintText_27_get_mut()).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, string, ___n)
        });
        (*PrintText_27_get_mut())
            [((::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (*PrintX_28_get_mut()) = x_pixel;
        (*PrintY_29_get_mut()) = y_pixel;
        (*PrintF_30_get_mut()) = fcolor;
        (*PrintB_31_get_mut()) = bcolor;
        return ((0) as u32);
    }
pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        (*FillCalls_32_get_mut()).postfix_inc();
        (*FillX1_33_get_mut()) = sx;
        (*FillY1_34_get_mut()) = sy;
        (*FillX2_35_get_mut()) = dx;
        (*FillY2_36_get_mut()) = dy;
        (*FillColor_37_get_mut()) = (color as i32);
    }
pub unsafe fn Blit(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut x_pixel: i32,
        mut y_pixel: i32,
        mut dx_pixel: i32,
        mut dy_pixel: i32,
        mut pixel_width: i32,
        mut pixel_height: i32,
    ) -> i32 {
        (*BlitCalls_38_get_mut()).postfix_inc();
        return (0);
    }
}

pub unsafe fn Char_Pixel_Width(mut chr: c_char) -> i32 {
    let mut width: i32 = 0_i32;
    width = ((((*((*FontWidthBlockPtr_7_get_mut())
        .offset(((chr as u8) as i32) as isize))) as u8) as i32)
        + (*FontXSpacing_5_get_mut()));
    return (width);
}
pub unsafe fn String_Pixel_Width(mut string: *const c_char) -> u32 {
    let mut width: u16 = 0_u16;
    let mut largest: u16 = 0_u16;
    if !(!(string).is_null()) {
        return ((0) as u32);
    }
    width = 0_u16;
    'loop_: while ((*string) != 0) {
        if (((*string) as i32) == (('\r' as c_char) as i32)) {
            string.postfix_inc();
            largest = (unsafe { MAX_0(largest, width) });
            width = 0_u16;
        } else {
            width =
                ((width as i32) + (unsafe { Char_Pixel_Width((*string.postfix_inc())) })) as u16;
        }
    }
    largest = (unsafe { MAX_0(largest, width) });
    return ((largest) as u32);
}
pub unsafe fn CNC_WINDOWS_W32_TD_Reset() {
    {
        let mut byte_0 = ((*WindowList_2_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 9]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_2_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*FontWidthBlockPtr_7_get_mut()) = std::ptr::null_mut();
    (*FontXSpacing_5_get_mut()) = 0;
    (*FontYSpacing_6_get_mut()) = 0;
    (*FontWidth_3_get_mut()) = (8 as c_char);
    (*FontHeight_4_get_mut()) = (8 as c_char);
    (*LogicPage_10_get_mut()) = std::ptr::null_mut();
    (*PrintCalls_26_get_mut()) = 0;
    (*PrintText_27_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*PrintX_28_get_mut()) = {
        (*PrintY_29_get_mut()) = {
            (*PrintF_30_get_mut()) = {
                (*PrintB_31_get_mut()) = 0;
                (*PrintB_31_get_mut())
            };
            (*PrintF_30_get_mut())
        };
        (*PrintY_29_get_mut())
    };
    (*FillCalls_32_get_mut()) = 0;
    (*FillX1_33_get_mut()) = {
        (*FillY1_34_get_mut()) = {
            (*FillX2_35_get_mut()) = {
                (*FillY2_36_get_mut()) = {
                    (*FillColor_37_get_mut()) = 0;
                    (*FillColor_37_get_mut())
                };
                (*FillY2_36_get_mut())
            };
            (*FillX2_35_get_mut())
        };
        (*FillY1_34_get_mut())
    };
    (*BlitCalls_38_get_mut()) = 0;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetWidthBlock(mut ptr: *mut c_void) {
    (*FontWidthBlockPtr_7_get_mut()) =
        (ptr as *mut c_char);
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetFontXSpacing(mut value: i32) {
    (*FontXSpacing_5_get_mut()) = value;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetFontYSpacing(mut value: i32) {
    (*FontYSpacing_6_get_mut()) = value;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetLogicPage(mut ptr: *mut c_void) {
    (*LogicPage_10_get_mut()) =
        (ptr as *mut GraphicViewPortClass);
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintCalls() -> i32 {
    return (*PrintCalls_26_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastText(mut buf: *mut c_char, mut cap: i32) {
    (unsafe {
        cnc_strncpy(
            buf,
            ((*PrintText_27_get_mut()).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as c_char);
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastX() -> i32 {
    return (*PrintX_28_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastY() -> i32 {
    return (*PrintY_29_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastF() -> i32 {
    return (*PrintF_30_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastB() -> i32 {
    return (*PrintB_31_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillCalls() -> i32 {
    return (*FillCalls_32_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastX1() -> i32 {
    return (*FillX1_33_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastY1() -> i32 {
    return (*FillY1_34_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastX2() -> i32 {
    return (*FillX2_35_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastY2() -> i32 {
    return (*FillY2_36_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastColor() -> i32 {
    return (*FillColor_37_get_mut());
}
pub unsafe fn CNC_WINDOWS_W32_TD_BlitCalls() -> i32 {
    return (*BlitCalls_38_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn MAX_60(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
pub unsafe fn MIN_61(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScrollCounter_62_SyncCell<T>(T);
impl<T> std::ops::Deref for ScrollCounter_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScrollCounter_62_SyncCell<T> {}
unsafe impl<T> Send for ScrollCounter_62_SyncCell<T> {}

unsafe fn __static_init_ScrollCounter_62() -> ScrollCounter_62_SyncCell<i32> {
    ScrollCounter_62_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScrollCounter_62: std::sync::OnceLock<ScrollCounter_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScrollCounter_62_get() -> &'static i32 {
    &ScrollCounter_62.get_or_init(|| unsafe { __static_init_ScrollCounter_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScrollCounter_62_get_mut() -> &'static mut i32 {
    let cell = ScrollCounter_62.get_or_init(|| unsafe { __static_init_ScrollCounter_62() });
    &mut (*(cell as *const ScrollCounter_62_SyncCell<i32> as *mut ScrollCounter_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Line_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Line_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Line_63_SyncCell<T> {}
unsafe impl<T> Send for Line_63_SyncCell<T> {}

unsafe fn __static_init_Line_63() -> Line_63_SyncCell<[c_char; 84]> {
    Line_63_SyncCell(unsafe {  [(0 as c_char); 84]
    })
}

/// The static, initialised exactly once.
pub static Line_63: std::sync::OnceLock<Line_63_SyncCell<[c_char; 84]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Line_63_get() -> &'static [c_char; 84] {
    &Line_63.get_or_init(|| unsafe { __static_init_Line_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Line_63_get_mut() -> &'static mut [c_char; 84] {
    let cell = Line_63.get_or_init(|| unsafe { __static_init_Line_63() });
    &mut (*(cell as *const Line_63_SyncCell<[c_char; 84]> as *mut Line_63_SyncCell<[c_char; 84]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pos_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Pos_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pos_64_SyncCell<T> {}
unsafe impl<T> Send for Pos_64_SyncCell<T> {}

unsafe fn __static_init_Pos_64() -> Pos_64_SyncCell<i32> {
    Pos_64_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static Pos_64: std::sync::OnceLock<Pos_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pos_64_get() -> &'static i32 {
    &Pos_64.get_or_init(|| unsafe { __static_init_Pos_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pos_64_get_mut() -> &'static mut i32 {
    let cell = Pos_64.get_or_init(|| unsafe { __static_init_Pos_64() });
    &mut (*(cell as *const Pos_64_SyncCell<i32> as *mut Pos_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PPos_65_SyncCell<T>(T);
impl<T> std::ops::Deref for PPos_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PPos_65_SyncCell<T> {}
unsafe impl<T> Send for PPos_65_SyncCell<T> {}

unsafe fn __static_init_PPos_65() -> PPos_65_SyncCell<i32> {
    PPos_65_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static PPos_65: std::sync::OnceLock<PPos_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PPos_65_get() -> &'static i32 {
    &PPos_65.get_or_init(|| unsafe { __static_init_PPos_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PPos_65_get_mut() -> &'static mut i32 {
    let cell = PPos_65.get_or_init(|| unsafe { __static_init_PPos_65() });
    &mut (*(cell as *const PPos_65_SyncCell<i32> as *mut PPos_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WPos_66_SyncCell<T>(T);
impl<T> std::ops::Deref for WPos_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WPos_66_SyncCell<T> {}
unsafe impl<T> Send for WPos_66_SyncCell<T> {}

unsafe fn __static_init_WPos_66() -> WPos_66_SyncCell<i32> {
    WPos_66_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static WPos_66: std::sync::OnceLock<WPos_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WPos_66_get() -> &'static i32 {
    &WPos_66.get_or_init(|| unsafe { __static_init_WPos_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WPos_66_get_mut() -> &'static mut i32 {
    let cell = WPos_66.get_or_init(|| unsafe { __static_init_WPos_66() });
    &mut (*(cell as *const WPos_66_SyncCell<i32> as *mut WPos_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainSource_67_SyncCell<T>(T);
impl<T> std::ops::Deref for MainSource_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainSource_67_SyncCell<T> {}
unsafe impl<T> Send for MainSource_67_SyncCell<T> {}

unsafe fn __static_init_MainSource_67() -> MainSource_67_SyncCell<*mut c_char> {
    MainSource_67_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainSource_67: std::sync::OnceLock<MainSource_67_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainSource_67_get() -> &'static *mut c_char {
    &MainSource_67.get_or_init(|| unsafe { __static_init_MainSource_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainSource_67_get_mut() -> &'static mut *mut c_char {
    let cell = MainSource_67.get_or_init(|| unsafe { __static_init_MainSource_67() });
    &mut (*(cell as *const MainSource_67_SyncCell<*mut c_char> as *mut MainSource_67_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AltSource_68_SyncCell<T>(T);
impl<T> std::ops::Deref for AltSource_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AltSource_68_SyncCell<T> {}
unsafe impl<T> Send for AltSource_68_SyncCell<T> {}

unsafe fn __static_init_AltSource_68() -> AltSource_68_SyncCell<*mut c_char> {
    AltSource_68_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static AltSource_68: std::sync::OnceLock<AltSource_68_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AltSource_68_get() -> &'static *mut c_char {
    &AltSource_68.get_or_init(|| unsafe { __static_init_AltSource_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AltSource_68_get_mut() -> &'static mut *mut c_char {
    let cell = AltSource_68.get_or_init(|| unsafe { __static_init_AltSource_68() });
    &mut (*(cell as *const AltSource_68_SyncCell<*mut c_char> as *mut AltSource_68_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Char_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Char_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Char_69_SyncCell<T> {}
unsafe impl<T> Send for Char_69_SyncCell<T> {}

unsafe fn __static_init_Char_69() -> Char_69_SyncCell<[c_char; 2]> {
    Char_69_SyncCell(unsafe {  [(0 as c_char); 2]
    })
}

/// The static, initialised exactly once.
pub static Char_69: std::sync::OnceLock<Char_69_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Char_69_get() -> &'static [c_char; 2] {
    &Char_69.get_or_init(|| unsafe { __static_init_Char_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Char_69_get_mut() -> &'static mut [c_char; 2] {
    let cell = Char_69.get_or_init(|| unsafe { __static_init_Char_69() });
    &mut (*(cell as *const Char_69_SyncCell<[c_char; 2]> as *mut Char_69_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stack_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Stack_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stack_70_SyncCell<T> {}
unsafe impl<T> Send for Stack_70_SyncCell<T> {}

unsafe fn __static_init_Stack_70() -> Stack_70_SyncCell<c_char> {
    Stack_70_SyncCell(unsafe {  (0 as c_char)
    })
}

/// The static, initialised exactly once.
pub static Stack_70: std::sync::OnceLock<Stack_70_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stack_70_get() -> &'static c_char {
    &Stack_70.get_or_init(|| unsafe { __static_init_Stack_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stack_70_get_mut() -> &'static mut c_char {
    let cell = Stack_70.get_or_init(|| unsafe { __static_init_Stack_70() });
    &mut (*(cell as *const Stack_70_SyncCell<c_char> as *mut Stack_70_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WordWrapFlag_71_SyncCell<T>(T);
impl<T> std::ops::Deref for WordWrapFlag_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WordWrapFlag_71_SyncCell<T> {}
unsafe impl<T> Send for WordWrapFlag_71_SyncCell<T> {}

unsafe fn __static_init_WordWrapFlag_71() -> WordWrapFlag_71_SyncCell<c_char> {
    WordWrapFlag_71_SyncCell(unsafe {  (0 as c_char)
    })
}

/// The static, initialised exactly once.
pub static WordWrapFlag_71: std::sync::OnceLock<WordWrapFlag_71_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WordWrapFlag_71_get() -> &'static c_char {
    &WordWrapFlag_71.get_or_init(|| unsafe { __static_init_WordWrapFlag_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WordWrapFlag_71_get_mut() -> &'static mut c_char {
    let cell = WordWrapFlag_71.get_or_init(|| unsafe { __static_init_WordWrapFlag_71() });
    &mut (*(cell as *const WordWrapFlag_71_SyncCell<c_char> as *mut WordWrapFlag_71_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoreSpace_72_SyncCell<T>(T);
impl<T> std::ops::Deref for MoreSpace_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoreSpace_72_SyncCell<T> {}
unsafe impl<T> Send for MoreSpace_72_SyncCell<T> {}

unsafe fn __static_init_MoreSpace_72() -> MoreSpace_72_SyncCell<i32> {
    MoreSpace_72_SyncCell(unsafe {  7
    })
}

/// The static, initialised exactly once.
pub static MoreSpace_72: std::sync::OnceLock<MoreSpace_72_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoreSpace_72_get() -> &'static i32 {
    &MoreSpace_72.get_or_init(|| unsafe { __static_init_MoreSpace_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoreSpace_72_get_mut() -> &'static mut i32 {
    let cell = MoreSpace_72.get_or_init(|| unsafe { __static_init_MoreSpace_72() });
    &mut (*(cell as *const MoreSpace_72_SyncCell<i32> as *mut MoreSpace_72_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoreFColor_73_SyncCell<T>(T);
impl<T> std::ops::Deref for MoreFColor_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoreFColor_73_SyncCell<T> {}
unsafe impl<T> Send for MoreFColor_73_SyncCell<T> {}

unsafe fn __static_init_MoreFColor_73() -> MoreFColor_73_SyncCell<i32> {
    MoreFColor_73_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MoreFColor_73: std::sync::OnceLock<MoreFColor_73_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoreFColor_73_get() -> &'static i32 {
    &MoreFColor_73.get_or_init(|| unsafe { __static_init_MoreFColor_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoreFColor_73_get_mut() -> &'static mut i32 {
    let cell = MoreFColor_73.get_or_init(|| unsafe { __static_init_MoreFColor_73() });
    &mut (*(cell as *const MoreFColor_73_SyncCell<i32> as *mut MoreFColor_73_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoreBColor_74_SyncCell<T>(T);
impl<T> std::ops::Deref for MoreBColor_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoreBColor_74_SyncCell<T> {}
unsafe impl<T> Send for MoreBColor_74_SyncCell<T> {}

unsafe fn __static_init_MoreBColor_74() -> MoreBColor_74_SyncCell<i32> {
    MoreBColor_74_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MoreBColor_74: std::sync::OnceLock<MoreBColor_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoreBColor_74_get() -> &'static i32 {
    &MoreBColor_74.get_or_init(|| unsafe { __static_init_MoreBColor_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoreBColor_74_get_mut() -> &'static mut i32 {
    let cell = MoreBColor_74.get_or_init(|| unsafe { __static_init_MoreBColor_74() });
    &mut (*(cell as *const MoreBColor_74_SyncCell<i32> as *mut MoreBColor_74_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowColumns_11_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowColumns_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowColumns_11_SyncCell<T> {}
unsafe impl<T> Send for WindowColumns_11_SyncCell<T> {}

unsafe fn __static_init_WindowColumns_11() -> WindowColumns_11_SyncCell<i32> {
    WindowColumns_11_SyncCell(unsafe {  40
    })
}

/// The static, initialised exactly once.
pub static WindowColumns_11: std::sync::OnceLock<WindowColumns_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowColumns_11_get() -> &'static i32 {
    &WindowColumns_11.get_or_init(|| unsafe { __static_init_WindowColumns_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowColumns_11_get_mut() -> &'static mut i32 {
    let cell = WindowColumns_11.get_or_init(|| unsafe { __static_init_WindowColumns_11() });
    &mut (*(cell as *const WindowColumns_11_SyncCell<i32> as *mut WindowColumns_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowLines_12_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowLines_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowLines_12_SyncCell<T> {}
unsafe impl<T> Send for WindowLines_12_SyncCell<T> {}

unsafe fn __static_init_WindowLines_12() -> WindowLines_12_SyncCell<i32> {
    WindowLines_12_SyncCell(unsafe {  25
    })
}

/// The static, initialised exactly once.
pub static WindowLines_12: std::sync::OnceLock<WindowLines_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowLines_12_get() -> &'static i32 {
    &WindowLines_12.get_or_init(|| unsafe { __static_init_WindowLines_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowLines_12_get_mut() -> &'static mut i32 {
    let cell = WindowLines_12.get_or_init(|| unsafe { __static_init_WindowLines_12() });
    &mut (*(cell as *const WindowLines_12_SyncCell<i32> as *mut WindowLines_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowWidth_13_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowWidth_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowWidth_13_SyncCell<T> {}
unsafe impl<T> Send for WindowWidth_13_SyncCell<T> {}

unsafe fn __static_init_WindowWidth_13() -> WindowWidth_13_SyncCell<i32> {
    WindowWidth_13_SyncCell(unsafe {  40
    })
}

/// The static, initialised exactly once.
pub static WindowWidth_13: std::sync::OnceLock<WindowWidth_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowWidth_13_get() -> &'static i32 {
    &WindowWidth_13.get_or_init(|| unsafe { __static_init_WindowWidth_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowWidth_13_get_mut() -> &'static mut i32 {
    let cell = WindowWidth_13.get_or_init(|| unsafe { __static_init_WindowWidth_13() });
    &mut (*(cell as *const WindowWidth_13_SyncCell<i32> as *mut WindowWidth_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinB_14_SyncCell<T>(T);
impl<T> std::ops::Deref for WinB_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinB_14_SyncCell<T> {}
unsafe impl<T> Send for WinB_14_SyncCell<T> {}

unsafe fn __static_init_WinB_14() -> WinB_14_SyncCell<u32> {
    WinB_14_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static WinB_14: std::sync::OnceLock<WinB_14_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinB_14_get() -> &'static u32 {
    &WinB_14.get_or_init(|| unsafe { __static_init_WinB_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinB_14_get_mut() -> &'static mut u32 {
    let cell = WinB_14.get_or_init(|| unsafe { __static_init_WinB_14() });
    &mut (*(cell as *const WinB_14_SyncCell<u32> as *mut WinB_14_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinC_15_SyncCell<T>(T);
impl<T> std::ops::Deref for WinC_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinC_15_SyncCell<T> {}
unsafe impl<T> Send for WinC_15_SyncCell<T> {}

unsafe fn __static_init_WinC_15() -> WinC_15_SyncCell<u32> {
    WinC_15_SyncCell(unsafe {  1_u32
    })
}

/// The static, initialised exactly once.
pub static WinC_15: std::sync::OnceLock<WinC_15_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinC_15_get() -> &'static u32 {
    &WinC_15.get_or_init(|| unsafe { __static_init_WinC_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinC_15_get_mut() -> &'static mut u32 {
    let cell = WinC_15.get_or_init(|| unsafe { __static_init_WinC_15() });
    &mut (*(cell as *const WinC_15_SyncCell<u32> as *mut WinC_15_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinX_16_SyncCell<T>(T);
impl<T> std::ops::Deref for WinX_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinX_16_SyncCell<T> {}
unsafe impl<T> Send for WinX_16_SyncCell<T> {}

unsafe fn __static_init_WinX_16() -> WinX_16_SyncCell<u32> {
    WinX_16_SyncCell(