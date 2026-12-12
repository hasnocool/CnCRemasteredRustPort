use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
    "sizeof(WPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(LPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<*mut c_void>())
        == (::std::mem::size_of::<*mut c_void>())),
    "sizeof(DLGPROC) == sizeof(void *)"
);
pub type FileAccessType = u32;
pub const FileAccessType_READ: FileAccessType = 0;
pub const FileAccessType_WRITE: FileAccessType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RGB {
    pub red: c_char,
    pub green: c_char,
    pub blue: c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PCX_HEADER {
    pub id: c_char,
    pub version: c_char,
    pub encoding: c_char,
    pub pixelsize: c_char,
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub xres: i16,
    pub yres: i16,
    pub ega_palette: [RGB; 16],
    pub nothing: c_char,
    pub color_planes: c_char,
    pub byte_per_line: i16,
    pub palette_type: i16,
    pub filler: [c_char; 58],
}
impl Default for PCX_HEADER {
    fn default() -> Self {
        unsafe {
            PCX_HEADER {
                id: (0 as c_char),
                version: (0 as c_char),
                encoding: (0 as c_char),
                pixelsize: (0 as c_char),
                x: 0_i16,
                y: 0_i16,
                width: 0_i16,
                height: 0_i16,
                xres: 0_i16,
                yres: 0_i16,
                ega_palette: [<RGB>::default(); 16],
                nothing: (0 as c_char),
                color_planes: (0 as c_char),
                byte_per_line: 0_i16,
                palette_type: 0_i16,
                filler: [(0 as c_char); 58],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
    pub LockCount: i32,
    pub ClearCalls: i32,
    pub BlitCalls: i32,
    pub LastSrcW: i32,
    pub LastSrcH: i32,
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
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
    pub Size: i32,
    pub Owned: bool,
}
impl GraphicBufferClass {
pub unsafe fn construct(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut buffer: *mut c_char,
        mut size: i32,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Buffer).write((buffer as *mut u8));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).Owned).write(false);
        if !(!((*this).Buffer).is_null()) {
            (*this).Buffer = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..(if ((size) > (0)) { size } else { 1 } as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            {
                let mut __tmp_0 = { ((*this).Buffer as *mut c_void) };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..((if ((size) > (0)) { size } else { 1 }) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            (*this).Owned = true;
        }
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Buffer;
    }
pub unsafe fn Blit(this: *mut Self, dst: *mut GraphicViewPortClass) {
        (*dst).BlitCalls.postfix_inc();
        (*dst).LastSrcW = (*this).Width;
        (*dst).LastSrcH = (*this).Height;
        if (((((!((*this).Buffer).is_null()) && (!((*dst).Buffer).is_null()))
            && (((*this).Width) > (0)))
            && (((*this).Height) > (0)))
            && (((*dst).Width) > (0)))
            && (((*dst).Height) > (0))
        {
            let mut w: i32 = if (((*this).Width) < ((*dst).Width)) {
                (*this).Width
            } else {
                (*dst).Width
            };
            let mut h: i32 = if (((*this).Height) < ((*dst).Height)) {
                (*this).Height
            } else {
                (*dst).Height
            };
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_1 = {
                                ((*dst).Buffer.offset(((y) * ((*dst).Width)) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_2 = {
                                ((*this).Buffer.offset(((y) * ((*this).Width)) as isize)
                                    as *const c_void)
                            };
                            let mut __tmp_3 = { (w as usize) };
                            if __tmp_3 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                            }
                            __tmp_1
                        };
                    }
                    y.postfix_inc();
                }
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {
    pub Name: [c_char; 32],
    pub Data: *const u8,
    pub Len: i32,
    pub Pos: i32,
    pub Available: bool,
    pub IsOpen: bool,
}
impl CCFileClass {
pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 32]);
        (&raw mut (*this).Data).write(std::ptr::null());
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Available).write(false);
        (&raw mut (*this).IsOpen).write(false);
        (*this).Name[(0) as usize] = ('\0' as c_char);
        if !(name).is_null() {
            (unsafe { cnc_strncpy((*this).Name.as_mut_ptr(), name, 31_usize) });
            (*this).Name[(31) as usize] = ('\0' as c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*RegCount_1_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*RegNames_2_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        ((*this).Name.as_mut_ptr()).cast_const(),
                    )) == (0))
                    {
                        (*this).Data = (*RegData_3_get_mut())
                            [(i) as usize];
                        (*this).Len = (*RegLen_4_get_mut())
                            [(i) as usize];
                        (*this).Available = true;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (*this).Available;
    }
pub unsafe fn Open(this: *mut Self, mut _a0: FileAccessType) -> i32 {
        (*this).IsOpen = (*this).Available;
        return if (*this).IsOpen { 1 } else { 0 };
    }
pub unsafe fn Read(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((len) <= (0))) || (((*this).Pos) >= ((*this).Len)) {
            return 0;
        }
        let mut n: i32 = if ((((*this).Len) - ((*this).Pos)) < (len)) {
            (((*this).Len) - ((*this).Pos))
        } else {
            len
        };
        {
            let mut __tmp_4 =
                { ((*this).Data.offset(((*this).Pos) as isize) as *const c_void) };
            let mut __tmp_5 = { (n as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, buf, __tmp_5)
            }
            buf
        };
        (*this).Pos += n;
        return n;
    }
pub unsafe fn Seek(this: *mut Self, mut offset: i32, mut whence: i32) -> i32 {
        if ((whence) == (2)) {
            (*this).Pos = (((*this).Len) + (offset as i32));
        } else if ((whence) == (0)) {
            (*this).Pos = (offset as i32);
        } else {
            (*this).Pos += (offset as i32);
        }
        if (((*this).Pos) < (0)) {
            (*this).Pos = 0;
        }
        return (*this).Pos;
    }
pub unsafe fn Close(this: *mut Self) {
        (*this).IsOpen = false;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ThemeClass {
    pub SuspendCalls: i32,
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapStub {
    pub FlagCalls: i32,
    pub LastFlag: bool,
}
impl Default for MapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapStub = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub ClearCalls: i32,
    pub SetCalls: i32,
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardStub {
    pub CheckCalls: i32,
}
impl Default for KeyboardStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardStub = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWMessageBox {}
impl Default for WWMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMessageBox = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_5_SyncCell<T> {}
unsafe impl<T> Send for Theme_5_SyncCell<T> {}

unsafe fn __static_init_Theme_5() -> Theme_5_SyncCell<ThemeClass> {
    Theme_5_SyncCell(unsafe {
    {
        let mut __v: ThemeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Theme_5: std::sync::OnceLock<Theme_5_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_5_get() -> &'static ThemeClass {
    &Theme_5.get_or_init(|| unsafe { __static_init_Theme_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_5_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_5.get_or_init(|| unsafe { __static_init_Theme_5() });
    &mut (*(cell as *const Theme_5_SyncCell<ThemeClass> as *mut Theme_5_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_6_SyncCell<T> {}
unsafe impl<T> Send for Map_6_SyncCell<T> {}

unsafe fn __static_init_Map_6() -> Map_6_SyncCell<MapStub> {
    Map_6_SyncCell(unsafe {
    {
        let mut __v: MapStub = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_6: std::sync::OnceLock<Map_6_SyncCell<MapStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_6_get() -> &'static MapStub {
    &Map_6.get_or_init(|| unsafe { __static_init_Map_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_6_get_mut() -> &'static mut MapStub {
    let cell = Map_6.get_or_init(|| unsafe { __static_init_Map_6() });
    &mut (*(cell as *const Map_6_SyncCell<MapStub> as *mut Map_6_SyncCell<MapStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_7_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_7_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_7_SyncCell<T> {}

unsafe fn __static_init_WWMouse_7() -> WWMouse_7_SyncCell<*mut MouseClass> {
    WWMouse_7_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WWMouse_7: std::sync::OnceLock<WWMouse_7_SyncCell<*mut MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_7_get() -> &'static *mut MouseClass {
    &WWMouse_7.get_or_init(|| unsafe { __static_init_WWMouse_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_7_get_mut() -> &'static mut *mut MouseClass {
    let cell = WWMouse_7.get_or_init(|| unsafe { __static_init_WWMouse_7() });
    &mut (*(cell as *const WWMouse_7_SyncCell<*mut MouseClass> as *mut WWMouse_7_SyncCell<*mut MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_8_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_8_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_8_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_8() -> VisiblePage_8_SyncCell<GraphicViewPortClass> {
    VisiblePage_8_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static VisiblePage_8: std::sync::OnceLock<VisiblePage_8_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_8_get() -> &'static GraphicViewPortClass {
    &VisiblePage_8.get_or_init(|| unsafe { __static_init_VisiblePage_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_8_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = VisiblePage_8.get_or_init(|| unsafe { __static_init_VisiblePage_8() });
    &mut (*(cell as *const VisiblePage_8_SyncCell<GraphicViewPortClass> as *mut VisiblePage_8_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_9_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_9_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_9_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_9() -> HiddenPage_9_SyncCell<GraphicViewPortClass> {
    HiddenPage_9_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HiddenPage_9: std::sync::OnceLock<HiddenPage_9_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_9_get() -> &'static GraphicViewPortClass {
    &HiddenPage_9.get_or_init(|| unsafe { __static_init_HiddenPage_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_9_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HiddenPage_9.get_or_init(|| unsafe { __static_init_HiddenPage_9() });
    &mut (*(cell as *const HiddenPage_9_SyncCell<GraphicViewPortClass> as *mut HiddenPage_9_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_10_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_10_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_10() -> SeenBuff_10_SyncCell<GraphicViewPortClass> {
    SeenBuff_10_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_10: std::sync::OnceLock<SeenBuff_10_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_10_get() -> &'static GraphicViewPortClass {
    &SeenBuff_10.get_or_init(|| unsafe { __static_init_SeenBuff_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_10_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_10.get_or_init(|| unsafe { __static_init_SeenBuff_10() });
    &mut (*(cell as *const SeenBuff_10_SyncCell<GraphicViewPortClass> as *mut SeenBuff_10_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_11_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_11_SyncCell<T> {}
unsafe impl<T> Send for HidPage_11_SyncCell<T> {}

unsafe fn __static_init_HidPage_11() -> HidPage_11_SyncCell<GraphicViewPortClass> {
    HidPage_11_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_11: std::sync::OnceLock<HidPage_11_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_11_get() -> &'static GraphicViewPortClass {
    &HidPage_11.get_or_init(|| unsafe { __static_init_HidPage_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_11_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_11.get_or_init(|| unsafe { __static_init_HidPage_11() });
    &mut (*(cell as *const HidPage_11_SyncCell<GraphicViewPortClass> as *mut HidPage_11_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_12_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_12_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_12_SyncCell<T> {}

unsafe fn __static_init_CCPalette_12() -> CCPalette_12_SyncCell<PaletteClass> {
    CCPalette_12_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CCPalette_12: std::sync::OnceLock<CCPalette_12_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_12_get() -> &'static PaletteClass {
    &CCPalette_12.get_or_init(|| unsafe { __static_init_CCPalette_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_12_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_12.get_or_init(|| unsafe { __static_init_CCPalette_12() });
    &mut (*(cell as *const CCPalette_12_SyncCell<PaletteClass> as *mut CCPalette_12_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_13_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_13_SyncCell<T> {}

unsafe fn __static_init_Keyboard_13() -> Keyboard_13_SyncCell<*mut KeyboardStub> {
    Keyboard_13_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Keyboard_13: std::sync::OnceLock<Keyboard_13_SyncCell<*mut KeyboardStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_13_get() -> &'static *mut KeyboardStub {
    &Keyboard_13.get_or_init(|| unsafe { __static_init_Keyboard_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_13_get_mut() -> &'static mut *mut KeyboardStub {
    let cell = Keyboard_13.get_or_init(|| unsafe { __static_init_Keyboard_13() });
    &mut (*(cell as *const Keyboard_13_SyncCell<*mut KeyboardStub> as *mut Keyboard_13_SyncCell<*mut KeyboardStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadyToQuit_14_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadyToQuit_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadyToQuit_14_SyncCell<T> {}
unsafe impl<T> Send for ReadyToQuit_14_SyncCell<T> {}

unsafe fn __static_init_ReadyToQuit_14() -> ReadyToQuit_14_SyncCell<i32> {
    ReadyToQuit_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ReadyToQuit_14: std::sync::OnceLock<ReadyToQuit_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_14_get() -> &'static i32 {
    &ReadyToQuit_14.get_or_init(|| unsafe { __static_init_ReadyToQuit_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_14_get_mut() -> &'static mut i32 {
    let cell = ReadyToQuit_14.get_or_init(|| unsafe { __static_init_ReadyToQuit_14() });
    &mut (*(cell as *const ReadyToQuit_14_SyncCell<i32> as *mut ReadyToQuit_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_15_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_15_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_15_SyncCell<T> {}

unsafe fn __static_init_MainWindow_15() -> MainWindow_15_SyncCell<*mut c_void> {
    MainWindow_15_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainWindow_15: std::sync::OnceLock<MainWindow_15_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_15_get() -> &'static *mut c_void {
    &MainWindow_15.get_or_init(|| unsafe { __static_init_MainWindow_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_15_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_15.get_or_init(|| unsafe { __static_init_MainWindow_15() });
    &mut (*(cell as *const MainWindow_15_SyncCell<*mut c_void> as *mut MainWindow_15_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteInterpolationTable_16_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteInterpolationTable_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteInterpolationTable_16_SyncCell<T> {}
unsafe impl<T> Send for PaletteInterpolationTable_16_SyncCell<T> {}

unsafe fn __static_init_PaletteInterpolationTable_16() -> PaletteInterpolationTable_16_SyncCell<[[u8; 256]; 256]> {
    PaletteInterpolationTable_16_SyncCell(unsafe {  [[0_u8; 256]; 256]
    })
}

/// The static, initialised exactly once.
pub static PaletteInterpolationTable_16: std::sync::OnceLock<PaletteInterpolationTable_16_SyncCell<[[u8; 256]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteInterpolationTable_16_get() -> &'static [[u8; 256]; 256] {
    &PaletteInterpolationTable_16.get_or_init(|| unsafe { __static_init_PaletteInterpolationTable_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteInterpolationTable_16_get_mut() -> &'static mut [[u8; 256]; 256] {
    let cell = PaletteInterpolationTable_16.get_or_init(|| unsafe { __static_init_PaletteInterpolationTable_16() });
    &mut (*(cell as *const PaletteInterpolationTable_16_SyncCell<[[u8; 256]; 256]> as *mut PaletteInterpolationTable_16_SyncCell<[[u8; 256]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolatedPalettes_17_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolatedPalettes_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolatedPalettes_17_SyncCell<T> {}
unsafe impl<T> Send for InterpolatedPalettes_17_SyncCell<T> {}

unsafe fn __static_init_InterpolatedPalettes_17() -> InterpolatedPalettes_17_SyncCell<[*mut u8; 100]> {
    InterpolatedPalettes_17_SyncCell(unsafe {  [std::ptr::null_mut(); 100]
    })
}

/// The static, initialised exactly once.
pub static InterpolatedPalettes_17: std::sync::OnceLock<InterpolatedPalettes_17_SyncCell<[*mut u8; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_17_get() -> &'static [*mut u8; 100] {
    &InterpolatedPalettes_17.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_17_get_mut() -> &'static mut [*mut u8; 100] {
    let cell = InterpolatedPalettes_17.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_17() });
    &mut (*(cell as *const InterpolatedPalettes_17_SyncCell<[*mut u8; 100]> as *mut InterpolatedPalettes_17_SyncCell<[*mut u8; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PalettesRead_18_SyncCell<T>(T);
impl<T> std::ops::Deref for PalettesRead_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PalettesRead_18_SyncCell<T> {}
unsafe impl<T> Send for PalettesRead_18_SyncCell<T> {}

unsafe fn __static_init_PalettesRead_18() -> PalettesRead_18_SyncCell<i32> {
    PalettesRead_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PalettesRead_18: std::sync::OnceLock<PalettesRead_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_18_get() -> &'static i32 {
    &PalettesRead_18.get_or_init(|| unsafe { __static_init_PalettesRead_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_18_get_mut() -> &'static mut i32 {
    let cell = PalettesRead_18.get_or_init(|| unsafe { __static_init_PalettesRead_18() });
    &mut (*(cell as *const PalettesRead_18_SyncCell<i32> as *mut PalettesRead_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteCounter_19_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteCounter_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteCounter_19_SyncCell<T> {}
unsafe impl<T> Send for PaletteCounter_19_SyncCell<T> {}

unsafe fn __static_init_PaletteCounter_19() -> PaletteCounter_19_SyncCell<u32> {
    PaletteCounter_19_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static PaletteCounter_19: std::sync::OnceLock<PaletteCounter_19_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_19_get() -> &'static u32 {
    &PaletteCounter_19.get_or_init(|| unsafe { __static_init_PaletteCounter_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_19_get_mut() -> &'static mut u32 {
    let cell = PaletteCounter_19.get_or_init(|| unsafe { __static_init_PaletteCounter_19() });
    &mut (*(cell as *const PaletteCounter_19_SyncCell<u32> as *mut PaletteCounter_19_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_StopSoundCalls_20_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_StopSoundCalls_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_StopSoundCalls_20_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_StopSoundCalls_20_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_StopSoundCalls_20() -> CNC_Winstub_StopSoundCalls_20_SyncCell<i32> {
    CNC_Winstub_StopSoundCalls_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_StopSoundCalls_20: std::sync::OnceLock<CNC_Winstub_StopSoundCalls_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StopSoundCalls_20_get() -> &'static i32 {
    &CNC_Winstub_StopSoundCalls_20.get_or_init(|| unsafe { __static_init_CNC_Winstub_StopSoundCalls_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StopSoundCalls_20_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_StopSoundCalls_20.get_or_init(|| unsafe { __static_init_CNC_Winstub_StopSoundCalls_20() });
    &mut (*(cell as *const CNC_Winstub_StopSoundCalls_20_SyncCell<i32> as *mut CNC_Winstub_StopSoundCalls_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_StartSoundCalls_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_StartSoundCalls_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_StartSoundCalls_21_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_StartSoundCalls_21_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_StartSoundCalls_21() -> CNC_Winstub_StartSoundCalls_21_SyncCell<i32> {
    CNC_Winstub_StartSoundCalls_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_StartSoundCalls_21: std::sync::OnceLock<CNC_Winstub_StartSoundCalls_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StartSoundCalls_21_get() -> &'static i32 {
    &CNC_Winstub_StartSoundCalls_21.get_or_init(|| unsafe { __static_init_CNC_Winstub_StartSoundCalls_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StartSoundCalls_21_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_StartSoundCalls_21.get_or_init(|| unsafe { __static_init_CNC_Winstub_StartSoundCalls_21() });
    &mut (*(cell as *const CNC_Winstub_StartSoundCalls_21_SyncCell<i32> as *mut CNC_Winstub_StartSoundCalls_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_StartSoundLastArg_22_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_StartSoundLastArg_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_StartSoundLastArg_22_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_StartSoundLastArg_22_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_StartSoundLastArg_22() -> CNC_Winstub_StartSoundLastArg_22_SyncCell<i32> {
    CNC_Winstub_StartSoundLastArg_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_StartSoundLastArg_22: std::sync::OnceLock<CNC_Winstub_StartSoundLastArg_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StartSoundLastArg_22_get() -> &'static i32 {
    &CNC_Winstub_StartSoundLastArg_22.get_or_init(|| unsafe { __static_init_CNC_Winstub_StartSoundLastArg_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_StartSoundLastArg_22_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_StartSoundLastArg_22.get_or_init(|| unsafe { __static_init_CNC_Winstub_StartSoundLastArg_22() });
    &mut (*(cell as *const CNC_Winstub_StartSoundLastArg_22_SyncCell<i32> as *mut CNC_Winstub_StartSoundLastArg_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_RestoreIconsCalls_23_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_RestoreIconsCalls_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_RestoreIconsCalls_23_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_RestoreIconsCalls_23_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_RestoreIconsCalls_23() -> CNC_Winstub_RestoreIconsCalls_23_SyncCell<i32> {
    CNC_Winstub_RestoreIconsCalls_23_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_RestoreIconsCalls_23: std::sync::OnceLock<CNC_Winstub_RestoreIconsCalls_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_RestoreIconsCalls_23_get() -> &'static i32 {
    &CNC_Winstub_RestoreIconsCalls_23.get_or_init(|| unsafe { __static_init_CNC_Winstub_RestoreIconsCalls_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_RestoreIconsCalls_23_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_RestoreIconsCalls_23.get_or_init(|| unsafe { __static_init_CNC_Winstub_RestoreIconsCalls_23() });
    &mut (*(cell as *const CNC_Winstub_RestoreIconsCalls_23_SyncCell<i32> as *mut CNC_Winstub_RestoreIconsCalls_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_IncreaseCalls_24_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_IncreaseCalls_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_IncreaseCalls_24_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_IncreaseCalls_24_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_IncreaseCalls_24() -> CNC_Winstub_IncreaseCalls_24_SyncCell<i32> {
    CNC_Winstub_IncreaseCalls_24_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_IncreaseCalls_24: std::sync::OnceLock<CNC_Winstub_IncreaseCalls_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreaseCalls_24_get() -> &'static i32 {
    &CNC_Winstub_IncreaseCalls_24.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreaseCalls_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreaseCalls_24_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_IncreaseCalls_24.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreaseCalls_24() });
    &mut (*(cell as *const CNC_Winstub_IncreaseCalls_24_SyncCell<i32> as *mut CNC_Winstub_IncreaseCalls_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_IncreaseLast_25_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_IncreaseLast_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_IncreaseLast_25_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_IncreaseLast_25_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_IncreaseLast_25() -> CNC_Winstub_IncreaseLast_25_SyncCell<[i32; 4]> {
    CNC_Winstub_IncreaseLast_25_SyncCell(unsafe {  [0, 0, 0, 0]
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_IncreaseLast_25: std::sync::OnceLock<CNC_Winstub_IncreaseLast_25_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreaseLast_25_get() -> &'static [i32; 4] {
    &CNC_Winstub_IncreaseLast_25.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreaseLast_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreaseLast_25_get_mut() -> &'static mut [i32; 4] {
    let cell = CNC_Winstub_IncreaseLast_25.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreaseLast_25() });
    &mut (*(cell as *const CNC_Winstub_IncreaseLast_25_SyncCell<[i32; 4]> as *mut CNC_Winstub_IncreaseLast_25_SyncCell<[i32; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_IncreasePalette_26_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_IncreasePalette_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_IncreasePalette_26_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_IncreasePalette_26_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_IncreasePalette_26() -> CNC_Winstub_IncreasePalette_26_SyncCell<*mut u8> {
    CNC_Winstub_IncreasePalette_26_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_IncreasePalette_26: std::sync::OnceLock<CNC_Winstub_IncreasePalette_26_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreasePalette_26_get() -> &'static *mut u8 {
    &CNC_Winstub_IncreasePalette_26.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreasePalette_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_IncreasePalette_26_get_mut() -> &'static mut *mut u8 {
    let cell = CNC_Winstub_IncreasePalette_26.get_or_init(|| unsafe { __static_init_CNC_Winstub_IncreasePalette_26() });
    &mut (*(cell as *const CNC_Winstub_IncreasePalette_26_SyncCell<*mut u8> as *mut CNC_Winstub_IncreasePalette_26_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_SetPaletteCalls_27_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_SetPaletteCalls_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_SetPaletteCalls_27_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_SetPaletteCalls_27_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_SetPaletteCalls_27() -> CNC_Winstub_SetPaletteCalls_27_SyncCell<i32> {
    CNC_Winstub_SetPaletteCalls_27_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_SetPaletteCalls_27: std::sync::OnceLock<CNC_Winstub_SetPaletteCalls_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_SetPaletteCalls_27_get() -> &'static i32 {
    &CNC_Winstub_SetPaletteCalls_27.get_or_init(|| unsafe { __static_init_CNC_Winstub_SetPaletteCalls_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_SetPaletteCalls_27_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_SetPaletteCalls_27.get_or_init(|| unsafe { __static_init_CNC_Winstub_SetPaletteCalls_27() });
    &mut (*(cell as *const CNC_Winstub_SetPaletteCalls_27_SyncCell<i32> as *mut CNC_Winstub_SetPaletteCalls_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_SetPaletteLast_28_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_SetPaletteLast_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_SetPaletteLast_28_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_SetPaletteLast_28_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_SetPaletteLast_28() -> CNC_Winstub_SetPaletteLast_28_SyncCell<*mut u8> {
    CNC_Winstub_SetPaletteLast_28_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_SetPaletteLast_28: std::sync::OnceLock<CNC_Winstub_SetPaletteLast_28_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_SetPaletteLast_28_get() -> &'static *mut u8 {
    &CNC_Winstub_SetPaletteLast_28.get_or_init(|| unsafe { __static_init_CNC_Winstub_SetPaletteLast_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_SetPaletteLast_28_get_mut() -> &'static mut *mut u8 {
    let cell = CNC_Winstub_SetPaletteLast_28.get_or_init(|| unsafe { __static_init_CNC_Winstub_SetPaletteLast_28() });
    &mut (*(cell as *const CNC_Winstub_SetPaletteLast_28_SyncCell<*mut u8> as *mut CNC_Winstub_SetPaletteLast_28_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MouseStateCalls_29_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MouseStateCalls_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MouseStateCalls_29_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MouseStateCalls_29_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MouseStateCalls_29() -> CNC_Winstub_MouseStateCalls_29_SyncCell<i32> {
    CNC_Winstub_MouseStateCalls_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MouseStateCalls_29: std::sync::OnceLock<CNC_Winstub_MouseStateCalls_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MouseStateCalls_29_get() -> &'static i32 {
    &CNC_Winstub_MouseStateCalls_29.get_or_init(|| unsafe { __static_init_CNC_Winstub_MouseStateCalls_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MouseStateCalls_29_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_MouseStateCalls_29.get_or_init(|| unsafe { __static_init_CNC_Winstub_MouseStateCalls_29() });
    &mut (*(cell as *const CNC_Winstub_MouseStateCalls_29_SyncCell<i32> as *mut CNC_Winstub_MouseStateCalls_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MouseTrueRemaining_30_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MouseTrueRemaining_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MouseTrueRemaining_30_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MouseTrueRemaining_30_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MouseTrueRemaining_30() -> CNC_Winstub_MouseTrueRemaining_30_SyncCell<i32> {
    CNC_Winstub_MouseTrueRemaining_30_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MouseTrueRemaining_30: std::sync::OnceLock<CNC_Winstub_MouseTrueRemaining_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MouseTrueRemaining_30_get() -> &'static i32 {
    &CNC_Winstub_MouseTrueRemaining_30.get_or_init(|| unsafe { __static_init_CNC_Winstub_MouseTrueRemaining_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MouseTrueRemaining_30_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_MouseTrueRemaining_30.get_or_init(|| unsafe { __static_init_CNC_Winstub_MouseTrueRemaining_30() });
    &mut (*(cell as *const CNC_Winstub_MouseTrueRemaining_30_SyncCell<i32> as *mut CNC_Winstub_MouseTrueRemaining_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_ShowMouseCalls_31_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_ShowMouseCalls_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_ShowMouseCalls_31_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_ShowMouseCalls_31_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_ShowMouseCalls_31() -> CNC_Winstub_ShowMouseCalls_31_SyncCell<i32> {
    CNC_Winstub_ShowMouseCalls_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_ShowMouseCalls_31: std::sync::OnceLock<CNC_Winstub_ShowMouseCalls_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ShowMouseCalls_31_get() -> &'static i32 {
    &CNC_Winstub_ShowMouseCalls_31.get_or_init(|| unsafe { __static_init_CNC_Winstub_ShowMouseCalls_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ShowMouseCalls_31_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_ShowMouseCalls_31.get_or_init(|| unsafe { __static_init_CNC_Winstub_ShowMouseCalls_31() });
    &mut (*(cell as *const CNC_Winstub_ShowMouseCalls_31_SyncCell<i32> as *mut CNC_Winstub_ShowMouseCalls_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_PostMessageCalls_32_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_PostMessageCalls_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_PostMessageCalls_32_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_PostMessageCalls_32_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_PostMessageCalls_32() -> CNC_Winstub_PostMessageCalls_32_SyncCell<i32> {
    CNC_Winstub_PostMessageCalls_32_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_PostMessageCalls_32: std::sync::OnceLock<CNC_Winstub_PostMessageCalls_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostMessageCalls_32_get() -> &'static i32 {
    &CNC_Winstub_PostMessageCalls_32.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostMessageCalls_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostMessageCalls_32_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_PostMessageCalls_32.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostMessageCalls_32() });
    &mut (*(cell as *const CNC_Winstub_PostMessageCalls_32_SyncCell<i32> as *mut CNC_Winstub_PostMessageCalls_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_PostLastMsg_33_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_PostLastMsg_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_PostLastMsg_33_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_PostLastMsg_33_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_PostLastMsg_33() -> CNC_Winstub_PostLastMsg_33_SyncCell<u32> {
    CNC_Winstub_PostLastMsg_33_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_PostLastMsg_33: std::sync::OnceLock<CNC_Winstub_PostLastMsg_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastMsg_33_get() -> &'static u32 {
    &CNC_Winstub_PostLastMsg_33.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastMsg_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastMsg_33_get_mut() -> &'static mut u32 {
    let cell = CNC_Winstub_PostLastMsg_33.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastMsg_33() });
    &mut (*(cell as *const CNC_Winstub_PostLastMsg_33_SyncCell<u32> as *mut CNC_Winstub_PostLastMsg_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_PostLastW_34_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_PostLastW_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_PostLastW_34_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_PostLastW_34_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_PostLastW_34() -> CNC_Winstub_PostLastW_34_SyncCell<u32> {
    CNC_Winstub_PostLastW_34_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_PostLastW_34: std::sync::OnceLock<CNC_Winstub_PostLastW_34_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastW_34_get() -> &'static u32 {
    &CNC_Winstub_PostLastW_34.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastW_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastW_34_get_mut() -> &'static mut u32 {
    let cell = CNC_Winstub_PostLastW_34.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastW_34() });
    &mut (*(cell as *const CNC_Winstub_PostLastW_34_SyncCell<u32> as *mut CNC_Winstub_PostLastW_34_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_PostLastL_35_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_PostLastL_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_PostLastL_35_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_PostLastL_35_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_PostLastL_35() -> CNC_Winstub_PostLastL_35_SyncCell<i32> {
    CNC_Winstub_PostLastL_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_PostLastL_35: std::sync::OnceLock<CNC_Winstub_PostLastL_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastL_35_get() -> &'static i32 {
    &CNC_Winstub_PostLastL_35.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastL_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastL_35_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_PostLastL_35.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastL_35() });
    &mut (*(cell as *const CNC_Winstub_PostLastL_35_SyncCell<i32> as *mut CNC_Winstub_PostLastL_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_PostLastHwnd_36_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_PostLastHwnd_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_PostLastHwnd_36_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_PostLastHwnd_36_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_PostLastHwnd_36() -> CNC_Winstub_PostLastHwnd_36_SyncCell<*mut c_void> {
    CNC_Winstub_PostLastHwnd_36_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_PostLastHwnd_36: std::sync::OnceLock<CNC_Winstub_PostLastHwnd_36_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastHwnd_36_get() -> &'static *mut c_void {
    &CNC_Winstub_PostLastHwnd_36.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastHwnd_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_PostLastHwnd_36_get_mut() -> &'static mut *mut c_void {
    let cell = CNC_Winstub_PostLastHwnd_36.get_or_init(|| unsafe { __static_init_CNC_Winstub_PostLastHwnd_36() });
    &mut (*(cell as *const CNC_Winstub_PostLastHwnd_36_SyncCell<*mut c_void> as *mut CNC_Winstub_PostLastHwnd_36_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_ExitCalls_37_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_ExitCalls_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_ExitCalls_37_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_ExitCalls_37_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_ExitCalls_37() -> CNC_Winstub_ExitCalls_37_SyncCell<i32> {
    CNC_Winstub_ExitCalls_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_ExitCalls_37: std::sync::OnceLock<CNC_Winstub_ExitCalls_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ExitCalls_37_get() -> &'static i32 {
    &CNC_Winstub_ExitCalls_37.get_or_init(|| unsafe { __static_init_CNC_Winstub_ExitCalls_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ExitCalls_37_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_ExitCalls_37.get_or_init(|| unsafe { __static_init_CNC_Winstub_ExitCalls_37() });
    &mut (*(cell as *const CNC_Winstub_ExitCalls_37_SyncCell<i32> as *mut CNC_Winstub_ExitCalls_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_ExitCode_38_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_ExitCode_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_ExitCode_38_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_ExitCode_38_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_ExitCode_38() -> CNC_Winstub_ExitCode_38_SyncCell<u32> {
    CNC_Winstub_ExitCode_38_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_ExitCode_38: std::sync::OnceLock<CNC_Winstub_ExitCode_38_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ExitCode_38_get() -> &'static u32 {
    &CNC_Winstub_ExitCode_38.get_or_init(|| unsafe { __static_init_CNC_Winstub_ExitCode_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_ExitCode_38_get_mut() -> &'static mut u32 {
    let cell = CNC_Winstub_ExitCode_38.get_or_init(|| unsafe { __static_init_CNC_Winstub_ExitCode_38() });
    &mut (*(cell as *const CNC_Winstub_ExitCode_38_SyncCell<u32> as *mut CNC_Winstub_ExitCode_38_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MsgBoxCalls_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MsgBoxCalls_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MsgBoxCalls_39_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MsgBoxCalls_39_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MsgBoxCalls_39() -> CNC_Winstub_MsgBoxCalls_39_SyncCell<i32> {
    CNC_Winstub_MsgBoxCalls_39_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MsgBoxCalls_39: std::sync::OnceLock<CNC_Winstub_MsgBoxCalls_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxCalls_39_get() -> &'static i32 {
    &CNC_Winstub_MsgBoxCalls_39.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxCalls_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxCalls_39_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_MsgBoxCalls_39.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxCalls_39() });
    &mut (*(cell as *const CNC_Winstub_MsgBoxCalls_39_SyncCell<i32> as *mut CNC_Winstub_MsgBoxCalls_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MsgBoxA_40_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MsgBoxA_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MsgBoxA_40_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MsgBoxA_40_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MsgBoxA_40() -> CNC_Winstub_MsgBoxA_40_SyncCell<[c_char; 128]> {
    CNC_Winstub_MsgBoxA_40_SyncCell(unsafe {  [0 as c_char; 128]
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MsgBoxA_40: std::sync::OnceLock<CNC_Winstub_MsgBoxA_40_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxA_40_get() -> &'static [c_char; 128] {
    &CNC_Winstub_MsgBoxA_40.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxA_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxA_40_get_mut() -> &'static mut [c_char; 128] {
    let cell = CNC_Winstub_MsgBoxA_40.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxA_40() });
    &mut (*(cell as *const CNC_Winstub_MsgBoxA_40_SyncCell<[c_char; 128]> as *mut CNC_Winstub_MsgBoxA_40_SyncCell<[c_char; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MsgBoxB_41_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MsgBoxB_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MsgBoxB_41_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MsgBoxB_41_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MsgBoxB_41() -> CNC_Winstub_MsgBoxB_41_SyncCell<[c_char; 128]> {
    CNC_Winstub_MsgBoxB_41_SyncCell(unsafe {  [0 as c_char; 128]
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MsgBoxB_41: std::sync::OnceLock<CNC_Winstub_MsgBoxB_41_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxB_41_get() -> &'static [c_char; 128] {
    &CNC_Winstub_MsgBoxB_41.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxB_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxB_41_get_mut() -> &'static mut [c_char; 128] {
    let cell = CNC_Winstub_MsgBoxB_41.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxB_41() });
    &mut (*(cell as *const CNC_Winstub_MsgBoxB_41_SyncCell<[c_char; 128]> as *mut CNC_Winstub_MsgBoxB_41_SyncCell<[c_char; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_MsgBoxC_42_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_MsgBoxC_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_MsgBoxC_42_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_MsgBoxC_42_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_MsgBoxC_42() -> CNC_Winstub_MsgBoxC_42_SyncCell<i32> {
    CNC_Winstub_MsgBoxC_42_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_MsgBoxC_42: std::sync::OnceLock<CNC_Winstub_MsgBoxC_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxC_42_get() -> &'static i32 {
    &CNC_Winstub_MsgBoxC_42.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxC_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_MsgBoxC_42_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_MsgBoxC_42.get_or_init(|| unsafe { __static_init_CNC_Winstub_MsgBoxC_42() });
    &mut (*(cell as *const CNC_Winstub_MsgBoxC_42_SyncCell<i32> as *mut CNC_Winstub_MsgBoxC_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Winstub_QuitAfter_43_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Winstub_QuitAfter_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Winstub_QuitAfter_43_SyncCell<T> {}
unsafe impl<T> Send for CNC_Winstub_QuitAfter_43_SyncCell<T> {}

unsafe fn __static_init_CNC_Winstub_QuitAfter_43() -> CNC_Winstub_QuitAfter_43_SyncCell<i32> {
    CNC_Winstub_QuitAfter_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Winstub_QuitAfter_43: std::sync::OnceLock<CNC_Winstub_QuitAfter_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_QuitAfter_43_get() -> &'static i32 {
    &CNC_Winstub_QuitAfter_43.get_or_init(|| unsafe { __static_init_CNC_Winstub_QuitAfter_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Winstub_QuitAfter_43_get_mut() -> &'static mut i32 {
    let cell = CNC_Winstub_QuitAfter_43.get_or_init(|| unsafe { __static_init_CNC_Winstub_QuitAfter_43() });
    &mut (*(cell as *const CNC_Winstub_QuitAfter_43_SyncCell<i32> as *mut CNC_Winstub_QuitAfter_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegNames_2_SyncCell<T>(T);
impl<T> std::ops::Deref for RegNames_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegNames_2_SyncCell<T> {}
unsafe impl<T> Send for RegNames_2_SyncCell<T> {}

unsafe fn __static_init_RegNames_2() -> RegNames_2_SyncCell<[[c_char; 32]; 8]> {
    RegNames_2_SyncCell(unsafe {  [[(0 as c_char); 32]; 8]
    })
}

/// The static, initialised exactly once.
pub static RegNames_2: std::sync::OnceLock<RegNames_2_SyncCell<[[c_char; 32]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegNames_2_get() -> &'static [[c_char; 32]; 8] {
    &RegNames_2.get_or_init(|| unsafe { __static_init_RegNames_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegNames_2_get_mut() -> &'static mut [[c_char; 32]; 8] {
    let cell = RegNames_2.get_or_init(|| unsafe { __static_init_RegNames_2() });
    &mut (*(cell as *const RegNames_2_SyncCell<[[c_char; 32]; 8]> as *mut RegNames_2_SyncCell<[[c_char; 32]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegData_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RegData_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegData_3_SyncCell<T> {}
unsafe impl<T> Send for RegData_3_SyncCell<T> {}

unsafe fn __static_init_RegData_3() -> RegData_3_SyncCell<[*const u8; 8]> {
    RegData_3_SyncCell(unsafe {  [std::ptr::null(); 8]
    })
}

/// The static, initialised exactly once.
pub static RegData_3: std::sync::OnceLock<RegData_3_SyncCell<[*const u8; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegData_3_get() -> &'static [*const u8; 8] {
    &RegData_3.get_or_init(|| unsafe { __static_init_RegData_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegData_3_get_mut() -> &'static mut [*const u8; 8] {
    let cell = RegData_3.get_or_init(|| unsafe { __static_init_RegData_3() });
    &mut (*(cell as *const RegData_3_SyncCell<[*const u8; 8]> as *mut RegData_3_SyncCell<[*const u8; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegLen_4_SyncCell<T>(T);
impl<T> std::ops::Deref for RegLen_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegLen_4_SyncCell<T> {}
unsafe impl<T> Send for RegLen_4_SyncCell<T> {}

unsafe fn __static_init_RegLen_4() -> RegLen_4_SyncCell<[i32; 8]> {
    RegLen_4_SyncCell(unsafe {  [0_i32; 8]
    })
}

/// The static, initialised exactly once.
pub static RegLen_4: std::sync::OnceLock<RegLen_4_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegLen_4_get() -> &'static [i32; 8] {
    &RegLen_4.get_or_init(|| unsafe { __static_init_RegLen_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegLen_4_get_mut() -> &'static mut [i32; 8] {
    let cell = RegLen_4.get_or_init(|| unsafe { __static_init_RegLen_4() });
    &mut (*(cell as *const RegLen_4_SyncCell<[i32; 8]> as *mut RegLen_4_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RegCount_1_SyncCell<T>(T);
impl<T> std::ops::Deref for RegCount_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RegCount_1_SyncCell<T> {}
unsafe impl<T> Send for RegCount_1_SyncCell<T> {}

unsafe fn __static_init_RegCount_1() -> RegCount_1_SyncCell<i32> {
    RegCount_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RegCount_1: std::sync::OnceLock<RegCount_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RegCount_1_get() -> &'static i32 {
    &RegCount_1.get_or_init(|| unsafe { __static_init_RegCount_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RegCount_1_get_mut() -> &'static mut i32 {
    let cell = RegCount_1.get_or_init(|| unsafe { __static_init_RegCount_1() });
    &mut (*(cell as *const RegCount_1_SyncCell<i32> as *mut RegCount_1_SyncCell<i32>)).0
}
pub unsafe fn CNC_Winstub_ResetRecorders_44() {
    (*CNC_Winstub_StopSoundCalls_20_get_mut()) = 0;
    (*CNC_Winstub_StartSoundCalls_21_get_mut()) = 0;
    (*CNC_Winstub_StartSoundLastArg_22_get_mut()) = 0;
    (*CNC_Winstub_RestoreIconsCalls_23_get_mut()) = 0;
    (*CNC_Winstub_IncreaseCalls_24_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*CNC_Winstub_IncreaseLast_25_get_mut())
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*CNC_Winstub_IncreasePalette_26_get_mut()) =
        std::ptr::null_mut();
    (*CNC_Winstub_SetPaletteCalls_27_get_mut()) = 0;
    (*CNC_Winstub_SetPaletteLast_28_get_mut()) =
        std::ptr::null_mut();
    (*CNC_Winstub_MouseStateCalls_29_get_mut()) = 0;
    (*CNC_Winstub_MouseTrueRemaining_30_get_mut()) = 0;
    (*CNC_Winstub_ShowMouseCalls_31_get_mut()) = 0;
    (*CNC_Winstub_PostMessageCalls_32_get_mut()) = 0;
    (*CNC_Winstub_PostLastMsg_33_get_mut()) = 0_u32;
    (*CNC_Winstub_PostLastW_34_get_mut()) = 0_u32;
    (*CNC_Winstub_PostLastL_35_get_mut()) = 0;
    (*CNC_Winstub_PostLastHwnd_36_get_mut()) =
        std::ptr::null_mut();
    (*CNC_Winstub_ExitCalls_37_get_mut()) = 0;
    (*CNC_Winstub_ExitCode_38_get_mut()) = 0_u32;
    (*CNC_Winstub_MsgBoxCalls_39_get_mut()) = 0;
    (*CNC_Winstub_MsgBoxA_40_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*CNC_Winstub_MsgBoxB_41_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*CNC_Winstub_MsgBoxC_42_get_mut()) = 0;
    (*CNC_Winstub_QuitAfter_43_get_mut()) = 0;
    (*Theme_5_get_mut()).SuspendCalls = 0;
    (*Map_6_get_mut()).FlagCalls = 0;
    (*Map_6_get_mut()).LastFlag = false;
    (*VisiblePage_8_get_mut()).ClearCalls = 0;
    (*HiddenPage_9_get_mut()).ClearCalls = 0;
    (*VisiblePage_8_get_mut()).BlitCalls = 0;
    (*HiddenPage_9_get_mut()).BlitCalls = 0;
    (*CCPalette_12_get_mut()).SetCalls = 0;
}
pub unsafe fn CNC_Winstub_RegisterFile_45(
    mut name: *const c_char,
    mut data: *const u8,
    mut len: i32,
) {
    if ((*RegCount_1_get_mut()) >= (8)) {
        return;
    }
    (unsafe {
        cnc_strncpy(
            (*RegNames_2_get_mut())
                [(*RegCount_1_get_mut()) as usize]
                .as_mut_ptr(),
            name,
            31_usize,
        )
    });
    (*RegNames_2_get_mut())
        [(*RegCount_1_get_mut()) as usize][(31) as usize] =
        ('\0' as c_char);
    (*RegData_3_get_mut())
        [(*RegCount_1_get_mut()) as usize] = data;
    (*RegLen_4_get_mut())
        [(*RegCount_1_get_mut()) as usize] = len;
    (*RegCount_1_get_mut()).postfix_inc();
}
impl GraphicViewPortClass {
pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return (*this).LockCount;
    }
}

impl ThemeClass {
    pub unsafe fn Suspend(this: *mut Self) {
        (*this).SuspendCalls.postfix_inc();
    }
}
impl MapStub {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut flag: bool) {
        (*this).FlagCalls.postfix_inc();
        (*this).LastFlag = flag;
    }
}
impl MouseClass {
pub unsafe fn Clear_Cursor_Clip(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
pub unsafe fn Set_Cursor_Clip(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}

impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
impl KeyboardStub {
    pub unsafe fn Check(this: *mut Self) {
        (*this).CheckCalls.postfix_inc();
        if ((*CNC_Winstub_QuitAfter_43_get_mut()) > (0))
            && (((*this).CheckCalls)
                >= (*CNC_Winstub_QuitAfter_43_get_mut()))
        {
            (*ReadyToQuit_14_get_mut()) = 2;
        }
    }
}
impl WWMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut a: *const c_char,
        mut b: *const c_char,
        mut c: bool,
    ) -> i32 {
        (*CNC_Winstub_MsgBoxCalls_39_get_mut()).postfix_inc();
        if !(a).is_null() {
            (unsafe {
                cnc_strncpy(
                    (*CNC_Winstub_MsgBoxA_40_get_mut())
                        .as_mut_ptr(),
                    a,
                    127_usize,
                )
            });
            (*CNC_Winstub_MsgBoxA_40_get_mut())
                [(127) as usize] = ('\0' as c_char);
        }
        if !(b).is_null() {
            (unsafe {
                cnc_strncpy(
                    (*CNC_Winstub_MsgBoxB_41_get_mut())
                        .as_mut_ptr(),
                    b,
                    127_usize,
                )
            });
            (*CNC_Winstub_MsgBoxB_41_get_mut())
                [(127) as usize] = ('\0' as c_char);
        }
        (*CNC_Winstub_MsgBoxC_42_get_mut()) =
            if c { 1 } else { 0 };
        return 1;
    }
}
pub unsafe fn Stop_Primary_Sound_Buffer_46() {
    (*CNC_Winstub_StopSoundCalls_20_get_mut()).postfix_inc();
}
pub unsafe fn Start_Primary_Sound_Buffer_47(mut flag: i32) {
    (*CNC_Winstub_StartSoundCalls_21_get_mut()).postfix_inc();
    (*CNC_Winstub_StartSoundLastArg_22_get_mut()) = flag;
}
pub unsafe fn Restore_Cached_Icons_48() {
    (*CNC_Winstub_RestoreIconsCalls_23_get_mut())
        .postfix_inc();
}
pub unsafe fn Increase_Palette_Luminance_49(
    mut palette: *mut u8,
    mut r: i32,
    mut g: i32,
    mut b: i32,
    mut cap: i32,
) {
    (*CNC_Winstub_IncreaseCalls_24_get_mut()).postfix_inc();
    (*CNC_Winstub_IncreasePalette_26_get_mut()) = palette;
    (*CNC_Winstub_IncreaseLast_25_get_mut())[(0) as usize] = r;
    (*CNC_Winstub_IncreaseLast_25_get_mut())[(1) as usize] = g;
    (*CNC_Winstub_IncreaseLast_25_get_mut())[(2) as usize] = b;
    (*CNC_Winstub_IncreaseLast_25_get_mut())[(3) as usize] =
        cap;
}
pub unsafe fn Set_Palette_50(mut palette: *mut u8) {
    (*CNC_Winstub_SetPaletteCalls_27_get_mut()).postfix_inc();
    (*CNC_Winstub_SetPaletteLast_28_get_mut()) = palette;
}
pub unsafe fn Get_Mouse_State_51() -> i32 {
    (*CNC_Winstub_MouseStateCalls_29_get_mut()).postfix_inc();
    if ((*CNC_Winstub_MouseTrueRemaining_30_get_mut()) > (0)) {
        (*CNC_Winstub_MouseTrueRemaining_30_get_mut())
            .postfix_dec();
        return 1;
    }
    return 0;
}
pub unsafe fn Show_Mouse_52() {
    (*CNC_Winstub_ShowMouseCalls_31_get_mut()).postfix_inc();
}
pub unsafe fn PostMessage_53(
    mut hwnd: *mut c_void,
    mut msg: u32,
    mut wparam: u32,
    mut lparam: i32,
) -> i32 {
    (*CNC_Winstub_PostMessageCalls_32_get_mut()).postfix_inc();
    (*CNC_Winstub_PostLastHwnd_36_get_mut()) = hwnd;
    (*CNC_Winstub_PostLastMsg_33_get_mut()) = msg;
    (*CNC_Winstub_PostLastW_34_get_mut()) = wparam;
    (*CNC_Winstub_PostLastL_35_get_mut()) = lparam;
    return 1;
}
pub unsafe fn ExitProcess_54(mut code: u32) {
    (*CNC_Winstub_ExitCalls_37_get_mut()).postfix_inc();
    (*CNC_Winstub_ExitCode_38_get_mut()) = code;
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(WPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(LPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<*mut c_void>())
        == (::std::mem::size_of::<*mut c_void>())),
    "sizeof(DLGPROC) == sizeof(void *)"
);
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
pub unsafe fn output_55(mut _a0: i16, mut _a1: i16) {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCFocusMessage_56_SyncCell<T>(T);
impl<T> std::ops::Deref for CCFocusMessage_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCFocusMessage_56_SyncCell<T> {}
unsafe impl<T> Send for CCFocusMessage_56_SyncCell<T> {}

unsafe fn __static_init_CCFocusMessage_56() -> CCFocusMessage_56_SyncCell<u32> {
    CCFocusMessage_56_SyncCell(unsafe {  (((1024) + (50)) as u32)
    })
}

/// The static, initialised exactly once.
pub static CCFocusMessage_56: std::sync::OnceLock<CCFocusMessage_56_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCFocusMessage_56_get() -> &'static u32 {
    &CCFocusMessage_56.get_or_init(|| unsafe { __static_init_CCFocusMessage_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCFocusMessage_56_get_mut() -> &'static mut u32 {
    let cell = CCFocusMessage_56.get_or_init(|| unsafe { __static_init_CCFocusMessage_56() });
    &mut (*(cell as *const CCFocusMessage_56_SyncCell<u32> as *mut CCFocusMessage_56_SyncCell<u32>)).0
}
pub unsafe fn Focus_Loss_57() {
    (unsafe {
        ThemeClass::Suspend(&raw mut (*Theme_5_get_mut()))
    });
    (unsafe { Stop_Primary_Sound_Buffer_46() });
    if !(*WWMouse_7_get_mut()).is_null() {
        (unsafe {
            MouseClass::Clear_Cursor_Clip(
                &raw mut (*(*WWMouse_7_get_mut())),
            )
        });
    }
}
pub unsafe fn Focus_Restore_58() {
    (unsafe { Restore_Cached_Icons_48() });
    (unsafe {
        MapStub::Flag_To_Redraw(
            &raw mut (*Map_6_get_mut()),
            true,
        )
    });
    (unsafe { Start_Primary_Sound_Buffer_47(1) });
    if !(*WWMouse_7_get_mut()).is_null() {
        (unsafe {
            MouseClass::Set_Cursor_Clip(
                &raw mut (*(*WWMouse_7_get_mut())),
            )
        });
    }
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*VisiblePage_8_get_mut()),
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*HiddenPage_9_get_mut()),
        )
    });
}
pub unsafe fn Check_For_Focus_Loss_59() {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugFile_61_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugFile_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugFile_61_SyncCell<T> {}
unsafe impl<T> Send for DebugFile_61_SyncCell<T> {}

unsafe fn __static_init_DebugFile_61() -> DebugFile_61_SyncCell<*mut c_void> {
    DebugFile_61_SyncCell(unsafe {  ((-1_i32 as i64) as *mut c_void)
    })
}

/// The static, initialised exactly once.
pub static DebugFile_61: std::sync::OnceLock<DebugFile_61_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugFile_61_get() -> &'static *mut c_void {
    &DebugFile_61.get_or_init(|| unsafe { __static_init_DebugFile_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugFile_61_get_mut() -> &'static mut *mut c_void {
    let cell = DebugFile_61.get_or_init(|| unsafe { __static_init_DebugFile_61() });
    &mut (*(cell as *const DebugFile_61_SyncCell<*mut c_void> as *mut DebugFile_61_SyncCell<*mut c_void>)).0
}
pub unsafe fn WWDebugString_62(mut string: *mut c_char) {
    string = string;
}
pub unsafe fn Create_Main_Window_63(
    mut instance: *mut c_void,
    mut command_show: i32,
    mut width: i32,
    mut height: i32,
) {
    (*MainWindow_15_get_mut()) = std::ptr::null_mut();
    return;
}
pub unsafe fn Window_Dialog_Box_64(
    mut hinst: *mut c_void,
    mut lpszTemplate: *const c_char,
    mut hwndOwner: *mut c_void,
    mut dlgprc: *mut c_void,
) {
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tColourList {
    pub Red: c_char,
    pub Green: c_char,
    pub Blue: c_char,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColourLookup_65_SyncCell<T>(T);
impl<T> std::ops::Deref for ColourLookup_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColourLookup_65_SyncCell<T> {}
unsafe impl<T> Send for ColourLookup_65_SyncCell<T> {}

unsafe fn __static_init_ColourLookup_65() -> ColourLookup_65_SyncCell<[tColourList; 9]> {
    ColourLookup_65_SyncCell(unsafe {
        [
            tColourList {
                Red: (0 as c_char),
                Green: (0 as c_char),
                Blue: (0 as c_char),
            },
            tColourList {
                Red: (63 as c_char),
                Green: (0 as c_char),
                Blue: (0 as c_char),
            },
            tColourList {
                Red: (0 as c_char),
                Green: (63 as c_char),
                Blue: (0 as c_char),
            },
            tColourList {
                Red: (0 as c_char),
                Green: (0 as c_char),
                Blue: (63 as c_char),
            },
            tColourList {
                Red: (63 as c_char),
                Green: (0 as c_char),
                Blue: (63 as c_char),
            },
            tColourList {
                Red: (63 as c_char),
                Green: (63 as c_char),
                Blue: (0 as c_char),
            },
            tColourList {
                Red: (0 as c_char),
                Green: (63 as c_char),
                Blue: (63 as c_char),
            },
            tColourList {
                Red: (32 as c_char),
                Green: (32 as c_char),
                Blue: (32 as c_char),
            },
            tColourList {
                Red: (63 as c_char),
                Green: (63 as c_char),
                Blue: (63 as c_char),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static ColourLookup_65: std::sync::OnceLock<ColourLookup_65_SyncCell<[tColourList; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColourLookup_65_get() -> &'static [tColourList; 9] {
    &ColourLookup_65.get_or_init(|| unsafe { __static_init_ColourLookup_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColourLookup_65_get_mut() -> &'static mut [tColourList; 9] {
    let cell = ColourLookup_65.get_or_init(|| unsafe { __static_init_ColourLookup_65() });
    &mut (*(cell as *const ColourLookup_65_SyncCell<[tColourList; 9]> as *mut ColourLookup_65_SyncCell<[tColourList; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugColour_66_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugColour_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugColour_66_SyncCell<T> {}
unsafe impl<T> Send for DebugColour_66_SyncCell<T> {}

unsafe fn __static_init_DebugColour_66() -> DebugColour_66_SyncCell<i32> {
    DebugColour_66_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static DebugColour_66: std::sync::OnceLock<DebugColour_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugColour_66_get() -> &'static i32 {
    &DebugColour_66.get_or_init(|| unsafe { __static_init_DebugColour_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugColour_66_get_mut() -> &'static mut i32 {
    let cell = DebugColour_66.get_or_init(|| unsafe { __static_init_DebugColour_66() });
    &mut (*(cell as *const DebugColour_66_SyncCell<i32> as *mut DebugColour_66_SyncCell<i32>)).0
}
pub unsafe fn Colour_Debug_67(mut call_number: i32) {}
pub unsafe fn Any_Locked_68() -> i32 {
    if ((unsafe {
        GraphicViewPortClass::Get_LockCount(
            &raw mut (*SeenBuff_10_get_mut()),
        )
    }) != 0)
        || ((unsafe {
            GraphicViewPortClass::Get_LockCount(
                &raw mut (*HidPage_11_get_mut()),
            )
        }) != 0)
    {
        return (1);
    } else {
        return (0);
    }
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQPalette_69_SyncCell<T>(T);
impl<T> std::ops::Deref for VQPalette_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQPalette_69_SyncCell<T> {}
unsafe impl<T> Send for VQPalette_69_SyncCell<T> {}

unsafe fn __static_init_VQPalette_69() -> VQPalette_69_SyncCell<*mut u8> {
    VQPalette_69_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VQPalette_69: std::sync::OnceLock<VQPalette_69_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQPalette_69_get() -> &'static *mut u8 {
    &VQPalette_69.get_or_init(|| unsafe { __static_init_VQPalette_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQPalette_69_get_mut() -> &'static mut *mut u8 {
    let cell = VQPalette_69.get_or_init(|| unsafe { __static_init_VQPalette_69() });
    &mut (*(cell as *const VQPalette_69_SyncCell<*mut u8> as *mut VQPalette_69_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQNumBytes_70_SyncCell<T>(T);
impl<T> std::ops::Deref for VQNumBytes_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQNumBytes_70_SyncCell<T> {}
unsafe impl<T> Send for VQNumBytes_70_SyncCell<T> {}

unsafe fn __static_init_VQNumBytes_70() -> VQNumBytes_70_SyncCell<i32> {
    VQNumBytes_70_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static VQNumBytes_70: std::sync::OnceLock<VQNumBytes_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQNumBytes_70_get() -> &'static i32 {
    &VQNumBytes_70.get_or_init(|| unsafe { __static_init_VQNumBytes_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQNumBytes_70_get_mut() -> &'static mut i32 {
    let cell = VQNumBytes_70.get_or_init(|| unsafe { __static_init_VQNumBytes_70() });
    &mut (*(cell as *const VQNumBytes_70_SyncCell<i32> as *mut VQNumBytes_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQSlowpal_71_SyncCell<T>(T);
impl<T> std::ops::Deref for VQSlowpal_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQSlowpal_71_SyncCell<T> {}
unsafe impl<T> Send for VQSlowpal_71_SyncCell<T> {}

unsafe fn __static_init_VQSlowpal_71() -> VQSlowpal_71_SyncCell<u32> {
    VQSlowpal_71_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static VQSlowpal_71: std::sync::OnceLock<VQSlowpal_71_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQSlowpal_71_get() -> &'static u32 {
    &VQSlowpal_71.get_or_init(|| unsafe { __static_init_VQSlowpal_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQSlowpal_71_get_mut() -> &'static mut u32 {
    let cell = VQSlowpal_71.get_or_init(|| unsafe { __static_init_VQSlowpal_71() });
    &mut (*(cell as *const VQSlowpal_71_SyncCell<u32> as *mut VQSlowpal_71_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQPaletteChange_72_SyncCell<T>(T);
impl<T> std::ops::Deref for VQPaletteChange_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQPaletteChange_72_SyncCell<T> {}
unsafe impl<T> Send for VQPaletteChange_72_SyncCell<T> {}

unsafe fn __static_init_VQPaletteChange_72() -> VQPaletteChange_72_SyncCell<bool> {
    VQPaletteChange_72_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static VQPaletteChange_72: std::sync::OnceLock<VQPaletteChange_72_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQPaletteChange_72_get() -> &'static bool {
    &VQPaletteChange_72.get_or_init(|| unsafe { __static_init_VQPaletteChange_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQPaletteChange_72_get_mut() -> &'static mut bool {
    let cell = VQPaletteChange_72.get_or_init(|| unsafe { __static_init_VQPaletteChange_72() });
    &mut (*(cell as *const VQPaletteChange_72_SyncCell<bool> as *mut VQPaletteChange_72_SyncCell<bool>)).0
}
pub unsafe fn Flag_To_Set_Palette_73(mut palette: *mut u8, mut numbytes: i32, mut slowpal: u32) {
    (*VQPalette_69_get_mut()) = palette;
    (*VQNumBytes_70_get_mut()) = numbytes;
    (*VQSlowpal_71_get_mut()) = slowpal;
    (*VQPaletteChange_72_get_mut()) = true;
}
pub unsafe fn Check_VQ_Palette_Set_74() {
    if (*VQPaletteChange_72_get_mut()) {
        (unsafe {
            SetPalette_75(
                (*VQPalette_69_get_mut()),
                (*VQNumBytes_70_get_mut()),
                (*VQSlowpal_71_get_mut()),
            )
        });
        (*VQPaletteChange_72_get_mut()) = false;
    }
}
pub unsafe fn SetPalette_75(mut palette: *mut u8, mut _a1: i32, mut _a2: u32) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((256) * (3))) {
            'for_body: {
                (*(palette.offset((i) as isize))) =
                    (((*(palette.offset((i) as isize))) as i32) & 63) as u8;
            }
            i.postfix_inc();
        }
    }
    (unsafe { Increase_Palette_Luminance_49(palette, 15, 15, 15, 63) });
    if ((*PalettesRead_18_get_mut()) != 0) {
        {
            let mut __tmp_0 = {
                ((*InterpolatedPalettes_17_get_mut())
                    [((*PaletteCounter_19_get_mut())
                        .postfix_inc()) as usize] as *const c_void)
            };
            if 65536_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((&mut (*PaletteInterpolationTable_16_get_mut())[(0) as usize][(0) as usize] as *mut u8)
                        as *mut c_void),
                    65536_usize,
                )
            }
            ((&mut (*PaletteInterpolationTable_16_get_mut())
                [(0) as usize][(0) as usize] as *mut u8) as *mut c_void)
        };
    }
    (unsafe { Set_Palette_50(palette) });
}
pub unsafe fn Memory_Error_Handler_76() {
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*VisiblePage_8_get_mut()),
        )
    });
    (unsafe {
        PaletteClass::Set(&raw mut (*CCPalette_12_get_mut()))
    });
    'loop_: while ((unsafe { Get_Mouse_State_51() }) != 0) {
        (unsafe { Show_Mouse_52() });
    }
    {
        let mut __tmp_1: WWMessageBox = std::mem::zeroed();
        (unsafe {
            WWMessageBox::Process(
                &mut (*{

                    &mut __tmp_1
                }),
                c"Error - out of memory.".as_ptr(),
                c"Abort".as_ptr(),
                false,
            )
        })
    };
    (*ReadyToQuit_14_get_mut()) = 1;
    (unsafe {
        PostMessage_53(
            (*MainWindow_15_get_mut()),
            2_u32,
            0_u32,
            0,
        )
    });
    let mut __do_while = true;
    'loop_: while __do_while
        || ((*ReadyToQuit_14_get_mut()) == (1))
    {
        __do_while = false;
        (unsafe {
            KeyboardStub::Check(
                &raw mut (*(*Keyboard_13_get_mut())),
            )
        });
    }
    (unsafe { ExitProcess_54(0_u32) });
}
pub unsafe fn Load_Title_Screen_77(
    mut name: *mut c_char,
    mut video_page: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) {
    let mut load_buffer: *mut GraphicBufferClass = std::ptr::null_mut();
    load_buffer = (unsafe {
        Read_PCX_File_78(
            name,
            (palette as *mut c_char),
            std::ptr::null_mut(),
            0,
        )
    });
    if !(load_buffer).is_null() {
        (unsafe { GraphicBufferClass::Blit(&raw mut (*load_buffer), &mut (*video_page)) });
        {
            let mut __p = load_buffer;
            if !__p.is_null() {

                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Read_PCX_File_78(
    mut name: *mut c_char,
    mut palette: *mut c_char,
    mut Buff: *mut c_void,
    mut Size: i32,
) -> *mut GraphicBufferClass {
    let mut i: u32 = 0_u32;
    let mut j: u32 = 0_u32;
    let mut rle: u32 = 0_u32;
    let mut color: u32 = 0_u32;
    let mut scan_pos: u32 = 0_u32;
    let mut file_ptr: *mut c_char = std::ptr::null_mut();
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut header: PCX_HEADER = <PCX_HEADER>::default();
    let mut pal: *mut RGB = std::ptr::null_mut();
    let mut pool: [c_char; 2048] = [(0 as c_char); 2048];
    let mut pic: *mut GraphicBufferClass = std::ptr::null_mut();
    let mut file_handle: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file_handle, (name).cast_const());
    if !(unsafe { CCFileClass::Is_Available(&raw mut file_handle) }) {
        return std::ptr::null_mut();
    }
    (unsafe { CCFileClass::Open(&raw mut file_handle, FileAccessType_READ) });
    (unsafe {
        CCFileClass::Read(
            &raw mut file_handle,
            ((&mut header as *mut PCX_HEADER) as *mut c_void),
            (::std::mem::size_of::<PCX_HEADER>() as i32),
        )
    });
    if (((header.id as i32) != (10)) && ((header.version as i32) != (5)))
        && ((header.pixelsize as i32) != (8))
    {
        return std::ptr::null_mut();
    }
    width = (((header.width as i32) - (header.x as i32)) + (1));
    height = (((header.height as i32) - (header.y as i32)) + (1));
    if !(Buff).is_null() {
        buffer = (Buff as *mut c_char);
        i = (((Size) / (width)) as u32);
        height = (if (((i as i32) - (1)) < (height)) {
            ((i as i32) - (1))
        } else {
            (height)
        });
        pic = {
            let mut __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            GraphicBufferClass::construct(__p, width, height, buffer, Size);
            __p
        };
        if !((!(pic).is_null())
            && (!(unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) }).is_null()))
        {
            return std::ptr::null_mut();
        }
    } else {
        pic = {
            let mut __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            GraphicBufferClass::construct(
                __p,
                width,
                height,
                std::ptr::null_mut(),
                ((width) * ((height) + (4))),
            );
            __p
        };
        if !((!(pic).is_null())
            && (!(unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) }).is_null()))
        {
            return std::ptr::null_mut();
        }
    }
    buffer = ((unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) }) as *mut c_char);
    file_ptr = pool.as_mut_ptr();
    (unsafe {
        CCFileClass::Read(
            &raw mut file_handle,
            (pool.as_mut_ptr() as *mut c_void),
            2048,
        )
    });
    if ((header.byte_per_line as i32) != (width)) {
        scan_pos = {
            j = 0_u32;
            j
        };
        'loop_: while ((j) < (height as u32)) {
            'for_body: {
                i = 0_u32;
                'loop__2: while ((i) < (width as u32)) {
                    rle = ((*file_ptr.postfix_inc()) as u32);
                    if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                        (unsafe {
                            CCFileClass::Read(
                                &raw mut file_handle,
                                (pool.as_mut_ptr() as *mut c_void),
                                2048,
                            )
                        });
                        file_ptr = pool.as_mut_ptr();
                    };
                    if ((rle) > (192_u32)) {
                        rle = (rle).wrapping_sub(192_u32);
                        color = ((*file_ptr.postfix_inc()) as u32);
                        if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                            (unsafe {
                                CCFileClass::Read(
                                    &raw mut file_handle,
                                    (pool.as_mut_ptr() as *mut c_void),
                                    2048,
                                )
                            });
                            file_ptr = pool.as_mut_ptr();
                        };
                        {
                            let mut __tmp_2 = {
                                (buffer.offset((scan_pos) as isize).offset((i) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_3 = { (color as i32) };
                            let mut byte_0 = __tmp_2 as *mut u8;
                            for offset in 0..(rle as usize) {
                                *byte_0.offset(offset as isize) = __tmp_3 as u8;
                            }
                            __tmp_2
                        };
                        i = (i).wrapping_add(rle);
                    } else {
                        (*(buffer
                            .offset((scan_pos) as isize)
                            .offset((i.postfix_inc()) as isize))) = (rle as c_char);
                    };
                }
            }
            {
                j.postfix_inc();
                scan_pos = (scan_pos).wrapping_add((width as u32))
            };
        }
        if ((i) == (width as u32)) {
            rle = ((*file_ptr.postfix_inc()) as u32);
        }
        if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file_handle,
                    (pool.as_mut_ptr() as *mut c_void),
                    2048,
                )
            });
            file_ptr = pool.as_mut_ptr();
        };
        if ((rle) > (192_u32)) {
            rle = ((*file_ptr.postfix_inc()) as u32);
        }
        if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file_handle,
                    (pool.as_mut_ptr() as *mut c_void),
                    2048,
                )
            });
            file_ptr = pool.as_mut_ptr();
        };
    } else {
        i = 0_u32;
        'loop_: while ((i) < ((width as u32).wrapping_mul((height as u32)))) {
            rle = ((*file_ptr.postfix_inc()) as u32);
            if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                (unsafe {
                    CCFileClass::Read(
                        &raw mut file_handle,
                        (pool.as_mut_ptr() as *mut c_void),
                        2048,
                    )
                });
                file_ptr = pool.as_mut_ptr();
            };
            rle &= 255_u32;
            if ((rle) > (192_u32)) {
                rle = (rle).wrapping_sub(192_u32);
                color = ((*file_ptr.postfix_inc()) as u32);
                if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                    (unsafe {
                        CCFileClass::Read(
                            &raw mut file_handle,
                            (pool.as_mut_ptr() as *mut c_void),
                            2048,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                };
                {
                    let mut __tmp_4 = { (buffer.offset((i) as isize) as *mut c_void) };
                    let mut __tmp_5 = { (color as i32) };
                    let mut byte_0 = __tmp_4 as *mut u8;
                    for offset in 0..(rle as usize) {
                        *byte_0.offset(offset as isize) = __tmp_5 as u8;
                    }
                    __tmp_4
                };
                i = (i).wrapping_add(rle);
            } else {
                (*(buffer.offset((i.postfix_inc()) as isize))) = (rle as c_char);
            };
        }
    }
    if !(palette).is_null() {
        (unsafe {
            CCFileClass::Seek(
                &raw mut file_handle,
                -((256) * (::std::mem::size_of::<RGB>() as i32)),
                2,
            )
        });
        (unsafe {
            CCFileClass::Read(
                &raw mut file_handle,
                (palette as *mut c_void),
                (((256_usize).wrapping_mul((::std::mem::size_of::<RGB>() as usize))) as i32),
            )
        });
        pal = (palette as *mut RGB);
        i = 0_u32;
        'loop_: while ((i) < (256_u32)) {
            'for_body: {
                (*pal).red = (((*pal).red as i32) >> 2) as c_char;
                (*pal).green = (((*pal).green as i32) >> 2) as c_char;
                (*pal).blue = (((*pal).blue as i32) >> 2) as c_char;
                pal.postfix_inc();
            }
            i.postfix_inc();
        }
    }
    (unsafe { CCFileClass::Close(&raw mut file_handle) });
    return pic;
}
pub unsafe fn __cpp2rust_init_globals() {
    *Theme_5_get();
    *Map_6_get();
    *WWMouse_7_get();
    *VisiblePage_8_get();
    *HiddenPage_9_get();
    *SeenBuff_10_get();
    *HidPage_11_get();
    *CCPalette_12_get();
    *Keyboard_13_get();
    *ReadyToQuit_14_get();
    *MainWindow_15_get();
    *PaletteInterpolationTable_16_get();
    *InterpolatedPalettes_17_get();
    *PalettesRead_18_get();
    *PaletteCounter_19_get();
    *CNC_Winstub_StopSoundCalls_20_get();
    *CNC_Winstub_StartSoundCalls_21_get();
    *CNC_Winstub_StartSoundLastArg_22_get();
    *CNC_Winstub_RestoreIconsCalls_23_get();
    *CNC_Winstub_IncreaseCalls_24_get();
    *CNC_Winstub_IncreaseLast_25_get();
    *CNC_Winstub_IncreasePalette_26_get();
    *CNC_Winstub_SetPaletteCalls_27_get();
    *CNC_Winstub_SetPaletteLast_28_get();
    *CNC_Winstub_MouseStateCalls_29_get();
    *CNC_Winstub_MouseTrueRemaining_30_get();
    *CNC_Winstub_ShowMouseCalls_31_get();
    *CNC_Winstub_PostMessageCalls_32_get();
    *CNC_Winstub_PostLastMsg_33_get();
    *CNC_Winstub_PostLastW_34_get();
    *CNC_Winstub_PostLastL_35_get();
    *CNC_Winstub_PostLastHwnd_36_get();
    *CNC_Winstub_ExitCalls_37_get();
    *CNC_Winstub_ExitCode_38_get();
    *CNC_Winstub_MsgBoxCalls_39_get();
    *CNC_Winstub_MsgBoxA_40_get();
    *CNC_Winstub_MsgBoxB_41_get();
    *CNC_Winstub_MsgBoxC_42_get();
    *CNC_Winstub_QuitAfter_43_get();
    *RegNames_2_get();
    *RegData_3_get();
    *RegLen_4_get();
    *RegCount_1_get();
    *CCFocusMessage_56_get();
    *DebugFile_61_get();
    *ColourLookup_65_get();
    *DebugColour_66_get();
    *VQPalette_69_get();
    *VQNumBytes_70_get();
    *VQSlowpal_71_get();
    *VQPaletteChange_72_get();
}
