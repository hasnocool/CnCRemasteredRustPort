extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
    pub Character: libc::c_char,
    pub Attribute: libc::c_char,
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
    X: libc::c_char,
    Y: libc::c_char,
    Attrib: libc::c_char,
    Page: libc::c_char,
}
impl MonoClass {
    pub unsafe fn Enable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) = 1;
    }
    pub unsafe fn Disable() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) = 0;
    }
    pub unsafe fn Is_Enabled() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3));
    }
    pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))[(0) as usize];
    }
    pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: libc::c_char) {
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
        (*((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
            + (unsafe { MonoClass::Offset((this).cast_const(), x, y) }))
            as *mut MonoClass_CellType)) = (*cell);
    }
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write((0 as libc::c_char));
        (&raw mut (*this).Y).write((0 as libc::c_char));
        (&raw mut (*this).Attrib).write((0 as libc::c_char));
        (&raw mut (*this).Page).write((0 as libc::c_char));
        let mut index: i32 = 0_i32;
        (*this).Attrib = (MonoClass_MonoClassPortEnums_DEFAULT_ATTRIBUTE as libc::c_char);
        (*this).X = {
            (*this).Y = (0 as libc::c_char);
            (*this).Y
        };
        index = 0;
        'loop_: while ((index) < (MonoClass_MonoClassPageEnums_MAX_MONO_PAGES as i32)) {
            'for_body: {
                if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))
                    [(index) as usize])
                    .is_null())
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))
                        [(index) as usize] = this;
                    (*this).Page = (index as libc::c_char);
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
static mut Enabled_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut PageUsage_2: std::cell::LazyCell<[*mut MonoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut MonoSegment_0: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (unsafe { MonoStub_Page_4(0) }) });
static mut CharData_1: std::cell::LazyCell<[MonoClass_BoxDataType; 4]> =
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))[((*this).Page) as usize] =
            std::ptr::null_mut();
    }
}
impl MonoClass {
    pub unsafe fn Draw_Box(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut attrib: libc::c_char,
        mut thick: MonoClass_BoxStyleType,
    ) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        let mut oldattrib: libc::c_char = (*this).Attrib;
        if ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) != 0)) || (!(w != 0)))
            || (!(h != 0))
        {
            return;
        }
        cell.Attribute = attrib;
        {
            let mut xpos: i32 = 0;
            'loop_: while ((xpos) < ((w) - (2))) {
                'for_body: {
                    cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                        [(thick) as usize]
                        .TopEdge as libc::c_char);
                    (unsafe { MonoClass::Store_Cell(this, &mut cell, (((x) + (xpos)) + (1)), y) });
                    cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                        [(thick) as usize]
                        .BottomEdge as libc::c_char);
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
                    cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                        [(thick) as usize]
                        .LeftEdge as libc::c_char);
                    (unsafe { MonoClass::Store_Cell(this, &mut cell, x, (((y) + (ypos)) + (1))) });
                    cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                        [(thick) as usize]
                        .RightEdge as libc::c_char);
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
            cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                [(thick) as usize]
                .UpperLeft as libc::c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, x, y) });
            cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                [(thick) as usize]
                .UpperRight as libc::c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, (((x) + (w)) - (1)), y) });
            cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                [(thick) as usize]
                .BottomRight as libc::c_char);
            (unsafe {
                MonoClass::Store_Cell(this, &mut cell, (((x) + (w)) - (1)), (((y) + (h)) - (1)))
            });
            cell.Character = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CharData_1))
                [(thick) as usize]
                .BottomLeft as libc::c_char);
            (unsafe { MonoClass::Store_Cell(this, &mut cell, x, (((y) + (h)) - (1))) });
        }
        (*this).Attrib = oldattrib;
    }
}
impl MonoClass {
    pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        x = y;
        y = x;
    }
}
impl MonoClass {
    pub unsafe fn Clear(this: *mut Self) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) != 0) {
            return;
        }
        (unsafe { MonoClass::Set_Cursor(this, 0, 0) });
        cell.Attribute = (*this).Attrib;
        cell.Character = (' ' as libc::c_char);
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (MonoClass_MonoClassPortEnums_LINES as i32)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (MonoClass_MonoClassPortEnums_COLUMNS as i32)) {
                            'for_body: {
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
}
impl MonoClass {
    unsafe fn Scroll(this: *mut Self, mut lines: i32) {
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) != 0)) || ((lines) <= (0))
        {
            return;
        }
        {
            let mut __tmp_0 = {
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                    + (unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }))
                    as *mut ::libc::c_void)
            };
            let mut __tmp_1 = {
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                    + (unsafe { MonoClass::Offset((this).cast_const(), 0, lines) }))
                    as *mut ::libc::c_void)
                    .cast_const()
            };
            let mut __tmp_2 = {
                ((((MonoClass_MonoClassPortEnums_LINES as i32) - (lines))
                    * (MonoClass_MonoClassPortEnums_COLUMNS as i32)) as usize)
                    .wrapping_mul((::std::mem::size_of::<MonoClass_CellType>() as usize))
            };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        (*this).Y.postfix_dec();
        cell.Attribute = (*this).Attrib;
        cell.Character = (' ' as libc::c_char);
        {
            let mut l: i32 = ((MonoClass_MonoClassPortEnums_LINES as i32) - (lines));
            'loop_: while ((l) < (MonoClass_MonoClassPortEnums_LINES as i32)) {
                'for_body: {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index) < (MonoClass_MonoClassPortEnums_COLUMNS as i32)) {
                            'for_body: {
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
}
impl MonoClass {
    pub unsafe fn Printf_13(this: *mut Self, mut text: *const libc::c_char, __args: Box<[VaArg]>) {
        let mut va: *const VaArg = ::std::ptr::null();
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) != 0) {
            return;
        }
        va = __args.as_ptr();
        (unsafe { vsprintf_5(buffer.as_mut_ptr(), text, va) });
        buffer[((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (unsafe { MonoClass::Print_11(this, (buffer.as_mut_ptr()).cast_const()) });
    }
}
impl MonoClass {
    pub unsafe fn Print_11(this: *mut Self, mut ptr: *const libc::c_char) {
        let mut startcol: libc::c_char = (*this).X;
        let mut text: *const libc::c_char = std::ptr::null();
        let mut cell: MonoClass_CellType = <MonoClass_CellType>::default();
        if (!(!(ptr).is_null()))
            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Enabled_3)) != 0))
        {
            return;
        }
        text = ptr;
        cell.Attribute = (*this).Attrib;
        'loop_: while ((*text) != 0) {
            'switch: {
                match { ((*text) as i32) } {
                    __v if __v == (('\r' as libc::c_char) as i32) => {
                        (*this).X = startcol;
                        (*this).Y.postfix_inc();
                        (unsafe {
                            let _lines: i32 = (((*this).Y as i32)
                                - ((MonoClass_MonoClassPortEnums_LINES as i32) - (1)));
                            MonoClass::Scroll(this, _lines)
                        });
                        break 'switch;
                    }
                    __v if __v == (('\n' as libc::c_char) as i32) => {
                        (*this).X = (0 as libc::c_char);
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
                            (*this).X = (0 as libc::c_char);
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
}
impl MonoClass {
    pub unsafe fn Text_Print_15(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut attrib: libc::c_char,
    ) {
        let mut oldx: libc::c_char = (*this).X;
        let mut oldy: libc::c_char = (*this).Y;
        let mut oldattrib: libc::c_char = (*this).Attrib;
        (*this).X = (x as libc::c_char);
        (*this).Y = (y as libc::c_char);
        (*this).Attrib = attrib;
        (unsafe { MonoClass::Print_11(this, text) });
        (*this).Attrib = oldattrib;
        (unsafe { MonoClass::Set_Cursor(this, (oldx as i32), (oldy as i32)) });
    }
}
impl CopyAssignableUnsafe for MonoClass {
    unsafe fn copy_assign(this: *mut Self, src: *const MonoClass) -> *mut MonoClass {
        {
            let mut __tmp_3 = {
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                    + (unsafe { MonoClass::Offset(&raw const (*src), 0, 0) }))
                    as *mut ::libc::c_void)
            };
            let mut __tmp_4 = {
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                    + (unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }))
                    as *mut ::libc::c_void)
                    .cast_const()
            };
            if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                ::std::ptr::copy_nonoverlapping(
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
    pub unsafe fn View(this: *mut Self) {
        let mut displace: *mut MonoClass = std::ptr::null_mut();
        if ((unsafe { MonoClass::Get_Current() }) == (this)) {
            return;
        }
        displace = (unsafe { MonoClass::Get_Current() });
        if !(displace).is_null() {
            let mut temp: [libc::c_char; 4000] = [(0 as libc::c_char); 4000];
            {
                let mut __tmp_5 =
                    { ((&mut temp[(0) as usize] as *mut libc::c_char) as *mut ::libc::c_void) };
                let mut __tmp_6 = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)).cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_6,
                        __tmp_5,
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                __tmp_5
            };
            {
                let mut __tmp_7 = {
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                        + (unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }))
                        as *mut ::libc::c_void)
                        .cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_7,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)),
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0))
            };
            {
                let mut __tmp_8 = {
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                        + (unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }))
                        as *mut ::libc::c_void)
                };
                let mut __tmp_9 =
                    { ((&mut temp[(0) as usize] as *mut libc::c_char) as *const ::libc::c_void) };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy_nonoverlapping(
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
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)) as i32)
                        + (unsafe { MonoClass::Offset((this).cast_const(), 0, 0) }))
                        as *mut ::libc::c_void)
                        .cast_const()
                };
                if (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize) != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_10,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0)),
                        (MonoClass_MonoClassPortEnums_SIZE_OF_PAGE as usize),
                    )
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MonoSegment_0))
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))[((*this).Page) as usize] =
            displace;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PageUsage_2))[(0) as usize] = this;
        (*this).Page = (0 as libc::c_char);
        (unsafe {
            let _x: i32 = ((*this).X as i32);
            let _y: i32 = ((*this).Y as i32);
            MonoClass::Set_Cursor(this, _x, _y)
        });
    }
}
pub unsafe fn Mono_Set_Cursor_6(mut x: i32, mut y: i32) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
        (unsafe { vsprintf_5(buffer.as_mut_ptr(), string, va) });
        (unsafe { MonoClass::Print_11(&raw mut (*mono), (buffer.as_mut_ptr()).cast_const()) });
    }
    return (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i16) as i32);
}
pub unsafe fn Mono_Clear_Screen_8() {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
            MonoClass::Text_Print_15(
                &raw mut (*mono),
                (text as *const libc::c_char),
                x,
                y,
                (attrib as libc::c_char),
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
                (attrib as libc::c_char),
                ((thick) as MonoClass_BoxStyleType),
            )
        });
    }
}
pub unsafe fn Mono_Print_11(mut text: *const ::libc::c_void) {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
        let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
        if !(!(mono).is_null()) {
            mono = {
                let __p: *mut MonoClass = Box::leak(Box::new(<MonoClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { MonoClass::View(&raw mut (*mono)) });
        }
        (unsafe { MonoClass::Print_11(&raw mut (*mono), (text as *const libc::c_char)) });
    }
}
pub unsafe fn Mono_X_12() -> i32 {
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
    if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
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
impl CopyConstructibleUnsafe for MonoClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("MonoClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Enabled_3);
    std::cell::LazyCell::force(&*&raw const PageUsage_2);
    std::cell::LazyCell::force(&*&raw const MonoSegment_0);
    std::cell::LazyCell::force(&*&raw const CharData_1);
}
