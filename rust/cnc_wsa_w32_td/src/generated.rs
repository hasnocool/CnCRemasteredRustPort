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
pub type WSAType = u32;
pub const WSAType_WSA_NORMAL: WSAType = 0;
pub const WSAType_WSA_GHOST: WSAType = 4096;
pub const WSAType_WSA_PRIORITY2: WSAType = 8192;
pub const WSAType_WSA_TRANS: WSAType = 16384;
pub const WSAType_WSA_PRIORITY: WSAType = 32768;
pub type WSAOpenType = u32;
pub const WSAOpenType_WSA_OPEN_FROM_MEM: WSAOpenType = 0;
pub const WSAOpenType_WSA_OPEN_INDIRECT: WSAOpenType = 0;
pub const WSAOpenType_WSA_OPEN_FROM_DISK: WSAOpenType = 1;
pub const WSAOpenType_WSA_OPEN_DIRECT: WSAOpenType = 2;
pub const WSAOpenType_WSA_OPEN_TO_PAGE: WSAOpenType = 2;
pub const WSAOpenType_WSA_OPEN_TO_BUFFER: WSAOpenType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Offset: i32,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub Pitch: i32,
}
impl GraphicViewPortClass {
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
pub unsafe fn Get_Pitch(this: *mut Self) -> i32 {
        return ((*this).Pitch);
    }
pub unsafe fn Get_Offset(this: *mut Self) -> i32 {
        return ((*this).Offset);
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        (*LockCalls_3_get_mut()).postfix_inc();
        return (1);
    }
pub unsafe fn Unlock(this: *mut Self) -> i32 {
        (*UnlockCalls_4_get_mut()).postfix_inc();
        return (1);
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
pub unsafe fn Buffer_To_Page(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut Buffer: *mut c_void,
    view: *mut GraphicViewPortClass,
) -> i32 {
    let mut return_code: i32 = 0;
    if ((unsafe { GraphicViewPortClass::Lock(&raw mut (*view)) }) != 0) {
        return_code =
            (unsafe { Buffer_To_Page_C(x, y, w, h, Buffer, ((view) as *mut c_void)) });
    }
    (unsafe { GraphicViewPortClass::Unlock(&raw mut (*view)) });
    return (return_code);
}
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
pub unsafe fn Add_Long_To_Pointer(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockCalls_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LockCalls_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockCalls_3_SyncCell<T> {}
unsafe impl<T> Send for LockCalls_3_SyncCell<T> {}

unsafe fn __static_init_LockCalls_3() -> LockCalls_3_SyncCell<i32> {
    LockCalls_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LockCalls_3: std::sync::OnceLock<LockCalls_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockCalls_3_get() -> &'static i32 {
    &LockCalls_3.get_or_init(|| unsafe { __static_init_LockCalls_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockCalls_3_get_mut() -> &'static mut i32 {
    let cell = LockCalls_3.get_or_init(|| unsafe { __static_init_LockCalls_3() });
    &mut (*(cell as *const LockCalls_3_SyncCell<i32> as *mut LockCalls_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnlockCalls_4_SyncCell<T>(T);
impl<T> std::ops::Deref for UnlockCalls_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnlockCalls_4_SyncCell<T> {}
unsafe impl<T> Send for UnlockCalls_4_SyncCell<T> {}

unsafe fn __static_init_UnlockCalls_4() -> UnlockCalls_4_SyncCell<i32> {
    UnlockCalls_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnlockCalls_4: std::sync::OnceLock<UnlockCalls_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnlockCalls_4_get() -> &'static i32 {
    &UnlockCalls_4.get_or_init(|| unsafe { __static_init_UnlockCalls_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnlockCalls_4_get_mut() -> &'static mut i32 {
    let cell = UnlockCalls_4.get_or_init(|| unsafe { __static_init_UnlockCalls_4() });
    &mut (*(cell as *const UnlockCalls_4_SyncCell<i32> as *mut UnlockCalls_4_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BufferToPageCalls_5_SyncCell<T>(T);
impl<T> std::ops::Deref for BufferToPageCalls_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BufferToPageCalls_5_SyncCell<T> {}
unsafe impl<T> Send for BufferToPageCalls_5_SyncCell<T> {}

unsafe fn __static_init_BufferToPageCalls_5() -> BufferToPageCalls_5_SyncCell<i32> {
    BufferToPageCalls_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BufferToPageCalls_5: std::sync::OnceLock<BufferToPageCalls_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BufferToPageCalls_5_get() -> &'static i32 {
    &BufferToPageCalls_5.get_or_init(|| unsafe { __static_init_BufferToPageCalls_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BufferToPageCalls_5_get_mut() -> &'static mut i32 {
    let cell = BufferToPageCalls_5.get_or_init(|| unsafe { __static_init_BufferToPageCalls_5() });
    &mut (*(cell as *const BufferToPageCalls_5_SyncCell<i32> as *mut BufferToPageCalls_5_SyncCell<i32>)).0
}
pub unsafe fn Buffer_To_Page_C(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut Buffer: *mut c_void,
    mut view: *mut c_void,
) -> i32 {
    (*BufferToPageCalls_5_get_mut()).postfix_inc();
    let mut v: *mut GraphicViewPortClass = (view as *mut GraphicViewPortClass);
    let mut dest: *mut c_char =
        ((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*v)) }) as *mut c_char);
    let mut stride: i32 = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*v)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*v)) }))
        + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*v)) }));
    let mut src: *mut c_char = (Buffer as *mut c_char);
    {
        let mut row: i32 = 0;
        'loop_: while ((row) < (h)) {
            'for_body: {
                {
                    let mut __tmp_0 = {
                        (dest
                            .offset((((y) + (row)) * (stride)) as isize)
                            .offset((x) as isize) as *mut c_void)
                    };
                    let mut __tmp_1 =
                        { (src.offset(((row) * (w)) as isize) as *const c_void) };
                    let mut __tmp_2 = { (w as usize) };
                    if __tmp_2 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                    }
                    __tmp_0
                };
            }
            row.postfix_inc();
        }
    }
    return (0);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VFile {
    pub name: [c_char; 64],
    pub data: *mut u8,
    pub length: i32,
    pub pos: i32,
    pub is_open: i32,
}
impl Default for VFile {
    fn default() -> Self {
        unsafe {
            VFile {
                name: [(0 as c_char); 64],
                data: std::ptr::null_mut(),
                length: 0_i32,
                pos: 0_i32,
                is_open: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Files_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Files_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Files_6_SyncCell<T> {}
unsafe impl<T> Send for Files_6_SyncCell<T> {}

unsafe fn __static_init_Files_6() -> Files_6_SyncCell<[VFile; 8]> {
    Files_6_SyncCell(unsafe {  [<VFile>::default(); 8]
    })
}

/// The static, initialised exactly once.
pub static Files_6: std::sync::OnceLock<Files_6_SyncCell<[VFile; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Files_6_get() -> &'static [VFile; 8] {
    &Files_6.get_or_init(|| unsafe { __static_init_Files_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Files_6_get_mut() -> &'static mut [VFile; 8] {
    let cell = Files_6.get_or_init(|| unsafe { __static_init_Files_6() });
    &mut (*(cell as *const Files_6_SyncCell<[VFile; 8]> as *mut Files_6_SyncCell<[VFile; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RamFreeValue_7_SyncCell<T>(T);
impl<T> std::ops::Deref for RamFreeValue_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RamFreeValue_7_SyncCell<T> {}
unsafe impl<T> Send for RamFreeValue_7_SyncCell<T> {}

unsafe fn __static_init_RamFreeValue_7() -> RamFreeValue_7_SyncCell<i32> {
    RamFreeValue_7_SyncCell(unsafe {  ((1) << (28))
    })
}

/// The static, initialised exactly once.
pub static RamFreeValue_7: std::sync::OnceLock<RamFreeValue_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RamFreeValue_7_get() -> &'static i32 {
    &RamFreeValue_7.get_or_init(|| unsafe { __static_init_RamFreeValue_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RamFreeValue_7_get_mut() -> &'static mut i32 {
    let cell = RamFreeValue_7.get_or_init(|| unsafe { __static_init_RamFreeValue_7() });
    &mut (*(cell as *const RamFreeValue_7_SyncCell<i32> as *mut RamFreeValue_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FramePixels_8_SyncCell<T>(T);
impl<T> std::ops::Deref for FramePixels_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FramePixels_8_SyncCell<T> {}
unsafe impl<T> Send for FramePixels_8_SyncCell<T> {}

unsafe fn __static_init_FramePixels_8() -> FramePixels_8_SyncCell<i32> {
    FramePixels_8_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FramePixels_8: std::sync::OnceLock<FramePixels_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FramePixels_8_get() -> &'static i32 {
    &FramePixels_8.get_or_init(|| unsafe { __static_init_FramePixels_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FramePixels_8_get_mut() -> &'static mut i32 {
    let cell = FramePixels_8.get_or_init(|| unsafe { __static_init_FramePixels_8() });
    &mut (*(cell as *const FramePixels_8_SyncCell<i32> as *mut FramePixels_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllocCalls_9_SyncCell<T>(T);
impl<T> std::ops::Deref for AllocCalls_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllocCalls_9_SyncCell<T> {}
unsafe impl<T> Send for AllocCalls_9_SyncCell<T> {}

unsafe fn __static_init_AllocCalls_9() -> AllocCalls_9_SyncCell<i32> {
    AllocCalls_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AllocCalls_9: std::sync::OnceLock<AllocCalls_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllocCalls_9_get() -> &'static i32 {
    &AllocCalls_9.get_or_init(|| unsafe { __static_init_AllocCalls_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllocCalls_9_get_mut() -> &'static mut i32 {
    let cell = AllocCalls_9.get_or_init(|| unsafe { __static_init_AllocCalls_9() });
    &mut (*(cell as *const AllocCalls_9_SyncCell<i32> as *mut AllocCalls_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FreeCalls_10_SyncCell<T>(T);
impl<T> std::ops::Deref for FreeCalls_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FreeCalls_10_SyncCell<T> {}
unsafe impl<T> Send for FreeCalls_10_SyncCell<T> {}

unsafe fn __static_init_FreeCalls_10() -> FreeCalls_10_SyncCell<i32> {
    FreeCalls_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FreeCalls_10: std::sync::OnceLock<FreeCalls_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_10_get() -> &'static i32 {
    &FreeCalls_10.get_or_init(|| unsafe { __static_init_FreeCalls_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_10_get_mut() -> &'static mut i32 {
    let cell = FreeCalls_10.get_or_init(|| unsafe { __static_init_FreeCalls_10() });
    &mut (*(cell as *const FreeCalls_10_SyncCell<i32> as *mut FreeCalls_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAllocSizeValue_11_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAllocSizeValue_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAllocSizeValue_11_SyncCell<T> {}
unsafe impl<T> Send for LastAllocSizeValue_11_SyncCell<T> {}

unsafe fn __static_init_LastAllocSizeValue_11() -> LastAllocSizeValue_11_SyncCell<u32> {
    LastAllocSizeValue_11_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastAllocSizeValue_11: std::sync::OnceLock<LastAllocSizeValue_11_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSizeValue_11_get() -> &'static u32 {
    &LastAllocSizeValue_11.get_or_init(|| unsafe { __static_init_LastAllocSizeValue_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSizeValue_11_get_mut() -> &'static mut u32 {
    let cell = LastAllocSizeValue_11.get_or_init(|| unsafe { __static_init_LastAllocSizeValue_11() });
    &mut (*(cell as *const LastAllocSizeValue_11_SyncCell<u32> as *mut LastAllocSizeValue_11_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_12_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_12_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_12_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_12() -> OpenCalls_12_SyncCell<i32> {
    OpenCalls_12_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_12: std::sync::OnceLock<OpenCalls_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_12_get() -> &'static i32 {
    &OpenCalls_12.get_or_init(|| unsafe { __static_init_OpenCalls_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_12_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_12.get_or_init(|| unsafe { __static_init_OpenCalls_12() });
    &mut (*(cell as *const OpenCalls_12_SyncCell<i32> as *mut OpenCalls_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CloseCalls_13_SyncCell<T>(T);
impl<T> std::ops::Deref for CloseCalls_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CloseCalls_13_SyncCell<T> {}
unsafe impl<T> Send for CloseCalls_13_SyncCell<T> {}

unsafe fn __static_init_CloseCalls_13() -> CloseCalls_13_SyncCell<i32> {
    CloseCalls_13_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CloseCalls_13: std::sync::OnceLock<CloseCalls_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CloseCalls_13_get() -> &'static i32 {
    &CloseCalls_13.get_or_init(|| unsafe { __static_init_CloseCalls_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CloseCalls_13_get_mut() -> &'static mut i32 {
    let cell = CloseCalls_13.get_or_init(|| unsafe { __static_init_CloseCalls_13() });
    &mut (*(cell as *const CloseCalls_13_SyncCell<i32> as *mut CloseCalls_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LCWCalls_14_SyncCell<T>(T);
impl<T> std::ops::Deref for LCWCalls_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LCWCalls_14_SyncCell<T> {}
unsafe impl<T> Send for LCWCalls_14_SyncCell<T> {}

unsafe fn __static_init_LCWCalls_14() -> LCWCalls_14_SyncCell<i32> {
    LCWCalls_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LCWCalls_14: std::sync::OnceLock<LCWCalls_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LCWCalls_14_get() -> &'static i32 {
    &LCWCalls_14.get_or_init(|| unsafe { __static_init_LCWCalls_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LCWCalls_14_get_mut() -> &'static mut i32 {
    let cell = LCWCalls_14.get_or_init(|| unsafe { __static_init_LCWCalls_14() });
    &mut (*(cell as *const LCWCalls_14_SyncCell<i32> as *mut LCWCalls_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct XorCalls_15_SyncCell<T>(T);
impl<T> std::ops::Deref for XorCalls_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for XorCalls_15_SyncCell<T> {}
unsafe impl<T> Send for XorCalls_15_SyncCell<T> {}

unsafe fn __static_init_XorCalls_15() -> XorCalls_15_SyncCell<i32> {
    XorCalls_15_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static XorCalls_15: std::sync::OnceLock<XorCalls_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn XorCalls_15_get() -> &'static i32 {
    &XorCalls_15.get_or_init(|| unsafe { __static_init_XorCalls_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn XorCalls_15_get_mut() -> &'static mut i32 {
    let cell = XorCalls_15.get_or_init(|| unsafe { __static_init_XorCalls_15() });
    &mut (*(cell as *const XorCalls_15_SyncCell<i32> as *mut XorCalls_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct XorPageCalls_16_SyncCell<T>(T);
impl<T> std::ops::Deref for XorPageCalls_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for XorPageCalls_16_SyncCell<T> {}
unsafe impl<T> Send for XorPageCalls_16_SyncCell<T> {}

unsafe fn __static_init_XorPageCalls_16() -> XorPageCalls_16_SyncCell<i32> {
    XorPageCalls_16_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static XorPageCalls_16: std::sync::OnceLock<XorPageCalls_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn XorPageCalls_16_get() -> &'static i32 {
    &XorPageCalls_16.get_or_init(|| unsafe { __static_init_XorPageCalls_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn XorPageCalls_16_get_mut() -> &'static mut i32 {
    let cell = XorPageCalls_16.get_or_init(|| unsafe { __static_init_XorPageCalls_16() });
    &mut (*(cell as *const XorPageCalls_16_SyncCell<i32> as *mut XorPageCalls_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastXorCopyValue_17_SyncCell<T>(T);
impl<T> std::ops::Deref for LastXorCopyValue_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastXorCopyValue_17_SyncCell<T> {}
unsafe impl<T> Send for LastXorCopyValue_17_SyncCell<T> {}

unsafe fn __static_init_LastXorCopyValue_17() -> LastXorCopyValue_17_SyncCell<i32> {
    LastXorCopyValue_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LastXorCopyValue_17: std::sync::OnceLock<LastXorCopyValue_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastXorCopyValue_17_get() -> &'static i32 {
    &LastXorCopyValue_17.get_or_init(|| unsafe { __static_init_LastXorCopyValue_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastXorCopyValue_17_get_mut() -> &'static mut i32 {
    let cell = LastXorCopyValue_17.get_or_init(|| unsafe { __static_init_LastXorCopyValue_17() });
    &mut (*(cell as *const LastXorCopyValue_17_SyncCell<i32> as *mut LastXorCopyValue_17_SyncCell<i32>)).0
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((!((*Files_6_get_mut())[(i) as usize]
                    .data)
                    .is_null())
                    && ((cnc_strcmp(
                        ((*Files_6_get_mut())[(i) as usize]
                            .name
                            .as_mut_ptr())
                        .cast_const(),
                        file_name,
                    )) == (0)))
                    && (!((*Files_6_get_mut())[(i) as usize]
                        .is_open
                        != 0))
                {
                    (*Files_6_get_mut())[(i) as usize].pos = 0;
                    (*Files_6_get_mut())[(i) as usize]
                        .is_open = 1;
                    (*OpenCalls_12_get_mut()).postfix_inc();
                    return ((i) + (1));
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn Close_File(mut handle: i32) {
    (*CloseCalls_13_get_mut()).postfix_inc();
    if ((handle) >= (1)) && ((handle) <= (8)) {
        (*Files_6_get_mut())[((handle) - (1)) as usize]
            .is_open = 0;
    }
}
pub unsafe fn Read_File(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if (((handle) < (1)) || ((handle) > (8)))
        || (!(!((*Files_6_get_mut())
            [((handle) - (1)) as usize]
            .data)
            .is_null()))
    {
        return (0);
    }
    let mut f: *mut VFile = (&mut (*Files_6_get_mut())
        [((handle) - (1)) as usize] as *mut VFile);
    let mut avail: i32 = (((*f).length) - ((*f).pos));
    if ((avail) <= (0)) {
        return (0);
    }
    let mut n: i32 = if ((bytes as i32) < (avail)) {
        (bytes as i32)
    } else {
        avail
    };
    if ((n) > (0)) {
        {
            let mut __tmp_3 = { ((*f).data.offset(((*f).pos) as isize) as *const c_void) };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
            }
            buf
        };
        (*f).pos += n;
    }
    return (n);
}
pub unsafe fn Seek_File(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (1)) || ((handle) > (8)))
        || (!(!((*Files_6_get_mut())
            [((handle) - (1)) as usize]
            .data)
            .is_null()))
    {
        return ((0) as u32);
    }
    let mut f: *mut VFile = (&mut (*Files_6_get_mut())
        [((handle) - (1)) as usize] as *mut VFile);
    if ((starting) == (0)) {
        (*f).pos = offset;
    } else if ((starting) == (1)) {
        (*f).pos += offset;
    } else if ((starting) == (2)) {
        (*f).pos = (((*f).length) + (offset));
    }
    if (((*f).pos) < (0)) {
        (*f).pos = 0;
    }
    return ((*f).pos as u32);
}
pub unsafe fn Alloc(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut c_void {
    (*AllocCalls_9_get_mut()).postfix_inc();
    (*LastAllocSizeValue_11_get_mut()) = bytes_to_alloc;
    let mut p: *mut c_void = malloc_unsafe(
        (if (bytes_to_alloc != 0) {
            bytes_to_alloc
        } else {
            1_u32
        } as usize),
    );
    if (!(p).is_null()) && (((flags as i32) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let mut byte_0 = p as *mut u8;
            for offset in 0..(bytes_to_alloc as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return (p);
}
pub unsafe fn Free(mut pointer: *const c_void) {
    (*FreeCalls_10_get_mut()).postfix_inc();
    free_unsafe((pointer as *mut c_void));
}
pub unsafe fn Ram_Free(mut flag: MemoryFlagType) -> i32 {
    return (*RamFreeValue_7_get_mut());
}
pub unsafe fn Mem_Copy(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut bytes_to_copy: u32,
) {
    let mut d: *mut u8 = (dest as *mut u8);
    let mut s: *const u8 = (source as *const u8);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (bytes_to_copy)) {
            'for_body: {
                (*d.offset((i) as isize)) = (*s.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn LCW_Uncompress(
    mut source: *mut c_void,
    mut dest: *mut c_void,
    mut length: u32,
) -> u32 {
    (*LCWCalls_14_get_mut()).postfix_inc();
    let mut d: *mut u8 = (dest as *mut u8);
    let mut s: *const u8 = (source as *const u8);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (length)) {
            'for_body: {
                (*d.offset((i) as isize)) = (*s.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    return (length);
}
pub unsafe fn Apply_XOR_Delta(
    mut source_ptr: *mut c_char,
    mut delta_ptr: *mut c_char,
) -> u32 {
    (*XorCalls_15_get_mut()).postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*FramePixels_8_get_mut())) {
            'for_body: {
                (*source_ptr.offset((i) as isize)) = (((*source_ptr.offset((i) as isize)) as i32)
                    ^ ((*delta_ptr.offset((i) as isize)) as i32))
                    as c_char;
            }
            i.postfix_inc();
        }
    }
    return ((*FramePixels_8_get_mut()) as u32);
}
pub unsafe fn Apply_XOR_Delta_To_Page_Or_Viewport(
    mut target: *mut c_void,
    mut delta: *mut c_void,
    mut width: i32,
    mut nextrow: i32,
    mut copy: i32,
) {
    (*XorPageCalls_16_get_mut()).postfix_inc();
    (*LastXorCopyValue_17_get_mut()) = copy;
    let mut t: *mut u8 = (target as *mut u8);
    let mut d: *mut u8 = (delta as *mut u8);
    if (copy != 0) {
        {
            let mut __tmp_5 = { (t as *mut c_void) };
            let mut __tmp_6 = { (d as *const c_void) };
            let mut __tmp_7 =
                { ((*FramePixels_8_get_mut()) as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*FramePixels_8_get_mut())) {
                'for_body: {
                    (*t.offset((i) as isize)) = (((*t.offset((i) as isize)) as i32)
                        ^ ((*d.offset((i) as isize)) as i32))
                        as u8;
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_WSA_W32_TD_Reset() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                free_unsafe(
                    ((*Files_6_get_mut())[(i) as usize].data
                        as *mut c_void),
                );
                {
                    let mut __tmp_8 = {
                        ((&mut (*Files_6_get_mut())
                            [(i) as usize] as *mut VFile)
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_8 as *mut u8;
                    for offset in 0..::std::mem::size_of::<VFile>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_8
                };
            }
            i.postfix_inc();
        }
    }
    (*RamFreeValue_7_get_mut()) = ((1) << (28));
    (*FramePixels_8_get_mut()) = 0;
    (*AllocCalls_9_get_mut()) = 0;
    (*FreeCalls_10_get_mut()) = 0;
    (*LastAllocSizeValue_11_get_mut()) = 0_u32;
    (*OpenCalls_12_get_mut()) = 0;
    (*CloseCalls_13_get_mut()) = 0;
    (*LCWCalls_14_get_mut()) = 0;
    (*XorCalls_15_get_mut()) = 0;
    (*XorPageCalls_16_get_mut()) = 0;
    (*LastXorCopyValue_17_get_mut()) = 0;
    (*BufferToPageCalls_5_get_mut()) = 0;
    (*LockCalls_3_get_mut()) = 0;
    (*UnlockCalls_4_get_mut()) = 0;
}
pub unsafe fn CNC_WSA_W32_TD_SetFile(
    mut name: *const c_char,
    mut data: *const c_void,
    mut length: i32,
) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !(!((*Files_6_get_mut())[(i) as usize]
                    .data)
                    .is_null())
                {
                    (unsafe {
                        let ___dest: *mut c_char =
                            (*Files_6_get_mut())[(i) as usize]
                                .name
                                .as_mut_ptr();
                        let ___n: usize = (::std::mem::size_of::<[c_char; 64]>() as usize)
                            .wrapping_sub(1_usize);
                        cnc_strncpy(___dest, name, ___n)
                    });
                    (*Files_6_get_mut())[(i) as usize].data =
                        ((malloc_unsafe(
                            (if (length != 0) { length } else { 1 } as usize),
                        )) as *mut u8);
                    {
                        let mut __tmp_9 = {
                            ((*Files_6_get_mut())[(i) as usize]
                                .data as *mut c_void)
                        };
                        let mut __tmp_10 = { (length as usize) };
                        if __tmp_10 != 0 {
                            ::std::ptr::copy_nonoverlapping(data, __tmp_9, __tmp_10)
                        }
                        __tmp_9
                    };
                    (*Files_6_get_mut())[(i) as usize]
                        .length = length;
                    (*Files_6_get_mut())[(i) as usize].pos = 0;
                    (*Files_6_get_mut())[(i) as usize]
                        .is_open = 0;
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_WSA_W32_TD_SetRamFree(mut value: i32) {
    (*RamFreeValue_7_get_mut()) = value;
}
pub unsafe fn CNC_WSA_W32_TD_SetFramePixels(mut value: i32) {
    (*FramePixels_8_get_mut()) = value;
}
pub unsafe fn CNC_WSA_W32_TD_AllocCount() -> i32 {
    return (*AllocCalls_9_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_FreeCount() -> i32 {
    return (*FreeCalls_10_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_LastAllocSize() -> u32 {
    return (*LastAllocSizeValue_11_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_OpenCount() -> i32 {
    return (*OpenCalls_12_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_CloseCount() -> i32 {
    return (*CloseCalls_13_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_LCWCount() -> i32 {
    return (*LCWCalls_14_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_XorCount() -> i32 {
    return (*XorCalls_15_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_XorPageCount() -> i32 {
    return (*XorPageCalls_16_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_LastXorCopy() -> i32 {
    return (*LastXorCopyValue_17_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_BufferToPageCount() -> i32 {
    return (*BufferToPageCalls_5_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_LockCount() -> i32 {
    return (*LockCalls_3_get_mut());
}
pub unsafe fn CNC_WSA_W32_TD_UnlockCount() -> i32 {
    return (*UnlockCalls_4_get_mut());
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
pub unsafe fn ABS(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SysAnimHeaderType {
    pub current_frame: u16,
    pub total_frames: u16,
    pub pixel_x: u16,
    pub pixel_y: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
    pub largest_frame_size: u16,
    pub delta_buffer: *mut c_char,
    pub file_buffer: *mut c_char,
    pub file_name: [c_char; 13],
    pub flags: i16,
    pub file_handle: i16,
    pub anim_mem_size: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WSA_FileHeaderType {
    pub total_frames: u16,
    pub pixel_x: u16,
    pub pixel_y: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
    pub frame0_offset: u32,
    pub frame0_end: u32,
}
pub unsafe fn Open_Animation(
    mut file_name: *const c_char,
    mut user_buffer: *mut c_char,
    mut user_buffer_size: i32,
    mut user_flags: WSAOpenType,
    mut palette: *mut u8,
) -> *mut c_void {
    let mut fh: i32 = 0_i32;
    let mut anim_flags: i32 = 0_i32;
    let mut palette_adjust: i32 = 0_i32;
    let mut offsets_size: u32 = 0_u32;
    let mut frame0_size: u32 = 0_u32;
    let mut target_buffer_size: i32 = 0_i32;
    let mut delta_buffer_size: i32 = 0_i32;
    let mut file_buffer_size: i32 = 0_i32;
    let mut max_buffer_size: i32 = 0_i32;
    let mut min_buffer_size: i32 = 0_i32;
    let mut sys_anim_header_buffer: *mut c_char = std::ptr::null_mut();
    let mut target_buffer: *mut c_char = std::ptr::null_mut();
    let mut delta_buffer: *mut c_char = std::ptr::null_mut();
    let mut delta_back: *mut c_char = std::ptr::null_mut();
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    let mut file_header: WSA_FileHeaderType = <WSA_FileHeaderType>::default();
    anim_flags = 0;
    fh = (unsafe { Open_File(file_name, 1) });
    (unsafe {
        Read_File(
            fh,
            (((&mut file_header as *mut WSA_FileHeaderType) as *mut c_char)
                as *mut c_void),
            (::std::mem::size_of::<WSA_FileHeaderType>() as u32),
        )
    });
    if (((file_header.flags as i32) & (1)) != 0) {
        anim_flags |= 256;
        palette_adjust = 768;
        if !((palette).is_null()) {
            (unsafe {
                Seek_File(
                    fh,
                    (((::std::mem::size_of::<u32>() as usize)
                        .wrapping_mul(((file_header.total_frames) as usize)))
                        as i32),
                    1,
                )
            });
            (unsafe { Read_File(fh, (palette as *mut c_void), 768_u32) });
        }
    } else {
        palette_adjust = 0;
    }
    if (((file_header.flags as i32) & (2)) != 0) {
        anim_flags |= 512;
    }
    file_buffer_size = ((unsafe { Seek_File(fh, 0_i32, 2) }) as i32);
    if (file_header.frame0_offset != 0) {
        let mut tlong: i32 = 0_i32;
        tlong = (((file_header.frame0_end).wrapping_sub(file_header.frame0_offset)) as i32);
        frame0_size = ((tlong as u16) as u32);
    } else {
        anim_flags |= 64;
        frame0_size = 0_u32;
    }
    file_buffer_size = ((file_buffer_size as usize).wrapping_sub(
        (((palette_adjust as u32).wrapping_add(frame0_size)) as usize).wrapping_add(
            (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
            )) as usize),
        ),
    )) as i32;
    if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_DIRECT as i32)) != 0) {
        target_buffer_size = 0_i32;
    } else {
        anim_flags |= 16;
        target_buffer_size = (((file_header.pixel_width as u32)
            .wrapping_mul((file_header.pixel_height as u32))) as i32);
    }
    delta_buffer_size = ((((file_header.largest_frame_size as u32) as usize).wrapping_add(
        (((::std::mem::size_of::<i16>() as usize)
            .wrapping_add((::std::mem::size_of::<u32>() as usize))) as usize),
    )) as i32);
    min_buffer_size = ((target_buffer_size) + (delta_buffer_size));
    max_buffer_size = ((min_buffer_size) + (file_buffer_size));
    if (!(user_buffer).is_null()) && ((user_buffer_size) < (min_buffer_size)) {
        (unsafe { Close_File(fh) });
        return std::ptr::null_mut();
    }
    if (user_buffer).is_null() {
        if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_FROM_DISK as i32)) != 0) {
            user_buffer_size = min_buffer_size;
        } else if !(user_buffer_size != 0) {
            user_buffer_size = max_buffer_size;
        } else if ((user_buffer_size) < (max_buffer_size)) {
            user_buffer_size = min_buffer_size;
        } else {
            user_buffer_size = max_buffer_size;
        }
        if ((user_buffer_size) > (unsafe { Ram_Free(MemoryFlagType_MEM_NORMAL) })) {
            if ((min_buffer_size) > (unsafe { Ram_Free(MemoryFlagType_MEM_NORMAL) })) {
                (unsafe { Close_File(fh) });
                return std::ptr::null_mut();
            }
            user_buffer_size = min_buffer_size;
        }
        user_buffer = ((unsafe { Alloc((user_buffer_size as u32), MemoryFlagType_MEM_CLEAR) })
            as *mut c_char);
        anim_flags |= 2;
    } else {
        if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_FROM_DISK as i32)) != 0)
            || ((user_buffer_size) < (max_buffer_size))
        {
            user_buffer_size = min_buffer_size;
        } else {
            user_buffer_size = max_buffer_size;
        }
        anim_flags |= 1;
    }
    sys_anim_header_buffer = user_buffer;
    target_buffer = ((unsafe {
        Add_Long_To_Pointer(
            (sys_anim_header_buffer as *const c_void),
            (::std::mem::size_of::<SysAnimHeaderType>() as i32),
        )
    }) as *mut c_char);
    delta_buffer = ((unsafe {
        Add_Long_To_Pointer((target_buffer as *const c_void), target_buffer_size)
    }) as *mut c_char);
    if (target_buffer_size != 0) {
        {
            let mut __tmp_0 = { (target_buffer as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((target_buffer_size as u16) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
    sys_header = (sys_anim_header_buffer as *mut SysAnimHeaderType);
    (*sys_header).current_frame = {
        (*sys_header).total_frames = file_header.total_frames;
        (*sys_header).total_frames
    };
    (*sys_header).pixel_x = file_header.pixel_x;
    (*sys_header).pixel_y = file_header.pixel_y;
    (*sys_header).pixel_width = file_header.pixel_width;
    (*sys_header).pixel_height = file_header.pixel_height;
    (*sys_header).anim_mem_size = (user_buffer_size as u32);
    (*sys_header).delta_buffer = delta_buffer;
    (*sys_header).largest_frame_size = (((delta_buffer_size as usize)
        .wrapping_sub((::std::mem::size_of::<SysAnimHeaderType>() as usize)))
        as u16);
    (unsafe { cnc_strcpy((*sys_header).file_name.as_mut_ptr(), file_name) });
    offsets_size = ((((file_header.total_frames as i32) + (2)) << (2)) as u32);
    if ((user_buffer_size) == (max_buffer_size)) {
        (*sys_header).file_buffer = ((unsafe {
            Add_Long_To_Pointer(
                (delta_buffer as *const c_void),
                ((*sys_header).largest_frame_size as i32),
            )
        }) as *mut c_char);
        (unsafe {
            Seek_File(
                fh,
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as i32),
                0,
            )
        });
        (unsafe {
            Read_File(
                fh,
                ((*sys_header).file_buffer as *mut c_void),
                offsets_size,
            )
        });
        (unsafe {
            Seek_File(
                fh,
                (((frame0_size).wrapping_add((palette_adjust as u32))) as i32),
                1,
            )
        });
        (unsafe {
            let _buf: *mut c_void =
                ((*sys_header).file_buffer.offset((offsets_size) as isize) as *mut c_void);
            let _bytes: u32 = (file_buffer_size as u32).wrapping_sub(offsets_size);
            Read_File(fh, _buf, _bytes)
        });
        if ((unsafe {
            let _file_buffer: *mut c_char = (*sys_header).file_buffer;
            let _frame: i32 = (((*sys_header).total_frames as i32) + (1));
            Get_Resident_Frame_Offset(_file_buffer, _frame)
        }) != 0)
        {
            anim_flags |= 8;
        } else {
            anim_flags |= ((32) | (8));
        }
    } else {
        if ((unsafe {
            Get_File_Frame_Offset(
                fh,
                (((*sys_header).total_frames as i32) + (1)),
                palette_adjust,
            )
        }) != 0)
        {
            anim_flags |= 4;
        } else {
            anim_flags |= ((32) | (4));
        }
        (*sys_header).file_buffer = std::ptr::null_mut();
    }
    delta_back = ((unsafe {
        Add_Long_To_Pointer(
            (delta_buffer as *const c_void),
            ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame0_size)) as i32),
        )
    }) as *mut c_char);
    (unsafe {
        Seek_File(
            fh,
            ((((((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
            )) as usize)
                .wrapping_add((offsets_size as usize)))
            .wrapping_add((palette_adjust as usize))) as i32),
            0,
        )
    });
    (unsafe { Read_File(fh, (delta_back as *mut c_void), frame0_size) });
    if (((anim_flags) & (8)) != 0) {
        (*sys_header).file_handle = (-1_i32 as i16);
        (unsafe { Close_File(fh) });
    } else {
        (*sys_header).file_handle = (fh as i16);
    }
    (unsafe {
        LCW_Uncompress(
            (delta_back as *mut c_void),
            (delta_buffer as *mut c_void),
            ((*sys_header).largest_frame_size as u32),
        )
    });
    (*sys_header).flags = (anim_flags as i16);
    return ((user_buffer) as *mut c_void);
}
pub unsafe fn Close_Animation(mut handle: *mut c_void) {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    sys_header = (handle as *mut SysAnimHeaderType);
    if ((((*sys_header).flags as i32) & (4)) != 0) {
        (unsafe { Close_File(((*sys_header).file_handle as i32)) });
    }
    if (!(handle).is_null()) && ((((*sys_header).flags as i32) & (2)) != 0) {
        (unsafe { Free((handle).cast_const()) });
    }
}
pub unsafe fn Animate_Frame(
    mut handle: *mut c_void,
    view: *mut GraphicViewPortClass,
    mut frame_number: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut flags_and_prio: WSAType,
    mut magic_cols: *mut c_void,
    mut magic: *mut c_void,
) -> i32 {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    let mut curr_frame: i32 = 0_i32;
    let mut total_frames: i32 = 0_i32;
    let mut distance: i32 = 0_i32;
    let mut search_dir: i32 = 0_i32;
    let mut search_frames: i32 = 0_i32;
    let mut loop_: i32 = 0_i32;
    let mut frame_buffer: *mut c_char = std::ptr::null_mut();
    let mut direct_to_dest: i32 = 0_i32;
    let mut dest_width: i32 = 0_i32;
    sys_header = (handle as *mut SysAnimHeaderType);
    total_frames = ((*sys_header).total_frames as i32);
    if (!(!(handle).is_null())) || ((total_frames) <= (frame_number)) {
        return 0;
    }
    if ((unsafe { GraphicViewPortClass::Lock(&raw mut (*view)) }) != (1)) {
        return (0);
    }
    dest_width = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*view)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*view)) }))
        + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*view)) }));
    x_pixel += (((*sys_header).pixel_x as i16) as i32);
    y_pixel += (((*sys_header).pixel_y as i16) as i32);
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        frame_buffer = ((unsafe {
            Add_Long_To_Pointer(
                (sys_header as *const c_void),
                (::std::mem::size_of::<SysAnimHeaderType>() as i32),
            )
        }) as *mut c_char);
        direct_to_dest = 0;
    } else {
        frame_buffer =
            ((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*view)) }) as *mut c_char);
        frame_buffer =
            (frame_buffer).wrapping_add((((y_pixel) * (dest_width)) + (x_pixel)) as usize);
        direct_to_dest = 1;
    }
    if (((*sys_header).current_frame as i32) == (total_frames)) {
        if !((((*sys_header).flags as i32) & (64)) != 0) {
            if (direct_to_dest != 0) {
                (unsafe {
                    let _delta: *mut c_void =
                        ((*sys_header).delta_buffer as *mut c_void);
                    let _width: i32 = ((*sys_header).pixel_width as i32);
                    let _copy: i32 = if ((((*sys_header).flags as i32) & (512)) != 0) {
                        0
                    } else {
                        1
                    };
                    Apply_XOR_Delta_To_Page_Or_Viewport(
                        (frame_buffer as *mut c_void),
                        _delta,
                        _width,
                        dest_width,
                        _copy,
                    )
                });
            } else {
                (unsafe { Apply_XOR_Delta(frame_buffer, (*sys_header).delta_buffer) });
            }
        }
        (*sys_header).current_frame = 0_u16;
    }
    curr_frame = ((*sys_header).current_frame as i32);
    distance = (unsafe { ABS(((curr_frame) - (frame_number))) });
    search_dir = 1;
    if ((frame_number) > (curr_frame)) {
        search_frames = (((total_frames) - (frame_number)) + (curr_frame));
        if ((search_frames) < (distance)) && (!((((*sys_header).flags as i32) & (32)) != 0)) {
            search_dir = -1_i32;
        } else {
            search_frames = distance;
        }
    } else {
        search_frames = (((total_frames) - (curr_frame)) + (frame_number));
        if ((search_frames) >= (distance)) || ((((*sys_header).flags as i32) & (32)) != 0) {
            search_dir = -1_i32;
            search_frames = distance;
        }
    }
    if ((search_dir) > (0)) {
        loop_ = 0;
        'loop_: while ((loop_) < (search_frames)) {
            'for_body: {
                curr_frame += search_dir;
                (unsafe { Apply_Delta(sys_header, curr_frame, frame_buffer, dest_width) });
                if ((curr_frame) == (total_frames)) {
                    curr_frame = 0;
                }
            }
            loop_.postfix_inc();
        }
    } else {
        loop_ = 0;
        'loop_: while ((loop_) < (search_frames)) {
            'for_body: {
                if ((curr_frame) == (0)) {
                    curr_frame = total_frames;
                }
                (unsafe { Apply_Delta(sys_header, curr_frame, frame_buffer, dest_width) });
                curr_frame += search_dir;
            }
            loop_.postfix_inc();
        }
    }
    (*sys_header).current_frame = ((frame_number as i16) as u16);
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        (unsafe {
            let _w: i32 = ((*sys_header).pixel_width as i32);
            let _h: i32 = ((*sys_header).pixel_height as i32);
            Buffer_To_Page(
                x_pixel,
                y_pixel,
                _w,
                _h,
                (frame_buffer as *mut c_void),
                view,
            )
        });
    }
    (unsafe { GraphicViewPortClass::Unlock(&raw mut (*view)) });
    return 1;
}
pub unsafe fn Get_Animation_Frame_Count(mut handle: *mut c_void) -> i32 {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType);
    return (((*sys_header).total_frames as i16) as i32);
}
pub unsafe fn Get_Animation_X(mut handle: *const c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_x) as i32);
}
pub unsafe fn Get_Animation_Y(mut handle: *const c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_y) as i32);
}
pub unsafe fn Get_Animation_Width(mut handle: *const c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_width) as i32);
}
pub unsafe fn Get_Animation_Height(mut handle: *const c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_height) as i32);
}
pub unsafe fn Get_Animation_Palette(mut handle: *const c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).flags as i32) & (256));
}
pub unsafe fn Get_Animation_Size(mut handle: *const c_void) -> u32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0_u32;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return ((*sys_header).anim_mem_size);
}
pub unsafe fn Get_Resident_Frame_Offset(
    mut file_buffer: *mut c_char,
    mut frame: i32,
) -> u32 {
    let mut frame0_size: u32 = 0_u32;
    let mut lptr: *mut u32 = std::ptr::null_mut();
    lptr = (file_buffer as *mut u32);
    if ((*lptr) != 0) {
        frame0_size = (*lptr.offset((1) as isize)).wrapping_sub((*lptr));
    } else {
        frame0_size = 0_u32;
    }
    lptr = (lptr).wrapping_add(frame as usize);
    if ((*lptr) != 0) {
        return ((((*lptr) as usize).wrapping_sub(
            ((frame0_size as usize).wrapping_add(
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as usize),
            )),
        )) as u32);
    } else {
        return ((0_i64) as u32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Get_File_Frame_Offset(
    mut file_handle: i32,
    mut frame: i32,
    mut palette_adjust: i32,
) -> u32 {
    let mut offset: u32 = 0_u32;
    (unsafe {
        Seek_File(
            file_handle,
            (((((frame) << (2)) as usize).wrapping_add(
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as usize),
            )) as i32),
            0,
        )
    });
    if (((unsafe {
        Read_File(
            file_handle,
            (((&mut offset as *mut u32) as *mut c_char) as *mut c_void),
            (::std::mem::size_of::<u32>() as u32),
        )
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        offset = 0_u32;
    }
    offset = (offset).wrapping_add((palette_adjust as u32));
    return (offset);
}
pub unsafe fn Apply_Delta(
    mut sys_header: *mut SysAnimHeaderType,
    mut curr_frame: i32,
    mut dest_ptr: *mut c_char,
    mut dest_w: i32,
) -> i32 {
    let mut data_ptr: *mut c_char = std::ptr::null_mut();
    let mut delta_back: *mut c_char = std::ptr::null_mut();
    let mut file_handle: i32 = 0_i32;
    let mut palette_adjust: i32 = 0_i32;
    let mut frame_data_size: u32 = 0_u32;
    let mut frame_offset: u32 = 0_u32;
    palette_adjust = (if ((((*sys_header).flags as i32) & (256)) != 0) {
        768
    } else {
        0
    });
    delta_back = (*sys_header).delta_buffer;
    if ((((*sys_header).flags as i32) & (8)) != 0) {
        frame_offset =
            (unsafe { Get_Resident_Frame_Offset((*sys_header).file_buffer, curr_frame) });
        frame_data_size = (unsafe {
            Get_Resident_Frame_Offset((*sys_header).file_buffer, ((curr_frame) + (1)))
        })
        .wrapping_sub(frame_offset);
        data_ptr = ((unsafe {
            Add_Long_To_Pointer(
                ((*sys_header).file_buffer as *const c_void),
                (frame_offset as i32),
            )
        }) as *mut c_char);
        delta_back = ((unsafe {
            Add_Long_To_Pointer(
                (delta_back as *const c_void),
                ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame_data_size)) as i32),
            )
        }) as *mut c_char);
        (unsafe {
            Mem_Copy(
                (data_ptr as *const c_void),
                (delta_back as *mut c_void),
                frame_data_size,
            )
        });
    } else if ((((*sys_header).flags as i32) & (4)) != 0) {
        file_handle = ((*sys_header).file_handle as i32);
        (unsafe { Seek_File(file_handle, 0_i32, 0) });
        frame_offset =
            (unsafe { Get_File_Frame_Offset(file_handle, curr_frame, palette_adjust) });
        frame_data_size = (unsafe {
            Get_File_Frame_Offset(file_handle, ((curr_frame) + (1)), palette_adjust)
        })
        .wrapping_sub(frame_offset);
        if (!(frame_offset != 0)) || (!(frame_data_size != 0)) {
            return (0);
        }
        (unsafe { Seek_File(file_handle, (frame_offset as i32), 0) });
        delta_back = ((unsafe {
            Add_Long_To_Pointer(
                (delta_back as *const c_void),
                ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame_data_size)) as i32),
            )
        }) as *mut c_char);
        if (((unsafe {
            Read_File(
                file_handle,
                (delta_back as *mut c_void),
                frame_data_size,
            )
        }) as u32)
            != (frame_data_size))
        {
            return (0);
        }
    }
    (unsafe {
        let _dest: *mut c_void = ((*sys_header).delta_buffer as *mut c_void);
        let _length: u32 = ((*sys_header).largest_frame_size as u32);
        LCW_Uncompress((delta_back as *mut c_void), _dest, _length)
    });
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        (unsafe { Apply_XOR_Delta(dest_ptr, (*sys_header).delta_buffer) });
    } else {
        (unsafe {
            let _delta: *mut c_void = ((*sys_header).delta_buffer as *mut c_void);
            let _width: i32 = ((*sys_header).pixel_width as i32);
            Apply_XOR_Delta_To_Page_Or_Viewport(
                (dest_ptr as *mut c_void),
                _delta,
                _width,
                dest_w,
                0,
            )
        });
    }
    return (1);
}
pub unsafe fn __cpp2rust_init_globals() {
    *LockCalls_3_get();
    *UnlockCalls_4_get();
    *BufferToPageCalls_5_get();
    *Files_6_get();
    *RamFreeValue_7_get();
    *FramePixels_8_get();
    *AllocCalls_9_get();
    *FreeCalls_10_get();
    *LastAllocSizeValue_11_get();
    *OpenCalls_12_get();
    *CloseCalls_13_get();
    *LCWCalls_14_get();
    *XorCalls_15_get();
    *XorPageCalls_16_get();
    *LastXorCopyValue_17_get();
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
