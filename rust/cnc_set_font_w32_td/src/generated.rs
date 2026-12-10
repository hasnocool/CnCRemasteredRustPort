use std::ffi::{c_char, c_void};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontPtr_0_SyncCell<T>(T);
impl<T> std::ops::Deref for FontPtr_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontPtr_0_SyncCell<T> {}
unsafe impl<T> Send for FontPtr_0_SyncCell<T> {}

unsafe fn __static_init_FontPtr_0() -> FontPtr_0_SyncCell<*const c_void> {
    FontPtr_0_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static FontPtr_0: std::sync::OnceLock<FontPtr_0_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_0_get() -> &'static *const c_void {
    &FontPtr_0.get_or_init(|| unsafe { __static_init_FontPtr_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_0_get_mut() -> &'static mut *const c_void {
    let cell = FontPtr_0.get_or_init(|| unsafe { __static_init_FontPtr_0() });
    &mut (*(cell as *const FontPtr_0_SyncCell<*const c_void> as *mut FontPtr_0_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidthBlockPtr_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidthBlockPtr_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidthBlockPtr_1_SyncCell<T> {}
unsafe impl<T> Send for FontWidthBlockPtr_1_SyncCell<T> {}

unsafe fn __static_init_FontWidthBlockPtr_1() -> FontWidthBlockPtr_1_SyncCell<*mut c_char> {
    FontWidthBlockPtr_1_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FontWidthBlockPtr_1: std::sync::OnceLock<FontWidthBlockPtr_1_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_1_get() -> &'static *mut c_char {
    &FontWidthBlockPtr_1.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_1_get_mut() -> &'static mut *mut c_char {
    let cell = FontWidthBlockPtr_1.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_1() });
    &mut (*(cell as *const FontWidthBlockPtr_1_SyncCell<*mut c_char> as *mut FontWidthBlockPtr_1_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidth_2_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidth_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidth_2_SyncCell<T> {}
unsafe impl<T> Send for FontWidth_2_SyncCell<T> {}

unsafe fn __static_init_FontWidth_2() -> FontWidth_2_SyncCell<c_char> {
    FontWidth_2_SyncCell(unsafe {  (8 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FontWidth_2: std::sync::OnceLock<FontWidth_2_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_2_get() -> &'static c_char {
    &FontWidth_2.get_or_init(|| unsafe { __static_init_FontWidth_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_2_get_mut() -> &'static mut c_char {
    let cell = FontWidth_2.get_or_init(|| unsafe { __static_init_FontWidth_2() });
    &mut (*(cell as *const FontWidth_2_SyncCell<c_char> as *mut FontWidth_2_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_3_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_3_SyncCell<T> {}

unsafe fn __static_init_FontHeight_3() -> FontHeight_3_SyncCell<c_char> {
    FontHeight_3_SyncCell(unsafe {  (8 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_3: std::sync::OnceLock<FontHeight_3_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_3_get() -> &'static c_char {
    &FontHeight_3.get_or_init(|| unsafe { __static_init_FontHeight_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_3_get_mut() -> &'static mut c_char {
    let cell = FontHeight_3.get_or_init(|| unsafe { __static_init_FontHeight_3() });
    &mut (*(cell as *const FontHeight_3_SyncCell<c_char> as *mut FontHeight_3_SyncCell<c_char>)).0
}
pub unsafe fn CNC_SETFONT_W32_TD_Reset() {
    (*FontPtr_0_get_mut()) = std::ptr::null();
    (*FontWidthBlockPtr_1_get_mut()) = std::ptr::null_mut();
    (*FontWidth_2_get_mut()) = (8 as c_char);
    (*FontHeight_3_get_mut()) = (8 as c_char);
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontPtr() -> *mut c_void {
    return ((*FontPtr_0_get_mut()) as *mut c_void);
}
pub unsafe fn CNC_SETFONT_W32_TD_SetFontPtr(mut ptr: *mut c_void) {
    (*FontPtr_0_get_mut()) = (ptr).cast_const();
}
pub unsafe fn CNC_SETFONT_W32_TD_GetWidthBlockPtr() -> *mut c_char {
    return (*FontWidthBlockPtr_1_get_mut());
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontWidth() -> i32 {
    return ((*FontWidth_2_get_mut()) as i32);
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontHeight() -> i32 {
    return ((*FontHeight_3_get_mut()) as i32);
}
pub unsafe fn Set_Font(mut fontptr: *const c_void) -> *mut c_void {
    let mut oldfont: *mut c_void = std::ptr::null_mut();
    let mut blockptr: *const c_char = std::ptr::null();
    oldfont = ((*FontPtr_0_get_mut()) as *mut c_void);
    if !(fontptr).is_null() {
        (*FontPtr_0_get_mut()) =
            (fontptr as *mut c_void).cast_const();
        (*FontWidthBlockPtr_1_get_mut()) =
            (fontptr as *mut c_char).offset(
                ((*(((fontptr as *mut c_char).offset((8) as isize)) as *mut u16)) as i32)
                    as isize,
            );
        blockptr = ((fontptr as *mut c_char).offset(
            ((*(((fontptr as *mut c_char).offset((4) as isize)) as *mut u16)) as i32)
                as isize,
        ))
        .cast_const();
        (*FontHeight_3_get_mut()) =
            (*(blockptr.offset((4) as isize)));
        (*FontWidth_2_get_mut()) =
            (*(blockptr.offset((5) as isize)));
    }
    return (oldfont);
}
pub unsafe fn __cpp2rust_init_globals() {
    *FontPtr_0_get();
    *FontWidthBlockPtr_1_get();
    *FontWidth_2_get();
    *FontHeight_3_get();
}
