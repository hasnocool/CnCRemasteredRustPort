use std::ffi::{c_char, c_void};
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_COLUMNS: MonoClass_MonoClassPageEnums = 80;
pub const MonoClass_MonoClassPageEnums_LINES: MonoClass_MonoClassPageEnums = 25;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
pub type MonoClass_MonoAttribute = u32;
pub const MonoClass_MonoAttribute_INVISIBLE: MonoClass_MonoAttribute = 0;
pub const MonoClass_MonoAttribute_UNDERLINE: MonoClass_MonoAttribute = 1;
pub const MonoClass_MonoAttribute_BLINKING: MonoClass_MonoAttribute = 144;
pub const MonoClass_MonoAttribute_NORMAL: MonoClass_MonoAttribute = 2;
pub const MonoClass_MonoAttribute_INVERSE: MonoClass_MonoAttribute = 112;
pub type MonoClass_BoxStyleType = u32;
pub const MonoClass_BoxStyleType_SINGLE: MonoClass_BoxStyleType = 0;
pub const MonoClass_BoxStyleType_DOUBLE_HORZ: MonoClass_BoxStyleType = 1;
pub const MonoClass_BoxStyleType_DOUBLE_VERT: MonoClass_BoxStyleType = 2;
pub const MonoClass_BoxStyleType_DOUBLE: MonoClass_BoxStyleType = 3;
pub const MonoClass_BoxStyleType_COUNT: MonoClass_BoxStyleType = 4;
pub type MonoClass_MonoClassPortEnums = u32;
pub const MonoClass_MonoClassPortEnums_CONTROL_PORT: MonoClass_MonoClassPortEnums = 948;
pub const MonoClass_MonoClassPortEnums_DATA_PORT: MonoClass_MonoClassPortEnums = 949;
pub const MonoClass_MonoClassPortEnums_SIZE_OF_PAGE: MonoClass_MonoClassPortEnums = 4000;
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
    pub Character: u8,
    pub Attribute: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MonoClass_MonoPageType {
    pub Data: [[MonoClass_CellType; 80]; 25],
}
impl Default for MonoClass_MonoPageType {
    fn default() -> Self {
        unsafe {
            MonoClass_MonoPageType {
                Data: [[<MonoClass_CellType>::default(); 80]; 25],
            }
        }
    }
}
#[repr(C)]

pub struct MonoClass {
    pub X: i32,
    pub Y: i32,
    pub Attrib: MonoClass_MonoAttribute,
    pub Page: i32,
    pub SubX: i32,
    pub SubY: i32,
    pub SubW: i32,
    pub SubH: i32,
}
impl MonoClass {
    /// `MONOC.CPP`'s default constructor, body verbatim from the
    /// raw translation (the normaliser drops it with cpp2rust's
    /// runtime trait), including the shipped `delete this` when
    /// every page is taken.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Attrib).write(MonoClass_MonoAttribute_NORMAL);
        (&raw mut (*this).Page).write(0);
        (&raw mut (*this).SubX).write(0);
        (&raw mut (*this).SubY).write(0);
        (&raw mut (*this).SubW).write((MonoClass_MonoClassPageEnums_COLUMNS as i32));
        (&raw mut (*this).SubH).write((MonoClass_MonoClassPageEnums_LINES as i32));
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index) < (MonoClass_MonoClassPageEnums_MAX_MONO_PAGES as i32)) {
            'for_body: {
                if !(!((*PageUsage_1_get_mut())
                    [(index) as usize])
                    .is_null())
                {
                    (*PageUsage_1_get_mut())
                        [(index) as usize] = this;
                    (*this).Page = ((index as c_char) as i32);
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
        (*PageUsage_1_get_mut())[((*this).Page) as usize] =
            std::ptr::null_mut();
    }
    /// `MONOC.CPP`'s `operator=`, body verbatim from the raw
    /// translation.
    pub unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {
        {
            let mut __tmp_12 =
                { ((unsafe { MonoClass::Page_Ptr((this).cast_const()) }) as *mut c_void) };
            let mut __tmp_13 =
                { ((unsafe { MonoClass::Page_Ptr(&raw const (*src)) }) as *const c_void) };
            if ::std::mem::size_of::<MonoClass_MonoPageType>() != 0 {
                ::std::ptr::copy(
                    __tmp_13,
                    __tmp_12,
                    ::std::mem::size_of::<MonoClass_MonoPageType>(),
                )
            }
            __tmp_12
        };
        (unsafe {
            let _x: i32 = (*src).X;
            let _y: i32 = (*src).Y;
            MonoClass::Set_Cursor(this, _x, _y)
        });
        return &mut (*this);
    }
}
impl MonoClass {
pub unsafe fn Enable() {
        (*Enabled_2_get_mut()) = true;
    }
pub unsafe fn Disable() {
        (*Enabled_2_get_mut()) = false;
    }
pub unsafe fn Is_Enabled() -> bool {
        return (*Enabled_2_get_mut());
    }
pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*PageUsage_1_get_mut())[(0) as usize];
    }
pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: MonoClass_MonoAttribute) {
        (*this).Attrib = attrib;
    }
pub unsafe fn Get_X(this: *const Self) -> i32 {
        return (*this).X;
    }
pub unsafe fn Get_Y(this: *const Self) -> i32 {
        return (*this).Y;
    }
pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return ((*this).SubW);
    }
pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return ((*this).SubH);
    }
unsafe fn Raw_Ptr(this: *const Self, mut page: i32) -> *mut MonoClass_MonoPageType {
        return ((unsafe { crate::monoc_page(page) }) as *mut MonoClass_MonoPageType);
    }
unsafe fn Page_Ptr(this: *const Self) -> *mut MonoClass_MonoPageType {
        return (unsafe {
            let _page: i32 = (*this).Page;
            MonoClass::Raw_Ptr(this, _page)
        });
    }
pub unsafe fn Pan(this: *mut Self, mut cols: i32) {
        if ((cols) == (0)) {
            return;
        }
        if ((cols.abs()) >= ((*this).SubW)) {
            (unsafe { MonoClass::Clear(this) });
            return;
        }
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Character = ((' ' as c_char) as u8);
        cell.Attribute = ((*this).Attrib as u8);
        if ((cols) > (0)) {
            {
                let mut index: i32 = (*this).SubY;
                'loop_: while ((index) < (((*this).SubY) + ((*this).SubH))) {
                    'for_body: {
                        {
                            let mut __tmp_0 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *mut c_void)
                            };
                            let mut __tmp_1 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [(((*this).SubX) + (cols)) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const c_void)
                            };
                            let mut __tmp_2 = {
                                (::std::mem::size_of::<MonoClass_CellType>() as usize)
                                    .wrapping_mul(((((*this).SubW) - (cols)) as usize))
                            };
                            if __tmp_2 != 0 {
                                ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
                            }
                            __tmp_0
                        };
                        {
                            let mut cc: i32 = ((((*this).SubX) + ((*this).SubW)) - (cols));
                            'loop__2: while ((cc) < (((*this).SubX) + ((*this).SubW))) {
                                'for_body_2: {
                                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                        [(index) as usize][(cc) as usize] = cell;
                                }
                                cc.postfix_inc();
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        } else {
            {
                let mut index: i32 = (*this).SubY;
                'loop_: while ((index) < (((*this).SubY) + ((*this).SubH))) {
                    'for_body: {
                        {
                            let mut __tmp_3 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [(((*this).SubX) - (cols)) as usize]
                                    as *mut MonoClass_CellType)
                                    as *mut c_void)
                            };
                            let mut __tmp_4 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const c_void)
                            };
                            let mut __tmp_5 = {
                                (::std::mem::size_of::<MonoClass_CellType>() as usize)
                                    .wrapping_mul(((((*this).SubW) + (cols)) as usize))
                            };
                            if __tmp_5 != 0 {
                                ::std::ptr::copy(__tmp_4, __tmp_3, __tmp_5)
                            }
                            __tmp_3
                        };
                        {
                            let mut cc: i32 = (*this).SubX;
                            'loop__3: while ((cc) < (((*this).SubX) - (cols))) {
                                'for_body_3: {
                                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                        [(index) as usize][(cc) as usize] = cell;
                                }
                                cc.postfix_inc();
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        (unsafe {
            let _x: i32 = (((*this).X) - (cols));
            let _y: i32 = (*this).Y;
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
pub unsafe fn Sub_Window(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
        (*this).X += (*this).SubX;
        (*this).Y += (*this).SubY;
        x = (if ((x) < ((MonoClass_MonoClassPageEnums_COLUMNS as i32) - (1))) {
            (x)
        } else {
            ((MonoClass_MonoClassPageEnums_COLUMNS as i32) - (1))
        });
        x = (if ((x) > (0)) { (x) } else { (0) });
        y = (if ((y) < ((MonoClass_MonoClassPageEnums_LINES as i32) - (1))) {
            (y)
        } else {
            ((MonoClass_MonoClassPageEnums_LINES as i32) - (1))
        });
        y = (if ((y) > (0)) { (y) } else { (0) });
        if ((w) == (-1_i32)) {
            w = ((MonoClass_MonoClassPageEnums_COLUMNS as i32) - (x));
        }
        if ((h) == (-1_i32)) {
            h = ((MonoClass_MonoClassPageEnums_LINES as i32) - (y));
        }
        (*this).SubX = x;
        (*this).SubY = y;
        (*this).SubW = w;
        (*this).SubH = h;
        let mut xx: i32 = (*this).X;
        let mut yy: i32 = (*this).Y;
        xx = (if ((xx) < ((((*this).SubX) + ((*this).SubW)) - (1))) {
            (xx)
        } else {
            ((((*this).SubX) + ((*this).SubW)) - (1))
        });
        xx = (if ((xx) > ((*this).SubX)) {
            (xx)
        } else {
            ((*this).SubX)
        });
        yy = (if ((yy) < ((((*this).SubY) + ((*this).SubH)) - (1))) {
            (yy)
        } else {
            ((((*this).SubY) + ((*this).SubH)) - (1))
        });
        yy = (if ((yy) > ((*this).SubY)) {
            (yy)
        } else {
            ((*this).SubY)
        });
        (unsafe {
            let _x: i32 = ((xx) - ((*this).SubX));
            let _y: i32 = ((yy) - ((*this).SubY));
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
pub unsafe fn Draw_Box(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut attrib: MonoClass_MonoAttribute,
        mut thick: MonoClass_BoxStyleType,
    ) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        let mut oldattrib: MonoClass_MonoAttribute = (*this).Attrib;
        if ((!(*Enabled_2_get_mut())) || (!(w != 0)))
            || (!(h != 0))
        {
            return;
        }
        x = (if ((x) < ((*this).SubW)) {
            (x)
        } else {
            ((*this).SubW)
        });
        x = (if ((x) > (0)) { (x) } else { (0) });
        y = (if ((y) < ((*this).SubH)) {
            (y)
        } else {
            ((*this).SubH)
        });
        y = (if ((y) > (0)) { (y) } else { (0) });
        w = (if ((w) < (((*this).SubW) - (x))) {
            (w)
        } else {
            (((*this).SubW) - (x))
        });
        w = (if ((w) > (1)) { (w) } else { (1) });
        h = (if ((h) < (((*this).SubH) - (y))) {
            (h)
        } else {
            (((*this).SubH) - (y))
        });
        h = (if ((h) > (1)) { (h) } else { (1) });
        x += (*this).SubX;
        y += (*this).SubY;
        cell.Attribute = (attrib as u8);
        {
            let mut xpos: i32 = 0;
            'loop_: while ((xpos) < ((w) - (2))) {
                'for_body: {
                    cell.Character = (*CharData_0_get_mut())
                        [(thick) as usize]
                        .TopEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                        [(((x) + (xpos)) + (1)) as usize] = cell;
                    cell.Character = (*CharData_0_get_mut())
                        [(thick) as usize]
                        .BottomEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((y) + (h)) - (1)) as usize][(((x) + (xpos)) + (1)) as usize] = cell;
                }
                xpos.postfix_inc();
            }
        }
        {
            let mut ypos: i32 = 0;
            'loop_: while ((ypos) < ((h) - (2))) {
                'for_body: {
                    cell.Character = (*CharData_0_get_mut())
                        [(thick) as usize]
                        .LeftEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((y) + (ypos)) + (1)) as usize][(x) as usize] = cell;
                    cell.Character = (*CharData_0_get_mut())
                        [(thick) as usize]
                        .RightEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((y) + (ypos)) + (1)) as usize][(((x) + (w)) - (1)) as usize] = cell;
                }
                ypos.postfix_inc();
            }
        }
        if ((w) > (1)) && ((h) > (1)) {
            cell.Character = (*CharData_0_get_mut())
                [(thick) as usize]
                .UpperLeft;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                [(x) as usize] = cell;
            cell.Character = (*CharData_0_get_mut())
                [(thick) as usize]
                .UpperRight;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                [(((x) + (w)) - (1)) as usize] = cell;
            cell.Character = (*CharData_0_get_mut())
                [(thick) as usize]
                .BottomRight;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                [(((y) + (h)) - (1)) as usize][(((x) + (w)) - (1)) as usize] = cell;
            cell.Character = (*CharData_0_get_mut())
                [(thick) as usize]
                .BottomLeft;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                [(((y) + (h)) - (1)) as usize][(x) as usize] = cell;
        }
        (*this).Attrib = oldattrib;
    }
pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        x = (if ((x) < ((*this).SubW)) {
            (x)
        } else {
            ((*this).SubW)
        });
        x = (if ((x) > (0)) { (x) } else { (0) });
        y = (if ((y) < ((*this).SubH)) {
            (y)
        } else {
            ((*this).SubH)
        });
        y = (if ((y) > (0)) { (y) } else { (0) });
        (*this).X = x;
        (*this).Y = y;
    }
pub unsafe fn Clear(this: *mut Self) {
        if !(*Enabled_2_get_mut()) {
            return;
        }
        (unsafe { MonoClass::Set_Cursor(this, 0, 0) });
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Attribute = ((*this).Attrib as u8);
        cell.Character = ((' ' as c_char) as u8);
        {
            let mut rows: i32 = 0;
            'loop_: while ((rows) < ((*this).SubH)) {
                'for_body: {
                    {
                        let mut cols: i32 = 0;
                        'loop__4: while ((cols) < ((*this).SubW)) {
                            'for_body_4: {
                                (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((rows) + ((*this).SubX)) as usize]
                                    [((cols) + ((*this).SubY)) as usize] = cell;
                            }
                            cols.postfix_inc();
                        }
                    }
                }
                rows.postfix_inc();
            }
        }
    }
pub unsafe fn Fill_Attrib(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut attrib: MonoClass_MonoAttribute,
    ) {
        if (((((!(w != 0)) || (!(h != 0))) || ((x) >= ((*this).SubW))) || ((h) >= ((*this).SubH)))
            || (((x) + (w)) > ((*this).SubW)))
            || (((y) + (h)) > ((*this).SubH))
        {
            return;
        }
        {
            let mut rows: i32 = y;
            'loop_: while ((rows) < ((y) + (h))) {
                'for_body: {
                    {
                        let mut cols: i32 = x;
                        'loop__5: while ((cols) < ((x) + (w))) {
                            'for_body_5: {
                                (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((rows) + ((*this).SubY)) as usize]
                                    [((cols) + ((*this).SubX)) as usize]
                                    .Attribute = (attrib as u8);
                            }
                            cols.postfix_inc();
                        }
                    }
                }
                rows.postfix_inc();
            }
        }
    }
