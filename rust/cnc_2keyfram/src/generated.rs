use std::ffi::{c_char, c_void};
pub type KeyFrameType = u32;
pub const KeyFrameType_KF_NUMBER: KeyFrameType = 8;
pub const KeyFrameType_KF_LCW: KeyFrameType = 16;
pub const KeyFrameType_KF_DELTA: KeyFrameType = 32;
pub const KeyFrameType_KF_KEYDELTA: KeyFrameType = 64;
pub const KeyFrameType_KF_KEYFRAME: KeyFrameType = 128;
pub const KeyFrameType_KF_MASK: KeyFrameType = 240;
pub unsafe fn Add_Long_To_Pointer_2(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyFrameHeaderType {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ShapeHeaderType {
    pub draw_flags: u32,
    pub shape_data: *mut c_char,
    pub shape_buffer: i32,
}

use cnc_support::libcshim::{cnc_malloc, cnc_malloc_usable_size};

// The closure's state and its four behavioral helpers. The shipped `Memory_Error`
// is a function pointer; the unit assigns NULL and `Memory_Error_Handler` around
// the one resize call, so the same Option is enough.
static mut Memory_Error_0: Option<unsafe extern "C" fn()> = None;

unsafe extern "C" fn Memory_Error_Handler_24() {}

/// `Alloc` from `WIN32LIB/ALLOC.CPP`: the C heap, because `Resize_Alloc` and
/// `delete []` later hand these pointers back to the C heap.
unsafe fn Alloc_29(size: u32, _flags: u32) -> *mut c_void {
    cnc_malloc(size as usize)
}

/// `Resize_Alloc`: the same block reallocated on the C heap. The shipped
/// implementation copies the old contents; `realloc` does the same.
unsafe fn Resize_Alloc_23(original: *const c_void, size: u32) -> *mut c_void {
    unsafe extern "C" {
        #[link_name = "realloc"]
        fn realloc_libc(ptr: *mut c_void, size: usize) -> *mut c_void;
    }
    realloc_libc(original as *mut c_void, size as usize)
}

/// `Mem_Copy` from `MiscAsm.cpp`.
unsafe fn Mem_Copy_30(source: *const c_void, dest: *mut c_void, bytes: u32) {
    if bytes != 0 {
        std::ptr::copy_nonoverlapping(source as *const u8, dest as *mut u8, bytes as usize)
    }
}

/// `LCW_Uncompress` from `REDALERT/LCWUNCMP.CPP`, already migrated as
/// `cnc_lcwuncmp`. The decoder has no bounds checks in the shipped source, so
/// neither does the crate.
unsafe fn LCW_Uncompress_31(source: *mut c_void, dest: *mut c_void, length: u32) -> u32 {
    cnc_lcwuncmp::cnc_lcw_uncompress(source, dest, length)
}

/// `Apply_XOR_Delta` from `WIN32LIB/DrawMisc.cpp`, re-spelled from the MASM.
///
/// The format is the shipped one:
/// * opcode 0x00: run, next byte is the count and the byte after it the XOR value
/// * opcode 0x01..0x7F: dump, the opcode is the count, then that many XOR bytes
/// * opcode 0x80: escape; a little-endian word follows:
///   * 0x0000: stop
///   * 0x0001..0x7FFF: skip that many bytes
///   * 0x8000..0xBFFF: long dump of (word - 0x8000) bytes
///   * 0xC000..0xFFFF: long run of (word - 0xC000) bytes of the next byte
/// * opcode 0x81..0xFF: short skip of (opcode - 0x80) bytes
unsafe fn Apply_XOR_Delta_32(target: *mut c_char, delta: *mut c_char) -> u32 {
    let mut dst = target as *mut u8;
    let mut src = delta as *const u8;
    loop {
        let op = *src;
        src = src.add(1);
        if op == 0 {
            let count = *src as usize;
            let value = *src.add(1);
            src = src.add(2);
            let mut i = 0;
            while i < count {
                *dst ^= value;
                dst = dst.add(1);
                i += 1;
            }
        } else if op < 0x80 {
            let mut i = 0;
            while i < op as usize {
                *dst ^= *src;
                src = src.add(1);
                dst = dst.add(1);
                i += 1;
            }
        } else {
            let short = (op - 0x80) as usize;
            if short != 0 {
                dst = dst.add(short);
            } else {
                let word = (*src as u16) | ((*src.add(1) as u16) << 8);
                src = src.add(2);
                let signed = word as i16;
                if signed > 0 {
                    dst = dst.add(word as usize);
                } else if signed == 0 {
                    break;
                } else if word & 0x4000 != 0 {
                    let count = (word - 0xC000) as usize;
                    let value = *src;
                    src = src.add(1);
                    let mut i = 0;
                    while i < count {
                        *dst ^= value;
                        dst = dst.add(1);
                        i += 1;
                    }
                } else {
                    let count = (word - 0x8000) as usize;
                    let mut i = 0;
                    while i < count {
                        *dst ^= *src;
                        src = src.add(1);
                        dst = dst.add(1);
                        i += 1;
                    }
                }
            }
        }
    }
    0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BigShapeBufferLength_3_SyncCell<T>(T);
impl<T> std::ops::Deref for BigShapeBufferLength_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BigShapeBufferLength_3_SyncCell<T> {}
unsafe impl<T> Send for BigShapeBufferLength_3_SyncCell<T> {}

unsafe fn __static_init_BigShapeBufferLength_3() -> BigShapeBufferLength_3_SyncCell<u32> {
    BigShapeBufferLength_3_SyncCell(unsafe {  8000000_u32 
    })
}

/// The static, initialised exactly once.
pub static BigShapeBufferLength_3: std::sync::OnceLock<BigShapeBufferLength_3_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferLength_3_get() -> &'static u32 {
    &BigShapeBufferLength_3.get_or_init(|| unsafe { __static_init_BigShapeBufferLength_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferLength_3_get_mut() -> &'static mut u32 {
    let cell = BigShapeBufferLength_3.get_or_init(|| unsafe { __static_init_BigShapeBufferLength_3() });
    &mut (*(cell as *const BigShapeBufferLength_3_SyncCell<u32> as *mut BigShapeBufferLength_3_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferLength_4_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferLength_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferLength_4_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferLength_4_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferLength_4() -> TheaterShapeBufferLength_4_SyncCell<u32> {
    TheaterShapeBufferLength_4_SyncCell(unsafe {  4000000_u32 
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferLength_4: std::sync::OnceLock<TheaterShapeBufferLength_4_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferLength_4_get() -> &'static u32 {
    &TheaterShapeBufferLength_4.get_or_init(|| unsafe { __static_init_TheaterShapeBufferLength_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferLength_4_get_mut() -> &'static mut u32 {
    let cell = TheaterShapeBufferLength_4.get_or_init(|| unsafe { __static_init_TheaterShapeBufferLength_4() });
    &mut (*(cell as *const TheaterShapeBufferLength_4_SyncCell<u32> as *mut TheaterShapeBufferLength_4_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BigShapeBufferStart_5_SyncCell<T>(T);
impl<T> std::ops::Deref for BigShapeBufferStart_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BigShapeBufferStart_5_SyncCell<T> {}
unsafe impl<T> Send for BigShapeBufferStart_5_SyncCell<T> {}

unsafe fn __static_init_BigShapeBufferStart_5() -> BigShapeBufferStart_5_SyncCell<*mut c_char> {
    BigShapeBufferStart_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BigShapeBufferStart_5: std::sync::OnceLock<BigShapeBufferStart_5_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_5_get() -> &'static *mut c_char {
    &BigShapeBufferStart_5.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_5_get_mut() -> &'static mut *mut c_char {
    let cell = BigShapeBufferStart_5.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_5() });
    &mut (*(cell as *const BigShapeBufferStart_5_SyncCell<*mut c_char> as *mut BigShapeBufferStart_5_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferStart_6_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferStart_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferStart_6_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferStart_6_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferStart_6() -> TheaterShapeBufferStart_6_SyncCell<*mut c_char> {
    TheaterShapeBufferStart_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferStart_6: std::sync::OnceLock<TheaterShapeBufferStart_6_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_6_get() -> &'static *mut c_char {
    &TheaterShapeBufferStart_6.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_6_get_mut() -> &'static mut *mut c_char {
    let cell = TheaterShapeBufferStart_6.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_6() });
    &mut (*(cell as *const TheaterShapeBufferStart_6_SyncCell<*mut c_char> as *mut TheaterShapeBufferStart_6_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseBigShapeBuffer_7_SyncCell<T>(T);
impl<T> std::ops::Deref for UseBigShapeBuffer_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseBigShapeBuffer_7_SyncCell<T> {}
unsafe impl<T> Send for UseBigShapeBuffer_7_SyncCell<T> {}

unsafe fn __static_init_UseBigShapeBuffer_7() -> UseBigShapeBuffer_7_SyncCell<i32> {
    UseBigShapeBuffer_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UseBigShapeBuffer_7: std::sync::OnceLock<UseBigShapeBuffer_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_7_get() -> &'static i32 {
    &UseBigShapeBuffer_7.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_7_get_mut() -> &'static mut i32 {
    let cell = UseBigShapeBuffer_7.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_7() });
    &mut (*(cell as *const UseBigShapeBuffer_7_SyncCell<i32> as *mut UseBigShapeBuffer_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_8_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_8_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_8_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_8() -> IsTheaterShape_8_SyncCell<bool> {
    IsTheaterShape_8_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_8: std::sync::OnceLock<IsTheaterShape_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_8_get() -> &'static bool {
    &IsTheaterShape_8.get_or_init(|| unsafe { __static_init_IsTheaterShape_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_8_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_8.get_or_init(|| unsafe { __static_init_IsTheaterShape_8() });
    &mut (*(cell as *const IsTheaterShape_8_SyncCell<bool> as *mut IsTheaterShape_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalUseBigShapeBuffer_17_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalUseBigShapeBuffer_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalUseBigShapeBuffer_17_SyncCell<T> {}
unsafe impl<T> Send for OriginalUseBigShapeBuffer_17_SyncCell<T> {}

unsafe fn __static_init_OriginalUseBigShapeBuffer_17() -> OriginalUseBigShapeBuffer_17_SyncCell<bool> {
    OriginalUseBigShapeBuffer_17_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static OriginalUseBigShapeBuffer_17: std::sync::OnceLock<OriginalUseBigShapeBuffer_17_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalUseBigShapeBuffer_17_get() -> &'static bool {
    &OriginalUseBigShapeBuffer_17.get_or_init(|| unsafe { __static_init_OriginalUseBigShapeBuffer_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalUseBigShapeBuffer_17_get_mut() -> &'static mut bool {
    let cell = OriginalUseBigShapeBuffer_17.get_or_init(|| unsafe { __static_init_OriginalUseBigShapeBuffer_17() });
    &mut (*(cell as *const OriginalUseBigShapeBuffer_17_SyncCell<bool> as *mut OriginalUseBigShapeBuffer_17_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BigShapeBufferPtr_9_SyncCell<T>(T);
impl<T> std::ops::Deref for BigShapeBufferPtr_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BigShapeBufferPtr_9_SyncCell<T> {}
unsafe impl<T> Send for BigShapeBufferPtr_9_SyncCell<T> {}

unsafe fn __static_init_BigShapeBufferPtr_9() -> BigShapeBufferPtr_9_SyncCell<*mut c_char> {
    BigShapeBufferPtr_9_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BigShapeBufferPtr_9: std::sync::OnceLock<BigShapeBufferPtr_9_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferPtr_9_get() -> &'static *mut c_char {
    &BigShapeBufferPtr_9.get_or_init(|| unsafe { __static_init_BigShapeBufferPtr_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferPtr_9_get_mut() -> &'static mut *mut c_char {
    let cell = BigShapeBufferPtr_9.get_or_init(|| unsafe { __static_init_BigShapeBufferPtr_9() });
    &mut (*(cell as *const BigShapeBufferPtr_9_SyncCell<*mut c_char> as *mut BigShapeBufferPtr_9_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalBigShapes_10_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalBigShapes_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalBigShapes_10_SyncCell<T> {}
unsafe impl<T> Send for TotalBigShapes_10_SyncCell<T> {}

unsafe fn __static_init_TotalBigShapes_10() -> TotalBigShapes_10_SyncCell<i32> {
    TotalBigShapes_10_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TotalBigShapes_10: std::sync::OnceLock<TotalBigShapes_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalBigShapes_10_get() -> &'static i32 {
    &TotalBigShapes_10.get_or_init(|| unsafe { __static_init_TotalBigShapes_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalBigShapes_10_get_mut() -> &'static mut i32 {
    let cell = TotalBigShapes_10.get_or_init(|| unsafe { __static_init_TotalBigShapes_10() });
    &mut (*(cell as *const TotalBigShapes_10_SyncCell<i32> as *mut TotalBigShapes_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReallocShapeBufferFlag_11_SyncCell<T>(T);
impl<T> std::ops::Deref for ReallocShapeBufferFlag_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReallocShapeBufferFlag_11_SyncCell<T> {}
unsafe impl<T> Send for ReallocShapeBufferFlag_11_SyncCell<T> {}

unsafe fn __static_init_ReallocShapeBufferFlag_11() -> ReallocShapeBufferFlag_11_SyncCell<i32> {
    ReallocShapeBufferFlag_11_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReallocShapeBufferFlag_11: std::sync::OnceLock<ReallocShapeBufferFlag_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReallocShapeBufferFlag_11_get() -> &'static i32 {
    &ReallocShapeBufferFlag_11.get_or_init(|| unsafe { __static_init_ReallocShapeBufferFlag_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReallocShapeBufferFlag_11_get_mut() -> &'static mut i32 {
    let cell = ReallocShapeBufferFlag_11.get_or_init(|| unsafe { __static_init_ReallocShapeBufferFlag_11() });
    &mut (*(cell as *const ReallocShapeBufferFlag_11_SyncCell<i32> as *mut ReallocShapeBufferFlag_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferPtr_12_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferPtr_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferPtr_12_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferPtr_12_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferPtr_12() -> TheaterShapeBufferPtr_12_SyncCell<*mut c_char> {
    TheaterShapeBufferPtr_12_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferPtr_12: std::sync::OnceLock<TheaterShapeBufferPtr_12_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferPtr_12_get() -> &'static *mut c_char {
    &TheaterShapeBufferPtr_12.get_or_init(|| unsafe { __static_init_TheaterShapeBufferPtr_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferPtr_12_get_mut() -> &'static mut *mut c_char {
    let cell = TheaterShapeBufferPtr_12.get_or_init(|| unsafe { __static_init_TheaterShapeBufferPtr_12() });
    &mut (*(cell as *const TheaterShapeBufferPtr_12_SyncCell<*mut c_char> as *mut TheaterShapeBufferPtr_12_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalTheaterShapes_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalTheaterShapes_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalTheaterShapes_13_SyncCell<T> {}
unsafe impl<T> Send for TotalTheaterShapes_13_SyncCell<T> {}

unsafe fn __static_init_TotalTheaterShapes_13() -> TotalTheaterShapes_13_SyncCell<i32> {
    TotalTheaterShapes_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TotalTheaterShapes_13: std::sync::OnceLock<TotalTheaterShapes_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalTheaterShapes_13_get() -> &'static i32 {
    &TotalTheaterShapes_13.get_or_init(|| unsafe { __static_init_TotalTheaterShapes_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalTheaterShapes_13_get_mut() -> &'static mut i32 {
    let cell = TotalTheaterShapes_13.get_or_init(|| unsafe { __static_init_TotalTheaterShapes_13() });
    &mut (*(cell as *const TotalTheaterShapes_13_SyncCell<i32> as *mut TotalTheaterShapes_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyFrameSlots_14_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyFrameSlots_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyFrameSlots_14_SyncCell<T> {}
unsafe impl<T> Send for KeyFrameSlots_14_SyncCell<T> {}

unsafe fn __static_init_KeyFrameSlots_14() -> KeyFrameSlots_14_SyncCell<[*mut *mut c_char; 1500]> {
    KeyFrameSlots_14_SyncCell(unsafe {  [std::ptr::null_mut(); 1500] 
    })
}

/// The static, initialised exactly once.
pub static KeyFrameSlots_14: std::sync::OnceLock<KeyFrameSlots_14_SyncCell<[*mut *mut c_char; 1500]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyFrameSlots_14_get() -> &'static [*mut *mut c_char; 1500] {
    &KeyFrameSlots_14.get_or_init(|| unsafe { __static_init_KeyFrameSlots_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyFrameSlots_14_get_mut() -> &'static mut [*mut *mut c_char; 1500] {
    let cell = KeyFrameSlots_14.get_or_init(|| unsafe { __static_init_KeyFrameSlots_14() });
    &mut (*(cell as *const KeyFrameSlots_14_SyncCell<[*mut *mut c_char; 1500]> as *mut KeyFrameSlots_14_SyncCell<[*mut *mut c_char; 1500]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalSlotsUsed_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalSlotsUsed_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalSlotsUsed_15_SyncCell<T> {}
unsafe impl<T> Send for TotalSlotsUsed_15_SyncCell<T> {}

unsafe fn __static_init_TotalSlotsUsed_15() -> TotalSlotsUsed_15_SyncCell<i32> {
    TotalSlotsUsed_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TotalSlotsUsed_15: std::sync::OnceLock<TotalSlotsUsed_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalSlotsUsed_15_get() -> &'static i32 {
    &TotalSlotsUsed_15.get_or_init(|| unsafe { __static_init_TotalSlotsUsed_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalSlotsUsed_15_get_mut() -> &'static mut i32 {
    let cell = TotalSlotsUsed_15.get_or_init(|| unsafe { __static_init_TotalSlotsUsed_15() });
    &mut (*(cell as *const TotalSlotsUsed_15_SyncCell<i32> as *mut TotalSlotsUsed_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterSlotsUsed_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterSlotsUsed_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterSlotsUsed_16_SyncCell<T> {}
unsafe impl<T> Send for TheaterSlotsUsed_16_SyncCell<T> {}

unsafe fn __static_init_TheaterSlotsUsed_16() -> TheaterSlotsUsed_16_SyncCell<i32> {
    TheaterSlotsUsed_16_SyncCell(unsafe {  1000 
    })
}

/// The static, initialised exactly once.
pub static TheaterSlotsUsed_16: std::sync::OnceLock<TheaterSlotsUsed_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterSlotsUsed_16_get() -> &'static i32 {
    &TheaterSlotsUsed_16.get_or_init(|| unsafe { __static_init_TheaterSlotsUsed_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterSlotsUsed_16_get_mut() -> &'static mut i32 {
    let cell = TheaterSlotsUsed_16.get_or_init(|| unsafe { __static_init_TheaterSlotsUsed_16() });
    &mut (*(cell as *const TheaterSlotsUsed_16_SyncCell<i32> as *mut TheaterSlotsUsed_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Length_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Length_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Length_18_SyncCell<T> {}
unsafe impl<T> Send for Length_18_SyncCell<T> {}

unsafe fn __static_init_Length_18() -> Length_18_SyncCell<i32> {
    Length_18_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Length_18: std::sync::OnceLock<Length_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Length_18_get() -> &'static i32 {
    &Length_18.get_or_init(|| unsafe { __static_init_Length_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Length_18_get_mut() -> &'static mut i32 {
    let cell = Length_18.get_or_init(|| unsafe { __static_init_Length_18() });
    &mut (*(cell as *const Length_18_SyncCell<i32> as *mut Length_18_SyncCell<i32>)).0
}
pub unsafe fn Get_Shape_Header_Data_19(mut ptr: *mut c_void) -> *mut c_void {
    if ((*UseBigShapeBuffer_7_get_mut()) != 0) {
        let mut header: *mut ShapeHeaderType = (ptr as *mut ShapeHeaderType);
        return (((*header).shape_data.offset(
            (((if ((*header).shape_buffer != 0) {
                (*TheaterShapeBufferStart_6_get_mut())
            } else {
                (*BigShapeBufferStart_5_get_mut())
            }) as usize) as u32) as isize,
        )) as *mut c_void);
    } else {
        return (ptr);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Get_Last_Frame_Length_20() -> i32 {
    return (*Length_18_get_mut());
}
pub unsafe fn Reset_Theater_Shapes_21() {
    {
        let mut i: i32 = 1000;
        'loop_: while ((i) < (*TheaterSlotsUsed_16_get_mut()))
        {
            'for_body: {
                {
                    let mut __p = (*KeyFrameSlots_14_get_mut())
                        [(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<*mut c_char>(),
                        )))
                    }
                };
            }
            i.postfix_inc();
        }
    }
    (*TheaterShapeBufferPtr_12_get_mut()) =
        (*TheaterShapeBufferStart_6_get_mut());
    (*TotalTheaterShapes_13_get_mut()) = 0;
    (*TheaterSlotsUsed_16_get_mut()) = 1000;
}
pub unsafe fn Reallocate_Big_Shape_Buffer_22() {
    if ((*ReallocShapeBufferFlag_11_get_mut()) != 0) {
        (*BigShapeBufferLength_3_get_mut()) =
            (*BigShapeBufferLength_3_get_mut())
                .wrapping_add(2000000_u32);
        (*BigShapeBufferPtr_9_get_mut()) =
            (*BigShapeBufferPtr_9_get_mut()).wrapping_sub(
                (((*BigShapeBufferStart_5_get_mut()) as usize)
                    as u32) as usize,
            );
        (*&raw mut Memory_Error_0) = None;
        (*BigShapeBufferStart_5_get_mut()) = ((unsafe {
            Resize_Alloc_23(
                ((*BigShapeBufferStart_5_get_mut())
                    as *const c_void),
                (*BigShapeBufferLength_3_get_mut()),
            )
        })
            as *mut c_char);
        (*&raw mut Memory_Error_0) =
            (Some(Memory_Error_Handler_24));
        if !(!(*BigShapeBufferStart_5_get_mut()).is_null()) {
            (*UseBigShapeBuffer_7_get_mut()) = (false as i32);
            return;
        }
        (*BigShapeBufferPtr_9_get_mut()) =
            (*BigShapeBufferPtr_9_get_mut()).wrapping_add(
                (((*BigShapeBufferStart_5_get_mut()) as usize)
                    as u32) as usize,
            );
        (*ReallocShapeBufferFlag_11_get_mut()) = 0;
    }
}
pub unsafe fn Disable_Uncompressed_Shapes_25() {
    (*UseBigShapeBuffer_7_get_mut()) = (false as i32);
}
pub unsafe fn Enable_Uncompressed_Shapes_26() {
    (*UseBigShapeBuffer_7_get_mut()) =
        ((*OriginalUseBigShapeBuffer_17_get_mut()) as i32);
}
pub unsafe fn Check_Use_Compressed_Shapes_27() {
    (*UseBigShapeBuffer_7_get_mut()) = (true as i32);
    (*OriginalUseBigShapeBuffer_17_get_mut()) = true;
}
pub unsafe fn Build_Frame_28(
    mut dataptr: *const c_void,
    mut framenumber: u16,
    mut buffptr: *mut c_void,
) -> u32 {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    let mut lockptr: *mut c_char = std::ptr::null_mut();
    let mut offcurr: u32 = 0_u32;
    let mut off16: u32 = 0_u32;
    let mut offdiff: u32 = 0_u32;
    let mut offset: [u32; 7] = [0_u32; 7];
    let mut keyfr: *mut KeyFrameHeaderType = std::ptr::null_mut();
    let mut buffsize: u16 = 0_u16;
    let mut currframe: u16 = 0_u16;
    let mut subframe: u16 = 0_u16;
    let mut length: u32 = 0_u32;
    let mut frameflags: c_char = (0 as c_char);
    let mut return_value: u32 = 0_u32;
    let mut temp_shape_ptr: *mut c_char = std::ptr::null_mut();
    (*Length_18_get_mut()) = 0;
    if (!(!(dataptr).is_null())) || (!(!(buffptr).is_null())) {
        return ((0) as u32);
    }
    keyfr = (dataptr as *mut KeyFrameHeaderType);
    if ((framenumber as i32) >= ((*keyfr).frames as i32)) {
        return ((0) as u32);
    }
    if ((*UseBigShapeBuffer_7_get_mut()) != 0) {
        if !(!(*BigShapeBufferStart_5_get_mut()).is_null()) {
            (*BigShapeBufferStart_5_get_mut()) = ((unsafe {
                Alloc_29(
                    (*BigShapeBufferLength_3_get_mut()),
                    0_u32,
                )
            })
                as *mut c_char);
            (*BigShapeBufferPtr_9_get_mut()) =
                (*BigShapeBufferStart_5_get_mut());
            (*TheaterShapeBufferStart_6_get_mut()) = ((unsafe {
                Alloc_29(
                    (*TheaterShapeBufferLength_4_get_mut()),
                    0_u32,
                )
            })
                as *mut c_char);
            (*TheaterShapeBufferPtr_12_get_mut()) =
                (*TheaterShapeBufferStart_6_get_mut());
        }
        if ((((((*BigShapeBufferStart_5_get_mut()) as usize)
            as u32)
            .wrapping_add(
                (*BigShapeBufferLength_3_get_mut()),
            ))
        .wrapping_sub(
            (((*BigShapeBufferPtr_9_get_mut()) as usize)
                as u32),
        )) < (128000_u32))
        {
            (*ReallocShapeBufferFlag_11_get_mut()) = 1;
        }
        if (((*keyfr).x as i32) != (56789)) {
            (*keyfr).x = 56789_u16;
            if (*IsTheaterShape_8_get_mut()) {
                (*keyfr).y =
                    ((*TheaterSlotsUsed_16_get_mut()) as u16);
                (*TheaterSlotsUsed_16_get_mut()).postfix_inc();
            } else {
                (*keyfr).y =
                    ((*TotalSlotsUsed_15_get_mut()) as u16);
                (*TotalSlotsUsed_15_get_mut()).postfix_inc();
            }
            (*KeyFrameSlots_14_get_mut())
                [((*keyfr).y) as usize] = Box::leak(
                (0..((*keyfr).frames as usize))
                    .map(|_| std::ptr::null_mut())
                    .collect::<Box<[*mut c_char]>>(),
            ).as_mut_ptr();
            {
                let mut __tmp_0 = {
                    ((*KeyFrameSlots_14_get_mut())
                        [((*keyfr).y) as usize] as *mut c_void)
                };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..((((*keyfr).frames as i32) * (4)) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
        }
        if !(*((*KeyFrameSlots_14_get_mut())
            [((*keyfr).y) as usize]
            .offset((framenumber as i32) as isize)))
        .is_null()
        {
            if (*IsTheaterShape_8_get_mut()) {
                return ((((*TheaterShapeBufferStart_6_get_mut()) as usize) as u32)
                    .wrapping_add(
                        (((*((*KeyFrameSlots_14_get_mut())
                            [((*keyfr).y) as usize]
                            .offset((framenumber as i32) as isize)))
                            as usize) as u32),
                    ));
            } else {
                return ((((*BigShapeBufferStart_5_get_mut())
                    as usize) as u32)
                    .wrapping_add(
                        (((*((*KeyFrameSlots_14_get_mut())
                            [((*keyfr).y) as usize]
                            .offset((framenumber as i32) as isize)))
                            as usize) as u32),
                    ));
            }
        }
    }
    buffsize = ((((*keyfr).width as i32) * ((*keyfr).height as i32)) as u16);
    ptr = ((unsafe {
        Add_Long_To_Pointer_2(
            dataptr,
            (((((framenumber as u32) << (3)) as usize)
                .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                as i32),
        )
    }) as *mut c_char);
    (unsafe {
        Mem_Copy_30(
            (ptr as *const c_void),
            ((&mut offset[(0) as usize] as *mut u32) as *mut c_void),
            12_u32,
        )
    });
    frameflags = (((offset[(0) as usize]) >> (24)) as c_char);
    if (((frameflags as i32) & (KeyFrameType_KF_KEYFRAME as i32)) != 0) {
        ptr = ((unsafe {
            Add_Long_To_Pointer_2(
                dataptr,
                (((offset[(0) as usize] as i64) & (16777215_i64)) as i32),
            )
        }) as *mut c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_2((ptr as *const c_void), 768_i32) })
                as *mut c_char);
        }
        length = (unsafe {
            LCW_Uncompress_31((ptr as *mut c_void), buffptr, (buffsize as u32))
        });
    } else {
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe = (offset[(1) as usize] as u16);
            ptr = ((unsafe {
                Add_Long_To_Pointer_2(
                    dataptr,
                    (((((currframe as u32) << (3)) as usize)
                        .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                        as i32),
                )
            }) as *mut c_char);
            (unsafe {
                Mem_Copy_30(
                    (ptr as *const c_void),
                    ((&mut offset[(0) as usize] as *mut u32) as *mut c_void),
                    ((((7_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as i32)
                        as u32),
                )
            });
        }
        offcurr = (((offset[(1) as usize] as i64) & (16777215_i64)) as u32);
        offdiff = ((((offset[(0) as usize] as i64) & (16777215_i64)) - (offcurr as i64)) as u32);
        ptr = ((unsafe { Add_Long_To_Pointer_2(dataptr, (offcurr as i32)) }) as *mut c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_2((ptr as *const c_void), 768_i32) })
                as *mut c_char);
        }
        off16 = (((((lockptr as usize) as u32) as i64) & (16383_i64)) as u32);
        length = (unsafe {
            LCW_Uncompress_31((ptr as *mut c_void), buffptr, (buffsize as u32))
        });
        if ((length) > (buffsize as u32)) {
            return ((0) as u32);
        }
        if ((((offset[(2) as usize] as i64) & (16777215_i64)) - (offcurr as i64))
            >= ((65536_i64) - (off16 as i64)))
        {
            ptr = ((unsafe {
                Add_Long_To_Pointer_2((ptr as *const c_void), (offdiff as i32))
            }) as *mut c_char);
            off16 = (((((ptr as usize) as u32) as i64) & (16383_i64)) as u32);
            offcurr = (offcurr).wrapping_add(offdiff);
            offdiff = 0_u32;
        }
        length = (buffsize as u32);
        (unsafe {
            Apply_XOR_Delta_32(
                ((buffptr) as *mut c_char),
                ((unsafe {
                    Add_Long_To_Pointer_2((ptr as *const c_void), (offdiff as i32))
                }) as *mut c_char),
            )
        });
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe.postfix_inc();
            subframe = 2_u16;
            'loop_: while ((currframe as i32) <= (framenumber as i32)) {
                offdiff = ((((offset[(subframe) as usize] as i64) & (16777215_i64))
                    - (offcurr as i64)) as u32);
                if ((((offset[((subframe as i32) + (2)) as usize] as i64) & (16777215_i64))
                    - (offcurr as i64))
                    >= ((65536_i64) - (off16 as i64)))
                {
                    ptr = ((unsafe {
                        Add_Long_To_Pointer_2((ptr as *const c_void), (offdiff as i32))
                    }) as *mut c_char);
                    off16 = (((((lockptr as usize) as u32) as i64) & (16383_i64)) as u32);
                    offcurr = (offcurr).wrapping_add(offdiff);
                    offdiff = 0_u32;
                }
                length = (buffsize as u32);
                (unsafe {
                    Apply_XOR_Delta_32(
                        ((buffptr) as *mut c_char),
                        ((unsafe {
                            Add_Long_To_Pointer_2((ptr as *const c_void), (offdiff as i32))
                        }) as *mut c_char),
                    )
                });
                currframe.postfix_inc();
                subframe = ((subframe as i32) + 2) as u16;
                if ((subframe as i32) >= ((7) - (1)))
                    && ((currframe as i32) <= (framenumber as i32))
                {
                    (unsafe {
                        Mem_Copy_30(
                            (unsafe {
                                Add_Long_To_Pointer_2(
                                    dataptr,
                                    (((((currframe as u32) << (3)) as usize).wrapping_add(
                                        (::std::mem::size_of::<KeyFrameHeaderType>() as usize),
                                    )) as i32),
                                )
                            })
                            .cast_const(),
                            ((&mut offset[(0) as usize] as *mut u32) as *mut c_void),
                            ((((7_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize)))
                                as i32) as u32),
                        )
                    });
                    subframe = 0_u16;
                }
            }
        }
    }
    if ((*UseBigShapeBuffer_7_get_mut()) != 0) {
        if (*IsTheaterShape_8_get_mut()) {
            return_value =
                (((*TheaterShapeBufferPtr_12_get_mut())
                    as usize) as u32);
            temp_shape_ptr =
                (*TheaterShapeBufferPtr_12_get_mut())
                    .offset(((*keyfr).height as i32) as isize)
                    .offset((::std::mem::size_of::<ShapeHeaderType>()) as isize);
            if (((3_u32) & ((temp_shape_ptr as usize) as u32)) != 0) {
                temp_shape_ptr = ((((((temp_shape_ptr.offset((3) as isize)) as usize) as u32)
                    & (4294967292_u32)) as usize)
                    as *mut c_char);
            }
            {
                let mut __tmp_1 = { (temp_shape_ptr as *mut c_void) };
                let mut __tmp_2 = { (buffptr).cast_const() };
                let mut __tmp_3 = { (length as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                }
                __tmp_1
            };
            (*((*TheaterShapeBufferPtr_12_get_mut())
                as *mut ShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*TheaterShapeBufferPtr_12_get_mut())
                as *mut ShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -((((*TheaterShapeBufferStart_6_get_mut())
                    as usize) as u32) as isize),
            );
            (*((*TheaterShapeBufferPtr_12_get_mut())
                as *mut ShapeHeaderType))
                .shape_buffer = 1;
            (*((*KeyFrameSlots_14_get_mut())
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*TheaterShapeBufferPtr_12_get_mut()).offset(
                    -((((*TheaterShapeBufferStart_6_get_mut())
                        as usize) as u32) as isize),
                );
            (*TheaterShapeBufferPtr_12_get_mut()) =
                ((((length).wrapping_add(((temp_shape_ptr as usize) as u32))) as usize)
                    as *mut c_char);
            if (((3_u32)
                & (((*TheaterShapeBufferPtr_12_get_mut())
                    as usize) as u32))
                != 0)
            {
                (*TheaterShapeBufferPtr_12_get_mut()) =
                    (((((((*TheaterShapeBufferPtr_12_get_mut())
                    .offset((3) as isize)) as usize) as u32)
                        & (4294967292_u32)) as usize) as *mut c_char);
            }
            (*Length_18_get_mut()) = (length as i32);
            return (return_value);
        } else {
            return_value = (((*BigShapeBufferPtr_9_get_mut())
                as usize) as u32);
            temp_shape_ptr = (*BigShapeBufferPtr_9_get_mut())
                .offset(((*keyfr).height as i32) as isize)
                .offset((::std::mem::size_of::<ShapeHeaderType>()) as isize);
            if (((3_u32) & ((temp_shape_ptr as usize) as u32)) != 0) {
                temp_shape_ptr = ((((((temp_shape_ptr.offset((3) as isize)) as usize) as u32)
                    & (4294967292_u32)) as usize)
                    as *mut c_char);
            }
            {
                let mut __tmp_4 = { (temp_shape_ptr as *mut c_void) };
                let mut __tmp_5 = { (buffptr).cast_const() };
                let mut __tmp_6 = { (length as usize) };
                if __tmp_6 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                }
                __tmp_4
            };
            (*((*BigShapeBufferPtr_9_get_mut())
                as *mut ShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*BigShapeBufferPtr_9_get_mut())
                as *mut ShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -((((*BigShapeBufferStart_5_get_mut())
                    as usize) as u32) as isize),
            );
            (*((*BigShapeBufferPtr_9_get_mut())
                as *mut ShapeHeaderType))
                .shape_buffer = 0;
            (*((*KeyFrameSlots_14_get_mut())
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*BigShapeBufferPtr_9_get_mut()).offset(
                    -((((*BigShapeBufferStart_5_get_mut())
                        as usize) as u32) as isize),
                );
            (*BigShapeBufferPtr_9_get_mut()) =
                ((((length).wrapping_add(((temp_shape_ptr as usize) as u32))) as usize)
                    as *mut c_char);
            if (((3_u32)
                & (((*BigShapeBufferPtr_9_get_mut()) as usize)
                    as u32))
                != 0)
            {
                (*BigShapeBufferPtr_9_get_mut()) =
                    (((((((*BigShapeBufferPtr_9_get_mut())
                        .offset((3) as isize)) as usize) as u32)
                        & (4294967292_u32)) as usize) as *mut c_char);
            }
            (*Length_18_get_mut()) = (length as i32);
            return (return_value);
        }
    } else {
        return ((buffptr as usize) as u32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Get_Build_Frame_Count_33(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).frames);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_X_34(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).x);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Y_35(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).y);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Width_36(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_37(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Palette_38(
    mut dataptr: *const c_void,
    mut palette: *mut c_void,
) -> bool {
    if (!(dataptr).is_null())
        && ((((*(dataptr as *const KeyFrameHeaderType)).flags as i32) & (1)) != 0)
    {
        let mut ptr: *const c_char = ((unsafe {
            let _ptr: *const c_void = dataptr;
            let _size: i32 = (((((((::std::mem::size_of::<u32>() as i32) << (1))
                * ((*(dataptr as *mut KeyFrameHeaderType)).frames as i32))
                + (16)) as usize)
                .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                as i32);
            Add_Long_To_Pointer_2(_ptr, _size)
        }) as *const c_char);
        {
            let mut __tmp_7 = { (ptr as *const c_void) };
            if 768_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, palette, 768_usize)
            }
            palette
        };
        return (true);
    }
    return (false);
}
pub unsafe fn __cpp2rust_init_globals() {
    *BigShapeBufferLength_3_get();
    *TheaterShapeBufferLength_4_get();
    *BigShapeBufferStart_5_get();
    *TheaterShapeBufferStart_6_get();
    *UseBigShapeBuffer_7_get();
    *IsTheaterShape_8_get();
    *OriginalUseBigShapeBuffer_17_get();
    *BigShapeBufferPtr_9_get();
    *TotalBigShapes_10_get();
    *ReallocShapeBufferFlag_11_get();
    *TheaterShapeBufferPtr_12_get();
    *TotalTheaterShapes_13_get();
    *KeyFrameSlots_14_get();
    *TotalSlotsUsed_15_get();
    *TheaterSlotsUsed_16_get();
    *Length_18_get();
}
