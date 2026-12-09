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
)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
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
pub struct KeyboardClass {}
impl KeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        return (((key) & (255)) as i32);
    }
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
pub struct GraphicViewPortClass {
    pub Dummy: i32,
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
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
            if ((link) == (this)) {
                break;
            }
        }
        return &mut (*link);
    }
    pub unsafe fn Tail_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = (*link).Next;
            if ((link) == (this)) {
                break;
            }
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
            (unsafe { cnc_draw_one_6(gadget, if forced { 1 } else { 0 }) });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
    pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5)).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5))),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5))),
                )
            });
        }
        (*this).Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5)) = this;
    }
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5)) == (this)) {
            (*this).Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5)) = std::ptr::null_mut();
        }
    }
    pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_5)));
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
    pub UserData1: u32,
    pub UserData2: u32,
    pub Style: u16,
    pub Text: *mut libc::c_char,
    pub Color: *mut RemapControlType,
    pub PixWidth: i32,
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
    pub OnMessageCalls: i32,
    pub OnMessageTimeout: f32,
    pub OnMessageId: i64,
    pub OnMessageText: [libc::c_char; 256],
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
                OnMessageCalls: 0_i32,
                OnMessageTimeout: 0_f32,
                OnMessageId: 0_i64,
                OnMessageText: [(0 as libc::c_char); 256],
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
    EnableOverflow: u32,
    IsEdit: u32,
    AdjustEdit: u32,
    EditX: i32,
    EditY: i32,
    EditLabel: *mut TextLabelClass,
    EditBuf: [libc::c_char; 150],
    OverflowBuf: [libc::c_char; 150],
    EditCurPos: i32,
    EditInitPos: i32,
    CursorChar: libc::c_char,
    OverflowStart: i32,
    OverflowEnd: i32,
    Width: i32,
    MessageBuffers: [[libc::c_char; 150]; 14],
    BufferAvail: [libc::c_char; 14],
}
impl MessageListClass {
    pub unsafe fn Get_Overflow_Buf(this: *mut Self) -> *mut libc::c_char {
        return ((*this).OverflowBuf).as_mut_ptr();
    }
    pub unsafe fn Clear_Overflow_Buf(this: *mut Self) {
        (*this).OverflowBuf[(0) as usize] = (0 as libc::c_char);
    }
    pub unsafe fn Is_Edit(this: *mut Self) -> i32 {
        return (((*this).IsEdit) as i32);
    }
}
impl DefaultConstructibleUnsafe for MessageListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MessageList).write(std::ptr::null_mut());
        (&raw mut (*this).MessageX).write(0_i32);
        (&raw mut (*this).MessageY).write(0_i32);
        (&raw mut (*this).MaxMessages).write(0_i32);
        (&raw mut (*this).MaxChars).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).EnableOverflow).write(0_u32);
        (&raw mut (*this).IsEdit).write(0_u32);
        (&raw mut (*this).AdjustEdit).write(0_u32);
        (&raw mut (*this).EditX).write(0_i32);
        (&raw mut (*this).EditY).write(0_i32);
        (&raw mut (*this).EditLabel).write(std::ptr::null_mut());
        (&raw mut (*this).EditBuf).write([(0 as libc::c_char); 150]);
        (&raw mut (*this).OverflowBuf).write([(0 as libc::c_char); 150]);
        (&raw mut (*this).EditCurPos).write(0_i32);
        (&raw mut (*this).EditInitPos).write(0_i32);
        (&raw mut (*this).CursorChar).write((0 as libc::c_char));
        (&raw mut (*this).OverflowStart).write(0_i32);
        (&raw mut (*this).OverflowEnd).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).MessageBuffers).write([[(0 as libc::c_char); 150]; 14]);
        (&raw mut (*this).BufferAvail).write([(0 as libc::c_char); 14]);
        let mut i: i32 = 0_i32;
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = 0;
        (*this).MessageY = 0;
        (*this).MaxMessages = 0;
        (*this).MaxChars = 0;
        (*this).Height = 0;
        (*this).EnableOverflow = 0_u32;
        (*this).AdjustEdit = 0_u32;
        (*this).IsEdit = 0_u32;
        (*this).EditX = 0;
        (*this).EditY = 0;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf[(0) as usize] = (0 as libc::c_char);
        (*this).OverflowBuf[(0) as usize] = (0 as libc::c_char);
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        (*this).CursorChar = (0 as libc::c_char);
        (*this).OverflowStart = 0;
        (*this).OverflowEnd = 0;
        i = 0;
        'loop_: while ((i) < (14)) {
            'for_body: {
                (*this).BufferAvail[(i) as usize] = (1 as libc::c_char);
            }
            i.postfix_inc();
        }
    }
}
impl DestructibleUnsafe for MessageListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { MessageListClass::Init(this, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 640) });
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
        mut edit_x: i32,
        mut edit_y: i32,
        mut overflow_on: i32,
        mut over_start: i32,
        mut over_end: i32,
        mut width: i32,
    ) {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        (*this).Width = width;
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
        'loop_: while ((i) < (14)) {
            'for_body: {
                (*this).BufferAvail[(i) as usize] = (1 as libc::c_char);
            }
            i.postfix_inc();
        }
        if ((*this).IsEdit != 0) {
            {
                let __p = (*this).EditLabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).EditLabel = std::ptr::null_mut();
        }
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = x;
        (*this).MessageY = y;
        (*this).MaxMessages = max_msg;
        if (((*this).MaxMessages) > (14)) {
            (*this).MaxMessages = 14;
        }
        (*this).MaxChars = maxchars;
        if (((*this).MaxChars) > (120)) {
            (*this).MaxChars = 120;
        }
        (*this).Height = height;
        (*this).EnableOverflow = (overflow_on as u32);
        (*this).IsEdit = 0_u32;
        if ((edit_x) == (-1_i32)) || ((edit_y) == (-1_i32)) {
            (*this).AdjustEdit = 1_u32;
            (*this).EditX = x;
            (*this).EditY = y;
        } else {
            (*this).AdjustEdit = 0_u32;
            (*this).EditX = edit_x;
            (*this).EditY = edit_y;
        }
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf[(0) as usize] = (0 as libc::c_char);
        (*this).OverflowBuf[(0) as usize] = (0 as libc::c_char);
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        (*this).CursorChar = (0 as libc::c_char);
        (*this).OverflowStart = over_start;
        (*this).OverflowEnd = over_end;
        if (((*this).OverflowEnd) >= ((*this).MaxChars)) {
            (*this).OverflowEnd = (((*this).MaxChars) - (1));
        }
        if (((*this).OverflowStart) >= ((*this).OverflowEnd)) {
            (*this).OverflowStart = (((*this).OverflowEnd) - (1));
        }
    }
}
impl MessageListClass {
    pub unsafe fn Reset(this: *mut Self) {
        let mut txtlabel: *mut TextLabelClass = (*this).MessageList;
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
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (14)) {
                'for_body: {
                    (*this).BufferAvail[(index) as usize] = (1 as libc::c_char);
                }
                index.postfix_inc();
            }
        }
        if ((*this).IsEdit != 0) {
            {
                let __p = (*this).EditLabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).EditLabel = std::ptr::null_mut();
        }
        (*this).MessageList = std::ptr::null_mut();
        (*this).EditLabel = std::ptr::null_mut();
        (*this).IsEdit = 0_u32;
    }
}
impl MessageListClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut id: i32,
        mut txt: *const libc::c_char,
        mut color: i32,
        mut style: u16,
        mut timeout: i32,
    ) -> *mut TextLabelClass {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut message: [libc::c_char; 150] = [(0 as libc::c_char); 150];
        if !(name).is_null() {
            (unsafe {
                sprintf_7(
                    message.as_mut_ptr(),
                    c"%s:%s".as_ptr(),
                    Box::new([(name).into(), (txt).into()]),
                )
            });
            id = -1_i32;
        } else {
            (unsafe { strcpy_8(message.as_mut_ptr(), txt) });
        }
        (unsafe {
            On_Message_9(
                (message.as_mut_ptr()).cast_const(),
                (((timeout as f32) * (60_f32)) / (((15) * (60)) as f32)),
                (id as i64),
            )
        });
        return (txtlabel);
    }
}
impl MessageListClass {
    pub unsafe fn Get_Message(this: *mut Self, mut id: i32) -> *mut libc::c_char {
        let mut gadg: *mut TextLabelClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                if (((*gadg).UserData2) == (id as u32)) {
                    return ((*gadg).Text);
                }
                gadg =
                    ((unsafe { GadgetClass::Get_Next(&raw const (*gadg)) }) as *mut TextLabelClass);
            }
        }
        return std::ptr::null_mut();
    }
}
impl MessageListClass {
    pub unsafe fn Get_Label(this: *mut Self, mut id: i32) -> *mut TextLabelClass {
        let mut gadg: *mut TextLabelClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                if (((*gadg).UserData2) == (id as u32)) {
                    return (gadg);
                }
                gadg =
                    ((unsafe { GadgetClass::Get_Next(&raw const (*gadg)) }) as *mut TextLabelClass);
            }
        }
        return std::ptr::null_mut();
    }
}
impl MessageListClass {
    pub unsafe fn Concat_Message(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut id: i32,
        mut txt: *const libc::c_char,
        mut timeout: i32,
    ) -> i32 {
        let mut min_chars: i32 = 0_i32;
        let mut max_chars: i32 = 0_i32;
        let mut msg: *mut libc::c_char = std::ptr::null_mut();
        let mut tlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut found: i32 = 0_i32;
        if (!(!(name).is_null())) || (!((*this).EnableOverflow != 0)) {
            return (0);
        }
        found = 0;
        if !((*this).MessageList).is_null() {
            tlabel = (*this).MessageList;
            'loop_: while !(tlabel).is_null() {
                if (((*tlabel).UserData2) == (id as u32))
                    && (!({
                        let mut __tmp_0 = { libc::strlen(name) };
                        let sa = core::slice::from_raw_parts(
                            ((*tlabel).Text as *const ::libc::c_void) as *const u8,
                            __tmp_0,
                        );
                        let sb = core::slice::from_raw_parts(
                            (name as *const ::libc::c_void) as *const u8,
                            __tmp_0,
                        );
                        let mut diff = 0_i32;
                        for (x, y) in sa.iter().zip(sb.iter()) {
                            if x != y {
                                diff = (*x as i32) - (*y as i32);
                                break;
                            }
                        }
                        diff
                    } != 0))
                {
                    found = 1;
                    break;
                }
                tlabel = ((unsafe { GadgetClass::Get_Next(&raw const (*tlabel)) })
                    as *mut TextLabelClass);
            }
        }
        if !(found != 0) {
            return (0);
        }
        msg = (*tlabel)
            .Text
            .offset((libc::strlen(name)) as isize)
            .offset((1) as isize);
        if ((((libc::strlen((msg).cast_const())).wrapping_add(libc::strlen(txt))) as i32)
            < ((*this).MaxChars))
        {
            let mut concat_test: *mut libc::c_char = Box::leak(
                (0..((((*this).MaxChars) + (1)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            )
            .as_mut_ptr();
            (unsafe {
                let _fore: *mut RemapControlType = (*tlabel).Color;
                let _flag: u16 = (*tlabel).Style;
                Fancy_Text_Print_10(0, 0_u32, 0_u32, _fore, 0_u32, _flag, Box::new([]))
            });
            let mut name_width: i32 =
                (((unsafe { String_Pixel_Width_11(((*tlabel).Text).cast_const()) })
                    .wrapping_sub((unsafe { String_Pixel_Width_11((msg).cast_const()) })))
                    as i32);
            let mut width: i32 = 0_i32;
            (unsafe { strcpy_8(concat_test, (msg).cast_const()) });
            (unsafe { strcat_12(concat_test, txt) });
            width = (((unsafe { String_Pixel_Width_11((concat_test).cast_const()) })
                .wrapping_add((name_width as u32))) as i32);
            min_chars = 10;
            'loop_: while ((width) >= (((*this).Width) - (8))) {
                max_chars = ((libc::strlen((msg).cast_const())) as i32);
                if ((max_chars) < (min_chars)) {
                    max_chars = min_chars;
                }
                (unsafe {
                    MessageListClass::Trim_Message(
                        this,
                        std::ptr::null_mut(),
                        msg,
                        min_chars,
                        max_chars,
                        0,
                    )
                });
                (unsafe { strcpy_8(concat_test, (msg).cast_const()) });
                (unsafe { strcat_12(concat_test, txt) });
                width = (((unsafe { String_Pixel_Width_11((concat_test).cast_const()) })
                    .wrapping_add((name_width as u32))) as i32);
            }
            {
                let __p = concat_test;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            (unsafe { strcat_12(msg, txt) });
        } else {
            min_chars = ((((libc::strlen((msg).cast_const())).wrapping_add(libc::strlen(txt)))
                .wrapping_sub(((*this).MaxChars as usize))) as i32);
            max_chars = ((libc::strlen((msg).cast_const())) as i32);
            if ((max_chars) < (min_chars)) {
                max_chars = min_chars;
            }
            (unsafe {
                MessageListClass::Trim_Message(
                    this,
                    std::ptr::null_mut(),
                    msg,
                    min_chars,
                    max_chars,
                    0,
                )
            });
            (unsafe { strcat_12(msg, txt) });
        }
        if ((timeout) == (-1_i32)) {
            (*tlabel).UserData1 = 0_u32;
        } else {
            (*tlabel).UserData1 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_2))
                .wrapping_add((timeout as u32));
        }
        return (1);
    }
}
impl MessageListClass {
    pub unsafe fn Set_Edit_Focus(this: *mut Self) {
        if ((*this).IsEdit != 0) {
            (unsafe { GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel)) });
        }
    }
}
impl MessageListClass {
    pub unsafe fn Has_Edit_Focus(this: *mut Self) -> bool {
        if ((*this).IsEdit != 0) {
            return (unsafe { GadgetClass::Has_Focus(&raw mut (*(*this).EditLabel)) });
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl MessageListClass {
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut color: i32,
        mut style: u16,
        mut to: *mut libc::c_char,
        mut cursor: libc::c_char,
        mut width: i32,
    ) -> *mut TextLabelClass {
        let mut i: i32 = 0_i32;
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        if ((*this).IsEdit != 0) {
            (unsafe { GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel)) });
            return std::ptr::null_mut();
        }
        if ((*this).AdjustEdit != 0)
            && (((unsafe { MessageListClass::Num_Messages(this) }) + (1)) > ((*this).MaxMessages))
        {
            txtlabel = (*this).MessageList;
            (*this).MessageList =
                ((unsafe { GadgetClass::Remove(&raw mut (*txtlabel)) }) as *mut TextLabelClass);
            i = 0;
            'loop_: while ((i) < (14)) {
                'for_body: {
                    if (((*txtlabel).Text) == ((*this).MessageBuffers[(i) as usize].as_mut_ptr())) {
                        (*this).BufferAvail[(i) as usize] = (1 as libc::c_char);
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
        }
        if !(!(to).is_null()) {
            to = (c"".as_ptr()).cast_mut();
        }
        (*this).CursorChar = cursor;
        {
            let mut __tmp_1 = { ((*this).EditBuf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 150]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        (unsafe { strcpy_8((*this).EditBuf.as_mut_ptr(), (to).cast_const()) });
        (*this).OverflowBuf[(0) as usize] = (0 as libc::c_char);
        (*this).EditCurPos = {
            (*this).EditInitPos = ((libc::strlen((to).cast_const())) as i32);
            (*this).EditInitPos
        };
        (*this).EditLabel = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct(
                __p,
                (*this).EditBuf.as_mut_ptr(),
                (*this).EditX,
                (*this).EditY,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_0))
                    [(color) as usize] as *mut RemapControlType),
                style,
            );
            __p
        };
        (*this).Width = width;
        if !((*this).EditLabel).is_null() {
            (*this).IsEdit = 1_u32;
            (unsafe { GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel)) });
        } else {
            (*this).IsEdit = 0_u32;
        }
        if ((*this).AdjustEdit != 0) {
            (unsafe { MessageListClass::Compute_Y(this) });
            (*this).MaxMessages.postfix_dec();
        }
        return ((*this).EditLabel);
    }
}
impl MessageListClass {
    pub unsafe fn Remove_Edit(this: *mut Self) {
        if ((*this).IsEdit != 0) {
            (*this).IsEdit = 0_u32;
            {
                let __p = (*this).EditLabel;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            if ((*this).AdjustEdit != 0) {
                (unsafe { MessageListClass::Compute_Y(this) });
                (*this).MaxMessages.postfix_inc();
            }
        }
    }
}
impl MessageListClass {
    pub unsafe fn Get_Edit_Buf(this: *mut Self) -> *mut libc::c_char {
        return ((*this)
            .EditBuf
            .as_mut_ptr()
            .offset(((*this).EditInitPos) as isize));
    }
}
impl MessageListClass {
    pub unsafe fn Set_Edit_Color(this: *mut Self, mut color: i32) {
        if ((*this).IsEdit != 0) {
            (*(*this).EditLabel).Color =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_0))
                    [(color) as usize] as *mut RemapControlType);
        }
    }
}
impl MessageListClass {
    pub unsafe fn Manage(this: *mut Self) -> i32 {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut next: *mut TextLabelClass = std::ptr::null_mut();
        let mut changed: i32 = 0;
        let mut i: i32 = 0_i32;
        txtlabel = (*this).MessageList;
        'loop_: while !(txtlabel).is_null() {
            if (((*txtlabel).UserData1) != (0_u32))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_2))
                    > ((*txtlabel).UserData1))
            {
                next = ((unsafe { GadgetClass::Get_Next(&raw const (*txtlabel)) })
                    as *mut TextLabelClass);
                (*this).MessageList =
                    ((unsafe { GadgetClass::Remove(&raw mut (*txtlabel)) }) as *mut TextLabelClass);
                i = 0;
                'loop_: while ((i) < (14)) {
                    'for_body: {
                        if (((*txtlabel).Text)
                            == ((*this).MessageBuffers[(i) as usize].as_mut_ptr()))
                        {
                            (*this).BufferAvail[(i) as usize] = (1 as libc::c_char);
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
            (unsafe { MessageListClass::Compute_Y(this) });
        }
        return (changed);
    }
}
impl MessageListClass {
    pub unsafe fn Input(this: *mut Self, input: *mut i32) -> i32 {
        let mut ascii: i32 = 0_i32;
        let mut retcode: i32 = 0;
        let mut numchars: i32 = 0_i32;
        if ((*input) == (0)) {
            return (0);
        }
        if (((*input) & (!2048)) == (4097)) || (((*input) & (!2048)) == (4098)) {
            return (0);
        }
        if ((*this).IsEdit != 0) {
            ascii = (((unsafe {
                KeyboardClass::To_ASCII(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut KeyboardInstance_1,
                    )) as *mut KeyboardClass)),
                    (*input),
                )
            }) & (255)) as i32);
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
                        (unsafe { MessageListClass::Remove_Edit(this) });
                        retcode = 2;
                        (*input) = 0;
                        break 'switch;
                    }
                    __v if __v == ((4109) & (255)) => {
                        if (((*this).EditCurPos) == ((*this).EditInitPos)) {
                            retcode = 0;
                            (*input) = 0;
                            break 'switch;
                        }
                        if ((((*this).EditCurPos) - ((*this).EditInitPos))
                            < (((*this).MaxChars) - (1)))
                        {
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (' ' as libc::c_char);
                            (*this).EditCurPos.postfix_inc();
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (0 as libc::c_char);
                        }
                        (unsafe { MessageListClass::Remove_Edit(this) });
                        retcode = 3;
                        (*input) = 0;
                        break 'switch;
                    }
                    __v if __v == ((4104) & (255)) => {
                        if (((*this).EditCurPos) > ((*this).EditInitPos)) {
                            (*this).EditCurPos.postfix_dec();
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (0 as libc::c_char);
                            retcode = 2;
                        }
                        (*input) = 0;
                        (unsafe { GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel)) });
                        break 'switch;
                    }
                    _ => {
                        (unsafe { GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel)) });
                        let mut overflowed: bool = false;
                        if ((ascii) >= ((' ' as libc::c_char) as i32)) && ((ascii) <= (127)) {
                            if ((((*this).EditCurPos) - ((*this).EditInitPos))
                                < (((*this).MaxChars) - (1)))
                            {
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (ascii as libc::c_char);
                                (*this).EditCurPos.postfix_inc();
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (0 as libc::c_char);
                                retcode = 1;
                                (unsafe {
                                    let _fore: *mut RemapControlType = (*(*this).EditLabel).Color;
                                    let _flag: u16 = (*(*this).EditLabel).Style;
                                    Fancy_Text_Print_10(
                                        0,
                                        0_u32,
                                        0_u32,
                                        _fore,
                                        0_u32,
                                        _flag,
                                        Box::new([]),
                                    )
                                });
                                let mut width: i32 = ((unsafe {
                                    String_Pixel_Width_11(
                                        ((*this).EditBuf.as_mut_ptr()).cast_const(),
                                    )
                                }) as i32);
                                if ((width) >= (((*this).Width) - (10))) {
                                    overflowed = true;
                                    (*this).EditCurPos.postfix_dec();
                                    (*this).EditBuf[((*this).EditCurPos) as usize] =
                                        (0 as libc::c_char);
                                    retcode = 0;
                                }
                            } else {
                                overflowed = true;
                            }
                            if overflowed {
                                numchars = (unsafe {
                                    let _dest: *mut libc::c_char = (*this).OverflowBuf.as_mut_ptr();
                                    let _src: *mut libc::c_char = (*this)
                                        .EditBuf
                                        .as_mut_ptr()
                                        .offset(((*this).EditInitPos) as isize);
                                    let _min_chars: i32 = (*this).OverflowStart;
                                    let _max_chars: i32 = (*this).OverflowEnd;
                                    MessageListClass::Trim_Message(
                                        this, _dest, _src, _min_chars, _max_chars, 1,
                                    )
                                });
                                (*this).EditCurPos -= numchars;
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (ascii as libc::c_char);
                                (*this).EditCurPos.postfix_inc();
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (0 as libc::c_char);
                                retcode = 4;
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
        let mut txt: [libc::c_char; 2] = [(0 as libc::c_char), (0 as libc::c_char)];
        if ((*this).IsEdit != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Hide_Mouse_13() });
            }
            (unsafe { (*(*this).EditLabel).Draw_Me((true as i32)) });
            if (((*this).CursorChar != 0)
                && ((((*this).EditCurPos) - ((*this).EditInitPos)) < (((*this).MaxChars) - (1))))
                && (unsafe { GadgetClass::Has_Focus(&raw mut (*(*this).EditLabel)) })
            {
                txt[(0) as usize] = (*this).CursorChar;
                (unsafe {
                    let _x: u32 = ((*(*this).EditLabel).X as u32).wrapping_add(
                        (unsafe {
                            String_Pixel_Width_11(((*(*this).EditLabel).Text).cast_const())
                        }),
                    );
                    let _y: u32 = ((*(*this).EditLabel).Y as u32);
                    let _fore: *mut RemapControlType = (*(*this).EditLabel).Color;
                    let _flag: u16 = (*(*this).EditLabel).Style;
                    Fancy_Text_Print_14(
                        (txt.as_mut_ptr()).cast_const(),
                        _x,
                        _y,
                        _fore,
                        0_u32,
                        _flag,
                        Box::new([]),
                    )
                });
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_15() });
            }
        }
        if !((*this).MessageList).is_null() {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Hide_Mouse_13() });
            }
            (unsafe { GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_15() });
            }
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
        if ((*this).IsEdit != 0) && ((*this).AdjustEdit != 0) {
            num.postfix_inc();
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
        if ((*this).IsEdit != 0) {
            (*(*this).EditLabel).PixWidth = width;
        }
    }
}
impl MessageListClass {
    unsafe fn Trim_Message(
        this: *mut Self,
        mut dest: *mut libc::c_char,
        mut src: *mut libc::c_char,
        mut min_chars: i32,
        mut max_chars: i32,
        mut scandir: i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut len: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        if ((min_chars) <= (0)) {
            return (0);
        }
        len = ((libc::strlen((src).cast_const())) as i32);
        if ((max_chars) > (len)) {
            max_chars = len;
        }
        found = 0;
        if ((scandir) == (0)) {
            i = min_chars;
            'loop_: while ((i) <= (max_chars)) {
                'for_body: {
                    if ((unsafe { isspace_16(((*src.offset(((i) - (1)) as isize)) as i32)) }) != 0)
                    {
                        found = 1;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        } else {
            i = max_chars;
            'loop_: while ((i) >= (min_chars)) {
                'for_body: {
                    if ((unsafe { isspace_16(((*src.offset(((i) - (1)) as isize)) as i32)) }) != 0)
                    {
                        found = 1;
                        break 'loop_;
                    }
                }
                i.postfix_dec();
            }
        }
        if !(found != 0) {
            i = min_chars;
        }
        if !(dest).is_null() {
            {
                let mut __tmp_2 = { (dest as *mut ::libc::c_void) };
                let mut __tmp_3 = { (src as *const ::libc::c_void) };
                let mut __tmp_4 = { (i as usize) };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                }
                __tmp_2
            };
            (*dest.offset((i) as isize)) = ('\0' as libc::c_char);
        }
        {
            let mut __tmp_5 = { (src as *mut ::libc::c_void) };
            let mut __tmp_6 = { (src.offset((i) as isize) as *const ::libc::c_void) };
            let mut __tmp_7 = { ((((len) - (i)) + (1)) as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
        return (i);
    }
}
impl MessageListClass {
    unsafe fn Compute_Y(this: *mut Self) {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut y: i32 = 0_i32;
        if ((*this).IsEdit != 0) && ((*this).AdjustEdit != 0) {
            y = (((*this).MessageY) + ((*this).Height));
        } else {
            y = (*this).MessageY;
        }
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                (*gadg).Y = y;
                gadg = (unsafe { GadgetClass::Get_Next(&raw const (*(gadg).cast_const())) });
                y += (*this).Height;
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
        mut color: *mut RemapControlType,
        mut style: u16,
    ) {
        (&raw mut (*this).UserData1).write(0_u32);
        (&raw mut (*this).UserData2).write(0_u32);
        (&raw mut (*this).Style).write(0_u16);
        (&raw mut (*this).Text).write(std::ptr::null_mut());
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (&raw mut (*this).PixWidth).write(0_i32);
        (*this).Text = txt;
        (*this).Color = color;
        (*this).Style = style;
        (*this).UserData1 = 0_u32;
        (*this).UserData2 = 0_u32;
        (*this).PixWidth = -1_i32;
    }
}
pub static mut Record_17: std::cell::LazyCell<CNC_Msg_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Msg_Record>::default() });
pub static mut TickCount_2: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ColorRemaps_0: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe { [<RemapControlType>::default(); 11] });
pub static mut KeyboardInstance_1: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut SeenBuff_4: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_3: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4))
            as *mut GraphicViewPortClass)
    });
