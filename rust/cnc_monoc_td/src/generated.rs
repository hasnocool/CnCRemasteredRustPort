use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type MonoClass_MonoClassPortEnums = u32;
pub const MonoClass_MonoClassPortEnums_CONTROL_PORT: MonoClass_MonoClassPortEnums = 948;
pub const MonoClass_MonoClassPortEnums_DATA_PORT: MonoClass_MonoClassPortEnums = 949;
pub const MonoClass_MonoClassPortEnums_COLUMNS: MonoClass_MonoClassPortEnums = 80;
pub const MonoClass_MonoClassPortEnums_LINES: MonoClass_MonoClassPortEnums = 25;
pub const MonoClass_MonoClassPortEnums_SIZE_OF_PAGE: MonoClass_MonoClassPortEnums = 4000;
pub const MonoClass_MonoClassPortEnums_DEFAULT_ATTRIBUTE: MonoClass_MonoClassPortEnums = 2;
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
pub const MonoClass_MonoClassPageEnums_SEGMENT: MonoClass_MonoClassPageEnums = 45056;
pub type MonoClass_BoxStyleType = u32;
pub const MonoClass_BoxStyleType_SINGLE: MonoClass_BoxStyleType = 0;
pub const MonoClass_BoxStyleType_DOUBLE_HORZ: MonoClass_BoxStyleType = 1;
pub const MonoClass_BoxStyleType_DOUBLE_VERT: MonoClass_BoxStyleType = 2;
pub const MonoClass_BoxStyleType_DOUBLE: MonoClass_BoxStyleType = 3;
pub const MonoClass_BoxStyleType_COUNT: MonoClass_BoxStyleType = 4;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct MonoClass_BoxDataType {
    pub UpperLeft: u8,
    pub TopEdge: u8,
    pub UpperRight: u8,
    pub RightEdge: u8,
    pub BottomRight: u8,
    pub BottomEdge: u8,
    pub BottomLeft: u8,
    pub LeftEdge: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct MonoClass_CellType {
    pub Character: c_char,
    pub Attribute: c_char,
}
#[repr(C)]

pub struct MonoClass {
    pub X: c_char,
    pub Y: c_char,
    pub Attrib: c_char,
    pub Page: c_char,
}
impl MonoClass {
    /// `MONOC.CPP`'s default constructor, body verbatim from the
    /// raw translation (the normaliser drops it with cpp2rust's
    /// runtime trait), including the shipped `delete this` when
    /// every page is taken.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).X).write((0 as c_char));
        (&raw mut (*this).Y).write((0 as c_char));
        (&raw mut (*this).Attrib).write((0 as c_char));
        (&raw mut (*this).Page).write((0 as c_char));
        let mut index: i32 = 0_i32;
        (*this).Attrib = (MonoClass_MonoClassPortEnums_DEFAULT_ATTRIBUTE as c_char);
        (*this).X = {
            (*this).Y = (0 as c_char);
            (*this).Y
        };
        index = 0;
        'loop_: while ((index) < (MonoClass_MonoClassPageEnums_MAX_MONO_PAGES as i32)) {
            'for_body: {
                if !(!((*PageUsage_2_get_mut())
                    [(index) as usize])
                    .is_null())
                {
                    (*PageUsage_2_get_mut())
                        [(index) as usize] = this;
                    (*this).Page = (index as c_char);
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        if ((index) == (MonoClass_MonoClassPageEnums_MAX_MONO_PAGES as i32)) {
            {
                let __p = this;
                if !__p.is_null() {
                    MonoClass::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
    /// `MONOC.CPP`'s destructor, body verbatim from the raw
    /// translation: release this object's page.
    pub unsafe fn destroy(this: *mut Self) {
        (*PageUsage_2_get_mut())[((*this).Page) as usize] =
            std::ptr::null_mut();
    }
    /// `MONOC.CPP`'s `operator=`, body verbatim from the raw
    /// translation. NOTE the shipped TD argument order: the
    /// `memcpy` destination is `src`'s page, so the copy runs
    /// this -> src, not src -> this (`MONOC.CPP:583`).
    pub unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {
        {
            let mut __tmp_3 = {
                ((((*MonoSegment_0_get_mut()) as usize)
                    + ((unsafe { MonoClass::Offset(&raw const (*src), 0, 0) }) as usize))
                    as *mut c_void)
            };
            let mut __tmp_4 = {
                ((((*MonoSegment_0_get_mut()) as usize)
                    + ((unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }) as usize))
                    as *mut c_void)
                    .cast_const()
            };
            if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                ::std::ptr::copy(
                    __tmp_4,
                    __tmp_3,
                    (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                )
            }
            __tmp_3
        };
        (unsafe {
            let _x: i32 = ((*src).X as i32);
            let _y: i32 = ((*src).Y as i32);
            MonoClass::Set_Cursor(this, _x, _y)
        });
        return &mut (*this);
    }
}
impl MonoClass {
pub unsafe fn Enable() {
        (*Enabled_3_get_mut()) = 1;
    }
pub unsafe fn Disable() {
        (*Enabled_3_get_mut()) = 0;
    }
pub unsafe fn Is_Enabled() -> i32 {
        return (*Enabled_3_get_mut());
    }
pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*PageUsage_2_get_mut())[(0) as usize];
    }
pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: c_char) {
        (*this).Attrib = attrib;
    }
pub unsafe fn Get_X(this: *const Self) -> i32 {
        return ((*this).X as i32);
    }
pub unsafe fn Get_Y(this: *const Self) -> i32 {
        return ((*this).Y as i32);
    }
unsafe fn Offset(this: *const Self, mut x: i32, mut y: i32) -> i32 {
        return (((((MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as i32) * ((*this).Page as i32))
            as usize)
            .wrapping_add(
                (::std::mem::size_of::<MonoClass_CellType>() as usize).wrapping_mul(
                    (((x) + ((y) * (MonoClass_MonoClassPortEnums_COLUMNS as i32))) as usize),
                ),
            )) as i32);
    }
unsafe fn Store_Cell(this: *mut Self, cell: *mut MonoClass_CellType, mut x: i32, mut y: i32) {
        (*((((*MonoSegment_0_get_mut()) as usize)
            + ((unsafe { MonoClass::Offset((this).cast_const(), x, y) }) as usize))
            as *mut MonoClass_CellType)) = (*cell);
    }
pub unsafe fn Draw_Box(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut attrib: c_char,
        mut thick: MonoClass_BoxStyleType,
    ) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        let mut oldattrib: c_char = (*this).Attrib;
        if ((!((*Enabled_3_get_mut()) != 0)) || (!(w != 0)))
            || (!(h != 0))
        {
            return;
        }
        cell.Attribute = attrib;
        {
            let mut xpos: i32 = 0;
            'loop_: while ((xpos) < ((w) - (2))) {
                'for_body: {
                    cell.Character = ((*CharData_1_get_mut())
                        [(thick) as usize]
                        .TopEdge as c_char);
                    (unsafe { MonoClass::Store_Cell(this, &mut cell, (((x) + (xpos)) + (1)), y) });
                    cell.Character = ((*CharData_1_get_mut())
                        [(thick) as usize]
                        .BottomEdge as c_char);
                    (unsafe {
                        MonoClass::Store_Cell(
                            this,
                            &mut cell,
                            (((x) + (xpos)) + (1)),
                            (((y) + (h)) - (1)),
                        )
                    });
                }
                xpos.postfix_inc();
            }
        }
        {
            let mut ypos: i32 = 0;
            'loop_: while ((ypos) < ((h) - (2))) {
                'for_body: {
                    cell.Character = ((*CharData_1_get_mut())
                        [(thick) as usize]
                        .LeftEdge as c_char);
                    (unsafe { MonoClass::Store_Cell(this, &mut cell, x, (((y) + (ypos)) + (1))) });
                    cell.Character = ((*CharData_1_get_mut())
                        [(thick) as usize]
                        .RightEdge as c_char);
                    (unsafe {
                        MonoClass::Store_Cell(
                            this,
                            &mut cell,
                            (((x) + (w)) - (1)),
                            (((y) + (ypos)) + (1)),
                        )
                    });
                }
                ypos.postfix_inc();
            }
        }
        if ((w) > (1)) && ((h) > (1)) {
            cell.Character = ((*CharData_1_get_mut())
                [(thick) as usize]
                .UpperLeft as c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, x, y) });
            cell.Character = ((*CharData_1_get_mut())
                [(thick) as usize]
                .UpperRight as c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, (((x) + (w)) - (1)), y) });
            cell.Character = ((*CharData_1_get_mut())
                [(thick) as usize]
                .BottomRight as c_char);
            (unsafe {
                MonoClass::Store_Cell(this, &mut cell, (((x) + (w)) - (1)), (((y) + (h)) - (1)))
            });
            cell.Character = ((*CharData_1_get_mut())
                [(thick) as usize]
                .BottomLeft as c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, x, (((y) + (h)) - (1))) });
        }
        (*this).Attrib = oldattrib;
    }
pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        x = y;
        y = x;
    }
pub unsafe fn Clear(this: *mut Self) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if !((*Enabled_3_get_mut()) != 0) {
            return;
        }
        (unsafe { MonoClass::Set_Cursor(this, 0, 0) });
        cell.Attribute = (*this).Attrib;
        cell.Character = (' ' as c_char);
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (MonoClass_MonoClassPortEnums_LINES as i32)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__2: while ((x) < (MonoClass_MonoClassPortEnums_COLUMNS as i32)) {
                            'for_body_2: {
                                (unsafe { MonoClass::Store_Cell(this, &mut cell, x, y) });
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
    }
pub unsafe fn Scroll(this: *mut Self, mut lines: i32) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!((*Enabled_3_get_mut()) != 0)) || ((lines) <= (0))
        {
            return;
        }
        {
            let mut __tmp_0 = {
                ((((*MonoSegment_0_get_mut()) as usize)
                    + ((unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }) as usize))
                    as *mut c_void)
            };
            let mut __tmp_1 = {
                ((((*MonoSegment_0_get_mut()) as usize)
                    + ((unsafe { MonoClass::Offset((this).cast_const(), 0, lines) }) as usize))
                    as *mut c_void)
                    .cast_const()
            };
            let mut __tmp_2 = {
                ((((MonoClass_MonoClassPortEnums_LINES as i32) - (lines))
                    * (MonoClass_MonoClassPortEnums_COLUMNS as i32)) as usize)
                    .wrapping_mul((::std::mem::size_of::<MonoClass_CellType>() as usize))
            };
            if __tmp_2 != 0 {
                ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        (*this).Y.postfix_dec();
        cell.Attribute = (*this).Attrib;
        cell.Character = (' ' as c_char);
        {
            let mut l: i32 = ((MonoClass_MonoClassPortEnums_LINES as i32) - (lines));
            'loop_: while ((l) < (MonoClass_MonoClassPortEnums_LINES as i32)) {
                'for_body: {
                    {
                        let mut index: i32 = 0;
                        'loop__3: while ((index) < (MonoClass_MonoClassPortEnums_COLUMNS as i32)) {
                            'for_body_3: {
                                (unsafe { MonoClass::Store_Cell(this, &mut cell, index, l) });
                            }
                            index.postfix_inc();
                        }
                    }
                }
                l.postfix_inc();
            }
        }
    }