pub unsafe fn Scroll(this: *mut Self, mut lines: i32) {
        if (!(*Enabled_2_get_mut())) || ((lines) <= (0)) {
            return;
        }
        if ((lines.abs()) >= ((*this).SubH)) {
            (unsafe { MonoClass::Clear(this) });
            return;
        }
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Attribute = ((*this).Attrib as u8);
        cell.Character = ((' ' as c_char) as u8);
        if ((lines) > (0)) {
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (((*this).SubH) - (lines))) {
                    'for_body: {
                        {
                            let mut __tmp_6 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(((*this).SubY) + (row)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *mut c_void)
                            };
                            let mut __tmp_7 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((((*this).SubY) + (row)) + (1)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const c_void)
                            };
                            let mut __tmp_8 = {
                                ((*this).SubW as usize).wrapping_mul(
                                    (::std::mem::size_of::<MonoClass_CellType>() as usize),
                                )
                            };
                            if __tmp_8 != 0 {
                                ::std::ptr::copy(__tmp_7, __tmp_6, __tmp_8)
                            }
                            __tmp_6
                        };
                    }
                    row.postfix_inc();
                }
            }
            {
                let mut frow: i32 = (((*this).SubH) - (lines));
                'loop_: while ((frow) < ((*this).SubH)) {
                    'for_body: {
                        {
                            let mut cc: i32 = 0;
                            'loop__6: while ((cc) < ((*this).SubW)) {
                                'for_body_6: {
                                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                        [(((*this).SubY) + (frow)) as usize]
                                        [(((*this).SubX) + (cc)) as usize] = cell;
                                }
                                cc.postfix_inc();
                            }
                        }
                    }
                    frow.postfix_inc();
                }
            }
        } else {
            {
                let mut row: i32 = (((*this).SubH) - (1));
                'loop_: while ((row) >= (-lines)) {
                    'for_body: {
                        {
                            let mut __tmp_9 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(((*this).SubY) + (row)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *mut c_void)
                            };
                            let mut __tmp_10 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((((*this).SubY) + (row)) - (1)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const c_void)
                            };
                            let mut __tmp_11 = {
                                ((*this).SubW as usize).wrapping_mul(
                                    (::std::mem::size_of::<MonoClass_CellType>() as usize),
                                )
                            };
                            if __tmp_11 != 0 {
                                ::std::ptr::copy(__tmp_10, __tmp_9, __tmp_11)
                            }
                            __tmp_9
                        };
                    }
                    row.postfix_dec();
                }
            }
            {
                let mut frow: i32 = 0;
                'loop_: while ((frow) < (-lines)) {
                    'for_body: {
                        {
                            let mut cc: i32 = 0;
                            'loop__7: while ((cc) < ((*this).SubW)) {
                                'for_body_7: {
                                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                        [(((*this).SubY) + (frow)) as usize]
                                        [(((*this).SubX) + (cc)) as usize] = cell;
                                }
                                cc.postfix_inc();
                            }
                        }
                    }
                    frow.postfix_inc();
                }
            }
        }
        (unsafe {
            let _x: i32 = (*this).X;
            let _y: i32 = (((*this).Y) - (lines));
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
pub unsafe fn Printf_15(this: *mut Self, mut text: *const c_char, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        if !(*Enabled_2_get_mut()) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), text, va) });
        buffer[((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe { MonoClass::Print_13(this, (buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Printf_16(this: *mut Self, mut text: i32, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        if !(*Enabled_2_get_mut()) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), (unsafe { crate::monoc_text_string(text) }), va) });
        buffer[((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe { MonoClass::Print_13(this, (buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Print_13(this: *mut Self, mut ptr: *const c_char) {
        let mut startcol: i32 = (*this).X;
        let mut text: *const c_char = std::ptr::null();
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!(!(ptr).is_null())) || (!(*Enabled_2_get_mut())) {
            return;
        }
        text = ptr;
        cell.Attribute = ((*this).Attrib as u8);
        'loop_: while ((*text) != 0) {
            cell.Character = ((*text) as u8);
            if cell.Character == ('\r' as c_char) as u8 {
                if (((*this).Y) == (((*this).SubH) - (1))) {
                    (unsafe { MonoClass::Scroll(this, 1) });
                }
                (unsafe {
                    let _y: i32 = (((*this).Y) + (1));
                    MonoClass::Set_Cursor(this, startcol, _y)
                });
            } else if cell.Character == ('\n' as c_char) as u8 {
                if (((*this).Y) == (((*this).SubH) - (1))) {
                    (unsafe { MonoClass::Scroll(this, 1) });
                }
                (unsafe {
                    let _y: i32 = (((*this).Y) + (1));
                    MonoClass::Set_Cursor(this, 0, _y)
                });
            } else {
                if cell.Character == ('\t' as c_char) as u8 {
                    cell.Character = ((' ' as c_char) as u8);
                }
                (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                    [(((*this).SubY) + ((*this).Y)) as usize]
                    [(((*this).SubX) + ((*this).X)) as usize] = cell;
                if (((*this).X) < (((*this).SubW) - (1))) {
                    (unsafe {
                        let _x: i32 = (((*this).X) + (1));
                        let _y: i32 = (*this).Y;
                        MonoClass::Set_Cursor(this, _x, _y)
                    });
                } else {
                    if (((*this).Y) == (((*this).SubH) - (1))) {
                        (unsafe { MonoClass::Scroll(this, 1) });
                    }
                    (unsafe {
                        let _y: i32 = (((*this).Y) + (1));
                        MonoClass::Set_Cursor(this, 0, _y)
                    });
                }
            }
            text.postfix_inc();
        }
    }
pub unsafe fn Text_Print_17(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut attrib: MonoClass_MonoAttribute,
    ) {
        let mut oldx: i32 = (*this).X;
        let mut oldy: i32 = (*this).Y;
        let mut oldattrib: MonoClass_MonoAttribute = (*this).Attrib;
        (*this).X = ((x as c_char) as i32);
        (*this).Y = ((y as c_char) as i32);
        (*this).Attrib = attrib;
        (unsafe { MonoClass::Print_13(this, text) });
        (*this).Attrib = oldattrib;
        (unsafe { MonoClass::Set_Cursor(this, oldx, oldy) });
    }
pub unsafe fn Text_Print_18(
        this: *mut Self,
        mut text: i32,
        mut x: i32,
        mut y: i32,
        mut attrib: MonoClass_MonoAttribute,
    ) {
        let mut oldx: i32 = (*this).X;
        let mut oldy: i32 = (*this).Y;
        let mut oldattrib: MonoClass_MonoAttribute = (*this).Attrib;
        if ((text) != (0)) {
            (*this).X = ((x as c_char) as i32);
            (*this).Y = ((y as c_char) as i32);
            (*this).Attrib = attrib;
            (unsafe { MonoClass::Print_13(this, (unsafe { crate::monoc_text_string(text) })) });
            (*this).Attrib = oldattrib;
            (unsafe { MonoClass::Set_Cursor(this, oldx, oldy) });
        }
    }
pub unsafe fn Print_14(this: *mut Self, mut text: i32) {
        (unsafe { MonoClass::Print_13(this, (unsafe { crate::monoc_text_string(text) })) });
    }
pub unsafe fn View(this: *mut Self) {
        if ((unsafe { MonoClass::Get_Current() }) == (this)) {
            return;
        }
        let mut displace: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(displace).is_null() {
            {
                let mut line: i32 = 0;
                'loop_: while ((line) < (MonoClass_MonoClassPageEnums_LINES as i32)) {
                    'for_body: {
                        {
                            let mut col: i32 = 0;
                            'loop__8: while ((col) < (MonoClass_MonoClassPageEnums_COLUMNS as i32)) {
                                'for_body_8: {
                                    let mut temp: MonoClass_CellType =
                                        (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) }))
                                            .Data[(line) as usize]
                                            [(col) as usize];
                                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                        [(line) as usize][(col) as usize] =
                                        (*(unsafe { MonoClass::Raw_Ptr((this).cast_const(), 0) }))
                                            .Data[(line) as usize]
                                            [(col) as usize];
                                    (*(unsafe { MonoClass::Raw_Ptr((this).cast_const(), 0) }))
                                        .Data[(line) as usize]
                                        [(col) as usize] = temp;
                                }
                                col.postfix_inc();
                            }
                        }
                    }
                    line.postfix_inc();
                }
            }
            (*displace).Page = (*this).Page;
        } else {
            {
                let mut __tmp_14 = {
                    ((unsafe { MonoClass::Raw_Ptr((this).cast_const(), 0) }) as *mut c_void)
                };
                let mut __tmp_15 = {
                    ((unsafe { MonoClass::Page_Ptr((this).cast_const()) }) as *const c_void)
                };
                if ::std::mem::size_of::<MonoClass_MonoPageType>() != 0 {
                    ::std::ptr::copy(
                        __tmp_15,
                        __tmp_14,
                        ::std::mem::size_of::<MonoClass_MonoPageType>(),
                    )
                }
                __tmp_14
            };
        }
        (*PageUsage_1_get_mut())[((*this).Page) as usize] =
            displace;
        (*PageUsage_1_get_mut())[(0) as usize] = this;
        (*this).Page = 0;
        (unsafe {
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Enabled_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Enabled_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Enabled_2_SyncCell<T> {}
unsafe impl<T> Send for Enabled_2_SyncCell<T> {}

unsafe fn __static_init_Enabled_2() -> Enabled_2_SyncCell<bool> {
    Enabled_2_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Enabled_2: std::sync::OnceLock<Enabled_2_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Enabled_2_get() -> &'static bool {
    &Enabled_2.get_or_init(|| unsafe { __static_init_Enabled_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Enabled_2_get_mut() -> &'static mut bool {
    let cell = Enabled_2.get_or_init(|| unsafe { __static_init_Enabled_2() });
    &mut (*(cell as *const Enabled_2_SyncCell<bool> as *mut Enabled_2_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PageUsage_1_SyncCell<T>(T);
impl<T> std::ops::Deref for PageUsage_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PageUsage_1_SyncCell<T> {}
unsafe impl<T> Send for PageUsage_1_SyncCell<T> {}

unsafe fn __static_init_PageUsage_1() -> PageUsage_1_SyncCell<[*mut MonoClass; 16]> {
    PageUsage_1_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static PageUsage_1: std::sync::OnceLock<PageUsage_1_SyncCell<[*mut MonoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_1_get() -> &'static [*mut MonoClass; 16] {
    &PageUsage_1.get_or_init(|| unsafe { __static_init_PageUsage_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_1_get_mut() -> &'static mut [*mut MonoClass; 16] {
    let cell = PageUsage_1.get_or_init(|| unsafe { __static_init_PageUsage_1() });
    &mut (*(cell as *const PageUsage_1_SyncCell<[*mut MonoClass; 16]> as *mut PageUsage_1_SyncCell<[*mut MonoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CharData_0_SyncCell<T>(T);
impl<T> std::ops::Deref for CharData_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CharData_0_SyncCell<T> {}
unsafe impl<T> Send for CharData_0_SyncCell<T> {}

unsafe fn __static_init_CharData_0() -> CharData_0_SyncCell<[MonoClass_BoxDataType; 4]> {
    CharData_0_SyncCell(unsafe { 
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
pub static CharData_0: std::sync::OnceLock<CharData_0_SyncCell<[MonoClass_BoxDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CharData_0_get() -> &'static [MonoClass_BoxDataType; 4] {
    &CharData_0.get_or_init(|| unsafe { __static_init_CharData_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CharData_0_get_mut() -> &'static mut [MonoClass_BoxDataType; 4] {
    let cell = CharData_0.get_or_init(|| unsafe { __static_init_CharData_0() });
    &mut (*(cell as *const CharData_0_SyncCell<[MonoClass_BoxDataType; 4]> as *mut CharData_0_SyncCell<[MonoClass_BoxDataType; 4]>)).0
}

pub unsafe fn Mono_Set_Cursor_6(mut x: i32, mut y: i32) {
    if (unsafe { MonoClass::Is_Enabled() }) {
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
    if (unsafe { MonoClass::Is_Enabled() }) {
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
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
pub unsafe fn Mono_Clear_Screen_8() {
    if (unsafe { MonoClass::Is_Enabled() }) {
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
    if (unsafe { MonoClass::Is_Enabled() }) {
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
            MonoClass::Text_Print_17(
                &raw mut (*mono),
                (text as *const c_char),
                x,
                y,
                ((attrib) as MonoClass_MonoAttribute),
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
    if (unsafe { MonoClass::Is_Enabled() }) {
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
                ((attrib) as MonoClass_MonoAttribute),
                ((thick) as MonoClass_BoxStyleType),
            )
        });
    }
}
pub unsafe fn Mono_Print_11(mut text: *const c_void) {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(std::mem::zeroed()));
                MonoClass::construct(__p);
                
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (text as *const c_char)) });
    }
}
pub unsafe fn Mono_X_12() -> i32 {
    if (unsafe { MonoClass::Is_Enabled() }) {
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
    if (unsafe { MonoClass::Is_Enabled() }) {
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
pub unsafe fn Mono_Printf_17(mut string: i32, __args: Box<[VaArg]>) -> i32 {
    let mut va: *const VaArg = ::std::ptr::null();
    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
    buffer[(0) as usize] = ('\0' as c_char);
    if (unsafe { MonoClass::Is_Enabled() }) {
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
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), (unsafe { crate::monoc_text_string(string) }), va) });
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    *Enabled_2_get();
    *PageUsage_1_get();
    *CharData_0_get();
}
