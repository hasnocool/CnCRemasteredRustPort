use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub static mut GVPC_Blit_to_VVPC_Func: std::cell::LazyCell<
    Option<unsafe fn(*mut c_void, *mut c_void, i32, i32, i32, i32, i32, i32, i32) -> i32>,
> = std::cell::LazyCell::new(|| unsafe { None });
pub static mut GVPC_Scale_To_VVPC: std::cell::LazyCell<
    Option<
        unsafe fn(
            *mut c_void,
            *mut c_void,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            *mut c_char,
        ) -> i32,
    >,
> = std::cell::LazyCell::new(|| unsafe { None });
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for LogicPage_2_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_2_SyncCell<T> {}

unsafe fn __static_init_LogicPage_2() -> LogicPage_2_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_2_SyncCell(unsafe { std::ptr::null_mut() })
}

/// The static, initialised exactly once.
pub static LogicPage: std::sync::OnceLock<LogicPage_2_SyncCell<*mut GraphicViewPortClass>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage
        .get_or_init(|| unsafe { __static_init_LogicPage_2() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage.get_or_init(|| unsafe { __static_init_LogicPage_2() });
    &mut (*(cell as *const LogicPage_2_SyncCell<*mut GraphicViewPortClass>
        as *mut LogicPage_2_SyncCell<*mut GraphicViewPortClass>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconCacheAllowed_3_SyncCell<T>(T);
impl<T> std::ops::Deref for IconCacheAllowed_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for IconCacheAllowed_3_SyncCell<T> {}
unsafe impl<T> Send for IconCacheAllowed_3_SyncCell<T> {}

unsafe fn __static_init_IconCacheAllowed_3() -> IconCacheAllowed_3_SyncCell<i32> {
    IconCacheAllowed_3_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static IconCacheAllowed: std::sync::OnceLock<IconCacheAllowed_3_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconCacheAllowed_3_get() -> &'static i32 {
    &IconCacheAllowed
        .get_or_init(|| unsafe { __static_init_IconCacheAllowed_3() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconCacheAllowed_3_get_mut() -> &'static mut i32 {
    let cell = IconCacheAllowed.get_or_init(|| unsafe { __static_init_IconCacheAllowed_3() });
    &mut (*(cell as *const IconCacheAllowed_3_SyncCell<i32>
        as *mut IconCacheAllowed_3_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gbuffer_Focus_Loss_Function_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Gbuffer_Focus_Loss_Function_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Gbuffer_Focus_Loss_Function_4_SyncCell<T> {}
unsafe impl<T> Send for Gbuffer_Focus_Loss_Function_4_SyncCell<T> {}

unsafe fn __static_init_Gbuffer_Focus_Loss_Function_4(
) -> Gbuffer_Focus_Loss_Function_4_SyncCell<Option<unsafe fn()>> {
    Gbuffer_Focus_Loss_Function_4_SyncCell(unsafe { None })
}

/// The static, initialised exactly once.
pub static Gbuffer_Focus_Loss_Function: std::sync::OnceLock<
    Gbuffer_Focus_Loss_Function_4_SyncCell<Option<unsafe fn()>>,
> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gbuffer_Focus_Loss_Function_4_get() -> &'static Option<unsafe fn()> {
    &Gbuffer_Focus_Loss_Function
        .get_or_init(|| unsafe { __static_init_Gbuffer_Focus_Loss_Function_4() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gbuffer_Focus_Loss_Function_4_get_mut() -> &'static mut Option<unsafe fn()> {
    let cell = Gbuffer_Focus_Loss_Function
        .get_or_init(|| unsafe { __static_init_Gbuffer_Focus_Loss_Function_4() });
    &mut (*(cell as *const Gbuffer_Focus_Loss_Function_4_SyncCell<Option<unsafe fn()>>
        as *mut Gbuffer_Focus_Loss_Function_4_SyncCell<Option<unsafe fn()>>))
        .0
}
#[derive(Clone, Copy, Default)]
pub struct GraphicViewPortClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const GVPC_Blit_to_VVPC_Func);
    std::cell::LazyCell::force(&*&raw const GVPC_Scale_To_VVPC);
    *LogicPage_2_get();
    *IconCacheAllowed_3_get();
    *Gbuffer_Focus_Loss_Function_4_get();
}
