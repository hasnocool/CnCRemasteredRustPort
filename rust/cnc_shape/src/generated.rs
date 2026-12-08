use std::ffi::{c_void};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBuffer_0_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_0_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_0_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_0() -> _ShapeBuffer_0_SyncCell<*mut u8> {
    _ShapeBuffer_0_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_0: std::sync::OnceLock<_ShapeBuffer_0_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_0_get() -> &'static *mut u8 {
    &_ShapeBuffer_0.get_or_init(|| unsafe { __static_init__ShapeBuffer_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_0_get_mut() -> &'static mut *mut u8 {
    let cell = _ShapeBuffer_0.get_or_init(|| unsafe { __static_init__ShapeBuffer_0() });
    &mut (*(cell as *const _ShapeBuffer_0_SyncCell<*mut u8> as *mut _ShapeBuffer_0_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBufferSize_1_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBufferSize_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBufferSize_1_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBufferSize_1_SyncCell<T> {}

unsafe fn __static_init__ShapeBufferSize_1() -> _ShapeBufferSize_1_SyncCell<i32> {
    _ShapeBufferSize_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBufferSize_1: std::sync::OnceLock<_ShapeBufferSize_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_1_get() -> &'static i32 {
    &_ShapeBufferSize_1.get_or_init(|| unsafe { __static_init__ShapeBufferSize_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_1_get_mut() -> &'static mut i32 {
    let cell = _ShapeBufferSize_1.get_or_init(|| unsafe { __static_init__ShapeBufferSize_1() });
    &mut (*(cell as *const _ShapeBufferSize_1_SyncCell<i32> as *mut _ShapeBufferSize_1_SyncCell<i32>)).0
}
pub unsafe fn Set_Shape_Buffer_2(mut buffer: *const c_void, mut size: i32) {
    (*_ShapeBuffer_0_get_mut()) = (buffer as *mut u8);
    (*_ShapeBufferSize_1_get_mut()) = size;
}
pub unsafe fn __cpp2rust_init_globals() {
    *_ShapeBuffer_0_get();
    *_ShapeBufferSize_1_get();
}
