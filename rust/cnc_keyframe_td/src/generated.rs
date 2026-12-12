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
pub type KeyFrameType = u32;
pub const KeyFrameType_KF_NUMBER: KeyFrameType = 8;
pub const KeyFrameType_KF_UNCOMP: KeyFrameType = 16;
pub const KeyFrameType_KF_DELTA: KeyFrameType = 32;
pub const KeyFrameType_KF_KEYDELTA: KeyFrameType = 64;
pub const KeyFrameType_KF_KEYFRAME: KeyFrameType = 128;
pub const KeyFrameType_KF_MASK: KeyFrameType = 240;
pub unsafe fn Add_Long_To_Pointer_0(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct _MEMORYSTATUS {
    pub dwLength: u32,
    pub dwMemoryLoad: u32,
    pub dwTotalPhys: usize,
    pub dwAvailPhys: usize,
    pub dwTotalPageFile: usize,
    pub dwAvailPageFile: usize,
    pub dwTotalVirtual: usize,
    pub dwAvailVirtual: usize,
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
pub struct tShapeHeaderType {
    pub draw_flags: u32,
    pub shape_data: *mut c_char,
    pub shape_buffer: i32,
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
    BigShapeBufferLength_3_SyncCell(unsafe {  (((12000) * (1024)) as u32)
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
    TheaterShapeBufferLength_4_SyncCell(unsafe {  (((1000) * (1024)) as u32)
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
struct BigShapeBufferStart_6_SyncCell<T>(T);
impl<T> std::ops::Deref for BigShapeBufferStart_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BigShapeBufferStart_6_SyncCell<T> {}
unsafe impl<T> Send for BigShapeBufferStart_6_SyncCell<T> {}

unsafe fn __static_init_BigShapeBufferStart_6() -> BigShapeBufferStart_6_SyncCell<*mut c_char> {
    BigShapeBufferStart_6_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static BigShapeBufferStart_6: std::sync::OnceLock<BigShapeBufferStart_6_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_6_get() -> &'static *mut c_char {
    &BigShapeBufferStart_6.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BigShapeBufferStart_6_get_mut() -> &'static mut *mut c_char {
    let cell = BigShapeBufferStart_6.get_or_init(|| unsafe { __static_init_BigShapeBufferStart_6() });
    &mut (*(cell as *const BigShapeBufferStart_6_SyncCell<*mut c_char> as *mut BigShapeBufferStart_6_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferStart_7_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferStart_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferStart_7_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferStart_7_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferStart_7() -> TheaterShapeBufferStart_7_SyncCell<*mut c_char> {
    TheaterShapeBufferStart_7_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferStart_7: std::sync::OnceLock<TheaterShapeBufferStart_7_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_7_get() -> &'static *mut c_char {
    &TheaterShapeBufferStart_7.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferStart_7_get_mut() -> &'static mut *mut c_char {
    let cell = TheaterShapeBufferStart_7.get_or_init(|| unsafe { __static_init_TheaterShapeBufferStart_7() });
    &mut (*(cell as *const TheaterShapeBufferStart_7_SyncCell<*mut c_char> as *mut TheaterShapeBufferStart_7_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseBigShapeBuffer_5_SyncCell<T>(T);
impl<T> std::ops::Deref for UseBigShapeBuffer_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseBigShapeBuffer_5_SyncCell<T> {}
unsafe impl<T> Send for UseBigShapeBuffer_5_SyncCell<T> {}

unsafe fn __static_init_UseBigShapeBuffer_5() -> UseBigShapeBuffer_5_SyncCell<i32> {
    UseBigShapeBuffer_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UseBigShapeBuffer_5: std::sync::OnceLock<UseBigShapeBuffer_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_5_get() -> &'static i32 {
    &UseBigShapeBuffer_5.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseBigShapeBuffer_5_get_mut() -> &'static mut i32 {
    let cell = UseBigShapeBuffer_5.get_or_init(|| unsafe { __static_init_UseBigShapeBuffer_5() });
    &mut (*(cell as *const UseBigShapeBuffer_5_SyncCell<i32> as *mut UseBigShapeBuffer_5_SyncCell<i32>)).0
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
struct OriginalUseBigShapeBuffer_12_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalUseBigShapeBuffer_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalUseBigShapeBuffer_12_SyncCell<T> {}
unsafe impl<T> Send for OriginalUseBigShapeBuffer_12_SyncCell<T> {}

unsafe fn __static_init_OriginalUseBigShapeBuffer_12() -> OriginalUseBigShapeBuffer_12_SyncCell<bool> {
    OriginalUseBigShapeBuffer_12_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static OriginalUseBigShapeBuffer_12: std::sync::OnceLock<OriginalUseBigShapeBuffer_12_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalUseBigShapeBuffer_12_get() -> &'static bool {
    &OriginalUseBigShapeBuffer_12.get_or_init(|| unsafe { __static_init_OriginalUseBigShapeBuffer_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalUseBigShapeBuffer_12_get_mut() -> &'static mut bool {
    let cell = OriginalUseBigShapeBuffer_12.get_or_init(|| unsafe { __static_init_OriginalUseBigShapeBuffer_12() });
    &mut (*(cell as *const OriginalUseBigShapeBuffer_12_SyncCell<bool> as *mut OriginalUseBigShapeBuffer_12_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterShapeBufferPtr_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterShapeBufferPtr_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterShapeBufferPtr_13_SyncCell<T> {}
unsafe impl<T> Send for TheaterShapeBufferPtr_13_SyncCell<T> {}

unsafe fn __static_init_TheaterShapeBufferPtr_13() -> TheaterShapeBufferPtr_13_SyncCell<*mut c_char> {
    TheaterShapeBufferPtr_13_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TheaterShapeBufferPtr_13: std::sync::OnceLock<TheaterShapeBufferPtr_13_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferPtr_13_get() -> &'static *mut c_char {
    &TheaterShapeBufferPtr_13.get_or_init(|| unsafe { __static_init_TheaterShapeBufferPtr_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterShapeBufferPtr_13_get_mut() -> &'static mut *mut c_char {
    let cell = TheaterShapeBufferPtr_13.get_or_init(|| unsafe { __static_init_TheaterShapeBufferPtr_13() });
    &mut (*(cell as *const TheaterShapeBufferPtr_13_SyncCell<*mut c_char> as *mut TheaterShapeBufferPtr_13_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalTheaterShapes_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalTheaterShapes_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalTheaterShapes_14_SyncCell<T> {}
unsafe impl<T> Send for TotalTheaterShapes_14_SyncCell<T> {}

unsafe fn __static_init_TotalTheaterShapes_14() -> TotalTheaterShapes_14_SyncCell<i32> {
    TotalTheaterShapes_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TotalTheaterShapes_14: std::sync::OnceLock<TotalTheaterShapes_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalTheaterShapes_14_get() -> &'static i32 {
    &TotalTheaterShapes_14.get_or_init(|| unsafe { __static_init_TotalTheaterShapes_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalTheaterShapes_14_get_mut() -> &'static mut i32 {
    let cell = TotalTheaterShapes_14.get_or_init(|| unsafe { __static_init_TotalTheaterShapes_14() });
    &mut (*(cell as *const TotalTheaterShapes_14_SyncCell<i32> as *mut TotalTheaterShapes_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyFrameSlots_15_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyFrameSlots_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyFrameSlots_15_SyncCell<T> {}
unsafe impl<T> Send for KeyFrameSlots_15_SyncCell<T> {}

unsafe fn __static_init_KeyFrameSlots_15() -> KeyFrameSlots_15_SyncCell<[*mut *mut c_char; 1500]> {
    KeyFrameSlots_15_SyncCell(unsafe {  [std::ptr::null_mut(); 1500]
    })
}

/// The static, initialised exactly once.
pub static KeyFrameSlots_15: std::sync::OnceLock<KeyFrameSlots_15_SyncCell<[*mut *mut c_char; 1500]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyFrameSlots_15_get() -> &'static [*mut *mut c_char; 1500] {
    &KeyFrameSlots_15.get_or_init(|| unsafe { __static_init_KeyFrameSlots_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyFrameSlots_15_get_mut() -> &'static mut [*mut *mut c_char; 1500] {
    let cell = KeyFrameSlots_15.get_or_init(|| unsafe { __static_init_KeyFrameSlots_15() });
    &mut (*(cell as *const KeyFrameSlots_15_SyncCell<[*mut *mut c_char; 1500]> as *mut KeyFrameSlots_15_SyncCell<[*mut *mut c_char; 1500]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalSlotsUsed_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalSlotsUsed_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalSlotsUsed_16_SyncCell<T> {}
unsafe impl<T> Send for TotalSlotsUsed_16_SyncCell<T> {}

unsafe fn __static_init_TotalSlotsUsed_16() -> TotalSlotsUsed_16_SyncCell<i32> {
    TotalSlotsUsed_16_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TotalSlotsUsed_16: std::sync::OnceLock<TotalSlotsUsed_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalSlotsUsed_16_get() -> &'static i32 {
    &TotalSlotsUsed_16.get_or_init(|| unsafe { __static_init_TotalSlotsUsed_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalSlotsUsed_16_get_mut() -> &'static mut i32 {
    let cell = TotalSlotsUsed_16.get_or_init(|| unsafe { __static_init_TotalSlotsUsed_16() });
    &mut (*(cell as *const TotalSlotsUsed_16_SyncCell<i32> as *mut TotalSlotsUsed_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterSlotsUsed_17_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterSlotsUsed_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterSlotsUsed_17_SyncCell<T> {}
unsafe impl<T> Send for TheaterSlotsUsed_17_SyncCell<T> {}

unsafe fn __static_init_TheaterSlotsUsed_17() -> TheaterSlotsUsed_17_SyncCell<i32> {
    TheaterSlotsUsed_17_SyncCell(unsafe {  1000
    })
}

/// The static, initialised exactly once.
pub static TheaterSlotsUsed_17: std::sync::OnceLock<TheaterSlotsUsed_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterSlotsUsed_17_get() -> &'static i32 {
    &TheaterSlotsUsed_17.get_or_init(|| unsafe { __static_init_TheaterSlotsUsed_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterSlotsUsed_17_get_mut() -> &'static mut i32 {
    let cell = TheaterSlotsUsed_17.get_or_init(|| unsafe { __static_init_TheaterSlotsUsed_17() });
    &mut (*(cell as *const TheaterSlotsUsed_17_SyncCell<i32> as *mut TheaterSlotsUsed_17_SyncCell<i32>)).0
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
    if ((*UseBigShapeBuffer_5_get_mut()) != 0) {
        let mut header: *mut tShapeHeaderType = (ptr as *mut tShapeHeaderType);
        return (((*header).shape_data.offset(
            ((if ((*header).shape_buffer != 0) {
                (*TheaterShapeBufferStart_7_get_mut())
            } else {
                (*BigShapeBufferStart_6_get_mut())
            }) as i32) as isize,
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
        'loop_: while ((i) < (*TheaterSlotsUsed_17_get_mut()))
        {
            'for_body: {
                {
                    let mut __p = (*KeyFrameSlots_15_get_mut())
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
    (*TheaterShapeBufferPtr_13_get_mut()) =
        (*TheaterShapeBufferStart_7_get_mut());
    (*TotalTheaterShapes_14_get_mut()) = 0;
    (*TheaterSlotsUsed_17_get_mut()) = 1000;
}
pub unsafe fn Reallocate_Big_Shape_Buffer_22() {
    if ((*ReallocShapeBufferFlag_11_get_mut()) != 0) {
        (*BigShapeBufferLength_3_get_mut()) =
            (*BigShapeBufferLength_3_get_mut())
                .wrapping_add((((200) * (1024)) as u32));
        (*BigShapeBufferPtr_9_get_mut()) =
            (*BigShapeBufferPtr_9_get_mut()).wrapping_sub(
                ((*BigShapeBufferStart_6_get_mut()) as u32)
                    as usize,
            );
        (Memory_Error_1) = None;
        (*BigShapeBufferStart_6_get_mut()) = ((unsafe {
            Resize_Alloc_23(
                ((*BigShapeBufferStart_6_get_mut())
                    as *mut c_void),
                (*BigShapeBufferLength_3_get_mut()),
            )
        })
            as *mut c_char);
        (Memory_Error_1) =
            (Some(Memory_Error_Handler_24));
        if !(!(*BigShapeBufferStart_6_get_mut()).is_null()) {
            (*UseBigShapeBuffer_5_get_mut()) = (false as i32);
            return;
        }
        (*BigShapeBufferPtr_9_get_mut()) =
            (*BigShapeBufferPtr_9_get_mut()).wrapping_add(
                ((*BigShapeBufferStart_6_get_mut()) as u32)
                    as usize,
            );
        (*ReallocShapeBufferFlag_11_get_mut()) = 0;
    }
}
pub unsafe fn Check_Use_Compressed_Shapes_25() {
    let mut mem_info: _MEMORYSTATUS = <_MEMORYSTATUS>::default();
    mem_info.dwLength = (::std::mem::size_of::<_MEMORYSTATUS>() as u32);
    (unsafe { GlobalMemoryStatus_26((&mut mem_info as *mut _MEMORYSTATUS)) });
    (*UseBigShapeBuffer_5_get_mut()) =
        if ((mem_info.dwTotalPhys) > ((((16) * (1024)) * (1024)) as usize)) {
            1
        } else {
            0
        };
    (*OriginalUseBigShapeBuffer_12_get_mut()) =
        ((*UseBigShapeBuffer_5_get_mut()) != 0);
}
pub unsafe fn Disable_Uncompressed_Shapes_27() {
    (*UseBigShapeBuffer_5_get_mut()) = (false as i32);
}
pub unsafe fn Enable_Uncompressed_Shapes_28() {
    (*UseBigShapeBuffer_5_get_mut()) =
        ((*OriginalUseBigShapeBuffer_12_get_mut()) as i32);
}
pub unsafe fn Build_Frame_29(
    mut dataptr: *const c_void,
    mut framenumber: u16,
    mut buffptr: *mut c_void,
) -> u32 {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    let mut offcurr: u32 = 0_u32;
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
    if ((*UseBigShapeBuffer_5_get_mut()) != 0) {
        if !(!(*BigShapeBufferStart_6_get_mut()).is_null()) {
            (*BigShapeBufferStart_6_get_mut()) = ((unsafe {
                Alloc_30(
                    (*BigShapeBufferLength_3_get_mut()),
                    0,
                )
            })
                as *mut c_char);
            (*BigShapeBufferPtr_9_get_mut()) =
                (*BigShapeBufferStart_6_get_mut());
            (*TheaterShapeBufferStart_7_get_mut()) = ((unsafe {
                Alloc_30(
                    (*TheaterShapeBufferLength_4_get_mut()),
                    0,
                )
            })
                as *mut c_char);
            (*TheaterShapeBufferPtr_13_get_mut()) =
                (*TheaterShapeBufferStart_7_get_mut());
        };
        if (((Frame_2) & (255)) == (0)) {
            if (*show_info_31_get_mut()) {
                let mut debugstr: [c_char; 128] = [(0 as c_char); 128];
                (unsafe {
                    cnc_sprintf(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - Big shape buffer is now %d Kb.\n".as_ptr(),
                        Box::new([((*BigShapeBufferLength_3_get_mut())
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (unsafe {
                    cnc_sprintf(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - %d Kb Used in big shape buffer.\n".as_ptr(),
                        Box::new([((((*BigShapeBufferPtr_9_get_mut()) as u32)
                            .wrapping_sub(
                                ((*BigShapeBufferStart_6_get_mut()) as u32),
                            ))
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (unsafe {
                    cnc_sprintf(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - %d Kb Used in theater shape buffer.\n".as_ptr(),
                        Box::new([((((*TheaterShapeBufferPtr_13_get_mut()) as u32)
                            .wrapping_sub(
                                ((*TheaterShapeBufferStart_7_get_mut()) as u32),
                            ))
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (*show_info_31_get_mut()) = false;
            }
        } else {
            (*show_info_31_get_mut()) = true;
        }
        if (((((*BigShapeBufferStart_6_get_mut()) as u32)
            .wrapping_add(
                (*BigShapeBufferLength_3_get_mut()),
            ))
        .wrapping_sub(
            ((*BigShapeBufferPtr_9_get_mut()) as u32),
        )) < (((128) * (1024)) as u32))
        {
            (*ReallocShapeBufferFlag_11_get_mut()) = 1;
        }
        if (((*keyfr).x as i32) != (56789)) {
            (*keyfr).x = 56789_u16;
            if (*IsTheaterShape_8_get_mut()) {
                (*keyfr).y =
                    ((*TheaterSlotsUsed_17_get_mut()) as u16);
                (*TheaterSlotsUsed_17_get_mut()).postfix_inc();
            } else {
                (*keyfr).y =
                    ((*TotalSlotsUsed_16_get_mut()) as u16);
                (*TotalSlotsUsed_16_get_mut()).postfix_inc();
            }
            (*KeyFrameSlots_15_get_mut())
                [((*keyfr).y) as usize] = Box::leak(
                (0..((*keyfr).frames as usize))
                    .map(|_| std::ptr::null_mut())
                    .collect::<Box<[*mut c_char]>>(),
            ) as *mut [*mut c_char] as *mut *mut c_char;
            {
                let mut __tmp_0 = {
                    ((*KeyFrameSlots_15_get_mut())
                        [((*keyfr).y) as usize] as *mut c_void)
                };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..((((*keyfr).frames as i32) * (4)) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
        }
        if !(*((*KeyFrameSlots_15_get_mut())
            [((*keyfr).y) as usize]
            .offset((framenumber as i32) as isize)))
        .is_null()
        {
            if (*IsTheaterShape_8_get_mut()) {
                return ( ( ( (*TheaterShapeBufferStart_7_get_mut()) as u32 ) ) . wrapping_add ( ( ( * ( (*KeyFrameSlots_15_get_mut()) [ ( ( * keyfr ) . y ) as usize ] . offset ( ( ( framenumber as i32 ) ) as isize ) ) ) as u32 ) ) ) ;
            } else {
                return (((*BigShapeBufferStart_6_get_mut())
                    as u32)
                    .wrapping_add(
                        ((*((*KeyFrameSlots_15_get_mut())
                            [((*keyfr).y) as usize]
                            .offset((framenumber as i32) as isize)))
                            as u32),
                    ));
            }
        }
    }
    buffsize = ((((*keyfr).width as i32) * ((*keyfr).height as i32)) as u16);
    ptr = ((unsafe {
        Add_Long_To_Pointer_0(
            dataptr,
            (((((framenumber as u32) << (3)) as usize)
                .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                as i32),
        )
    }) as *mut c_char);
    (unsafe {
        Mem_Copy_34(
            (ptr as *const c_void),
            ((&mut offset[(0) as usize] as *mut u32) as *mut c_void),
            12_u32,
        )
    });
    frameflags = (((offset[(0) as usize]) >> (24)) as c_char);
    if (((frameflags as i32) & (KeyFrameType_KF_KEYFRAME as i32)) != 0) {
        ptr = ((unsafe {
            Add_Long_To_Pointer_0(
                dataptr,
                (((offset[(0) as usize] as i64) & (16777215_i64)) as i32),
            )
        }) as *mut c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_0((ptr as *const c_void), 768_i32) })
                as *mut c_char);
        }
        length = (unsafe {
            LCW_Uncompress_35((ptr as *mut c_void), buffptr, (buffsize as u32))
        });
    } else {
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe = (offset[(1) as usize] as u16);
            ptr = ((unsafe {
                Add_Long_To_Pointer_0(
                    dataptr,
                    (((((currframe as u32) << (3)) as usize)
                        .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                        as i32),
                )
            }) as *mut c_char);
            (unsafe {
                Mem_Copy_34(
                    (ptr as *const c_void),
                    ((&mut offset[(0) as usize] as *mut u32) as *mut c_void),
                    ((((7_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as i32)
                        as u32),
                )
            });
        }
        offcurr = (((offset[(1) as usize] as i64) & (16777215_i64)) as u32);
        offdiff = ((((offset[(0) as usize] as i64) & (16777215_i64)) - (offcurr as i64)) as u32);
        ptr = ((unsafe { Add_Long_To_Pointer_0(dataptr, (offcurr as i32)) }) as *mut c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_0((ptr as *const c_void), 768_i32) })
                as *mut c_char);
        }
        length = (unsafe {
            LCW_Uncompress_35((ptr as *mut c_void), buffptr, (buffsize as u32))
        });
        if ((length) > (buffsize as u32)) {
            return ((0) as u32);
        }
        length = (buffsize as u32);
        (unsafe {
            Apply_XOR_Delta_36(
                ((buffptr) as *mut c_char),
                ((unsafe {
                    Add_Long_To_Pointer_0((ptr as *const c_void), (offdiff as i32))
                }) as *mut c_char),
            )
        });
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe.postfix_inc();
            subframe = 2_u16;
            'loop_: while ((currframe as i32) <= (framenumber as i32)) {
                offdiff = ((((offset[(subframe) as usize] as i64) & (16777215_i64))
                    - (offcurr as i64)) as u32);
                length = (buffsize as u32);
                (unsafe {
                    Apply_XOR_Delta_36(
                        ((buffptr) as *mut c_char),
                        ((unsafe {
                            Add_Long_To_Pointer_0((ptr as *const c_void), (offdiff as i32))
                        }) as *mut c_char),
                    )
                });
                currframe.postfix_inc();
                subframe = ((subframe as i32) + 2) as u16;
                if ((subframe as i32) >= ((7) - (1)))
                    && ((currframe as i32) <= (framenumber as i32))
                {
                    (unsafe {
                        Mem_Copy_34(
                            (unsafe {
                                Add_Long_To_Pointer_0(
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
    if ((*UseBigShapeBuffer_5_get_mut()) != 0) {
        if (*IsTheaterShape_8_get_mut()) {
            return_value =
                ((*TheaterShapeBufferPtr_13_get_mut()) as u32)
                    .clone();
            temp_shape_ptr =
                (*TheaterShapeBufferPtr_13_get_mut())
                    .offset(((*keyfr).height as i32) as isize)
                    .offset((::std::mem::size_of::<tShapeHeaderType>()) as isize);
            if (((3_u32) & (temp_shape_ptr as u32)) != 0) {
                temp_shape_ptr = ((((temp_shape_ptr.offset((3) as isize)) as u32)
                    & (4294967292_u32)) as *mut c_char);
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
            (*((*TheaterShapeBufferPtr_13_get_mut())
                as *mut tShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*TheaterShapeBufferPtr_13_get_mut())
                as *mut tShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -(((*TheaterShapeBufferStart_7_get_mut())
                    as u32) as isize),
            );
            (*((*TheaterShapeBufferPtr_13_get_mut())
                as *mut tShapeHeaderType))
                .shape_buffer = 1;
            (*((*KeyFrameSlots_15_get_mut())
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*TheaterShapeBufferPtr_13_get_mut()).offset(
                    -(((*TheaterShapeBufferStart_7_get_mut())
                        as u32) as isize),
                );
            (*TheaterShapeBufferPtr_13_get_mut()) =
                (((length).wrapping_add((temp_shape_ptr as u32))) as *mut c_char);
            if (((3_u32)
                & ((*TheaterShapeBufferPtr_13_get_mut())
                    as u32))
                != 0)
            {
                (*TheaterShapeBufferPtr_13_get_mut()) =
                    (((((*TheaterShapeBufferPtr_13_get_mut())
                        .offset((3) as isize)) as u32)
                        & (4294967292_u32)) as *mut c_char);
            }
            (*Length_18_get_mut()) = (length as i32);
            return (return_value);
        } else {
            return_value = ((*BigShapeBufferPtr_9_get_mut())
                as u32)
                .clone();
            temp_shape_ptr = (*BigShapeBufferPtr_9_get_mut())
                .offset(((*keyfr).height as i32) as isize)
                .offset((::std::mem::size_of::<tShapeHeaderType>()) as isize);
            if (((3_u32) & (temp_shape_ptr as u32)) != 0) {
                temp_shape_ptr = ((((temp_shape_ptr.offset((3) as isize)) as u32)
                    & (4294967292_u32)) as *mut c_char);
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
                as *mut tShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*BigShapeBufferPtr_9_get_mut())
                as *mut tShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -(((*BigShapeBufferStart_6_get_mut()) as u32)
                    as isize),
            );
            (*((*BigShapeBufferPtr_9_get_mut())
                as *mut tShapeHeaderType))
                .shape_buffer = 0;
            (*((*KeyFrameSlots_15_get_mut())
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*BigShapeBufferPtr_9_get_mut()).offset(
                    -(((*BigShapeBufferStart_6_get_mut())
                        as u32) as isize),
                );
            (*BigShapeBufferPtr_9_get_mut()) =
                (((length).wrapping_add((temp_shape_ptr as u32))) as *mut c_char);
            if (((3_u32)
                & ((*BigShapeBufferPtr_9_get_mut()) as u32))
                != 0)
            {
                (*BigShapeBufferPtr_9_get_mut()) =
                    (((((*BigShapeBufferPtr_9_get_mut())
                        .offset((3) as isize)) as u32)
                        & (4294967292_u32)) as *mut c_char);
            }
            (*Length_18_get_mut()) = (length as i32);
            return (return_value);
        }
    } else {
        return (buffptr as u32);
    }
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct show_info_31_SyncCell<T>(T);
impl<T> std::ops::Deref for show_info_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for show_info_31_SyncCell<T> {}
unsafe impl<T> Send for show_info_31_SyncCell<T> {}

unsafe fn __static_init_show_info_31() -> show_info_31_SyncCell<bool> {
    show_info_31_SyncCell(unsafe {  true
    })
}

/// The static, initialised exactly once.
pub static show_info_31: std::sync::OnceLock<show_info_31_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn show_info_31_get() -> &'static bool {
    &show_info_31.get_or_init(|| unsafe { __static_init_show_info_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn show_info_31_get_mut() -> &'static mut bool {
    let cell = show_info_31.get_or_init(|| unsafe { __static_init_show_info_31() });
    &mut (*(cell as *const show_info_31_SyncCell<bool> as *mut show_info_31_SyncCell<bool>)).0
}
pub unsafe fn Get_Build_Frame_Count_37(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).frames);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_X_38(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).x);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Y_39(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).y);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Width_40(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_41(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Palette_42(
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
            Add_Long_To_Pointer_0(_ptr, _size)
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
    *BigShapeBufferStart_6_get();
    *TheaterShapeBufferStart_7_get();
    *UseBigShapeBuffer_5_get();
    *IsTheaterShape_8_get();
    *BigShapeBufferPtr_9_get();
    *TotalBigShapes_10_get();
    *ReallocShapeBufferFlag_11_get();
    *OriginalUseBigShapeBuffer_12_get();
    *TheaterShapeBufferPtr_13_get();
    *TotalTheaterShapes_14_get();
    *KeyFrameSlots_15_get();
    *TotalSlotsUsed_16_get();
    *TheaterSlotsUsed_17_get();
    *Length_18_get();
}

// --- external closure stand-ins -------------------------------------------
// `MEMFLAG.H`'s `Memory_Error` hook and `EXTERNS.H`'s handler.
pub static mut Memory_Error_1: Option<unsafe extern "C" fn()> = None;
// `EXTERNS.H`'s global frame counter.
pub static mut Frame_2: i64 = 0;

#[no_mangle]
pub unsafe extern "C" fn Memory_Error_Handler_24() {}

#[no_mangle]
pub unsafe extern "C" fn Resize_Alloc_23(_ptr: *mut c_void, _size: u32) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn GlobalMemoryStatus_26(_lpBuffer: *mut _MEMORYSTATUS) {}

#[no_mangle]
pub unsafe extern "C" fn Alloc_30(_size: u32, _flags: i32) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn CCDebugString_33(_string: *mut c_char) {}

// Pinned: size/length args are cnc_ulong (u32); pre-pin LP64 gave u64.
#[no_mangle]
pub unsafe extern "C" fn Mem_Copy_34(_source: *const c_void, _dest: *mut c_void,
                                     _bytes: u32) {}

#[no_mangle]
pub unsafe extern "C" fn LCW_Uncompress_35(_source: *mut c_void, _dest: *mut c_void,
                                           _length: u32) -> u32 { 0 }

#[no_mangle]
pub unsafe extern "C" fn Apply_XOR_Delta_36(_source: *mut c_char,
                                            _delta: *mut c_char) -> u32 { 0 }
