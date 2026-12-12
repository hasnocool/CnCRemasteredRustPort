use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllocCount_0_SyncCell<T>(T);
impl<T> std::ops::Deref for AllocCount_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllocCount_0_SyncCell<T> {}
unsafe impl<T> Send for AllocCount_0_SyncCell<T> {}

unsafe fn __static_init_AllocCount_0() -> AllocCount_0_SyncCell<i32> {
    AllocCount_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AllocCount_0: std::sync::OnceLock<AllocCount_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllocCount_0_get() -> &'static i32 {
    &AllocCount_0.get_or_init(|| unsafe { __static_init_AllocCount_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllocCount_0_get_mut() -> &'static mut i32 {
    let cell = AllocCount_0.get_or_init(|| unsafe { __static_init_AllocCount_0() });
    &mut (*(cell as *const AllocCount_0_SyncCell<i32> as *mut AllocCount_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FreeCount_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FreeCount_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FreeCount_1_SyncCell<T> {}
unsafe impl<T> Send for FreeCount_1_SyncCell<T> {}

unsafe fn __static_init_FreeCount_1() -> FreeCount_1_SyncCell<i32> {
    FreeCount_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FreeCount_1: std::sync::OnceLock<FreeCount_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FreeCount_1_get() -> &'static i32 {
    &FreeCount_1.get_or_init(|| unsafe { __static_init_FreeCount_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FreeCount_1_get_mut() -> &'static mut i32 {
    let cell = FreeCount_1.get_or_init(|| unsafe { __static_init_FreeCount_1() });
    &mut (*(cell as *const FreeCount_1_SyncCell<i32> as *mut FreeCount_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAllocSize_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAllocSize_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAllocSize_2_SyncCell<T> {}
unsafe impl<T> Send for LastAllocSize_2_SyncCell<T> {}

unsafe fn __static_init_LastAllocSize_2() -> LastAllocSize_2_SyncCell<u32> {
    LastAllocSize_2_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastAllocSize_2: std::sync::OnceLock<LastAllocSize_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSize_2_get() -> &'static u32 {
    &LastAllocSize_2.get_or_init(|| unsafe { __static_init_LastAllocSize_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSize_2_get_mut() -> &'static mut u32 {
    let cell = LastAllocSize_2.get_or_init(|| unsafe { __static_init_LastAllocSize_2() });
    &mut (*(cell as *const LastAllocSize_2_SyncCell<u32> as *mut LastAllocSize_2_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAllocFlags_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAllocFlags_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAllocFlags_3_SyncCell<T> {}
unsafe impl<T> Send for LastAllocFlags_3_SyncCell<T> {}

unsafe fn __static_init_LastAllocFlags_3() -> LastAllocFlags_3_SyncCell<i32> {
    LastAllocFlags_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LastAllocFlags_3: std::sync::OnceLock<LastAllocFlags_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAllocFlags_3_get() -> &'static i32 {
    &LastAllocFlags_3.get_or_init(|| unsafe { __static_init_LastAllocFlags_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAllocFlags_3_get_mut() -> &'static mut i32 {
    let cell = LastAllocFlags_3.get_or_init(|| unsafe { __static_init_LastAllocFlags_3() });
    &mut (*(cell as *const LastAllocFlags_3_SyncCell<i32> as *mut LastAllocFlags_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAllocPtr_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAllocPtr_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAllocPtr_4_SyncCell<T> {}
unsafe impl<T> Send for LastAllocPtr_4_SyncCell<T> {}

unsafe fn __static_init_LastAllocPtr_4() -> LastAllocPtr_4_SyncCell<*mut c_void> {
    LastAllocPtr_4_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LastAllocPtr_4: std::sync::OnceLock<LastAllocPtr_4_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAllocPtr_4_get() -> &'static *mut c_void {
    &LastAllocPtr_4.get_or_init(|| unsafe { __static_init_LastAllocPtr_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAllocPtr_4_get_mut() -> &'static mut *mut c_void {
    let cell = LastAllocPtr_4.get_or_init(|| unsafe { __static_init_LastAllocPtr_4() });
    &mut (*(cell as *const LastAllocPtr_4_SyncCell<*mut c_void> as *mut LastAllocPtr_4_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastFreePtr_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LastFreePtr_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastFreePtr_5_SyncCell<T> {}
unsafe impl<T> Send for LastFreePtr_5_SyncCell<T> {}

unsafe fn __static_init_LastFreePtr_5() -> LastFreePtr_5_SyncCell<*mut c_void> {
    LastFreePtr_5_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LastFreePtr_5: std::sync::OnceLock<LastFreePtr_5_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastFreePtr_5_get() -> &'static *mut c_void {
    &LastFreePtr_5.get_or_init(|| unsafe { __static_init_LastFreePtr_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastFreePtr_5_get_mut() -> &'static mut *mut c_void {
    let cell = LastFreePtr_5.get_or_init(|| unsafe { __static_init_LastFreePtr_5() });
    &mut (*(cell as *const LastFreePtr_5_SyncCell<*mut c_void> as *mut LastFreePtr_5_SyncCell<*mut c_void>)).0
}
pub unsafe fn Alloc(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut c_void {
    let mut p: *mut c_void = malloc_unsafe(
        (if (bytes_to_alloc != 0) {
            bytes_to_alloc
        } else {
            1_u32
        } as usize),
    );
    (*AllocCount_0_get_mut()).postfix_inc();
    (*LastAllocSize_2_get_mut()) = bytes_to_alloc;
    (*LastAllocFlags_3_get_mut()) = (flags as i32);
    (*LastAllocPtr_4_get_mut()) = p;
    return (p);
}
pub unsafe fn Free(mut pointer: *const c_void) {
    (*FreeCount_1_get_mut()).postfix_inc();
    (*LastFreePtr_5_get_mut()) =
        (pointer as *mut c_void);
    free_unsafe((pointer as *mut c_void));
}
pub unsafe fn CNC_NEWDEL_W32_TD_Reset() {
    (*AllocCount_0_get_mut()) = 0;
    (*FreeCount_1_get_mut()) = 0;
    (*LastAllocSize_2_get_mut()) = 0_u32;
    (*LastAllocFlags_3_get_mut()) = 0;
    (*LastAllocPtr_4_get_mut()) = std::ptr::null_mut();
    (*LastFreePtr_5_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_NEWDEL_W32_TD_AllocCount() -> i32 {
    return (*AllocCount_0_get_mut());
}
pub unsafe fn CNC_NEWDEL_W32_TD_FreeCount() -> i32 {
    return (*FreeCount_1_get_mut());
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocSize() -> u32 {
    return (*LastAllocSize_2_get_mut());
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocFlags() -> i32 {
    return (*LastAllocFlags_3_get_mut());
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocPtr() -> *mut c_void {
    return (*LastAllocPtr_4_get_mut());
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastFreePtr() -> *mut c_void {
    return (*LastFreePtr_5_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
    return (unsafe { Alloc((size as u32), MemoryFlagType_MEM_NEW) });
}
pub unsafe fn operator_new_arr(mut size: usize) -> *mut c_void {
    return (unsafe { Alloc((size as u32), MemoryFlagType_MEM_NEW) });
}
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
    (unsafe { Free((ptr).cast_const()) });
}
pub unsafe fn operator_delete_arr(mut ptr: *mut c_void) {
    (unsafe { Free((ptr).cast_const()) });
}
pub unsafe fn __cpp2rust_init_globals() {
    *AllocCount_0_get();
    *FreeCount_1_get();
    *LastAllocSize_2_get();
    *LastAllocFlags_3_get();
    *LastAllocPtr_4_get();
    *LastFreePtr_5_get();
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
