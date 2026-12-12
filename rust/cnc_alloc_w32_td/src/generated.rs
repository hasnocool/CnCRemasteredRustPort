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
struct MinRam_2_SyncCell<T>(T);
impl<T> std::ops::Deref for MinRam_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MinRam_2_SyncCell<T> {}
unsafe impl<T> Send for MinRam_2_SyncCell<T> {}

unsafe fn __static_init_MinRam_2() -> MinRam_2_SyncCell<u32> {
    MinRam_2_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static MinRam_2: std::sync::OnceLock<MinRam_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MinRam_2_get() -> &'static u32 {
    &MinRam_2.get_or_init(|| unsafe { __static_init_MinRam_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MinRam_2_get_mut() -> &'static mut u32 {
    let cell = MinRam_2.get_or_init(|| unsafe { __static_init_MinRam_2() });
    &mut (*(cell as *const MinRam_2_SyncCell<u32> as *mut MinRam_2_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MaxRam_3_SyncCell<T>(T);
impl<T> std::ops::Deref for MaxRam_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MaxRam_3_SyncCell<T> {}
unsafe impl<T> Send for MaxRam_3_SyncCell<T> {}

unsafe fn __static_init_MaxRam_3() -> MaxRam_3_SyncCell<u32> {
    MaxRam_3_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static MaxRam_3: std::sync::OnceLock<MaxRam_3_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MaxRam_3_get() -> &'static u32 {
    &MaxRam_3.get_or_init(|| unsafe { __static_init_MaxRam_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MaxRam_3_get_mut() -> &'static mut u32 {
    let cell = MaxRam_3.get_or_init(|| unsafe { __static_init_MaxRam_3() });
    &mut (*(cell as *const MaxRam_3_SyncCell<u32> as *mut MaxRam_3_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalRam_4_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalRam_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalRam_4_SyncCell<T> {}
unsafe impl<T> Send for TotalRam_4_SyncCell<T> {}

unsafe fn __static_init_TotalRam_4() -> TotalRam_4_SyncCell<u32> {
    TotalRam_4_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static TotalRam_4: std::sync::OnceLock<TotalRam_4_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalRam_4_get() -> &'static u32 {
    &TotalRam_4.get_or_init(|| unsafe { __static_init_TotalRam_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalRam_4_get_mut() -> &'static mut u32 {
    let cell = TotalRam_4.get_or_init(|| unsafe { __static_init_TotalRam_4() });
    &mut (*(cell as *const TotalRam_4_SyncCell<u32> as *mut TotalRam_4_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Memory_Calls_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Memory_Calls_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Memory_Calls_5_SyncCell<T> {}
unsafe impl<T> Send for Memory_Calls_5_SyncCell<T> {}

unsafe fn __static_init_Memory_Calls_5() -> Memory_Calls_5_SyncCell<u32> {
    Memory_Calls_5_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Memory_Calls_5: std::sync::OnceLock<Memory_Calls_5_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Memory_Calls_5_get() -> &'static u32 {
    &Memory_Calls_5.get_or_init(|| unsafe { __static_init_Memory_Calls_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Memory_Calls_5_get_mut() -> &'static mut u32 {
    let cell = Memory_Calls_5.get_or_init(|| unsafe { __static_init_Memory_Calls_5() });
    &mut (*(cell as *const Memory_Calls_5_SyncCell<u32> as *mut Memory_Calls_5_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Memory_Error_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Memory_Error_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Memory_Error_0_SyncCell<T> {}
unsafe impl<T> Send for Memory_Error_0_SyncCell<T> {}

unsafe fn __static_init_Memory_Error_0() -> Memory_Error_0_SyncCell<Option<
unsafe fn()>> {
    Memory_Error_0_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Memory_Error_0: std::sync::OnceLock<Memory_Error_0_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_0_get() -> &'static Option<
unsafe fn()> {
    &Memory_Error_0.get_or_init(|| unsafe { __static_init_Memory_Error_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_0_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = Memory_Error_0.get_or_init(|| unsafe { __static_init_Memory_Error_0() });
    &mut (*(cell as *const Memory_Error_0_SyncCell<Option<
unsafe fn()>> as *mut Memory_Error_0_SyncCell<Option<
unsafe fn()>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Memory_Error_Exit_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Memory_Error_Exit_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Memory_Error_Exit_1_SyncCell<T> {}
unsafe impl<T> Send for Memory_Error_Exit_1_SyncCell<T> {}

unsafe fn __static_init_Memory_Error_Exit_1() -> Memory_Error_Exit_1_SyncCell<Option<
unsafe fn(*mut c_char)>> {
    Memory_Error_Exit_1_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Memory_Error_Exit_1: std::sync::OnceLock<Memory_Error_Exit_1_SyncCell<Option<
unsafe fn(*mut c_char)>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_Exit_1_get() -> &'static Option<
unsafe fn(*mut c_char)> {
    &Memory_Error_Exit_1.get_or_init(|| unsafe { __static_init_Memory_Error_Exit_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Memory_Error_Exit_1_get_mut() -> &'static mut Option<
unsafe fn(*mut c_char)> {
    let cell = Memory_Error_Exit_1.get_or_init(|| unsafe { __static_init_Memory_Error_Exit_1() });
    &mut (*(cell as *const Memory_Error_Exit_1_SyncCell<Option<
unsafe fn(*mut c_char)>> as *mut Memory_Error_Exit_1_SyncCell<Option<
unsafe fn(*mut c_char)>>)).0
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn DPMI_Lock(mut _a0: *const c_void, _a1: i32) {}
pub unsafe fn DPMI_Unlock(mut _a0: *const c_void, _a1: i32) {}
pub unsafe fn Alloc(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut c_void {
    let mut mem_ptr: *mut c_void = std::ptr::null_mut();
    mem_ptr = malloc_unsafe((bytes_to_alloc as usize));
    if (!(!(mem_ptr).is_null()))
        && (!(*Memory_Error_0_get_mut()).is_none())
    {
        (unsafe { (*Memory_Error_0_get_mut()).unwrap()() });
    }
    if (!(mem_ptr).is_null()) && (((flags as i32) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let mut byte_0 = mem_ptr as *mut u8;
            for offset in 0..(bytes_to_alloc as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            mem_ptr
        };
    }
    (*Memory_Calls_5_get_mut()).postfix_inc();
    return (mem_ptr);
}
pub unsafe fn Free(mut pointer: *const c_void) {
    if !(pointer).is_null() {
        free_unsafe((pointer as *mut c_void));
        (*Memory_Calls_5_get_mut()).postfix_dec();
    }
}
pub unsafe fn Resize_Alloc(
    mut original_ptr: *mut c_void,
    mut new_size_in_bytes: u32,
) -> *mut c_void {
    let mut temp: *mut u32 = std::ptr::null_mut();
    temp = (original_ptr as *mut u32);
    temp = ((realloc_unsafe((temp as *mut c_void), (new_size_in_bytes as usize)))
        as *mut u32);
    if (temp).is_null() {
        if !((*Memory_Error_0_get_mut()).is_none()) {
            (unsafe {
                (*Memory_Error_0_get_mut()).unwrap()()
            });
        }
        return std::ptr::null_mut();
    }
    return ((temp) as *mut c_void);
}
pub unsafe fn Ram_Free(mut _a0: MemoryFlagType) -> i32 {
    return (((64) * (1024)) * (1024));
}
pub unsafe fn Heap_Size(mut _a0: MemoryFlagType) -> i32 {
    if !((*TotalRam_4_get_mut()) != 0) {
        (*TotalRam_4_get_mut()) =
            ((unsafe { Total_Ram_Free(MemoryFlagType_MEM_NORMAL) }) as u32);
    }
    return ((*TotalRam_4_get_mut()) as i32);
}
pub unsafe fn Total_Ram_Free(mut _a0: MemoryFlagType) -> i32 {
    return (((64) * (1024)) * (1024));
}
pub unsafe fn __cpp2rust_init_globals() {
    *MinRam_2_get();
    *MaxRam_3_get();
    *TotalRam_4_get();
    *Memory_Calls_5_get();
    *Memory_Error_0_get();
    *Memory_Error_Exit_1_get();
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn realloc_unsafe(p: *mut c_void, size: usize) -> *mut c_void {
    unsafe {
        unsafe extern "C" {
            #[link_name = "realloc"]
            fn libc_realloc(p: *mut c_void, size: usize) -> *mut c_void;
        }
        libc_realloc(p, size)
    }
}
