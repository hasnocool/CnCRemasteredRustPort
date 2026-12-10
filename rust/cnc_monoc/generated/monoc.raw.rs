extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
struct MonoClass_CellType {
    pub Character: u8,
    pub Attribute: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct MonoClass {
    X: i32,
    Y: i32,
    Attrib: MonoClass_MonoAttribute,
    Page: i32,
    SubX: i32,
    SubY: i32,
    SubW: i32,
    SubH: i32,
}
impl MonoClass {
    pub unsafe fn Enable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2)) = true;
    }
    pub unsafe fn Disable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2)) = false;
    }
    pub unsafe fn Is_Enabled() -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2));
    }
    pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))[(0) as usize];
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
        return ((unsafe { MonoStub_Page_3(page) }) as *mut MonoClass_MonoPageType);
    }
    unsafe fn Page_Ptr(this: *const Self) -> *mut MonoClass_MonoPageType {
        return (unsafe {
            let _page: i32 = (*this).Page;
            MonoClass::Raw_Ptr(this, _page)
        });
    }
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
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
                if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))
                    [(index) as usize])
                    .is_null())
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))
                        [(index) as usize] = this;
                    (*this).Page = ((index as libc::c_char) as i32);
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        if ((index) == (MonoClass_MonoClassPageEnums_MAX_MONO_PAGES as i32)) {
            {
                let __p = this;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
static mut Enabled_2: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut PageUsage_1: std::cell::LazyCell<[*mut MonoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
static mut CharData_0: std::cell::LazyCell<[MonoClass_BoxDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
impl DestructibleUnsafe for MonoClass {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))[((*this).Page) as usize] =
            std::ptr::null_mut();
    }
}
impl MonoClass {
    pub unsafe fn Pan(this: *mut Self, mut cols: i32) {
        if ((cols) == (0)) {
            return;
        }
        if ((cols.abs()) >= ((*this).SubW)) {
            (unsafe { MonoClass::Clear(this) });
            return;
        }
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Character = ((' ' as libc::c_char) as u8);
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
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_1 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [(((*this).SubX) + (cols)) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_2 = {
                                (::std::mem::size_of::<MonoClass_CellType>() as usize)
                                    .wrapping_mul(((((*this).SubW) - (cols)) as usize))
                            };
                            if __tmp_2 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                            }
                            __tmp_0
                        };
                        {
                            let mut cc: i32 = ((((*this).SubX) + ((*this).SubW)) - (cols));
                            'loop_: while ((cc) < (((*this).SubX) + ((*this).SubW))) {
                                'for_body: {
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
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_4 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [(index) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_5 = {
                                (::std::mem::size_of::<MonoClass_CellType>() as usize)
                                    .wrapping_mul(((((*this).SubW) + (cols)) as usize))
                            };
                            if __tmp_5 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                            }
                            __tmp_3
                        };
                        {
                            let mut cc: i32 = (*this).SubX;
                            'loop_: while ((cc) < (((*this).SubX) - (cols))) {
                                'for_body: {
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
}
impl MonoClass {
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
}
impl MonoClass {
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
        if ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2))) || (!(w != 0)))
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
                    cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                        [(thick) as usize]
                        .TopEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                        [(((x) + (xpos)) + (1)) as usize] = cell;
                    cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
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
                    cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                        [(thick) as usize]
                        .LeftEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((y) + (ypos)) + (1)) as usize][(x) as usize] = cell;
                    cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                        [(thick) as usize]
                        .RightEdge;
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((y) + (ypos)) + (1)) as usize][(((x) + (w)) - (1)) as usize] = cell;
                }
                ypos.postfix_inc();
            }
        }
        if ((w) > (1)) && ((h) > (1)) {
            cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                [(thick) as usize]
                .UpperLeft;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                [(x) as usize] = cell;
            cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                [(thick) as usize]
                .UpperRight;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data[(y) as usize]
                [(((x) + (w)) - (1)) as usize] = cell;
            cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                [(thick) as usize]
                .BottomRight;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                [(((y) + (h)) - (1)) as usize][(((x) + (w)) - (1)) as usize] = cell;
            cell.Character = (*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_0))
                [(thick) as usize]
                .BottomLeft;
            (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                [(((y) + (h)) - (1)) as usize][(x) as usize] = cell;
        }
        (*this).Attrib = oldattrib;
    }
}
impl MonoClass {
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
}
impl MonoClass {
    pub unsafe fn Clear(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2)) {
            return;
        }
        (unsafe { MonoClass::Set_Cursor(this, 0, 0) });
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Attribute = ((*this).Attrib as u8);
        cell.Character = ((' ' as libc::c_char) as u8);
        {
            let mut rows: i32 = 0;
            'loop_: while ((rows) < ((*this).SubH)) {
                'for_body: {
                    {
                        let mut cols: i32 = 0;
                        'loop_: while ((cols) < ((*this).SubW)) {
                            'for_body: {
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
}
impl MonoClass {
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
                        'loop_: while ((cols) < ((x) + (w))) {
                            'for_body: {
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
}
impl MonoClass {
    pub unsafe fn Scroll(this: *mut Self, mut lines: i32) {
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2))) || ((lines) <= (0)) {
            return;
        }
        if ((lines.abs()) >= ((*this).SubH)) {
            (unsafe { MonoClass::Clear(this) });
            return;
        }
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        cell.Attribute = ((*this).Attrib as u8);
        cell.Character = ((' ' as libc::c_char) as u8);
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
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_7 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((((*this).SubY) + (row)) + (1)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_8 = {
                                ((*this).SubW as usize).wrapping_mul(
                                    (::std::mem::size_of::<MonoClass_CellType>() as usize),
                                )
                            };
                            if __tmp_8 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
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
                            'loop_: while ((cc) < ((*this).SubW)) {
                                'for_body: {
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
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_10 = {
                                ((&mut (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                                    [((((*this).SubY) + (row)) - (1)) as usize]
                                    [((*this).SubX) as usize]
                                    as *mut MonoClass_CellType)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_11 = {
                                ((*this).SubW as usize).wrapping_mul(
                                    (::std::mem::size_of::<MonoClass_CellType>() as usize),
                                )
                            };
                            if __tmp_11 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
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
                            'loop_: while ((cc) < ((*this).SubW)) {
                                'for_body: {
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
}
impl MonoClass {
    pub unsafe fn Printf_15(this: *mut Self, mut text: *const libc::c_char, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2)) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { vsprintf_4(buffer.as_mut_ptr(), text, va) });
        buffer[((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (unsafe { MonoClass::Print_13(this, (buffer.as_mut_ptr()).cast_const()) });
    }
}
impl MonoClass {
    pub unsafe fn Printf_16(this: *mut Self, mut text: i32, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2)) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { vsprintf_4(buffer.as_mut_ptr(), (unsafe { Text_String_5(text) }), va) });
        buffer[((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (unsafe { MonoClass::Print_13(this, (buffer.as_mut_ptr()).cast_const()) });
    }
}
impl MonoClass {
    pub unsafe fn Print_13(this: *mut Self, mut ptr: *const libc::c_char) {
        let mut startcol: i32 = (*this).X;
        let mut text: *const libc::c_char = std::ptr::null();
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!(!(ptr).is_null())) || (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_2))) {
            return;
        }
        text = ptr;
        cell.Attribute = ((*this).Attrib as u8);
        'loop_: while ((*text) != 0) {
            cell.Character = ((*text) as u8);
            switch!(match (cell.Character as i32) {
                __v if __v == (('\r' as libc::c_char) as i32) => {
                    if (((*this).Y) == (((*this).SubH) - (1))) {
                        (unsafe { MonoClass::Scroll(this, 1) });
                    }
                    (unsafe {
                        let _y: i32 = (((*this).Y) + (1));
                        MonoClass::Set_Cursor(this, startcol, _y)
                    });
                    break;
                }
                __v if __v == (('\t' as libc::c_char) as i32) => {
                    cell.Character = ((' ' as libc::c_char) as u8);
                }
                _ => {
                    (*(unsafe { MonoClass::Page_Ptr((this).cast_const()) })).Data
                        [(((*this).SubY) + ((*this).Y)) as usize]
                        [(((*this).SubX) + ((*this).X)) as usize] = cell;
                    if (((*this).X) < (((*this).SubW) - (1))) {
                        (unsafe {
                            let _x: i32 = (((*this).X) + (1));
                            let _y: i32 = (*this).Y;
                            MonoClass::Set_Cursor(this, _x, _y)
                        });
                        break;
                    }
                }
                __v if __v == (('\n' as libc::c_char) as i32) => {
                    if (((*this).Y) == (((*this).SubH) - (1))) {
                        (unsafe { MonoClass::Scroll(this, 1) });
                    }
                    (unsafe {
                        let _y: i32 = (((*this).Y) + (1));
                        MonoClass::Set_Cursor(this, 0, _y)
                    });
                    break;
                }
            });
            text.postfix_inc();
        }
    }
}
impl MonoClass {
    pub unsafe fn Text_Print_17(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut attrib: MonoClass_MonoAttribute,
    ) {
        let mut oldx: i32 = (*this).X;
        let mut oldy: i32 = (*this).Y;
        let mut oldattrib: MonoClass_MonoAttribute = (*this).Attrib;
        (*this).X = ((x as libc::c_char) as i32);
        (*this).Y = ((y as libc::c_char) as i32);
        (*this).Attrib = attrib;
        (unsafe { MonoClass::Print_13(this, text) });
        (*this).Attrib = oldattrib;
        (unsafe { MonoClass::Set_Cursor(this, oldx, oldy) });
    }
}
impl MonoClass {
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
            (*this).X = ((x as libc::c_char) as i32);
            (*this).Y = ((y as libc::c_char) as i32);
            (*this).Attrib = attrib;
            (unsafe { MonoClass::Print_13(this, (unsafe { Text_String_5(text) })) });
            (*this).Attrib = oldattrib;
            (unsafe { MonoClass::Set_Cursor(this, oldx, oldy) });
        }
    }
}
impl MonoClass {
    pub unsafe fn Print_14(this: *mut Self, mut text: i32) {
        (unsafe { MonoClass::Print_13(this, (unsafe { Text_String_5(text) })) });
    }
}
impl CopyAssignableUnsafe for MonoClass {
    unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {
        {
            let mut __tmp_12 =
                { ((unsafe { MonoClass::Page_Ptr((this).cast_const()) }) as *mut ::libc::c_void) };
            let mut __tmp_13 =
                { ((unsafe { MonoClass::Page_Ptr(&raw const (*src)) }) as *const ::libc::c_void) };
            if ::std::mem::size_of::<MonoClass_MonoPageType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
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
                            'loop_: while ((col) < (MonoClass_MonoClassPageEnums_COLUMNS as i32)) {
                                'for_body: {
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
                    ((unsafe { MonoClass::Raw_Ptr((this).cast_const(), 0) }) as *mut ::libc::c_void)
                };
                let mut __tmp_15 = {
                    ((unsafe { MonoClass::Page_Ptr((this).cast_const()) }) as *const ::libc::c_void)
                };
                if ::std::mem::size_of::<MonoClass_MonoPageType>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_15,
                        __tmp_14,
                        ::std::mem::size_of::<MonoClass_MonoPageType>(),
                    )
                }
                __tmp_14
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))[((*this).Page) as usize] =
            displace;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_1))[(0) as usize] = this;
        (*this).Page = 0;
        (unsafe {
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
}
pub unsafe fn Mono_Set_Cursor_6(mut x: i32, mut y: i32) {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), x, y) });
    }
}
pub unsafe fn Mono_Printf_7(mut string: *const libc::c_char, __args: Box<[VaArg]>) -> i32 {
    let mut va: *const VaArg = ::std::ptr::null();
    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    buffer[(0) as usize] = ('\0' as libc::c_char);
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        va = __args.as_ptr();
        (unsafe { vsprintf_4(buffer.as_mut_ptr(), string, va) });
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
pub unsafe fn Mono_Clear_Screen_8() {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Clear(&raw mut (*mono)) });
    }
}
pub unsafe fn Mono_Text_Print_9(
    mut text: *const ::libc::c_void,
    mut x: i32,
    mut y: i32,
    mut attrib: i32,
) {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe {
            MonoClass::Text_Print_17(
                &raw mut (*mono),
                (text as *const libc::c_char),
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
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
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
pub unsafe fn Mono_Print_11(mut text: *const ::libc::c_void) {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (text as *const libc::c_char)) });
    }
}
pub unsafe fn Mono_X_12() -> i32 {
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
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
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        return (((unsafe { MonoClass::Get_X(&raw const (*(mono).cast_const())) }) as i16) as i32);
    }
    return (0);
}
pub unsafe fn Mono_Put_Char_14(mut _a0: libc::c_char, mut _a1: i32) {}
pub unsafe fn Mono_Scroll_15(mut _a0: i32) {}
pub unsafe fn Mono_View_Page_16(mut _a0: i32) {}
pub unsafe fn Mono_Printf_17(mut string: i32, __args: Box<[VaArg]>) -> i32 {
    let mut va: *const VaArg = ::std::ptr::null();
    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    buffer[(0) as usize] = ('\0' as libc::c_char);
    if (unsafe { MonoClass::Is_Enabled() }) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        va = __args.as_ptr();
        (unsafe { vsprintf_4(buffer.as_mut_ptr(), (unsafe { Text_String_5(string) }), va) });
        (unsafe { MonoClass::Print_13(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
impl CopyConstructibleUnsafe for MonoClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("MonoClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Enabled_2);
    std::cell::LazyCell::force(&*&raw const PageUsage_1);
    std::cell::LazyCell::force(&*&raw const CharData_0);
}
