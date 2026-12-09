extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn To_ASCII(mut key: i32) -> i32 {
        return (((key) & (255)) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerClass {
    pub Value: i32,
}
impl TimerClass {
    pub unsafe fn Time(this: *const Self) -> i32 {
        return ((*this).Value);
    }
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
    }
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = <TimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct GadgetClass {
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
    }
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return ((*this).Next);
    }
    pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return ((*this).Prev);
    }
    pub unsafe fn Head_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
    pub unsafe fn Tail_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = (*link).Next;
        }
        return &mut (*link);
    }
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        let mut ptr: *mut GadgetClass = (unsafe { GadgetClass::Tail_Of_List(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { GadgetClass::Head_Of_List(this) }));
    }
    pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        let mut head: *mut GadgetClass = (unsafe { GadgetClass::Head_Of_List(this) });
        let mut tail: *mut GadgetClass = (unsafe { GadgetClass::Tail_Of_List(this) });
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (*this).Next;
        }
        if !((*this).Next).is_null() {
            (*(*this).Next).Prev = (*this).Prev;
        }
        (*this).Prev = std::ptr::null_mut();
        (*this).Next = std::ptr::null_mut();
        if ((head) == (this)) {
            if ((tail) == (this)) {
                return std::ptr::null_mut();
            }
            return (unsafe { GadgetClass::Head_Of_List(&raw mut (*tail)) });
        }
        return (head);
    }
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !(gadget).is_null() {
            (unsafe { cnc_draw_one_1(gadget, if forced { 1 } else { 0 }) });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TextLabelClass {
    pub UserData: u32,
    pub Style: u16,
    pub Text: *mut libc::c_char,
    pub Color: i32,
    pub PixWidth: i32,
    pub Segments: libc::c_char,
    pub CRC: u16,
}
impl TextLabelClass {}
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
pub struct CNC_Msg_Record {
    pub PrintCalls: i32,
    pub PrintKind: i32,
    pub PrintX: u32,
    pub PrintY: u32,
    pub PrintFore: u32,
    pub PrintBack: u32,
    pub PrintFlag: u16,
    pub PrintWidth: u32,
    pub PrintText: [libc::c_char; 128],
    pub StringWidthCalls: i32,
    pub HideCalls: i32,
    pub ShowCalls: i32,
}
impl Default for CNC_Msg_Record {
    fn default() -> Self {
        unsafe {
            CNC_Msg_Record {
                PrintCalls: 0_i32,
                PrintKind: 0_i32,
                PrintX: 0_u32,
                PrintY: 0_u32,
                PrintFore: 0_u32,
                PrintBack: 0_u32,
                PrintFlag: 0_u16,
                PrintWidth: 0_u32,
                PrintText: [(0 as libc::c_char); 128],
                StringWidthCalls: 0_i32,
                HideCalls: 0_i32,
                ShowCalls: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct MessageListClass {
    MessageList: *mut TextLabelClass,
    MessageX: i32,
    MessageY: i32,
    MaxMessages: i32,
    MaxChars: i32,
    Height: i32,
    EditLabel: *mut TextLabelClass,
    EditBuf: *mut libc::c_char,
    EditCurPos: i32,
    EditInitPos: i32,
    Width: i32,
}
impl DefaultConstructibleUnsafe for MessageListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MessageList).write(std::ptr::null_mut());
        (&raw mut (*this).MessageX).write(0_i32);
        (&raw mut (*this).MessageY).write(0_i32);
        (&raw mut (*this).MaxMessages).write(0_i32);
        (&raw mut (*this).MaxChars).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).EditLabel).write(std::ptr::null_mut());
        (&raw mut (*this).EditBuf).write(std::ptr::null_mut());
        (&raw mut (*this).EditCurPos).write(0_i32);
        (&raw mut (*this).EditInitPos).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = 0;
        (*this).MessageY = 0;
        (*this).MaxMessages = 0;
        (*this).MaxChars = 0;
        (*this).Height = 0;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf = std::ptr::null_mut();
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        i = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))[(i) as usize] =
                    (1 as libc::c_char);
            }
            i.postfix_inc();
        }
    }
}
static mut MessageBuffers_2: std::cell::LazyCell<[[libc::c_char; 114]; 10]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 114]; 10] });
static mut BufferAvail_3: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 10] });
impl DestructibleUnsafe for MessageListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { MessageListClass::Init(this, 0, 0, 0, 0, 0) });
    }
}
impl MessageListClass {
    pub unsafe fn Init(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut max_msg: i32,
        mut maxchars: i32,
        mut height: i32,
    ) {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        txtlabel = (*this).MessageList;
        'loop_: while !(txtlabel).is_null() {
            (*this).MessageList =
                ((unsafe { GadgetClass::Remove(&raw mut (*txtlabel)) }) as *mut TextLabelClass);
            {
                let __p = txtlabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            txtlabel = (*this).MessageList;
        }
        i = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))[(i) as usize] =
                    (1 as libc::c_char);
            }
            i.postfix_inc();
        }
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = x;
        (*this).MessageY = y;
        (*this).MaxMessages = max_msg;
        if (((*this).MaxMessages) > (10)) {
            (*this).MaxMessages = 10;
        }
        (*this).MaxChars = maxchars;
        if (((*this).MaxChars) > ((28) * (3))) {
            (*this).MaxChars = ((28) * (3));
        }
        (*this).Height = height;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf = std::ptr::null_mut();
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
    }
}
impl MessageListClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut txt: *mut libc::c_char,
        mut color: i32,
        mut style: u16,
        mut timeout: i32,
        mut magic_number: u16,
        mut crc: u16,
    ) -> *mut TextLabelClass {
        let mut num_msg: i32 = 0_i32;
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        let mut position: i32 = 0_i32;
        let mut raw_string: *mut libc::c_char = std::ptr::null_mut();
        let mut current_string: *mut libc::c_char = std::ptr::null_mut();
        let mut s1: *mut libc::c_char = std::ptr::null_mut();
        let mut s2: *mut libc::c_char = std::ptr::null_mut();
        let mut same: bool = false;
        if !((*this).MessageList).is_null() {
            txtlabel = (*this).MessageList;
            'loop_: while !(txtlabel).is_null() {
                if !((*txtlabel).Segments != 0) {
                    if ((!(libc::strcmp(((*txtlabel).Text).cast_const(), (txt).cast_const()) != 0))
                        && (((*txtlabel).Color) == (color)))
                        && (((*txtlabel).Style as i32) == (style as i32))
                    {
                        return (txtlabel);
                    }
                }
                txtlabel = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
            }
        }
        if ((magic_number as i32) > (64206)) && ((magic_number as i32) < ((64206) + (3))) {
            position = ((magic_number as i32) - (64206));
            txtlabel = (*this).MessageList;
            'loop_: while !(txtlabel).is_null() {
                if ((((*txtlabel).Color) == (color))
                    && (((*txtlabel).Style as i32) == (style as i32)))
                    && (((*txtlabel).CRC as i32) == (crc as i32))
                {
                    same = true;
                    s1 = (unsafe { strchr_4((*txtlabel).Text, ((':' as libc::c_char) as i32)) });
                    s2 = (unsafe { strchr_4(txt, ((':' as libc::c_char) as i32)) });
                    if (!(s1).is_null()) && (!(s2).is_null()) {
                        (*s1) = (0 as libc::c_char);
                        (*s2) = (0 as libc::c_char);
                        same = !(libc::strcmp(((*txtlabel).Text).cast_const(), (txt).cast_const())
                            != 0);
                        (*s1) = (':' as libc::c_char);
                        (*s2) = (':' as libc::c_char);
                    }
                    if same {
                        if !((((*txtlabel).Segments as i32) & ((1) << (position))) != 0) {
                            raw_string = s2;
                            current_string = s1;
                            if (!(raw_string.postfix_inc()).is_null())
                                && (!(current_string.postfix_inc()).is_null())
                            {
                                {
                                    let mut __tmp_0 = {
                                        (current_string.offset(((position) * ((28) - (5))) as isize)
                                            as *mut ::libc::c_void)
                                    };
                                    let mut __tmp_1 = { (raw_string as *const ::libc::c_void) };
                                    if (((28) - (4)) as usize) != 0 {
                                        ::std::ptr::copy_nonoverlapping(
                                            __tmp_1,
                                            __tmp_0,
                                            (((28) - (4)) as usize),
                                        )
                                    }
                                    __tmp_0
                                };
                                (*txtlabel).Segments = (((*txtlabel).Segments as i32)
                                    | ((1) << (position)))
                                    as libc::c_char;
                                return (txtlabel);
                            }
                        } else {
                            return (txtlabel);
                        }
                    }
                }
                txtlabel = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
            }
        }
        num_msg = 0;
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                num_msg.postfix_inc();
                gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
            }
        }
        if (((*this).MaxMessages) > (0)) && (((num_msg) + (1)) > ((*this).MaxMessages)) {
            txtlabel = (*this).MessageList;
            if ((txtlabel) == ((*this).EditLabel)) {
                txtlabel = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
            }
            if (txtlabel).is_null() {
                return std::ptr::null_mut();
            }
            (*this).MessageList =
                ((unsafe { GadgetClass::Remove(&raw mut (*txtlabel)) }) as *mut TextLabelClass);
            i = 0;
            'loop_: while ((i) < (10)) {
                'for_body: {
                    if (((*txtlabel).Text)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                            [(i) as usize]
                            .as_mut_ptr()))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))
                            [(i) as usize] = (1 as libc::c_char);
                    }
                }
                i.postfix_inc();
            }
            {
                let __p = txtlabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            y = (*this).MessageY;
            if !((*this).MessageList).is_null() {
                gadg = (*this).MessageList;
                'loop_: while !(gadg).is_null() {
                    (*gadg).Y = y;
                    gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
                    y += (*this).Height;
                }
            }
        }
        x = (*this).MessageX;
        y = (*this).MessageY;
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
                y += (*this).Height;
            }
        }
        txtlabel = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct(__p, txt, x, y, color, style);
            __p
        };
        if ((timeout) == (-1_i32)) {
            (*txtlabel).UserData = 0_u32;
        } else {
            (*txtlabel).UserData = (((unsafe {
                TimerClass::Time(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)),
                )
            }) + (timeout)) as u32);
        }
        found = 0;
        (*txtlabel).Segments = (0 as libc::c_char);
        (*txtlabel).CRC = crc;
        i = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))[(i) as usize]
                    != 0)
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))[(i) as usize] =
                        (0 as libc::c_char);
                    {
                        let mut __tmp_2 = {
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                                [(i) as usize]
                                .as_mut_ptr() as *mut ::libc::c_void)
                        };
                        let byte_0 = __tmp_2 as *mut u8;
                        for offset in 0..((((28) * (3)) + (30)) as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_2
                    };
                    (unsafe {
                        strcpy_5(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                                [(i) as usize]
                                .as_mut_ptr(),
                            (txt).cast_const(),
                        )
                    });
                    if ((magic_number as i32) >= (64206))
                        && ((magic_number as i32) < ((64206) + (3)))
                    {
                        raw_string = (unsafe { strchr_4(txt, ((':' as libc::c_char) as i32)) });
                        let mut dest_str: *mut libc::c_char = (unsafe {
                            strchr_4(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                                    [(i) as usize]
                                    .as_mut_ptr(),
                                ((':' as libc::c_char) as i32),
                            )
                        });
                        if !(dest_str).is_null() {
                            dest_str.postfix_inc();
                        } else {
                            dest_str =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                                    [(i) as usize]
                                    .as_mut_ptr();
                        }
                        if !(raw_string.postfix_inc()).is_null() {
                            j = 0;
                            'loop_: while ((j) < (3)) {
                                'for_body: {
                                    if !(((magic_number as i32) - (j)) == (64206)) {
                                        {
                                            let mut __tmp_3 = {
                                                (dest_str.offset(((j) * ((28) - (4))) as isize)
                                                    as *mut ::libc::c_void)
                                            };
                                            let byte_0 = __tmp_3 as *mut u8;
                                            for offset in 0..(((28) - (4)) as usize) {
                                                *byte_0.offset(offset as isize) = 32 as u8;
                                            }
                                            __tmp_3
                                        };
                                    } else {
                                        (unsafe {
                                            strcpy_5(
                                                dest_str.offset(((j) * ((28) - (4))) as isize),
                                                (raw_string).cast_const(),
                                            )
                                        });
                                    }
                                }
                                j.postfix_inc();
                            }
                            (*(dest_str.offset(((((28) - (4)) * (3)) - (1)) as isize))) =
                                (0 as libc::c_char);
                        }
                        position = ((magic_number as i32) - (64206));
                        (*txtlabel).Segments = (((1) << (position)) as libc::c_char);
                    }
                    (*txtlabel).Text =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                            [(i) as usize]
                            .as_mut_ptr();
                    found = 1;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if !(found != 0) {
            {
                let __p = txtlabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return std::ptr::null_mut();
        }
        if !((*this).MessageList).is_null() {
            (unsafe { GadgetClass::Add_Tail(&raw mut (*txtlabel), &mut (*(*this).MessageList)) });
        } else {
            (*this).MessageList = txtlabel;
        }
        return (txtlabel);
    }
}
impl MessageListClass {
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut color: i32,
        mut style: u16,
        mut to: *mut libc::c_char,
        mut width: i32,
    ) -> *mut TextLabelClass {
        if !((*this).EditLabel).is_null() {
            return std::ptr::null_mut();
        }
        (*this).EditCurPos = {
            (*this).EditInitPos = ((libc::strlen((to).cast_const())) as i32);
            (*this).EditInitPos
        };
        (*this).EditLabel = (unsafe {
            MessageListClass::Add_Message(this, to, color, style, -1_i32, 0_u16, 0_u16)
        });
        (*this).Width = width;
        if !((*this).EditLabel).is_null() {
            (*this).EditBuf = (*(*this).EditLabel).Text;
        } else {
            (*this).EditBuf = std::ptr::null_mut();
        }
        return ((*this).EditLabel);
    }
}
impl MessageListClass {
    pub unsafe fn Get_Edit_Buf(this: *mut Self) -> *mut libc::c_char {
        if !(!((*this).EditBuf).is_null()) {
            return std::ptr::null_mut();
        }
        return ((*this).EditBuf.offset(((*this).EditInitPos) as isize));
    }
}
impl MessageListClass {
    pub unsafe fn Manage(this: *mut Self) -> i32 {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut next: *mut TextLabelClass = std::ptr::null_mut();
        let mut changed: i32 = 0;
        let mut y: i32 = 0_i32;
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        txtlabel = (*this).MessageList;
        'loop_: while !(txtlabel).is_null() {
            if (((*txtlabel).UserData) != (0_u32))
                && (((unsafe {
                    TimerClass::Time(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)),
                    )
                }) as u32)
                    > ((*txtlabel).UserData))
            {
                if ((txtlabel) == ((*this).EditLabel)) {
                    (*this).EditLabel = std::ptr::null_mut();
                    (*this).EditBuf = std::ptr::null_mut();
                }
                next = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
                (*this).MessageList =
                    ((unsafe { GadgetClass::Remove(&raw mut (*txtlabel)) }) as *mut TextLabelClass);
                i = 0;
                'loop_: while ((i) < (10)) {
                    'for_body: {
                        if (((*txtlabel).Text)
                            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBuffers_2))
                                [(i) as usize]
                                .as_mut_ptr()))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferAvail_3))
                                [(i) as usize] = (1 as libc::c_char);
                        }
                    }
                    i.postfix_inc();
                }
                {
                    let __p = txtlabel;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                changed = 1;
                txtlabel = next;
            } else {
                txtlabel = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
            }
        }
        if (changed != 0) {
            y = (*this).MessageY;
            if !((*this).MessageList).is_null() {
                gadg = (*this).MessageList;
                'loop_: while !(gadg).is_null() {
                    (*gadg).Y = y;
                    gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
                    y += (*this).Height;
                }
            }
        }
        return (changed);
    }
}
impl MessageListClass {
    pub unsafe fn Input(this: *mut Self, input: *mut i32) -> i32 {
        let mut ascii: i32 = 0_i32;
        let mut retcode: i32 = 0;
        if ((*input) == (0)) {
            return (0);
        }
        if (((*input) & (!2048)) == (4097)) || (((*input) & (!2048)) == (4098)) {
            return (0);
        }
        if !((*this).EditLabel).is_null() {
            ascii = (((unsafe { Keyboard::To_ASCII((*input)) }) & (255)) as i32);
            if ((((*input) & (4096)) != 0) && ((ascii) >= (('0' as libc::c_char) as i32)))
                && ((ascii) <= (('9' as libc::c_char) as i32))
            {
                (*input) = (((*input) & (!4096)) as i32);
            } else {
                if ((((((!(((*input) & (4096)) != 0)) && (!(((*input) & (32768)) != 0)))
                    && ((ascii) >= ((' ' as libc::c_char) as i32)))
                    && ((ascii) <= (127)))
                    || (((*input) & (255)) == ((4109) & (255))))
                    || (((*input) & (255)) == ((4104) & (255))))
                    || (((*input) & (255)) == ((4123) & (255)))
                {
                } else {
                    (*input) = 0;
                    return (0);
                }
            }
            'switch: {
                match { ascii } {
                    __v if __v == ((4123) & (255)) => {
                        (*(*this).EditLabel).UserData = 1_u32;
                        (*input) = 0;
                        break 'switch;
                    }
                    __v if __v == ((4109) & (255)) => {
                        (*(*this).EditLabel).UserData = 1_u32;
                        retcode = 3;
                        (*input) = 0;
                        break 'switch;
                    }
                    __v if __v == ((4104) & (255)) => {
                        if (((*this).EditCurPos) > ((*this).EditInitPos)) {
                            (*this).EditCurPos.postfix_dec();
                            (*(*this).EditBuf.offset(((*this).EditCurPos) as isize)) =
                                (0 as libc::c_char);
                            retcode = 2;
                        }
                        (*input) = 0;
                        break 'switch;
                    }
                    _ => {
                        if ((((*this).EditCurPos) - ((*this).EditInitPos))
                            < (((*this).MaxChars) - (1)))
                        {
                            if ((!(((*input) & (4096)) != 0))
                                && ((ascii) >= ((' ' as libc::c_char) as i32)))
                                && ((ascii) <= (127))
                            {
                                (*(*this).EditBuf.offset(((*this).EditCurPos) as isize)) =
                                    (ascii as libc::c_char);
                                (*this).EditCurPos.postfix_inc();
                                retcode = 1;
                                (unsafe {
                                    let _fore: u32 = ((*(*this).EditLabel).Color as u32);
                                    let _flag: u16 = (*(*this).EditLabel).Style;
                                    Fancy_Text_Print_6(
                                        std::ptr::null(),
                                        0_u32,
                                        0_u32,
                                        _fore,
                                        0_u32,
                                        _flag,
                                        Box::new([]),
                                    )
                                });
                                let mut width: i32 = ((unsafe {
                                    String_Pixel_Width_7(((*this).EditBuf).cast_const())
                                }) as i32);
                                if ((width) >= ((*this).Width)) {
                                    (*(*this)
                                        .EditBuf
                                        .offset(((*this).EditCurPos.postfix_dec()) as isize)) =
                                        (0 as libc::c_char);
                                    retcode = 0;
                                }
                            }
                        }
                        (*input) = 0;
                        break 'switch;
                    }
                }
            };
        }
        return (retcode);
    }
}
impl MessageListClass {
    pub unsafe fn Draw(this: *mut Self) {
        if !((*this).MessageList).is_null() {
            (unsafe { Hide_Mouse_8() });
            (unsafe { GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true) });
            (unsafe { Show_Mouse_9() });
        }
    }
}
impl MessageListClass {
    pub unsafe fn Num_Messages(this: *mut Self) -> i32 {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut num: i32 = 0_i32;
        num = 0;
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                num.postfix_inc();
                gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
            }
        }
        return (num);
    }
}
impl MessageListClass {
    pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                (*(gadg as *mut TextLabelClass)).PixWidth = width;
                gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
            }
        }
    }
}
impl TextLabelClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut txt: *mut libc::c_char,
        mut x: i32,
        mut y: i32,
        mut color: i32,
        mut style: u16,
    ) {
        (&raw mut (*this).UserData).write(0_u32);
        (&raw mut (*this).Style).write(0_u16);
        (&raw mut (*this).Text).write(std::ptr::null_mut());
        (&raw mut (*this).Color).write(0_i32);
        (&raw mut (*this).PixWidth).write(0_i32);
        (&raw mut (*this).Segments).write((0 as libc::c_char));
        (&raw mut (*this).CRC).write(0_u16);
        (*this).Text = txt;
        (*this).Color = color;
        (*this).Style = style;
        (*this).UserData = 0_u32;
        (*this).PixWidth = -1_i32;
        (*this).Segments = (0 as libc::c_char);
    }
}
pub static mut Record_10: std::cell::LazyCell<CNC_Msg_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Msg_Record>::default() });
pub static mut TickCount_0: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: TimerClass = <TimerClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn CNC_Msg_Record_Get_11() -> *const CNC_Msg_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        as *mut CNC_Msg_Record)
        .cast_const();
}
pub unsafe fn CNC_Msg_Record_Reset_12() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
            as *mut CNC_Msg_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Msg_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
            as *mut CNC_Msg_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn cnc_draw_one_1(mut gadget: *mut GadgetClass, mut forced: i32) -> i32 {
    return (unsafe { (*(gadget as *mut TextLabelClass)).Draw_Me(forced) });
}
pub unsafe fn record_text_13(mut text: *const libc::c_char) {
    if !(!(text).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintText[(0) as usize] =
            (0 as libc::c_char);
        return;
    }
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
                .PrintText
                .as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
        strncpy_14(___dest, text, ___n)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintText
        [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        (0 as libc::c_char);
}
pub unsafe fn Fancy_Text_Print_6(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut arg: *const libc::c_char = std::ptr::null();
    if !(text).is_null() {
        let mut args: *const VaArg = ::std::ptr::null();
        args = __args.as_ptr();
        arg = args.arg::<*const libc::c_char>();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintKind = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintWidth = 0_u32;
    (unsafe { record_text_13(arg) });
}
pub unsafe fn Conquer_Clip_Text_Print_15(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    mut width: u32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintKind = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10)).PrintWidth = width;
    (unsafe { record_text_13(text) });
}
pub unsafe fn String_Pixel_Width_7(mut string: *const libc::c_char) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        .StringWidthCalls
        .postfix_inc();
    return (if !(string).is_null() {
        (((libc::strlen(string)).wrapping_mul(8_usize)) as u32)
    } else {
        0_u32
    });
}
impl TextLabelClass {}
pub unsafe fn Hide_Mouse_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_9() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_10))
        .ShowCalls
        .postfix_inc();
}
unsafe impl GadgetClass for TextLabelClass {
    unsafe fn Set_Text(&mut self, txt: *mut libc::c_char) {
        self.Text = txt;
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((self.PixWidth) == (-1_i32)) {
                (unsafe {
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: u32 = (self.Color as u32);
                    let _flag: u16 = self.Style;
                    Fancy_Text_Print_6(
                        c"%s".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        0_u32,
                        _flag,
                        Box::new([(self.Text).into()]),
                    )
                });
            } else {
                (unsafe {
                    let _text: *const libc::c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: u32 = (self.Color as u32);
                    let _flag: u16 = self.Style;
                    let _width: u32 = (self.PixWidth as u32);
                    Conquer_Clip_Text_Print_15(_text, _x, _y, _fore, 0_u32, _flag, _width)
                });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MessageBuffers_2);
    std::cell::LazyCell::force(&*&raw const BufferAvail_3);
    std::cell::LazyCell::force(&*&raw const Record_10);
    std::cell::LazyCell::force(&*&raw const TickCount_0);
}
