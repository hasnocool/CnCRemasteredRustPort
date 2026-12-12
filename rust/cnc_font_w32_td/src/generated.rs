use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub XAdd: i32,
    pub Offset: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
    pub unsafe fn Get_Offset(this: *mut Self) -> i32 {
        return ((*this).Offset);
    }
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
struct FontWidthBlockPtr_0_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidthBlockPtr_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidthBlockPtr_0_SyncCell<T> {}
unsafe impl<T> Send for FontWidthBlockPtr_0_SyncCell<T> {}

unsafe fn __static_init_FontWidthBlockPtr_0() -> FontWidthBlockPtr_0_SyncCell<*mut c_char> {
    FontWidthBlockPtr_0_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static FontWidthBlockPtr_0: std::sync::OnceLock<FontWidthBlockPtr_0_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_0_get() -> &'static *mut c_char {
    &FontWidthBlockPtr_0.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_0_get_mut() -> &'static mut *mut c_char {
    let cell = FontWidthBlockPtr_0.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_0() });
    &mut (*(cell as *const FontWidthBlockPtr_0_SyncCell<*mut c_char> as *mut FontWidthBlockPtr_0_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_1_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_1_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_1() -> FontXSpacing_1_SyncCell<i32> {
    FontXSpacing_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_1: std::sync::OnceLock<FontXSpacing_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_1_get() -> &'static i32 {
    &FontXSpacing_1.get_or_init(|| unsafe { __static_init_FontXSpacing_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_1_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_1.get_or_init(|| unsafe { __static_init_FontXSpacing_1() });
    &mut (*(cell as *const FontXSpacing_1_SyncCell<i32> as *mut FontXSpacing_1_SyncCell<i32>)).0
}
pub unsafe fn CNC_FONT_W32_TD_Reset() {
    (*FontWidthBlockPtr_0_get_mut()) = std::ptr::null_mut();
    (*FontXSpacing_1_get_mut()) = 0;
}
pub unsafe fn CNC_FONT_W32_TD_SetFontXSpacing(mut value: i32) {
    (*FontXSpacing_1_get_mut()) = value;
}
pub unsafe fn CNC_FONT_W32_TD_GetFontXSpacing() -> i32 {
    return (*FontXSpacing_1_get_mut());
}
pub unsafe fn CNC_FONT_W32_TD_SetWidthBlockPtr(mut ptr: *mut c_void) {
    (*FontWidthBlockPtr_0_get_mut()) =
        (ptr as *mut c_char);
}
pub unsafe fn CNC_FONT_W32_TD_GetWidthBlockPtr() -> *mut c_void {
    return ((*FontWidthBlockPtr_0_get_mut())
        as *mut c_void);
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
pub unsafe fn MAX_7(mut a: u16, mut b: u16) -> u16 {
    return if ((b as i32) > (a as i32)) { b } else { a };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Char_Pixel_Width(mut chr: c_char) -> i32 {
    let mut width: i32 = 0_i32;
    width = ((((*((*FontWidthBlockPtr_0_get_mut())
        .offset(((chr as u8) as i32) as isize))) as u8) as i32)
        + (*FontXSpacing_1_get_mut()));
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
            largest = (unsafe { MAX_7(largest, width) });
            width = 0_u16;
        } else {
            width =
                ((width as i32) + (unsafe { Char_Pixel_Width((*string.postfix_inc())) })) as u16;
        }
    }
    largest = (unsafe { MAX_7(largest, width) });
    return ((largest) as u32);
}
pub unsafe fn Get_Next_Text_Print_XY(
    gp: *mut GraphicViewPortClass,
    mut offset: u32,
    mut x: *mut i32,
    mut y: *mut i32,
) {
    let mut buffwidth: i32 = 0_i32;
    if (offset != 0) {
        buffwidth = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gp)) })
            + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*gp)) }));
        offset = (offset)
            .wrapping_sub(((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*gp)) }) as u32));
        (*x) = (((offset).wrapping_rem((buffwidth as u32))) as i32);
        (*y) = (((offset).wrapping_div((buffwidth as u32))) as i32);
    } else {
        (*x) = {
            (*y) = 0;
            (*y)
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *FontWidthBlockPtr_0_get();
    *FontXSpacing_1_get();
}
