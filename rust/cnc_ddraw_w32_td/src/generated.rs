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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDCAPS {
    pub dwSize: u64,
    pub dwCaps: u64,
    pub dwVidMemFree: u64,
    pub dwSVBCaps: u64,
    pub dwVSBCaps: u64,
    pub dwSSBCaps: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PALETTEENTRY {
    pub peRed: u8,
    pub peGreen: u8,
    pub peBlue: u8,
    pub peFlags: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DirectDrawSurfaceStub {
    pub StubId: i32,
}
impl Default for DirectDrawSurfaceStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DirectDrawSurfaceStub = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DirectDrawPaletteStub {
    pub StubId: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DirectDrawStub {}
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub const GBC_Enum_GBC_VIDEOMEM: GBC_Enum = 1;
pub const GBC_Enum_GBC_VISIBLE: GBC_Enum = 2;
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Buffer: *mut u8,
    pub Size: i32,
    pub Width: i32,
    pub Height: i32,
    pub Allocated: i32,
}
impl GraphicBufferClass {
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = (buffer as *mut u8);
            (*this).Allocated = 0;
        } else {
            if !((*this).Size != 0) {
                (*this).Size = ((w) * (h));
            }
            (*this).Buffer = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            (*this).Allocated = 1;
        }
    }
pub unsafe fn Clear(this: *mut Self) {
        if !((*this).Buffer).is_null() {
            {
                let mut __tmp_1 = { ((*this).Buffer as *mut c_void) };
                let mut byte_0 = __tmp_1 as *mut u8;
                for offset in 0..((*this).Size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_1
            };
        }
    }
pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: u8) {
        if ((((!((*this).Buffer).is_null()) && ((x) >= (0))) && ((y) >= (0)))
            && ((x) < ((*this).Width)))
            && ((y) < ((*this).Height))
        {
            (*(*this)
                .Buffer
                .offset((((y) * ((*this).Width)) + (x)) as isize)) = color;
        }
    }
pub unsafe fn Get_Pixel(this: *mut Self, mut x: i32, mut y: i32) -> i32 {
        if ((((!(!((*this).Buffer).is_null())) || ((x) < (0))) || ((y) < (0)))
            || ((x) >= ((*this).Width)))
            || ((y) >= ((*this).Height))
        {
            return (0);
        }
        return ((*(*this)
            .Buffer
            .offset((((y) * ((*this).Width)) + (x)) as isize)) as i32);
    }
pub unsafe fn Blit(
        this: *mut Self,
        dest: *mut GraphicBufferClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) -> i32 {
        if (!(!((*this).Buffer).is_null())) || (!(!((*dest).Buffer).is_null())) {
            return (0);
        }
        if ((*BlitSmear_9_get_mut()) != 0) {
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        let mut srow: *mut u8 = (*this)
                            .Buffer
                            .offset((((sy) + (row)) * ((*this).Width)) as isize)
                            .offset((sx) as isize);
                        let mut drow: *mut u8 = (*dest)
                            .Buffer
                            .offset((((dy) + (row)) * ((*dest).Width)) as isize)
                            .offset((dx) as isize);
                        {
                            let mut col: i32 = 0;
                            'loop__2: while ((col) < (w)) {
                                'for_body_2: {
                                    (*drow.offset((col) as isize)) = (*srow.offset((col) as isize));
                                }
                                col.postfix_inc();
                            }
                        }
                    }
                    row.postfix_inc();
                }
            }
        } else {
            let mut tmp: *mut u8 = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..(((w) * (h)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_2 =
                                { (tmp.offset(((row) * (w)) as isize) as *mut c_void) };
                            let mut __tmp_3 = {
                                ((*this)
                                    .Buffer
                                    .offset((((sy) + (row)) * ((*this).Width)) as isize)
                                    .offset((sx) as isize)
                                    as *const c_void)
                            };
                            let mut __tmp_4 = { (w as usize) };
                            if __tmp_4 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                            }
                            __tmp_2
                        };
                    }
                    row.postfix_inc();
                }
            }
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_5 = {
                                ((*dest)
                                    .Buffer
                                    .offset((((dy) + (row)) * ((*dest).Width)) as isize)
                                    .offset((dx) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_6 =
                                { (tmp.offset(((row) * (w)) as isize) as *const c_void) };
                            let mut __tmp_7 = { (w as usize) };
                            if __tmp_7 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
                            }
                            __tmp_5
                        };
                    }
                    row.postfix_inc();
                }
            }
            {
                let mut __p = tmp;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
        return (0);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
    pub Surface: [*mut DirectDrawSurfaceStub; 20],
    pub InFocus: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GetCapsResult_1_SyncCell<T>(T);
impl<T> std::ops::Deref for GetCapsResult_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GetCapsResult_1_SyncCell<T> {}
unsafe impl<T> Send for GetCapsResult_1_SyncCell<T> {}

unsafe fn __static_init_GetCapsResult_1() -> GetCapsResult_1_SyncCell<i32> {
    GetCapsResult_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static GetCapsResult_1: std::sync::OnceLock<GetCapsResult_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GetCapsResult_1_get() -> &'static i32 {
    &GetCapsResult_1.get_or_init(|| unsafe { __static_init_GetCapsResult_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GetCapsResult_1_get_mut() -> &'static mut i32 {
    let cell = GetCapsResult_1.get_or_init(|| unsafe { __static_init_GetCapsResult_1() });
    &mut (*(cell as *const GetCapsResult_1_SyncCell<i32> as *mut GetCapsResult_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubCaps_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubCaps_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubCaps_2_SyncCell<T> {}
unsafe impl<T> Send for StubCaps_2_SyncCell<T> {}

unsafe fn __static_init_StubCaps_2() -> StubCaps_2_SyncCell<u32> {
    StubCaps_2_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static StubCaps_2: std::sync::OnceLock<StubCaps_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubCaps_2_get() -> &'static u32 {
    &StubCaps_2.get_or_init(|| unsafe { __static_init_StubCaps_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubCaps_2_get_mut() -> &'static mut u32 {
    let cell = StubCaps_2.get_or_init(|| unsafe { __static_init_StubCaps_2() });
    &mut (*(cell as *const StubCaps_2_SyncCell<u32> as *mut StubCaps_2_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubVidMemFree_3_SyncCell<T>(T);
impl<T> std::ops::Deref for StubVidMemFree_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubVidMemFree_3_SyncCell<T> {}
unsafe impl<T> Send for StubVidMemFree_3_SyncCell<T> {}

unsafe fn __static_init_StubVidMemFree_3() -> StubVidMemFree_3_SyncCell<u32> {
    StubVidMemFree_3_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static StubVidMemFree_3: std::sync::OnceLock<StubVidMemFree_3_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubVidMemFree_3_get() -> &'static u32 {
    &StubVidMemFree_3.get_or_init(|| unsafe { __static_init_StubVidMemFree_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubVidMemFree_3_get_mut() -> &'static mut u32 {
    let cell = StubVidMemFree_3.get_or_init(|| unsafe { __static_init_StubVidMemFree_3() });
    &mut (*(cell as *const StubVidMemFree_3_SyncCell<u32> as *mut StubVidMemFree_3_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaitResult_4_SyncCell<T>(T);
impl<T> std::ops::Deref for WaitResult_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaitResult_4_SyncCell<T> {}
unsafe impl<T> Send for WaitResult_4_SyncCell<T> {}

unsafe fn __static_init_WaitResult_4() -> WaitResult_4_SyncCell<i32> {
    WaitResult_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static WaitResult_4: std::sync::OnceLock<WaitResult_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaitResult_4_get() -> &'static i32 {
    &WaitResult_4.get_or_init(|| unsafe { __static_init_WaitResult_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaitResult_4_get_mut() -> &'static mut i32 {
    let cell = WaitResult_4.get_or_init(|| unsafe { __static_init_WaitResult_4() });
    &mut (*(cell as *const WaitResult_4_SyncCell<i32> as *mut WaitResult_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RestoreResult_5_SyncCell<T>(T);
impl<T> std::ops::Deref for RestoreResult_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RestoreResult_5_SyncCell<T> {}
unsafe impl<T> Send for RestoreResult_5_SyncCell<T> {}

unsafe fn __static_init_RestoreResult_5() -> RestoreResult_5_SyncCell<i32> {
    RestoreResult_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RestoreResult_5: std::sync::OnceLock<RestoreResult_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RestoreResult_5_get() -> &'static i32 {
    &RestoreResult_5.get_or_init(|| unsafe { __static_init_RestoreResult_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RestoreResult_5_get_mut() -> &'static mut i32 {
    let cell = RestoreResult_5.get_or_init(|| unsafe { __static_init_RestoreResult_5() });
    &mut (*(cell as *const RestoreResult_5_SyncCell<i32> as *mut RestoreResult_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltStatusBusyCalls_6_SyncCell<T>(T);
impl<T> std::ops::Deref for BltStatusBusyCalls_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltStatusBusyCalls_6_SyncCell<T> {}
unsafe impl<T> Send for BltStatusBusyCalls_6_SyncCell<T> {}

unsafe fn __static_init_BltStatusBusyCalls_6() -> BltStatusBusyCalls_6_SyncCell<i32> {
    BltStatusBusyCalls_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltStatusBusyCalls_6: std::sync::OnceLock<BltStatusBusyCalls_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltStatusBusyCalls_6_get() -> &'static i32 {
    &BltStatusBusyCalls_6.get_or_init(|| unsafe { __static_init_BltStatusBusyCalls_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltStatusBusyCalls_6_get_mut() -> &'static mut i32 {
    let cell = BltStatusBusyCalls_6.get_or_init(|| unsafe { __static_init_BltStatusBusyCalls_6() });
    &mut (*(cell as *const BltStatusBusyCalls_6_SyncCell<i32> as *mut BltStatusBusyCalls_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltStatusCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for BltStatusCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltStatusCalls_7_SyncCell<T> {}
unsafe impl<T> Send for BltStatusCalls_7_SyncCell<T> {}

unsafe fn __static_init_BltStatusCalls_7() -> BltStatusCalls_7_SyncCell<i32> {
    BltStatusCalls_7_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltStatusCalls_7: std::sync::OnceLock<BltStatusCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltStatusCalls_7_get() -> &'static i32 {
    &BltStatusCalls_7.get_or_init(|| unsafe { __static_init_BltStatusCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltStatusCalls_7_get_mut() -> &'static mut i32 {
    let cell = BltStatusCalls_7.get_or_init(|| unsafe { __static_init_BltStatusCalls_7() });
    &mut (*(cell as *const BltStatusCalls_7_SyncCell<i32> as *mut BltStatusCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltStatusLost_8_SyncCell<T>(T);
impl<T> std::ops::Deref for BltStatusLost_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltStatusLost_8_SyncCell<T> {}
unsafe impl<T> Send for BltStatusLost_8_SyncCell<T> {}

unsafe fn __static_init_BltStatusLost_8() -> BltStatusLost_8_SyncCell<i32> {
    BltStatusLost_8_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltStatusLost_8: std::sync::OnceLock<BltStatusLost_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltStatusLost_8_get() -> &'static i32 {
    &BltStatusLost_8.get_or_init(|| unsafe { __static_init_BltStatusLost_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltStatusLost_8_get_mut() -> &'static mut i32 {
    let cell = BltStatusLost_8.get_or_init(|| unsafe { __static_init_BltStatusLost_8() });
    &mut (*(cell as *const BltStatusLost_8_SyncCell<i32> as *mut BltStatusLost_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlitSmear_9_SyncCell<T>(T);
impl<T> std::ops::Deref for BlitSmear_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlitSmear_9_SyncCell<T> {}
unsafe impl<T> Send for BlitSmear_9_SyncCell<T> {}

unsafe fn __static_init_BlitSmear_9() -> BlitSmear_9_SyncCell<i32> {
    BlitSmear_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BlitSmear_9: std::sync::OnceLock<BlitSmear_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlitSmear_9_get() -> &'static i32 {
    &BlitSmear_9.get_or_init(|| unsafe { __static_init_BlitSmear_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlitSmear_9_get_mut() -> &'static mut i32 {
    let cell = BlitSmear_9.get_or_init(|| unsafe { __static_init_BlitSmear_9() });
    &mut (*(cell as *const BlitSmear_9_SyncCell<i32> as *mut BlitSmear_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MessageBoxCalls_10_SyncCell<T>(T);
impl<T> std::ops::Deref for MessageBoxCalls_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MessageBoxCalls_10_SyncCell<T> {}
unsafe impl<T> Send for MessageBoxCalls_10_SyncCell<T> {}

unsafe fn __static_init_MessageBoxCalls_10() -> MessageBoxCalls_10_SyncCell<i32> {
    MessageBoxCalls_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MessageBoxCalls_10: std::sync::OnceLock<MessageBoxCalls_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MessageBoxCalls_10_get() -> &'static i32 {
    &MessageBoxCalls_10.get_or_init(|| unsafe { __static_init_MessageBoxCalls_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MessageBoxCalls_10_get_mut() -> &'static mut i32 {
    let cell = MessageBoxCalls_10.get_or_init(|| unsafe { __static_init_MessageBoxCalls_10() });
    &mut (*(cell as *const MessageBoxCalls_10_SyncCell<i32> as *mut MessageBoxCalls_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MbText_11_SyncCell<T>(T);
impl<T> std::ops::Deref for MbText_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MbText_11_SyncCell<T> {}
unsafe impl<T> Send for MbText_11_SyncCell<T> {}

unsafe fn __static_init_MbText_11() -> MbText_11_SyncCell<[c_char; 512]> {
    MbText_11_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static MbText_11: std::sync::OnceLock<MbText_11_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MbText_11_get() -> &'static [c_char; 512] {
    &MbText_11.get_or_init(|| unsafe { __static_init_MbText_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MbText_11_get_mut() -> &'static mut [c_char; 512] {
    let cell = MbText_11.get_or_init(|| unsafe { __static_init_MbText_11() });
    &mut (*(cell as *const MbText_11_SyncCell<[c_char; 512]> as *mut MbText_11_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MbCaption_12_SyncCell<T>(T);
impl<T> std::ops::Deref for MbCaption_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MbCaption_12_SyncCell<T> {}
unsafe impl<T> Send for MbCaption_12_SyncCell<T> {}

unsafe fn __static_init_MbCaption_12() -> MbCaption_12_SyncCell<[c_char; 128]> {
    MbCaption_12_SyncCell(unsafe {  [(0 as c_char); 128]
    })
}

/// The static, initialised exactly once.
pub static MbCaption_12: std::sync::OnceLock<MbCaption_12_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MbCaption_12_get() -> &'static [c_char; 128] {
    &MbCaption_12.get_or_init(|| unsafe { __static_init_MbCaption_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MbCaption_12_get_mut() -> &'static mut [c_char; 128] {
    let cell = MbCaption_12.get_or_init(|| unsafe { __static_init_MbCaption_12() });
    &mut (*(cell as *const MbCaption_12_SyncCell<[c_char; 128]> as *mut MbCaption_12_SyncCell<[c_char; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MbType_13_SyncCell<T>(T);
impl<T> std::ops::Deref for MbType_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MbType_13_SyncCell<T> {}
unsafe impl<T> Send for MbType_13_SyncCell<T> {}

unsafe fn __static_init_MbType_13() -> MbType_13_SyncCell<u32> {
    MbType_13_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static MbType_13: std::sync::OnceLock<MbType_13_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MbType_13_get() -> &'static u32 {
    &MbType_13.get_or_init(|| unsafe { __static_init_MbType_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MbType_13_get_mut() -> &'static mut u32 {
    let cell = MbType_13.get_or_init(|| unsafe { __static_init_MbType_13() });
    &mut (*(cell as *const MbType_13_SyncCell<u32> as *mut MbType_13_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RestoreDisplayModeCalls_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RestoreDisplayModeCalls_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RestoreDisplayModeCalls_14_SyncCell<T> {}
unsafe impl<T> Send for RestoreDisplayModeCalls_14_SyncCell<T> {}

unsafe fn __static_init_RestoreDisplayModeCalls_14() -> RestoreDisplayModeCalls_14_SyncCell<i32> {
    RestoreDisplayModeCalls_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RestoreDisplayModeCalls_14: std::sync::OnceLock<RestoreDisplayModeCalls_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RestoreDisplayModeCalls_14_get() -> &'static i32 {
    &RestoreDisplayModeCalls_14.get_or_init(|| unsafe { __static_init_RestoreDisplayModeCalls_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RestoreDisplayModeCalls_14_get_mut() -> &'static mut i32 {
    let cell = RestoreDisplayModeCalls_14.get_or_init(|| unsafe { __static_init_RestoreDisplayModeCalls_14() });
    &mut (*(cell as *const RestoreDisplayModeCalls_14_SyncCell<i32> as *mut RestoreDisplayModeCalls_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReleaseCalls_15_SyncCell<T>(T);
impl<T> std::ops::Deref for ReleaseCalls_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReleaseCalls_15_SyncCell<T> {}
unsafe impl<T> Send for ReleaseCalls_15_SyncCell<T> {}

unsafe fn __static_init_ReleaseCalls_15() -> ReleaseCalls_15_SyncCell<i32> {
    ReleaseCalls_15_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ReleaseCalls_15: std::sync::OnceLock<ReleaseCalls_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReleaseCalls_15_get() -> &'static i32 {
    &ReleaseCalls_15.get_or_init(|| unsafe { __static_init_ReleaseCalls_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReleaseCalls_15_get_mut() -> &'static mut i32 {
    let cell = ReleaseCalls_15.get_or_init(|| unsafe { __static_init_ReleaseCalls_15() });
    &mut (*(cell as *const ReleaseCalls_15_SyncCell<i32> as *mut ReleaseCalls_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GetCapsCalls_16_SyncCell<T>(T);
impl<T> std::ops::Deref for GetCapsCalls_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GetCapsCalls_16_SyncCell<T> {}
unsafe impl<T> Send for GetCapsCalls_16_SyncCell<T> {}

unsafe fn __static_init_GetCapsCalls_16() -> GetCapsCalls_16_SyncCell<i32> {
    GetCapsCalls_16_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static GetCapsCalls_16: std::sync::OnceLock<GetCapsCalls_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GetCapsCalls_16_get() -> &'static i32 {
    &GetCapsCalls_16.get_or_init(|| unsafe { __static_init_GetCapsCalls_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GetCapsCalls_16_get_mut() -> &'static mut i32 {
    let cell = GetCapsCalls_16.get_or_init(|| unsafe { __static_init_GetCapsCalls_16() });
    &mut (*(cell as *const GetCapsCalls_16_SyncCell<i32> as *mut GetCapsCalls_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaitCalls_17_SyncCell<T>(T);
impl<T> std::ops::Deref for WaitCalls_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaitCalls_17_SyncCell<T> {}
unsafe impl<T> Send for WaitCalls_17_SyncCell<T> {}

unsafe fn __static_init_WaitCalls_17() -> WaitCalls_17_SyncCell<i32> {
    WaitCalls_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static WaitCalls_17: std::sync::OnceLock<WaitCalls_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaitCalls_17_get() -> &'static i32 {
    &WaitCalls_17.get_or_init(|| unsafe { __static_init_WaitCalls_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaitCalls_17_get_mut() -> &'static mut i32 {
    let cell = WaitCalls_17.get_or_init(|| unsafe { __static_init_WaitCalls_17() });
    &mut (*(cell as *const WaitCalls_17_SyncCell<i32> as *mut WaitCalls_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaitFlags_18_SyncCell<T>(T);
impl<T> std::ops::Deref for WaitFlags_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaitFlags_18_SyncCell<T> {}
unsafe impl<T> Send for WaitFlags_18_SyncCell<T> {}

unsafe fn __static_init_WaitFlags_18() -> WaitFlags_18_SyncCell<u32> {
    WaitFlags_18_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static WaitFlags_18: std::sync::OnceLock<WaitFlags_18_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaitFlags_18_get() -> &'static u32 {
    &WaitFlags_18.get_or_init(|| unsafe { __static_init_WaitFlags_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaitFlags_18_get_mut() -> &'static mut u32 {
    let cell = WaitFlags_18.get_or_init(|| unsafe { __static_init_WaitFlags_18() });
    &mut (*(cell as *const WaitFlags_18_SyncCell<u32> as *mut WaitFlags_18_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetPaletteCalls_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SetPaletteCalls_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetPaletteCalls_19_SyncCell<T> {}
unsafe impl<T> Send for SetPaletteCalls_19_SyncCell<T> {}

unsafe fn __static_init_SetPaletteCalls_19() -> SetPaletteCalls_19_SyncCell<i32> {
    SetPaletteCalls_19_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetPaletteCalls_19: std::sync::OnceLock<SetPaletteCalls_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetPaletteCalls_19_get() -> &'static i32 {
    &SetPaletteCalls_19.get_or_init(|| unsafe { __static_init_SetPaletteCalls_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetPaletteCalls_19_get_mut() -> &'static mut i32 {
    let cell = SetPaletteCalls_19.get_or_init(|| unsafe { __static_init_SetPaletteCalls_19() });
    &mut (*(cell as *const SetPaletteCalls_19_SyncCell<i32> as *mut SetPaletteCalls_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetEntriesCalls_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SetEntriesCalls_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetEntriesCalls_20_SyncCell<T> {}
unsafe impl<T> Send for SetEntriesCalls_20_SyncCell<T> {}

unsafe fn __static_init_SetEntriesCalls_20() -> SetEntriesCalls_20_SyncCell<i32> {
    SetEntriesCalls_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetEntriesCalls_20: std::sync::OnceLock<SetEntriesCalls_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetEntriesCalls_20_get() -> &'static i32 {
    &SetEntriesCalls_20.get_or_init(|| unsafe { __static_init_SetEntriesCalls_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetEntriesCalls_20_get_mut() -> &'static mut i32 {
    let cell = SetEntriesCalls_20.get_or_init(|| unsafe { __static_init_SetEntriesCalls_20() });
    &mut (*(cell as *const SetEntriesCalls_20_SyncCell<i32> as *mut SetEntriesCalls_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastEntries_21_SyncCell<T>(T);
impl<T> std::ops::Deref for LastEntries_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastEntries_21_SyncCell<T> {}
unsafe impl<T> Send for LastEntries_21_SyncCell<T> {}

unsafe fn __static_init_LastEntries_21() -> LastEntries_21_SyncCell<[PALETTEENTRY; 256]> {
    LastEntries_21_SyncCell(unsafe {  [<PALETTEENTRY>::default(); 256]
    })
}

/// The static, initialised exactly once.
pub static LastEntries_21: std::sync::OnceLock<LastEntries_21_SyncCell<[PALETTEENTRY; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastEntries_21_get() -> &'static [PALETTEENTRY; 256] {
    &LastEntries_21.get_or_init(|| unsafe { __static_init_LastEntries_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastEntries_21_get_mut() -> &'static mut [PALETTEENTRY; 256] {
    let cell = LastEntries_21.get_or_init(|| unsafe { __static_init_LastEntries_21() });
    &mut (*(cell as *const LastEntries_21_SyncCell<[PALETTEENTRY; 256]> as *mut LastEntries_21_SyncCell<[PALETTEENTRY; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastSetEntriesFlags_22_SyncCell<T>(T);
impl<T> std::ops::Deref for LastSetEntriesFlags_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastSetEntriesFlags_22_SyncCell<T> {}
unsafe impl<T> Send for LastSetEntriesFlags_22_SyncCell<T> {}

unsafe fn __static_init_LastSetEntriesFlags_22() -> LastSetEntriesFlags_22_SyncCell<u32> {
    LastSetEntriesFlags_22_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastSetEntriesFlags_22: std::sync::OnceLock<LastSetEntriesFlags_22_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesFlags_22_get() -> &'static u32 {
    &LastSetEntriesFlags_22.get_or_init(|| unsafe { __static_init_LastSetEntriesFlags_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesFlags_22_get_mut() -> &'static mut u32 {
    let cell = LastSetEntriesFlags_22.get_or_init(|| unsafe { __static_init_LastSetEntriesFlags_22() });
    &mut (*(cell as *const LastSetEntriesFlags_22_SyncCell<u32> as *mut LastSetEntriesFlags_22_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastSetEntriesStart_23_SyncCell<T>(T);
impl<T> std::ops::Deref for LastSetEntriesStart_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastSetEntriesStart_23_SyncCell<T> {}
unsafe impl<T> Send for LastSetEntriesStart_23_SyncCell<T> {}

unsafe fn __static_init_LastSetEntriesStart_23() -> LastSetEntriesStart_23_SyncCell<u32> {
    LastSetEntriesStart_23_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastSetEntriesStart_23: std::sync::OnceLock<LastSetEntriesStart_23_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesStart_23_get() -> &'static u32 {
    &LastSetEntriesStart_23.get_or_init(|| unsafe { __static_init_LastSetEntriesStart_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesStart_23_get_mut() -> &'static mut u32 {
    let cell = LastSetEntriesStart_23.get_or_init(|| unsafe { __static_init_LastSetEntriesStart_23() });
    &mut (*(cell as *const LastSetEntriesStart_23_SyncCell<u32> as *mut LastSetEntriesStart_23_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastSetEntriesCount_24_SyncCell<T>(T);
impl<T> std::ops::Deref for LastSetEntriesCount_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastSetEntriesCount_24_SyncCell<T> {}
unsafe impl<T> Send for LastSetEntriesCount_24_SyncCell<T> {}

unsafe fn __static_init_LastSetEntriesCount_24() -> LastSetEntriesCount_24_SyncCell<u32> {
    LastSetEntriesCount_24_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastSetEntriesCount_24: std::sync::OnceLock<LastSetEntriesCount_24_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesCount_24_get() -> &'static u32 {
    &LastSetEntriesCount_24.get_or_init(|| unsafe { __static_init_LastSetEntriesCount_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastSetEntriesCount_24_get_mut() -> &'static mut u32 {
    let cell = LastSetEntriesCount_24.get_or_init(|| unsafe { __static_init_LastSetEntriesCount_24() });
    &mut (*(cell as *const LastSetEntriesCount_24_SyncCell<u32> as *mut LastSetEntriesCount_24_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenWidth_25_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenWidth_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenWidth_25_SyncCell<T> {}
unsafe impl<T> Send for ScreenWidth_25_SyncCell<T> {}

unsafe fn __static_init_ScreenWidth_25() -> ScreenWidth_25_SyncCell<i32> {
    ScreenWidth_25_SyncCell(unsafe {  640
    })
}

/// The static, initialised exactly once.
pub static ScreenWidth_25: std::sync::OnceLock<ScreenWidth_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_25_get() -> &'static i32 {
    &ScreenWidth_25.get_or_init(|| unsafe { __static_init_ScreenWidth_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_25_get_mut() -> &'static mut i32 {
    let cell = ScreenWidth_25.get_or_init(|| unsafe { __static_init_ScreenWidth_25() });
    &mut (*(cell as *const ScreenWidth_25_SyncCell<i32> as *mut ScreenWidth_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_0_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_0_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_0_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_0() -> CurrentPalette_0_SyncCell<[u8; 768]> {
    CurrentPalette_0_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_0: std::sync::OnceLock<CurrentPalette_0_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_0_get() -> &'static [u8; 768] {
    &CurrentPalette_0.get_or_init(|| unsafe { __static_init_CurrentPalette_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_0_get_mut() -> &'static mut [u8; 768] {
    let cell = CurrentPalette_0.get_or_init(|| unsafe { __static_init_CurrentPalette_0() });
    &mut (*(cell as *const CurrentPalette_0_SyncCell<[u8; 768]> as *mut CurrentPalette_0_SyncCell<[u8; 768]>)).0
}
impl DirectDrawSurfaceStub {
pub unsafe fn Restore(this: *mut Self) -> i32 {
        return ((*RestoreResult_5_get_mut()) as i32);
    }
pub unsafe fn Release(this: *mut Self) {
        (*ReleaseCalls_15_get_mut()).postfix_inc();
    }
pub unsafe fn SetPalette(this: *mut Self, mut palette: *mut c_void) -> i32 {
        (*SetPaletteCalls_19_get_mut()).postfix_inc();
        return (0);
    }
pub unsafe fn GetBltStatus(this: *mut Self, mut flags: u64) -> i32 {
        (*BltStatusCalls_7_get_mut()).postfix_inc();
        if ((*BltStatusCalls_7_get_mut())
            <= (*BltStatusBusyCalls_6_get_mut()))
        {
            return (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((540) as u32)) as i32);
        }
        if ((*BltStatusLost_8_get_mut()) != 0) {
            return (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32);
        }
        return (0);
    }
}

impl DirectDrawPaletteStub {
    pub unsafe fn SetEntries(
        this: *mut Self,
        mut flags: u64,
        mut start: u64,
        mut count: u64,
        mut entries: *mut PALETTEENTRY,
    ) -> i32 {
        (*SetEntriesCalls_20_get_mut()).postfix_inc();
        (*LastSetEntriesFlags_22_get_mut()) = (flags as u32);
        (*LastSetEntriesStart_23_get_mut()) = (start as u32);
        (*LastSetEntriesCount_24_get_mut()) = (count as u32);
        if !(entries).is_null() {
            {
                let mut __tmp_0 = { (entries as *const c_void) };
                if ::std::mem::size_of::<[PALETTEENTRY; 256]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*LastEntries_21_get_mut())
                            .as_mut_ptr() as *mut c_void),
                        ::std::mem::size_of::<[PALETTEENTRY; 256]>(),
                    )
                }
                ((*LastEntries_21_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
        return (0);
    }
}
impl DirectDrawStub {
pub unsafe fn RestoreDisplayMode(this: *mut Self) -> i32 {
        (*RestoreDisplayModeCalls_14_get_mut()).postfix_inc();
        return (0);
    }
pub unsafe fn Release(this: *mut Self) -> i32 {
        (*ReleaseCalls_15_get_mut()).postfix_inc();
        return (0);
    }
pub unsafe fn GetCaps(
        this: *mut Self,
        mut caps: *mut DDCAPS,
        mut emulated: *mut DDCAPS,
    ) -> i32 {
        (*GetCapsCalls_16_get_mut()).postfix_inc();
        if !(caps).is_null() {
            (*caps).dwCaps = ((*StubCaps_2_get_mut()) as u64);
            (*caps).dwVidMemFree =
                ((*StubVidMemFree_3_get_mut()) as u64);
        }
        return ((*GetCapsResult_1_get_mut()) as i32);
    }
pub unsafe fn WaitForVerticalBlank(
        this: *mut Self,
        mut flags: u64,
        mut event: *mut c_void,
    ) -> i32 {
        (*WaitCalls_17_get_mut()).postfix_inc();
        (*WaitFlags_18_get_mut()) = (flags as u32);
        return ((*WaitResult_4_get_mut()) as i32);
    }
}

pub unsafe fn MessageBox_26(
    mut hwnd: *mut c_void,
    mut text: *const c_char,
    mut caption: *const c_char,
    mut type_: u32,
) -> i32 {
    (*MessageBoxCalls_10_get_mut()).postfix_inc();
    (unsafe {
        let ___dest: *mut c_char =
            (*MbText_11_get_mut()).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(
            ___dest,
            if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*MbText_11_get_mut())
        [((::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
    (unsafe {
        let ___dest: *mut c_char =
            (*MbCaption_12_get_mut()).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(
            ___dest,
            if !(caption).is_null() {
                caption
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*MbCaption_12_get_mut())
        [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
    (*MbType_13_get_mut()) = type_;
    return (1);
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDDInstance_28_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDDInstance_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDDInstance_28_SyncCell<T> {}
unsafe impl<T> Send for StubDDInstance_28_SyncCell<T> {}

unsafe fn __static_init_StubDDInstance_28() -> StubDDInstance_28_SyncCell<DirectDrawStub> {
    StubDDInstance_28_SyncCell(unsafe {  <DirectDrawStub>::default()
    })
}

/// The static, initialised exactly once.
pub static StubDDInstance_28: std::sync::OnceLock<StubDDInstance_28_SyncCell<DirectDrawStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDDInstance_28_get() -> &'static DirectDrawStub {
    &StubDDInstance_28.get_or_init(|| unsafe { __static_init_StubDDInstance_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDDInstance_28_get_mut() -> &'static mut DirectDrawStub {
    let cell = StubDDInstance_28.get_or_init(|| unsafe { __static_init_StubDDInstance_28() });
    &mut (*(cell as *const StubDDInstance_28_SyncCell<DirectDrawStub> as *mut StubDDInstance_28_SyncCell<DirectDrawStub>)).0
}
pub unsafe fn CNC_DDRAW_W32_TD_Reset_29() {
    (*GetCapsResult_1_get_mut()) = 0;
    (*StubCaps_2_get_mut()) = 0_u32;
    (*StubVidMemFree_3_get_mut()) = 0_u32;
    (*WaitResult_4_get_mut()) = 0;
    (*RestoreResult_5_get_mut()) = 0;
    (*BltStatusBusyCalls_6_get_mut()) = 0;
    (*BltStatusCalls_7_get_mut()) = 0;
    (*BltStatusLost_8_get_mut()) = 0;
    (*BlitSmear_9_get_mut()) = 0;
    (*MessageBoxCalls_10_get_mut()) = 0;
    (*MbText_11_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*MbCaption_12_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*MbType_13_get_mut()) = 0_u32;
    (*RestoreDisplayModeCalls_14_get_mut()) = 0;
    (*ReleaseCalls_15_get_mut()) = 0;
    (*GetCapsCalls_16_get_mut()) = 0;
    (*WaitCalls_17_get_mut()) = 0;
    (*WaitFlags_18_get_mut()) = 0_u32;
    (*SetPaletteCalls_19_get_mut()) = 0;
    (*SetEntriesCalls_20_get_mut()) = 0;
    {
        let mut byte_0 = ((*LastEntries_21_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[PALETTEENTRY; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*LastEntries_21_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*LastSetEntriesFlags_22_get_mut()) = 0_u32;
    (*LastSetEntriesStart_23_get_mut()) = 0_u32;
    (*LastSetEntriesCount_24_get_mut()) = 0_u32;
    (*ScreenWidth_25_get_mut()) = 640;
    {
        let mut byte_0 = ((*CurrentPalette_0_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 768]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CurrentPalette_0_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
}
pub unsafe fn CNC_DDRAW_W32_TD_NewSurface_30() -> *mut DirectDrawSurfaceStub {
    return ({
        let mut __p: *mut DirectDrawSurfaceStub =
            Box::leak(Box::new(std::mem::zeroed()));

        __p
    });
}
pub unsafe fn CNC_DDRAW_W32_TD_GetDD_31() -> *mut DirectDrawStub {
    return (&raw mut (*StubDDInstance_28_get_mut())
        as *mut DirectDrawStub);
}
pub unsafe fn CNC_DDRAW_W32_TD_SetGetCapsResult_32(mut value: i32) {
    (*GetCapsResult_1_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetCaps_33(mut caps: u32, mut vid_mem_free: u32) {
    (*StubCaps_2_get_mut()) = caps;
    (*StubVidMemFree_3_get_mut()) = vid_mem_free;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetWaitResult_34(mut value: i32) {
    (*WaitResult_4_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetRestoreResult_35(mut value: i32) {
    (*RestoreResult_5_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBltStatusBusy_36(mut calls: i32) {
    (*BltStatusBusyCalls_6_get_mut()) = calls;
    (*BltStatusCalls_7_get_mut()) = 0;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBltStatusLost_37(mut value: i32) {
    (*BltStatusLost_8_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBlitSmear_38(mut value: i32) {
    (*BlitSmear_9_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetScreenWidth_39(mut value: i32) {
    (*ScreenWidth_25_get_mut()) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxCalls_40() -> i32 {
    return (*MessageBoxCalls_10_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastText_41(mut buf: *mut c_char, mut cap: i32) {
    (unsafe {
        cnc_strncpy(
            buf,
            ((*MbText_11_get_mut()).as_mut_ptr()).cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as c_char);
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastCaption_42(mut buf: *mut c_char, mut cap: i32) {
    (unsafe {
        cnc_strncpy(
            buf,
            ((*MbCaption_12_get_mut()).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as c_char);
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastType_43() -> u32 {
    return (*MbType_13_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_RestoreDisplayModeCalls_44() -> i32 {
    return (*RestoreDisplayModeCalls_14_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_ReleaseCalls_45() -> i32 {
    return (*ReleaseCalls_15_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_GetCapsCalls_46() -> i32 {
    return (*GetCapsCalls_16_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_WaitCalls_47() -> i32 {
    return (*WaitCalls_17_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_WaitFlags_48() -> u32 {
    return (*WaitFlags_18_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_SetPaletteCalls_49() -> i32 {
    return (*SetPaletteCalls_19_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_SetEntriesCalls_50() -> i32 {
    return (*SetEntriesCalls_20_get_mut());
}
pub unsafe fn CNC_DDRAW_W32_TD_SetEntriesLast_51(mut out: *mut PALETTEENTRY) {
    {
        let mut __tmp_8 = { (out as *mut c_void) };
        if ::std::mem::size_of::<[PALETTEENTRY; 256]>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                ((*LastEntries_21_get_mut()).as_mut_ptr()
                    as *const c_void),
                __tmp_8,
                ::std::mem::size_of::<[PALETTEENTRY; 256]>(),
            )
        }
        __tmp_8
    };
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
struct DirectDrawObject_52_SyncCell<T>(T);
impl<T> std::ops::Deref for DirectDrawObject_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DirectDrawObject_52_SyncCell<T> {}
unsafe impl<T> Send for DirectDrawObject_52_SyncCell<T> {}

unsafe fn __static_init_DirectDrawObject_52() -> DirectDrawObject_52_SyncCell<*mut DirectDrawStub> {
    DirectDrawObject_52_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static DirectDrawObject_52: std::sync::OnceLock<DirectDrawObject_52_SyncCell<*mut DirectDrawStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DirectDrawObject_52_get() -> &'static *mut DirectDrawStub {
    &DirectDrawObject_52.get_or_init(|| unsafe { __static_init_DirectDrawObject_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DirectDrawObject_52_get_mut() -> &'static mut *mut DirectDrawStub {
    let cell = DirectDrawObject_52.get_or_init(|| unsafe { __static_init_DirectDrawObject_52() });
    &mut (*(cell as *const DirectDrawObject_52_SyncCell<*mut DirectDrawStub> as *mut DirectDrawObject_52_SyncCell<*mut DirectDrawStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DirectDraw2Interface_53_SyncCell<T>(T);
impl<T> std::ops::Deref for DirectDraw2Interface_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DirectDraw2Interface_53_SyncCell<T> {}
unsafe impl<T> Send for DirectDraw2Interface_53_SyncCell<T> {}

unsafe fn __static_init_DirectDraw2Interface_53() -> DirectDraw2Interface_53_SyncCell<*mut DirectDrawStub> {
    DirectDraw2Interface_53_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static DirectDraw2Interface_53: std::sync::OnceLock<DirectDraw2Interface_53_SyncCell<*mut DirectDrawStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DirectDraw2Interface_53_get() -> &'static *mut DirectDrawStub {
    &DirectDraw2Interface_53.get_or_init(|| unsafe { __static_init_DirectDraw2Interface_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DirectDraw2Interface_53_get_mut() -> &'static mut *mut DirectDrawStub {
    let cell = DirectDraw2Interface_53.get_or_init(|| unsafe { __static_init_DirectDraw2Interface_53() });
    &mut (*(cell as *const DirectDraw2Interface_53_SyncCell<*mut DirectDrawStub> as *mut DirectDraw2Interface_53_SyncCell<*mut DirectDrawStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_54_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_54_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_54_SyncCell<T> {}

unsafe fn __static_init_MainWindow_54() -> MainWindow_54_SyncCell<*mut c_void> {
    MainWindow_54_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainWindow_54: std::sync::OnceLock<MainWindow_54_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_54_get() -> &'static *mut c_void {
    &MainWindow_54.get_or_init(|| unsafe { __static_init_MainWindow_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_54_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_54.get_or_init(|| unsafe { __static_init_MainWindow_54() });
    &mut (*(cell as *const MainWindow_54_SyncCell<*mut c_void> as *mut MainWindow_54_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteEntries_55_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteEntries_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteEntries_55_SyncCell<T> {}
unsafe impl<T> Send for PaletteEntries_55_SyncCell<T> {}

unsafe fn __static_init_PaletteEntries_55() -> PaletteEntries_55_SyncCell<[PALETTEENTRY; 256]> {
    PaletteEntries_55_SyncCell(unsafe {  [<PALETTEENTRY>::default(); 256]
    })
}

/// The static, initialised exactly once.
pub static PaletteEntries_55: std::sync::OnceLock<PaletteEntries_55_SyncCell<[PALETTEENTRY; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteEntries_55_get() -> &'static [PALETTEENTRY; 256] {
    &PaletteEntries_55.get_or_init(|| unsafe { __static_init_PaletteEntries_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteEntries_55_get_mut() -> &'static mut [PALETTEENTRY; 256] {
    let cell = PaletteEntries_55.get_or_init(|| unsafe { __static_init_PaletteEntries_55() });
    &mut (*(cell as *const PaletteEntries_55_SyncCell<[PALETTEENTRY; 256]> as *mut PaletteEntries_55_SyncCell<[PALETTEENTRY; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PalettePtr_56_SyncCell<T>(T);
impl<T> std::ops::Deref for PalettePtr_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PalettePtr_56_SyncCell<T> {}
unsafe impl<T> Send for PalettePtr_56_SyncCell<T> {}

unsafe fn __static_init_PalettePtr_56() -> PalettePtr_56_SyncCell<*mut DirectDrawPaletteStub> {
    PalettePtr_56_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PalettePtr_56: std::sync::OnceLock<PalettePtr_56_SyncCell<*mut DirectDrawPaletteStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PalettePtr_56_get() -> &'static *mut DirectDrawPaletteStub {
    &PalettePtr_56.get_or_init(|| unsafe { __static_init_PalettePtr_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PalettePtr_56_get_mut() -> &'static mut *mut DirectDrawPaletteStub {
    let cell = PalettePtr_56.get_or_init(|| unsafe { __static_init_PalettePtr_56() });
    &mut (*(cell as *const PalettePtr_56_SyncCell<*mut DirectDrawPaletteStub> as *mut PalettePtr_56_SyncCell<*mut DirectDrawPaletteStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FirstPaletteSet_57_SyncCell<T>(T);
impl<T> std::ops::Deref for FirstPaletteSet_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FirstPaletteSet_57_SyncCell<T> {}
unsafe impl<T> Send for FirstPaletteSet_57_SyncCell<T> {}

unsafe fn __static_init_FirstPaletteSet_57() -> FirstPaletteSet_57_SyncCell<i32> {
    FirstPaletteSet_57_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FirstPaletteSet_57: std::sync::OnceLock<FirstPaletteSet_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FirstPaletteSet_57_get() -> &'static i32 {
    &FirstPaletteSet_57.get_or_init(|| unsafe { __static_init_FirstPaletteSet_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FirstPaletteSet_57_get_mut() -> &'static mut i32 {
    let cell = FirstPaletteSet_57.get_or_init(|| unsafe { __static_init_FirstPaletteSet_57() });
    &mut (*(cell as *const FirstPaletteSet_57_SyncCell<i32> as *mut FirstPaletteSet_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteSurface_58_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteSurface_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteSurface_58_SyncCell<T> {}
unsafe impl<T> Send for PaletteSurface_58_SyncCell<T> {}

unsafe fn __static_init_PaletteSurface_58() -> PaletteSurface_58_SyncCell<*mut DirectDrawSurfaceStub> {
    PaletteSurface_58_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PaletteSurface_58: std::sync::OnceLock<PaletteSurface_58_SyncCell<*mut DirectDrawSurfaceStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteSurface_58_get() -> &'static *mut DirectDrawSurfaceStub {
    &PaletteSurface_58.get_or_init(|| unsafe { __static_init_PaletteSurface_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteSurface_58_get_mut() -> &'static mut *mut DirectDrawSurfaceStub {
    let cell = PaletteSurface_58.get_or_init(|| unsafe { __static_init_PaletteSurface_58() });
    &mut (*(cell as *const PaletteSurface_58_SyncCell<*mut DirectDrawSurfaceStub> as *mut PaletteSurface_58_SyncCell<*mut DirectDrawSurfaceStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_59_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_59_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_59_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_59() -> AllSurfaces_59_SyncCell<SurfaceMonitorClass> {
    AllSurfaces_59_SyncCell(unsafe {
        {
            let mut __v: SurfaceMonitorClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_59: std::sync::OnceLock<AllSurfaces_59_SyncCell<SurfaceMonitorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_59_get() -> &'static SurfaceMonitorClass {
    &AllSurfaces_59.get_or_init(|| unsafe { __static_init_AllSurfaces_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_59_get_mut() -> &'static mut SurfaceMonitorClass {
    let cell = AllSurfaces_59.get_or_init(|| unsafe { __static_init_AllSurfaces_59() });
    &mut (*(cell as *const AllSurfaces_59_SyncCell<SurfaceMonitorClass> as *mut AllSurfaces_59_SyncCell<SurfaceMonitorClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CanVblankSync_60_SyncCell<T>(T);
impl<T> std::ops::Deref for CanVblankSync_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CanVblankSync_60_SyncCell<T> {}
unsafe impl<T> Send for CanVblankSync_60_SyncCell<T> {}

unsafe fn __static_init_CanVblankSync_60() -> CanVblankSync_60_SyncCell<i32> {
    CanVblankSync_60_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static CanVblankSync_60: std::sync::OnceLock<CanVblankSync_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CanVblankSync_60_get() -> &'static i32 {
    &CanVblankSync_60.get_or_init(|| unsafe { __static_init_CanVblankSync_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CanVblankSync_60_get_mut() -> &'static mut i32 {
    let cell = CanVblankSync_60.get_or_init(|| unsafe { __static_init_CanVblankSync_60() });
    &mut (*(cell as *const CanVblankSync_60_SyncCell<i32> as *mut CanVblankSync_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemToVideoBlits_61_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemToVideoBlits_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemToVideoBlits_61_SyncCell<T> {}
unsafe impl<T> Send for SystemToVideoBlits_61_SyncCell<T> {}

unsafe fn __static_init_SystemToVideoBlits_61() -> SystemToVideoBlits_61_SyncCell<i32> {
    SystemToVideoBlits_61_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SystemToVideoBlits_61: std::sync::OnceLock<SystemToVideoBlits_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemToVideoBlits_61_get() -> &'static i32 {
    &SystemToVideoBlits_61.get_or_init(|| unsafe { __static_init_SystemToVideoBlits_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemToVideoBlits_61_get_mut() -> &'static mut i32 {
    let cell = SystemToVideoBlits_61.get_or_init(|| unsafe { __static_init_SystemToVideoBlits_61() });
    &mut (*(cell as *const SystemToVideoBlits_61_SyncCell<i32> as *mut SystemToVideoBlits_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VideoToSystemBlits_62_SyncCell<T>(T);
impl<T> std::ops::Deref for VideoToSystemBlits_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VideoToSystemBlits_62_SyncCell<T> {}
unsafe impl<T> Send for VideoToSystemBlits_62_SyncCell<T> {}

unsafe fn __static_init_VideoToSystemBlits_62() -> VideoToSystemBlits_62_SyncCell<i32> {
    VideoToSystemBlits_62_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static VideoToSystemBlits_62: std::sync::OnceLock<VideoToSystemBlits_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VideoToSystemBlits_62_get() -> &'static i32 {
    &VideoToSystemBlits_62.get_or_init(|| unsafe { __static_init_VideoToSystemBlits_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VideoToSystemBlits_62_get_mut() -> &'static mut i32 {
    let cell = VideoToSystemBlits_62.get_or_init(|| unsafe { __static_init_VideoToSystemBlits_62() });
    &mut (*(cell as *const VideoToSystemBlits_62_SyncCell<i32> as *mut VideoToSystemBlits_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemToSystemBlits_63_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemToSystemBlits_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemToSystemBlits_63_SyncCell<T> {}
unsafe impl<T> Send for SystemToSystemBlits_63_SyncCell<T> {}

unsafe fn __static_init_SystemToSystemBlits_63() -> SystemToSystemBlits_63_SyncCell<i32> {
    SystemToSystemBlits_63_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SystemToSystemBlits_63: std::sync::OnceLock<SystemToSystemBlits_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemToSystemBlits_63_get() -> &'static i32 {
    &SystemToSystemBlits_63.get_or_init(|| unsafe { __static_init_SystemToSystemBlits_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemToSystemBlits_63_get_mut() -> &'static mut i32 {
    let cell = SystemToSystemBlits_63.get_or_init(|| unsafe { __static_init_SystemToSystemBlits_63() });
    &mut (*(cell as *const SystemToSystemBlits_63_SyncCell<i32> as *mut SystemToSystemBlits_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlappedVideoBlits_64_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlappedVideoBlits_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlappedVideoBlits_64_SyncCell<T> {}
unsafe impl<T> Send for OverlappedVideoBlits_64_SyncCell<T> {}

unsafe fn __static_init_OverlappedVideoBlits_64() -> OverlappedVideoBlits_64_SyncCell<i32> {
    OverlappedVideoBlits_64_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static OverlappedVideoBlits_64: std::sync::OnceLock<OverlappedVideoBlits_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_64_get() -> &'static i32 {
    &OverlappedVideoBlits_64.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_64_get_mut() -> &'static mut i32 {
    let cell = OverlappedVideoBlits_64.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_64() });
    &mut (*(cell as *const OverlappedVideoBlits_64_SyncCell<i32> as *mut OverlappedVideoBlits_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Misc_Focus_Loss_Function_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Misc_Focus_Loss_Function_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Misc_Focus_Loss_Function_65_SyncCell<T> {}
unsafe impl<T> Send for Misc_Focus_Loss_Function_65_SyncCell<T> {}

unsafe fn __static_init_Misc_Focus_Loss_Function_65() -> Misc_Focus_Loss_Function_65_SyncCell<Option<
unsafe fn()>> {
    Misc_Focus_Loss_Function_65_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Misc_Focus_Loss_Function_65: std::sync::OnceLock<Misc_Focus_Loss_Function_65_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Misc_Focus_Loss_Function_65_get() -> &'static Option<
unsafe fn()> {
    &Misc_Focus_Loss_Function_65.get_or_init(|| unsafe { __static_init_Misc_Focus_Loss_Function_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Misc_Focus_Loss_Function_65_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = Misc_Focus_Loss_Function_65.get_or_init(|| unsafe { __static_init_Misc_Focus_Loss_Function_65() });
    &mut (*(cell as *const Misc_Focus_Loss_Function_65_SyncCell<Option<
unsafe fn()>> as *mut Misc_Focus_Loss_Function_65_SyncCell<Option<
unsafe fn()>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Misc_Focus_Restore_Function_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Misc_Focus_Restore_Function_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Misc_Focus_Restore_Function_66_SyncCell<T> {}
unsafe impl<T> Send for Misc_Focus_Restore_Function_66_SyncCell<T> {}

unsafe fn __static_init_Misc_Focus_Restore_Function_66() -> Misc_Focus_Restore_Function_66_SyncCell<Option<
unsafe fn()>> {
    Misc_Focus_Restore_Function_66_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Misc_Focus_Restore_Function_66: std::sync::OnceLock<Misc_Focus_Restore_Function_66_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Misc_Focus_Restore_Function_66_get() -> &'static Option<
unsafe fn()> {
    &Misc_Focus_Restore_Function_66.get_or_init(|| unsafe { __static_init_Misc_Focus_Restore_Function_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Misc_Focus_Restore_Function_66_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = Misc_Focus_Restore_Function_66.get_or_init(|| unsafe { __static_init_Misc_Focus_Restore_Function_66() });
    &mut (*(cell as *const Misc_Focus_Restore_Function_66_SyncCell<Option<
unsafe fn()>> as *mut Misc_Focus_Restore_Function_66_SyncCell<Option<
unsafe fn()>>)).0
}
pub unsafe fn Process_DD_Result_67(mut result: i32, mut display_ok_msg: i32) {
    'switch: {
        match { result } {
            __v if __v == 0 => {
                if (display_ok_msg != 0) {
                    (unsafe {
                        MessageBox_26(
                            (*MainWindow_54_get_mut()),
                            c"Direct Draw request went ok.".as_ptr(),
                            c"Note".as_ptr(),
                            (((48) | (0)) as u32),
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((5) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"This object is already initialized ".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((574) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Return if a clipper object is attached to the source surface passed into a BltFast call." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((10) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"This surface can not be attached to the requested surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((20) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"This surface can not be detached from the requested surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((585) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Windows can not create any more DCs".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((583) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Can\'t duplicate primary & 3D surfaces, or surfaces that are implicitly created." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((435) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Unable to lock surface because no driver exists which can supply a pointer to the surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((567) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"An attempt was made to set a cliplist for a clipper object that is already monitoring an hwnd." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((400) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No src color key specified for this operation.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((40) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Support is currently not available.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((562) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"A DirectDraw object representing this driver has already been created for this process.\t" .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((55) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"An exception was encountered while performing the requested operation.\t"
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((581) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"An attempt was made to set the cooperative level when it was already set to exclusive." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (-2147467259_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Generic failure.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((90) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Height of rectangle provided is not a multiple of reqd alignment."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((571) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"The CooperativeLevel HWND has already been set. It can not be reset while the process has surfaces or palettes created." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((570) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"HWND used by DirectDraw CooperativeLevel has been subclassed, this prevents DirectDraw from restoring state." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((588) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"This surface can not be restored because it is an implicitly created surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((95) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Unable to match primary surface creation request with existing primary surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((100) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"One or more of the caps bits passed to the callback are incorrect."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((110) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"DirectDraw does not support the provided cliplist.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((561) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"The GUID passed to DirectDrawCreate is not a valid DirectDraw driver identifier." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((120) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"DirectDraw does not support the requested mode.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((130) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"DirectDraw received a pointer that was an invalid DIRECTDRAW object."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (-2147024809_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"One or more of the parameters passed to the function are incorrect."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((145) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"The pixel format was invalid as specified.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((579) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Returned when the position of the overlay on the destination is no longer legal for that destination." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((150) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Rectangle provided was invalid.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((592) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"The requested action could not be performed because the surface was of the wrong type." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((160) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because one or more surfaces are locked." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((170) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"There is no 3D present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((180) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no alpha accleration hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((575) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No blter hardware present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((205) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No cliplist available.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((568) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No clipper object attached to surface object.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((210) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no color conversion hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((215) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Surface doesn\'t currently have a color key".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((220) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no hardware support of the destination color key." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((212) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Create function called without DirectDraw object method SetCooperativeLevel being called." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((586) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No DC was ever created for this surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((576) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No DirectDraw ROP hardware.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((563) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"A hardware-only DirectDraw object creation was attempted but the driver did not support any hardware." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((222) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No DirectDraw support possible with current display driver.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((565) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Software emulation not available.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((225) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation requires the application to have exclusive mode but the application does not have exclusive mode." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((230) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Flipping visible surfaces is not supported.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((240) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"There is no GDI present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((569) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Clipper notification requires an HWND or no HWND has previously been set as the CooperativeLevel HWND." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((250) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((578) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Returned when GetOverlayPosition is called on an overlay that UpdateOverlay has never been called on to establish a destination." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((260) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no overlay hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((572) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No palette object attached to this surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((573) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"No hardware support for 16 or 256 color palettes.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((280) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no appropriate raster op hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((290) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no rotation hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((310) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no hardware support for stretching." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((316) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"DirectDrawSurface is not in 4 bit color palette and the requested operation requires 4 bit color palette." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((317) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"DirectDrawSurface is not in 4 bit color index palette and the requested operation requires 4 bit color index palette." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((320) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"DirectDrawSurface is not in 8 bit color mode and the requested operation requires 8 bit color." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((580) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Returned when an overlay member is called for a non-overlay surface."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((330) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no texture mapping hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((582) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"An attempt has been made to flip a surface that is not flippable."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((255) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Requested item was not found.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((584) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Surface was not locked.  An attempt to unlock a surface that was not locked at all, or by this process, has been attempted." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((589) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"The surface being used is not a palette-based surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((335) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no hardware support for vertical blank synchronized operations." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((340) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Operation could not be carried out because there is no hardware support for zbuffer blting." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((350) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Overlay surfaces could not be z layered based on their BltOrder because the hardware does not support z layering of overlays." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((360) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"The hardware needed for the requested operation has already been allocated." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (-2147024882_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"DirectDraw does not have enough memory to perform the operation."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((380) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"DirectDraw does not have enough memory to perform the operation."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((382) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"The hardware does not support clipped overlays.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((384) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Can only have ony color key active at one time for overlays.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((577) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Returned when GetOverlayPosition is called on a hidden overlay.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((387) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Access to this palette is being refused because the palette is already locked by another thread." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((564) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"This process already has created a primary surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((566) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Region passed to Clipper::GetClipList is too small.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((410) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"This surface is already attached to the surface it is being attached to."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((420) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"This surface is already a dependency of the surface it is being made a dependency of." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((430) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Access to this surface is being refused because the surface is already locked by another thread." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((440) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Access to surface refused because the surface is obscured.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Access to this surface is being refused because the surface memory is gone. The DirectDrawSurface object representing this surface should have Restore called on it." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((460) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"The requested surface is not attached.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((470) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Height requested by DirectDraw is too large.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((480) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Size requested by DirectDraw is too large --\tthe individual height and width are OK." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((490) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Width requested by DirectDraw is too large.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (-2147467263_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Action not supported.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((510) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"FOURCC format requested is unsupported by DirectDraw.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((520) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Bitmask in the pixel format requested is unsupported by DirectDraw."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((537) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Vertical blank is in progress.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((540) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"Informs DirectDraw that the previous Blt which is transfering information to or from this Surface is incomplete." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((587) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*MainWindow_54_get_mut()) , c"This surface can not be restored because it was created in a different mode." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((560) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        c"Rectangle provided was not horizontally aligned on required boundary."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            _ => {
                let mut string: [c_char; 256] = [(0 as c_char); 256];
                (unsafe {
                    cnc_sprintf(
                        string.as_mut_ptr(),
                        c"Unrecognised Direct Draw result code: %d".as_ptr(),
                        Box::new([((result) & (65535)).into()]),
                    )
                });
                (unsafe {
                    MessageBox_26(
                        (*MainWindow_54_get_mut()),
                        (string.as_mut_ptr()).cast_const(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
        }
    };
}
pub unsafe fn Check_Overlapped_Blit_Capability_69() {
    (*OverlappedVideoBlits_64_get_mut()) = 1;
    let mut test_buffer: GraphicBufferClass = std::mem::zeroed();
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut test_buffer,
            64,
            64,
            std::ptr::null_mut(),
            0,
            (GBC_Enum_GBC_VIDEOMEM as GBC_Enum),
        )
    });
    (unsafe { GraphicBufferClass::Clear(&raw mut test_buffer) });
    (unsafe { GraphicBufferClass::Put_Pixel(&raw mut test_buffer, 0, 0, 255_u8) });
    (unsafe {
        let _dest: *mut GraphicBufferClass = &mut test_buffer;
        let _w: i32 = (unsafe { GraphicBufferClass::Get_Width(&raw mut test_buffer) });
        let _h: i32 = ((unsafe { GraphicBufferClass::Get_Height(&raw mut test_buffer) }) - (1));
        GraphicBufferClass::Blit(&raw mut test_buffer, _dest, 0, 0, 0, 1, _w, _h)
    });
    if ((unsafe { GraphicBufferClass::Get_Pixel(&raw mut test_buffer, 0, 5) }) == (255)) {
        (*OverlappedVideoBlits_64_get_mut()) = 0;
    }
}
pub unsafe fn Set_Video_Mode_70(
    mut hwnd: *mut c_void,
    mut w: i32,
    mut h: i32,
    mut bits_per_pixel: i32,
) -> i32 {
    return 1;
}
pub unsafe fn Reset_Video_Mode_71() {
    let mut result: i32 = 0_i32;
    if !(*DirectDrawObject_52_get_mut()).is_null() {
        result = (unsafe {
            DirectDrawStub::RestoreDisplayMode(
                &raw mut (*(*DirectDrawObject_52_get_mut())),
            )
        });
        (unsafe { Process_DD_Result_67(result, 0) });
        result = (unsafe {
            DirectDrawStub::Release(
                &raw mut (*(*DirectDrawObject_52_get_mut())),
            )
        });
        (unsafe { Process_DD_Result_67(result, 0) });
        (*DirectDrawObject_52_get_mut()) =
            std::ptr::null_mut();
    }
}
pub unsafe fn Get_Free_Video_Memory_72() -> u32 {
    let mut video_capabilities: DDCAPS = <DDCAPS>::default();
    if !(*DirectDrawObject_52_get_mut()).is_null() {
        video_capabilities.dwSize = (::std::mem::size_of::<DDCAPS>() as u64);
        if ((0)
            == (unsafe {
                DirectDrawStub::GetCaps(
                    &raw mut (*(*DirectDrawObject_52_get_mut())),
                    (&mut video_capabilities as *mut DDCAPS),
                    std::ptr::null_mut(),
                )
            }))
        {
            let mut string: [c_char; 256] = [(0 as c_char); 256];
            (unsafe {
                cnc_sprintf(
                    string.as_mut_ptr(),
                    c"In Get_Free_Video_Memory. About to return %d bytes".as_ptr(),
                    Box::new([(video_capabilities.dwVidMemFree).into()]),
                )
            });
            return ((video_capabilities.dwVidMemFree) as u32);
        }
    }
    return ((0) as u32);
}
pub unsafe fn Get_Video_Hardware_Capabilities_73() -> u32 {
    let mut video_capabilities: DDCAPS = <DDCAPS>::default();
    let mut video: u32 = 0_u32;
    if !(!(*DirectDrawObject_52_get_mut()).is_null()) {
        return ((0) as u32);
    }
    video_capabilities.dwSize = (::std::mem::size_of::<DDCAPS>() as u64);
    let mut result: i32 = (unsafe {
        DirectDrawStub::GetCaps(
            &raw mut (*(*DirectDrawObject_52_get_mut())),
            (&mut video_capabilities as *mut DDCAPS),
            std::ptr::null_mut(),
        )
    });
    if ((result) != (0)) {
        (unsafe { Process_DD_Result_67(result, 0) });
        return ((0) as u32);
    }
    video = 0_u32;
    if (((video_capabilities.dwCaps) & (64_u64)) != 0) {
        video |= 1_u32;
    }
    if (((video_capabilities.dwCaps) & (128_u64)) != 0) {
        video |= 2_u32;
    }
    if (((video_capabilities.dwCaps) & (65536_u64)) != 0) {
        video |= 4_u32;
    }
    if (((video_capabilities.dwCaps) & (134217728_u64)) != 0) {
        video |= 8_u32;
    }
    if (((video_capabilities.dwCaps) & (67108864_u64)) != 0) {
        video |= 16_u32;
    }
    if (((video_capabilities.dwCaps) & (33554432_u64)) != 0) {
        video |= 32_u32;
    }
    return (video);
}
pub unsafe fn Wait_Vert_Blank_74() {
    if (*DirectDrawObject_52_get_mut()).is_null() {
        return;
    }
    if ((*ScreenWidth_25_get_mut()) != (320))
        && ((*CanVblankSync_60_get_mut()) != 0)
    {
        let mut result: i32 = (unsafe {
            DirectDrawStub::WaitForVerticalBlank(
                &raw mut (*(*DirectDrawObject_52_get_mut())),
                1_u64,
                std::ptr::null_mut(),
            )
        });
        if ((result) == (-2147467263_i32)) {
            (*CanVblankSync_60_get_mut()) = 0;
            return;
        }
        (unsafe { Process_DD_Result_67(result, 0) });
    }
}
pub unsafe fn Set_DD_Palette_75(mut palette: *mut c_void) {
    if !(!(palette).is_null()) {
        return;
    }
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut palette_get: *mut c_char = std::ptr::null_mut();
    if (!(*DirectDrawObject_52_get_mut()).is_null())
        && (!(*PaletteSurface_58_get_mut()).is_null())
    {
        k = 0;
        palette_get = (palette as *mut c_char);
        j = 0;
        'loop_: while ((j) < (768)) {
            'for_body: {
                (*PaletteEntries_55_get_mut())[(k) as usize]
                    .peRed = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                (*PaletteEntries_55_get_mut())[(k) as usize]
                    .peGreen = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                (*PaletteEntries_55_get_mut())[(k) as usize]
                    .peBlue = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                k.postfix_inc();
            }
            j += 3;
        }
        if !((*FirstPaletteSet_57_get_mut()) != 0) {
            (unsafe {
                DirectDrawSurfaceStub::SetPalette(
                    &raw mut (*(*PaletteSurface_58_get_mut())),
                    ((*PalettePtr_56_get_mut())
                        as *mut c_void),
                )
            });
            (*FirstPaletteSet_57_get_mut()) = 1;
        }
        (unsafe {
            DirectDrawPaletteStub::SetEntries(
                &raw mut (*(*PalettePtr_56_get_mut())),
                0_u64,
                0_u64,
                256_u64,
                (&mut (*PaletteEntries_55_get_mut())
                    [(0) as usize] as *mut PALETTEENTRY),
            )
        });
    }
}
pub unsafe fn Wait_Blit_76() {
    let mut return_code: i32 = 0_i32;
    let mut __do_while = true;
    'loop_: while __do_while
        || (((return_code) != (0))
            && ((return_code)
                != (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32)))
    {
        __do_while = false;
        return_code = (unsafe {
            DirectDrawSurfaceStub::GetBltStatus(
                &raw mut (*(*PaletteSurface_58_get_mut())),
                2_u64,
            )
        });
    }
}
impl SurfaceMonitorClass {
pub unsafe fn Add_DD_Surface(this: *mut Self, mut new_surface: *mut DirectDrawSurfaceStub) {
        if !((unsafe { SurfaceMonitorClass::Got_Surface_Already(this, new_surface) }) != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (20)) {
                    'for_body: {
                        if ((*this).Surface[(i) as usize]).is_null() {
                            (*this).Surface[(i) as usize] = new_surface;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Remove_DD_Surface(this: *mut Self, mut old_surface: *mut DirectDrawSurfaceStub) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (old_surface)) {
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Got_Surface_Already(
        this: *mut Self,
        mut test_surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (test_surface)) {
                        return (1);
                    }
                }
                i.postfix_inc();
            }
        }
        return (0);
    }
pub unsafe fn Restore_Surfaces(this: *mut Self) {
        if ((*this).InFocus != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (20)) {
                    'for_body: {
                        if !((*this).Surface[(i) as usize]).is_null() {
                            if ((unsafe {
                                DirectDrawSurfaceStub::Restore(
                                    &raw mut (*(*this).Surface[(i) as usize]),
                                )
                            }) != (0))
                            {
                                if !(*Misc_Focus_Loss_Function_65_get_mut())
                                .is_none()
                                {
                                    (unsafe {
                                        (*Misc_Focus_Loss_Function_65_get_mut())
                                        .unwrap()()
                                    });
                                };
                                return;
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            if !(*Misc_Focus_Restore_Function_66_get_mut())
                .is_none()
            {
                (unsafe {
                    (*Misc_Focus_Restore_Function_66_get_mut())
                        .unwrap()()
                });
            }
            (*this).SurfacesRestored = 1;
            (unsafe {
                Set_DD_Palette_75(
                    ((*CurrentPalette_0_get_mut()).as_mut_ptr()
                        as *mut c_void),
                )
            });
        }
    }
pub unsafe fn Set_Surface_Focus(this: *mut Self, mut in_focus: i32) {
        (*this).InFocus = in_focus;
    }
pub unsafe fn Release(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if !((*this).Surface[(i) as usize]).is_null() {
                        (unsafe {
                            DirectDrawSurfaceStub::Release(
                                &raw mut (*(*this).Surface[(i) as usize]),
                            )
                        });
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                    }
                }
                i.postfix_inc();
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *GetCapsResult_1_get();
    *StubCaps_2_get();
    *StubVidMemFree_3_get();
    *WaitResult_4_get();
    *RestoreResult_5_get();
    *BltStatusBusyCalls_6_get();
    *BltStatusCalls_7_get();
    *BltStatusLost_8_get();
    *BlitSmear_9_get();
    *MessageBoxCalls_10_get();
    *MbText_11_get();
    *MbCaption_12_get();
    *MbType_13_get();
    *RestoreDisplayModeCalls_14_get();
    *ReleaseCalls_15_get();
    *GetCapsCalls_16_get();
    *WaitCalls_17_get();
    *WaitFlags_18_get();
    *SetPaletteCalls_19_get();
    *SetEntriesCalls_20_get();
    *LastEntries_21_get();
    *LastSetEntriesFlags_22_get();
    *LastSetEntriesStart_23_get();
    *LastSetEntriesCount_24_get();
    *ScreenWidth_25_get();
    *CurrentPalette_0_get();
    *StubDDInstance_28_get();
    *DirectDrawObject_52_get();
    *DirectDraw2Interface_53_get();
    *MainWindow_54_get();
    *PaletteEntries_55_get();
    *PalettePtr_56_get();
    *FirstPaletteSet_57_get();
    *PaletteSurface_58_get();
    *AllSurfaces_59_get();
    *CanVblankSync_60_get();
    *SystemToVideoBlits_61_get();
    *VideoToSystemBlits_62_get();
    *SystemToSystemBlits_63_get();
    *OverlappedVideoBlits_64_get();
    *Misc_Focus_Loss_Function_65_get();
    *Misc_Focus_Restore_Function_66_get();
}
