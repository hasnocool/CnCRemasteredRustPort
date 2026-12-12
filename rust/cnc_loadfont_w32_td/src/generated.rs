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
pub const READ: i32 = 1;
pub const WRITE: i32 = 2;
pub type MemoryFlagType = u32;
pub const MEM_NORMAL: MemoryFlagType = 0;
pub const MEM_NEW: MemoryFlagType = 1;
pub const MEM_CLEAR: MemoryFlagType = 2;
pub const MEM_REAL: MemoryFlagType = 4;
pub const MEM_TEMP: MemoryFlagType = 8;
pub const MEM_LOCK: MemoryFlagType = 16;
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

unsafe fn __static_init_Files_6() -> Files_6_SyncCell<[*mut c_void; 16]> {
    Files_6_SyncCell(unsafe {  [std::ptr::null_mut(); 16]
    })
}

/// The static, initialised exactly once.
pub static Files_6: std::sync::OnceLock<Files_6_SyncCell<[*mut c_void; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Files_6_get() -> &'static [*mut c_void; 16] {
    &Files_6.get_or_init(|| unsafe { __static_init_Files_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Files_6_get_mut() -> &'static mut [*mut c_void; 16] {
    let cell = Files_6.get_or_init(|| unsafe { __static_init_Files_6() });
    &mut (*(cell as *const Files_6_SyncCell<[*mut c_void; 16]> as *mut Files_6_SyncCell<[*mut c_void; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_7_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_7_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_7() -> OpenCalls_7_SyncCell<i32> {
    OpenCalls_7_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_7: std::sync::OnceLock<OpenCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_7_get() -> &'static i32 {
    &OpenCalls_7.get_or_init(|| unsafe { __static_init_OpenCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_7_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_7.get_or_init(|| unsafe { __static_init_OpenCalls_7() });
    &mut (*(cell as *const OpenCalls_7_SyncCell<i32> as *mut OpenCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CloseCalls_8_SyncCell<T>(T);
impl<T> std::ops::Deref for CloseCalls_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CloseCalls_8_SyncCell<T> {}
unsafe impl<T> Send for CloseCalls_8_SyncCell<T> {}

unsafe fn __static_init_CloseCalls_8() -> CloseCalls_8_SyncCell<i32> {
    CloseCalls_8_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CloseCalls_8: std::sync::OnceLock<CloseCalls_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CloseCalls_8_get() -> &'static i32 {
    &CloseCalls_8.get_or_init(|| unsafe { __static_init_CloseCalls_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CloseCalls_8_get_mut() -> &'static mut i32 {
    let cell = CloseCalls_8.get_or_init(|| unsafe { __static_init_CloseCalls_8() });
    &mut (*(cell as *const CloseCalls_8_SyncCell<i32> as *mut CloseCalls_8_SyncCell<i32>)).0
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
struct LastAllocSize_10_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAllocSize_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAllocSize_10_SyncCell<T> {}
unsafe impl<T> Send for LastAllocSize_10_SyncCell<T> {}

unsafe fn __static_init_LastAllocSize_10() -> LastAllocSize_10_SyncCell<u32> {
    LastAllocSize_10_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastAllocSize_10: std::sync::OnceLock<LastAllocSize_10_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSize_10_get() -> &'static u32 {
    &LastAllocSize_10.get_or_init(|| unsafe { __static_init_LastAllocSize_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAllocSize_10_get_mut() -> &'static mut u32 {
    let cell = LastAllocSize_10.get_or_init(|| unsafe { __static_init_LastAllocSize_10() });
    &mut (*(cell as *const LastAllocSize_10_SyncCell<u32> as *mut LastAllocSize_10_SyncCell<u32>)).0
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    let mut f: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*OpenCalls_7_get_mut()).postfix_inc();
    if ((mode) == (2)) {
        f = cnc_fopen(file_name, c"r+b".as_ptr());
        if !(!(f).is_null()) {
            f = cnc_fopen(file_name, c"w+b".as_ptr());
        }
    } else {
        f = cnc_fopen(file_name, c"rb".as_ptr());
    }
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*Files_6_get_mut())[(i) as usize])
                .is_null())
            {
                (*Files_6_get_mut())[(i) as usize] = f;
                return (i);
            }
        }
        i.postfix_inc();
    }
    cnc_fclose(f);
    return (-1_i32);
}
pub unsafe fn Close_File(mut handle: i32) {
    (*CloseCalls_8_get_mut()).postfix_inc();
    if (((handle) >= (0)) && ((handle) < (16)))
        && (!((*Files_6_get_mut())[(handle) as usize])
            .is_null())
    {
        cnc_fclose((*Files_6_get_mut())[(handle) as usize]);
        (*Files_6_get_mut())[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_6_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fread(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_6_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Alloc(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut c_void {
    (*AllocCalls_9_get_mut()).postfix_inc();
    (*LastAllocSize_10_get_mut()) = bytes_to_alloc;
    return (cnc_malloc((bytes_to_alloc as usize)));
}
pub unsafe fn CNC_LOADFONT_W32_TD_Reset() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*Files_6_get_mut())[(i) as usize]).is_null()
            {
                cnc_fclose(
                    (*Files_6_get_mut())[(i) as usize],
                );
            }
            (*Files_6_get_mut())[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*OpenCalls_7_get_mut()) = 0;
    (*CloseCalls_8_get_mut()) = 0;
    (*AllocCalls_9_get_mut()) = 0;
    (*LastAllocSize_10_get_mut()) = 0_u32;
    (*FontXSpacing_0_get_mut()) = 0;
    (*FontYSpacing_1_get_mut()) = 0;
    (*FontPtr_2_get_mut()) = std::ptr::null();
    (*FontWidth_3_get_mut()) = (8 as c_char);
    (*FontHeight_4_get_mut()) = (8 as c_char);
    (*FontWidthBlockPtr_5_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontXSpacing() -> i32 {
    return (*FontXSpacing_0_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontXSpacing(mut value: i32) {
    (*FontXSpacing_0_get_mut()) = value;
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontYSpacing() -> i32 {
    return (*FontYSpacing_1_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontYSpacing(mut value: i32) {
    (*FontYSpacing_1_get_mut()) = value;
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontPtr() -> *mut c_void {
    return ((*FontPtr_2_get_mut()) as *mut c_void);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontPtr(mut ptr: *mut c_void) {
    (*FontPtr_2_get_mut()) = (ptr).cast_const();
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontWidth() -> i32 {
    return ((*FontWidth_3_get_mut()) as i32);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontWidth(mut value: i32) {
    (*FontWidth_3_get_mut()) = (value as c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontHeight() -> i32 {
    return ((*FontHeight_4_get_mut()) as i32);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontHeight(mut value: i32) {
    (*FontHeight_4_get_mut()) = (value as c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetWidthBlockPtr() -> *mut c_char {
    return (*FontWidthBlockPtr_5_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetWidthBlockPtr(mut ptr: *mut c_void) {
    (*FontWidthBlockPtr_5_get_mut()) =
        (ptr as *mut c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_OpenCalls() -> i32 {
    return (*OpenCalls_7_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_CloseCalls() -> i32 {
    return (*CloseCalls_8_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_AllocCalls() -> i32 {
    return (*AllocCalls_9_get_mut());
}
pub unsafe fn CNC_LOADFONT_W32_TD_LastAllocSize() -> u32 {
    return (*LastAllocSize_10_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_0_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_0_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_0_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_0() -> FontXSpacing_0_SyncCell<i32> {
    FontXSpacing_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_0: std::sync::OnceLock<FontXSpacing_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_0_get() -> &'static i32 {
    &FontXSpacing_0.get_or_init(|| unsafe { __static_init_FontXSpacing_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_0_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_0.get_or_init(|| unsafe { __static_init_FontXSpacing_0() });
    &mut (*(cell as *const FontXSpacing_0_SyncCell<i32> as *mut FontXSpacing_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_1_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_1_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_1() -> FontYSpacing_1_SyncCell<i32> {
    FontYSpacing_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_1: std::sync::OnceLock<FontYSpacing_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_1_get() -> &'static i32 {
    &FontYSpacing_1.get_or_init(|| unsafe { __static_init_FontYSpacing_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_1_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_1.get_or_init(|| unsafe { __static_init_FontYSpacing_1() });
    &mut (*(cell as *const FontYSpacing_1_SyncCell<i32> as *mut FontYSpacing_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontPtr_2_SyncCell<T>(T);
impl<T> std::ops::Deref for FontPtr_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontPtr_2_SyncCell<T> {}
unsafe impl<T> Send for FontPtr_2_SyncCell<T> {}

unsafe fn __static_init_FontPtr_2() -> FontPtr_2_SyncCell<*const c_void> {
    FontPtr_2_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static FontPtr_2: std::sync::OnceLock<FontPtr_2_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_2_get() -> &'static *const c_void {
    &FontPtr_2.get_or_init(|| unsafe { __static_init_FontPtr_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_2_get_mut() -> &'static mut *const c_void {
    let cell = FontPtr_2.get_or_init(|| unsafe { __static_init_FontPtr_2() });
    &mut (*(cell as *const FontPtr_2_SyncCell<*const c_void> as *mut FontPtr_2_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidth_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidth_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidth_3_SyncCell<T> {}
unsafe impl<T> Send for FontWidth_3_SyncCell<T> {}

unsafe fn __static_init_FontWidth_3() -> FontWidth_3_SyncCell<c_char> {
    FontWidth_3_SyncCell(unsafe {  (8 as c_char)
    })
}

/// The static, initialised exactly once.
pub static FontWidth_3: std::sync::OnceLock<FontWidth_3_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_3_get() -> &'static c_char {
    &FontWidth_3.get_or_init(|| unsafe { __static_init_FontWidth_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_3_get_mut() -> &'static mut c_char {
    let cell = FontWidth_3.get_or_init(|| unsafe { __static_init_FontWidth_3() });
    &mut (*(cell as *const FontWidth_3_SyncCell<c_char> as *mut FontWidth_3_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_4_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_4_SyncCell<T> {}

unsafe fn __static_init_FontHeight_4() -> FontHeight_4_SyncCell<c_char> {
    FontHeight_4_SyncCell(unsafe {  (8 as c_char)
    })
}

/// The static, initialised exactly once.
pub static FontHeight_4: std::sync::OnceLock<FontHeight_4_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get() -> &'static c_char {
    &FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get_mut() -> &'static mut c_char {
    let cell = FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() });
    &mut (*(cell as *const FontHeight_4_SyncCell<c_char> as *mut FontHeight_4_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidthBlockPtr_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidthBlockPtr_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidthBlockPtr_5_SyncCell<T> {}
unsafe impl<T> Send for FontWidthBlockPtr_5_SyncCell<T> {}

unsafe fn __static_init_FontWidthBlockPtr_5() -> FontWidthBlockPtr_5_SyncCell<*mut c_char> {
    FontWidthBlockPtr_5_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static FontWidthBlockPtr_5: std::sync::OnceLock<FontWidthBlockPtr_5_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_5_get() -> &'static *mut c_char {
    &FontWidthBlockPtr_5.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidthBlockPtr_5_get_mut() -> &'static mut *mut c_char {
    let cell = FontWidthBlockPtr_5.get_or_init(|| unsafe { __static_init_FontWidthBlockPtr_5() });
    &mut (*(cell as *const FontWidthBlockPtr_5_SyncCell<*mut c_char> as *mut FontWidthBlockPtr_5_SyncCell<*mut c_char>)).0
}
pub unsafe fn Load_Font(mut name: *const c_char) -> *mut c_void {
    let mut valid: c_char = (0 as c_char);
    let mut fh: i32 = 0_i32;
    let mut size: u16 = 0_u16;
    let mut ptr: *mut c_char = std::ptr::null_mut();
    fh = (unsafe { Open_File(name, 1) });
    if ((fh) >= (0)) {
        if ((unsafe {
            Read_File(
                fh,
                (((&mut size as *mut u16) as *mut c_char) as *mut c_void),
                2_u32,
            )
        }) != (2))
        {
            return std::ptr::null_mut();
        }
        ptr =
            ((unsafe { Alloc((size as u32), MEM_NORMAL) }) as *mut c_char);
        // Original dereferences ptr unchecked (UB when Alloc fails);
        // the guard only covers that UB case.
        if (ptr).is_null() {
            return std::ptr::null_mut();
        }
        (*(ptr as *mut i16)) = (size as i16);
        (unsafe {
            Read_File(
                fh,
                (ptr.offset((2) as isize) as *mut c_void),
                (((size as i32) - (2)) as u32),
            )
        });
        (unsafe { Close_File(fh) });
    } else {
        return (cnc_errno() as *mut c_void);
    }
    valid = (0 as c_char);
    if (((*(ptr.offset((2) as isize))) as i32) == (0)) {
        if (((*(ptr.offset((3) as isize))) as i32) == (5)) {
            valid = (1 as c_char);
        }
    }
    if !(valid != 0) {
        return std::ptr::null_mut();
    }
    return ((ptr) as *mut c_void);
}
pub unsafe fn __cpp2rust_init_globals() {
    *Files_6_get();
    *OpenCalls_7_get();
    *CloseCalls_8_get();
    *AllocCalls_9_get();
    *LastAllocSize_10_get();
    *FontXSpacing_0_get();
    *FontYSpacing_1_get();
    *FontPtr_2_get();
    *FontWidth_3_get();
    *FontHeight_4_get();
    *FontWidthBlockPtr_5_get();
}