pub static mut Focused_5: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_Msg_Record_Get_18() -> *const CNC_Msg_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        as *mut CNC_Msg_Record)
        .cast_const();
}
pub unsafe fn CNC_Msg_Record_Reset_19() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
            as *mut CNC_Msg_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Msg_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
            as *mut CNC_Msg_Record) as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (11)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_0))[(i) as usize]
                    .Color = (i as u8);
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn cnc_draw_one_6(mut gadget: *mut GadgetClass, mut forced: i32) -> i32 {
    return (unsafe { (*(gadget as *mut TextLabelClass)).Draw_Me(forced) });
}
pub unsafe fn record_text_20(mut text: *const libc::c_char) {
    if !(!(text).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintText[(0) as usize] =
            (0 as libc::c_char);
        return;
    }
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
                .PrintText
                .as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
        strncpy_21(___dest, text, ___n)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintText
        [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        (0 as libc::c_char);
}
pub unsafe fn record_fore_22(mut fore: *mut RemapControlType) -> u32 {
    return (if !(fore).is_null() {
        ((*fore).Color as u32)
    } else {
        0_u32
    });
}
pub unsafe fn Simple_Text_Print_23(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintKind = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintWidth = 0_u32;
    (unsafe { record_text_20(text) });
}
pub unsafe fn Conquer_Clip_Text_Print_24(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintKind = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintWidth = (width as u32);
    (unsafe { record_text_20(text) });
}
pub unsafe fn Fancy_Text_Print_14(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintKind = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintWidth = 0_u32;
    (unsafe { record_text_20(text) });
}
pub unsafe fn Fancy_Text_Print_10(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintKind = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).PrintWidth = 0_u32;
    (unsafe { record_text_20(std::ptr::null()) });
}
pub unsafe fn String_Pixel_Width_11(mut string: *const libc::c_char) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .StringWidthCalls
        .postfix_inc();
    return (if !(string).is_null() {
        (((libc::strlen(string)).wrapping_mul(8_usize)) as u32)
    } else {
        0_u32
    });
}
impl TextLabelClass {}
pub unsafe fn Hide_Mouse_13() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_15() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn On_Message_9(
    mut message: *const libc::c_char,
    mut timeout_seconds: f32,
    mut message_id: i64,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .OnMessageCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).OnMessageTimeout = timeout_seconds;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).OnMessageId = message_id;
    if !(!(message).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).OnMessageText[(0) as usize] =
            (0 as libc::c_char);
    } else {
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
                    .OnMessageText
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
            strncpy_21(___dest, message, ___n)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).OnMessageText
            [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as libc::c_char);
    }
}
unsafe impl GadgetClass for TextLabelClass {
    unsafe fn Set_Text(&mut self, txt: *mut libc::c_char) {
        self.Text = txt;
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((self.PixWidth) == (-1_i32)) {
                (unsafe {
                    let _text: *const libc::c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = self.Style;
                    Simple_Text_Print_23(_text, _x, _y, _fore, 0_u32, _flag)
                });
            } else {
                (unsafe {
                    let _text: *const libc::c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = self.Style;
                    let _width: i32 = self.PixWidth;
                    Conquer_Clip_Text_Print_24(_text, _x, _y, _fore, 0_u32, _flag, _width)
                });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_17);
    std::cell::LazyCell::force(&*&raw const TickCount_2);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_0);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_1);
    std::cell::LazyCell::force(&*&raw const SeenBuff_4);
    std::cell::LazyCell::force(&*&raw const LogicPage_3);
    std::cell::LazyCell::force(&*&raw const Focused_5);
}
