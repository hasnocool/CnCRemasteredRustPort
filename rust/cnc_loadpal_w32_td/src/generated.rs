use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CallCount_0_SyncCell<T>(T);
impl<T> std::ops::Deref for CallCount_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CallCount_0_SyncCell<T> {}
unsafe impl<T> Send for CallCount_0_SyncCell<T> {}

unsafe fn __static_init_CallCount_0() -> CallCount_0_SyncCell<i32> {
    CallCount_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CallCount_0: std::sync::OnceLock<CallCount_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CallCount_0_get() -> &'static i32 {
    &CallCount_0.get_or_init(|| unsafe { __static_init_CallCount_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CallCount_0_get_mut() -> &'static mut i32 {
    let cell = CallCount_0.get_or_init(|| unsafe { __static_init_CallCount_0() });
    &mut (*(cell as *const CallCount_0_SyncCell<i32> as *mut CallCount_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastSize_1_SyncCell<T>(T);
impl<T> std::ops::Deref for LastSize_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastSize_1_SyncCell<T> {}
unsafe impl<T> Send for LastSize_1_SyncCell<T> {}

unsafe fn __static_init_LastSize_1() -> LastSize_1_SyncCell<u32> {
    LastSize_1_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastSize_1: std::sync::OnceLock<LastSize_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastSize_1_get() -> &'static u32 {
    &LastSize_1.get_or_init(|| unsafe { __static_init_LastSize_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastSize_1_get_mut() -> &'static mut u32 {
    let cell = LastSize_1.get_or_init(|| unsafe { __static_init_LastSize_1() });
    &mut (*(cell as *const LastSize_1_SyncCell<u32> as *mut LastSize_1_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastPtr_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LastPtr_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastPtr_2_SyncCell<T> {}
unsafe impl<T> Send for LastPtr_2_SyncCell<T> {}

unsafe fn __static_init_LastPtr_2() -> LastPtr_2_SyncCell<*mut c_void> {
    LastPtr_2_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LastPtr_2: std::sync::OnceLock<LastPtr_2_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastPtr_2_get() -> &'static *mut c_void {
    &LastPtr_2.get_or_init(|| unsafe { __static_init_LastPtr_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastPtr_2_get_mut() -> &'static mut *mut c_void {
    let cell = LastPtr_2.get_or_init(|| unsafe { __static_init_LastPtr_2() });
    &mut (*(cell as *const LastPtr_2_SyncCell<*mut c_void> as *mut LastPtr_2_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastName_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LastName_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastName_3_SyncCell<T> {}
unsafe impl<T> Send for LastName_3_SyncCell<T> {}

unsafe fn __static_init_LastName_3() -> LastName_3_SyncCell<[c_char; 128]> {
    LastName_3_SyncCell(unsafe {  [(0 as c_char); 128]
    })
}

/// The static, initialised exactly once.
pub static LastName_3: std::sync::OnceLock<LastName_3_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastName_3_get() -> &'static [c_char; 128] {
    &LastName_3.get_or_init(|| unsafe { __static_init_LastName_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastName_3_get_mut() -> &'static mut [c_char; 128] {
    let cell = LastName_3.get_or_init(|| unsafe { __static_init_LastName_3() });
    &mut (*(cell as *const LastName_3_SyncCell<[c_char; 128]> as *mut LastName_3_SyncCell<[c_char; 128]>)).0
}
pub unsafe fn Load_Data(
    mut name: *const c_char,
    mut ptr: *mut c_void,
    mut size: u32,
) -> u32 {
    (*CallCount_0_get_mut()).postfix_inc();
    (*LastSize_1_get_mut()) = size;
    (*LastPtr_2_get_mut()) = ptr;
    if !(name).is_null() {
        (unsafe {
            let ___dest: *mut c_char =
                (*LastName_3_get_mut()).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, name, ___n)
        });
        (*LastName_3_get_mut())
            [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    } else {
        (*LastName_3_get_mut())[(0) as usize] =
            ('\0' as c_char);
    }
    return (size);
}
pub unsafe fn CNC_LOADPAL_W32_TD_Reset() {
    (*CallCount_0_get_mut()) = 0;
    (*LastSize_1_get_mut()) = 0_u32;
    (*LastPtr_2_get_mut()) = std::ptr::null_mut();
    (*LastName_3_get_mut())[(0) as usize] =
        ('\0' as c_char);
}
pub unsafe fn CNC_LOADPAL_W32_TD_CallCount() -> i32 {
    return (*CallCount_0_get_mut());
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastSize() -> u32 {
    return (*LastSize_1_get_mut());
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastPtr() -> *mut c_void {
    return (*LastPtr_2_get_mut());
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastName() -> *const c_char {
    return ((*LastName_3_get_mut()).as_mut_ptr())
        .cast_const();
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Load_Palette(
    mut palette_file_name: *mut c_char,
    mut palette_pointer: *mut c_void,
) {
    (unsafe { Load_Data((palette_file_name).cast_const(), palette_pointer, 768_u32) });
}
pub unsafe fn __cpp2rust_init_globals() {
    *CallCount_0_get();
    *LastSize_1_get();
    *LastPtr_2_get();
    *LastName_3_get();
}