pub unsafe fn Printf_13(this: *mut Self, mut text: *const c_char, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        if !((*Enabled_3_get_mut()) != 0) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), text, va) });
        buffer[((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe { MonoClass::Print_11(this, (buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Print_11(this: *mut Self, mut ptr: *const c_char) {
        let mut startcol: c_char = (*this).X;
        let mut text: *const c_char = std::ptr::null();
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!(!(ptr).is_null()))
            || (!((*Enabled_3_get_mut()) != 0))
        {
            return;
        }
        text = ptr;
        cell.Attribute = (*this).Attrib;
        'loop_: while ((*text) != 0) {
            'switch: {
                match { ((*text) as i32) } {
                    __v if __v == (('\r' as c_char) as i32) => {
                        (*this).X = startcol;
                        (*this).Y.postfix_inc();
                        (unsafe {
                            let _lines: i32 = (((*this).Y as i32)
                                - ((MonoClass_MonoClassPortEnums_LINES as i32) - (1)));
                            MonoClass::Scroll(this, _lines)
                        });
                        break 'switch;
                    }
                    __v if __v == (('\n' as c_char) as i32) => {
                        (*this).X = (0 as c_char);
                        (*this).Y.postfix_inc();
                        (unsafe {
                            let _lines: i32 = (((*this).Y as i32)
                                - ((MonoClass_MonoClassPortEnums_LINES as i32) - (1)));
                            MonoClass::Scroll(this, _lines)
                        });
                        break 'switch;
                    }
                    _ => {
                        cell.Character = (*text);
                        (unsafe {
                            let _x: i32 = ((*this).X as i32);
                            let _y: i32 = ((*this).Y as i32);
                            MonoClass::Store_Cell(this, &mut cell, _x, _y)
                        });
                        (*this).X.postfix_inc();
                        if (((*this).X as i32) >= (MonoClass_MonoClassPortEnums_COLUMNS as i32)) {
                            (*this).X = (0 as c_char);
                            (*this).Y.postfix_inc();
                            if (((*this).Y as i32)
                                > ((MonoClass_MonoClassPortEnums_LINES as i32) - (1)))
                            {
                                (unsafe {
                                    let _lines: i32 = (((*this).Y as i32)
                                        - ((MonoClass_MonoClassPortEnums_LINES as i32) - (1)));
                                    MonoClass::Scroll(this, _lines)
                                });
                            }
                        }
                        break 'switch;
                    }
                }
            };
            text.postfix_inc();
        }
        (unsafe {
            let _x: i32 = ((*this).X as i32);
            let _y: i32 = ((*this).Y as i32);
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
pub unsafe fn Text_Print_15(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut attrib: c_char,
    ) {
        let mut oldx: c_char = (*this).X;
        let mut oldy: c_char = (*this).Y;
        let mut oldattrib: c_char = (*this).Attrib;
        (*this).X = (x as c_char);
        (*this).Y = (y as c_char);
        (*this).Attrib = attrib;
        (unsafe { MonoClass::Print_11(this, text) });
        (*this).Attrib = oldattrib;
        (unsafe { MonoClass::Set_Cursor(this, (oldx as i32), (oldy as i32)) });
    }
pub unsafe fn View(this: *mut Self) {
        let mut displace: *mut MonoClass = std::ptr::null_mut();
        if ((unsafe { MonoClass::Get_Current() }) == (this)) {
            return;
        }
        displace = (unsafe { MonoClass::Get_Current() });
        if !(displace).is_null() {
            let mut temp: [c_char; 4000] = [(0 as c_char); 4000];
            {
                let mut __tmp_5 =
                    { ((&mut temp[(0) as usize] as *mut c_char) as *mut c_void) };
                let mut __tmp_6 = {
                    (*MonoSegment_0_get_mut()).cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy(
                        __tmp_6,
                        __tmp_5,
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                __tmp_5
            };
            {
                let mut __tmp_7 = {
                    ((((*MonoSegment_0_get_mut()) as usize)
                        + ((unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }) as usize))
                        as *mut c_void)
                        .cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy(
                        __tmp_7,
                        (*MonoSegment_0_get_mut()),
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                (*MonoSegment_0_get_mut())
            };
            {
                let mut __tmp_8 = {
                    ((((*MonoSegment_0_get_mut()) as usize)
                        + ((unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }) as usize))
                        as *mut c_void)
                };
                let mut __tmp_9 =
                    { ((&mut temp[(0) as usize] as *mut c_char) as *const c_void) };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy(
                        __tmp_9,
                        __tmp_8,
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                __tmp_8
            };
            (*displace).Page = (*this).Page;
        } else {
            {
                let mut __tmp_10 = {
                    ((((*MonoSegment_0_get_mut()) as usize)
                        + ((unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }) as usize))
                        as *mut c_void)
                        .cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy(
                        __tmp_10,
                        (*MonoSegment_0_get_mut()),
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                (*MonoSegment_0_get_mut())
            };
        }
        (*PageUsage_2_get_mut())[((*this).Page) as usize] =
            displace;
        (*PageUsage_2_get_mut())[(0) as usize] = this;
        (*this).Page = (0 as c_char);
        (unsafe {
            let _x: i32 = ((*this).X as i32);
            let _y: i32 = ((*this).Y as i32);
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Enabled_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Enabled_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Enabled_3_SyncCell<T> {}
unsafe impl<T> Send for Enabled_3_SyncCell<T> {}

unsafe fn __static_init_Enabled_3() -> Enabled_3_SyncCell<i32> {
    Enabled_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Enabled_3: std::sync::OnceLock<Enabled_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Enabled_3_get() -> &'static i32 {
    &Enabled_3.get_or_init(|| unsafe { __static_init_Enabled_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Enabled_3_get_mut() -> &'static mut i32 {
    let cell = Enabled_3.get_or_init(|| unsafe { __static_init_Enabled_3() });
    &mut (*(cell as *const Enabled_3_SyncCell<i32> as *mut Enabled_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PageUsage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for PageUsage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PageUsage_2_SyncCell<T> {}
unsafe impl<T> Send for PageUsage_2_SyncCell<T> {}

unsafe fn __static_init_PageUsage_2() -> PageUsage_2_SyncCell<[*mut MonoClass; 16]> {
    PageUsage_2_SyncCell(unsafe {
        [
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static PageUsage_2: std::sync::OnceLock<PageUsage_2_SyncCell<[*mut MonoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_2_get() -> &'static [*mut MonoClass; 16] {
    &PageUsage_2.get_or_init(|| unsafe { __static_init_PageUsage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_2_get_mut() -> &'static mut [*mut MonoClass; 16] {
    let cell = PageUsage_2.get_or_init(|| unsafe { __static_init_PageUsage_2() });
    &mut (*(cell as *const PageUsage_2_SyncCell<[*mut MonoClass; 16]> as *mut PageUsage_2_SyncCell<[*mut MonoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoSegment_0_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoSegment_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoSegment_0_SyncCell<T> {}
unsafe impl<T> Send for MonoSegment_0_SyncCell<T> {}

unsafe fn __static_init_MonoSegment_0() -> MonoSegment_0_SyncCell<*mut c_void> {
    MonoSegment_0_SyncCell(unsafe {  (unsafe { crate::monoc_segment() })
    })
}

/// The static, initialised exactly once.
pub static MonoSegment_0: std::sync::OnceLock<MonoSegment_0_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoSegment_0_get() -> &'static *mut c_void {
    &MonoSegment_0.get_or_init(|| unsafe { __static_init_MonoSegment_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoSegment_0_get_mut() -> &'static mut *mut c_void {
    let cell = MonoSegment_0.get_or_init(|| unsafe { __static_init_MonoSegment_0() });
    &mut (*(cell as *const MonoSegment_0_SyncCell<*mut c_void> as *mut MonoSegment_0_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CharData_1_SyncCell<T>(T);
impl<T> std::ops::Deref for CharData_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CharData_1_SyncCell<T> {}
unsafe impl<T> Send for CharData_1_SyncCell<T> {}

unsafe fn __static_init_CharData_1() -> CharData_1_SyncCell<[MonoClass_BoxDataType; 4]> {
    CharData_1_SyncCell(unsafe {
        [
            MonoClass_BoxDataType {
                UpperLeft: 218_u8,
                TopEdge: 196_u8,
                UpperRight: 191_u8,
                RightEdge: 179_u8,
                BottomRight: 217_u8,
                BottomEdge: 196_u8,
                BottomLeft: 192_u8,
                LeftEdge: 179_u8,
            },
            MonoClass_BoxDataType {
                UpperLeft: 213_u8,
                TopEdge: 205_u8,
                UpperRight: 184_u8,
                RightEdge: 179_u8,
                BottomRight: 190_u8,
                BottomEdge: 205_u8,
                BottomLeft: 212_u8,
                LeftEdge: 179_u8,
            },
            MonoClass_BoxDataType {
                UpperLeft: 214_u8,
                TopEdge: 196_u8,
                UpperRight: 183_u8,
                RightEdge: 186_u8,
                BottomRight: 189_u8,
                BottomEdge: 196_u8,
                BottomLeft: 211_u8,
                LeftEdge: 186_u8,
            },
            MonoClass_BoxDataType {
                UpperLeft: 201_u8,
                TopEdge: 205_u8,
                UpperRight: 187_u8,
                RightEdge: 186_u8,
                BottomRight: 188_u8,
                BottomEdge: 205_u8,
                BottomLeft: 200_u8,
                LeftEdge: 186_u8,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static CharData_1: std::sync::OnceLock<CharData_1_SyncCell<[MonoClass_BoxDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CharData_1_get() -> &'static [MonoClass_BoxDataType; 4] {
    &CharData_1.get_or_init(|| unsafe { __static_init_CharData_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CharData_1_get_mut() -> &'static mut [MonoClass_BoxDataType; 4] {
    let cell = CharData_1.get_or_init(|| unsafe { __static_init_CharData_1() });
    &mut (*(cell as *const CharData_1_SyncCell<[MonoClass_BoxDataType; 4]> as *mut CharData_1_SyncCell<[MonoClass_BoxDataType; 4]>)).0
}

pub unsafe fn Mono_Set_Cursor_6(mut x: i32, mut y: i32) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), x, y) });
    }
}
pub unsafe fn Mono_Printf_7(mut string: *const c_char, __args: Box<[VaArg]>) -> i32 {
    let mut va: *const VaArg = ::std::ptr::null();
    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
    buffer[(0) as usize] = ('\0' as c_char);
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        va = __args.as_ptr();
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), string, va) });
        (unsafe { MonoClass::Print_11(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
pub unsafe fn Mono_Clear_Screen_8() {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Clear(&raw mut (*mono)) });
    }
}
pub unsafe fn Mono_Text_Print_9(
    mut text: *const c_void,
    mut x: i32,
    mut y: i32,
    mut attrib: i32,
) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe {
            MonoClass::Text_Print_15(
                &raw mut (*mono),
                (text as *const c_char),
                x,
                y,
                (attrib as c_char),
            )
        });
    }
}
pub unsafe fn Mono_Draw_Rect_10(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut attrib: i32,
    mut thick: i32,
) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe {
            MonoClass::Draw_Box(
                &raw mut (*mono),
                x,
                y,
                w,
                h,
                (attrib as c_char),
                ((thick) as MonoClass_BoxStyleType),
            )
        });
    }
}
pub unsafe fn Mono_Print_11(mut text: *const c_void) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Print_11(&raw mut (*mono), (text as *const c_char)) });
    }
}
pub unsafe fn Mono_X_12() -> i32 {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        return (((unsafe { MonoClass::Get_X(&raw const (*(mono).cast_const())) }) as i16) as i32);
    }
    return (0);
}
pub unsafe fn Mono_Y_13() -> i32 {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);

                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        return (((unsafe { MonoClass::Get_X(&raw const (*(mono).cast_const())) }) as i16) as i32);
    }
    return (0);
}
pub unsafe fn Mono_Put_Char_14(mut _a0: c_char, mut _a1: i32) {}
pub unsafe fn Mono_Scroll_15(mut _a0: i32) {}
pub unsafe fn Mono_View_Page_16(mut _a0: i32) {}
pub unsafe fn __cpp2rust_init_globals() {
    *Enabled_3_get();
    *PageUsage_2_get();
    *MonoSegment_0_get();
    *CharData_1_get();
}
