use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
impl KeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        return (((key) & (255)) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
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
        if !(*Focused_5_get_mut()).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*Focused_5_get_mut())),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*Focused_5_get_mut())),
                )
            });
        }
        (*this).Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*Focused_5_get_mut()) = this;
    }
pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*Focused_5_get_mut()) == (this)) {
            (*this).Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*Focused_5_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == (*Focused_5_get_mut()));
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextLabelClass {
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

    pub UserData1: u32,
    pub UserData2: u32,
    pub Style: u16,
    pub Text: *mut c_char,
    pub Color: *mut RemapControlType,
    pub PixWidth: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Msg_Record {
    pub PrintCalls: i32,
    pub PrintKind: i32,
    pub PrintX: u32,
    pub PrintY: u32,
    pub PrintFore: u32,
    pub PrintBack: u32,
    pub PrintFlag: u16,
    pub PrintWidth: u32,
    pub PrintText: [c_char; 128],
    pub StringWidthCalls: i32,
    pub HideCalls: i32,
    pub ShowCalls: i32,
    pub OnMessageCalls: i32,
    pub OnMessageTimeout: f32,
    pub OnMessageId: i64,
    pub OnMessageText: [c_char; 256],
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
                PrintText: [(0 as c_char); 128],
                StringWidthCalls: 0_i32,
                HideCalls: 0_i32,
                ShowCalls: 0_i32,
                OnMessageCalls: 0_i32,
                OnMessageTimeout: 0_f32,
                OnMessageId: 0_i64,
                OnMessageText: [(0 as c_char); 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct MessageListClass {
    pub MessageList: *mut TextLabelClass,
    pub MessageX: i32,
    pub MessageY: i32,
    pub MaxMessages: i32,
    pub MaxChars: i32,
    pub Height: i32,
    pub EnableOverflow: u32,
    pub IsEdit: u32,
    pub AdjustEdit: u32,
    pub EditX: i32,
    pub EditY: i32,
    pub EditLabel: *mut TextLabelClass,
    pub EditBuf: [c_char; 150],
    pub OverflowBuf: [c_char; 150],
    pub EditCurPos: i32,
    pub EditInitPos: i32,
    pub CursorChar: c_char,
    pub OverflowStart: i32,
    pub OverflowEnd: i32,
    pub Width: i32,
    pub MessageBuffers: [[c_char; 150]; 14],
    pub BufferAvail: [c_char; 14],
}
impl MessageListClass {
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MessageList).write(std::ptr::null_mut());
        (&raw mut (*this).MessageX).write(0_i32);
        (&raw mut (*this).MessageY).write(0_i32);
        (&raw mut (*this).MaxMessages).write(0_i32);
        (&raw mut (*this).MaxChars).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).EnableOverflow).write(0_u32);
        (&raw mut (*this).AdjustEdit).write(0_u32);
        (&raw mut (*this).IsEdit).write(0_u32);
        (&raw mut (*this).EditX).write(0_i32);
        (&raw mut (*this).EditY).write(0_i32);
        (&raw mut (*this).EditLabel).write(std::ptr::null_mut());
        (&raw mut (*this).EditCurPos).write(0_i32);
        (&raw mut (*this).EditInitPos).write(0_i32);
        (&raw mut (*this).CursorChar).write(0);
        (&raw mut (*this).OverflowStart).write(0_i32);
        (&raw mut (*this).OverflowEnd).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = 0;
        (*this).MessageY = 0;
        (*this).MaxMessages = 0;
        (*this).MaxChars = 0;
        (*this).Height = 0;
        (*this).EnableOverflow = 0;
        (*this).AdjustEdit = 0;
        (*this).IsEdit = 0;
        (*this).EditX = 0;
        (*this).EditY = 0;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf[0] = (0 as c_char);
        (*this).OverflowBuf[0] = (0 as c_char);
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        (*this).CursorChar = (0 as c_char);
        (*this).OverflowStart = 0;
        (*this).OverflowEnd = 0;
        i = 0;
        'loop_: while ((i) < (14)) {
            'for_body: {
                (*this).BufferAvail[(i) as usize] = (1 as c_char);
            }
            i.postfix_inc();
        }
    }
pub unsafe fn destroy(this: *mut Self) {
        (unsafe { MessageListClass::Init(this, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 640) });
    }
pub unsafe fn Get_Overflow_Buf(this: *mut Self) -> *mut c_char {
        return ((*this).OverflowBuf).as_mut_ptr();
    }
pub unsafe fn Clear_Overflow_Buf(this: *mut Self) {
        (*this).OverflowBuf[(0) as usize] = (0 as c_char);
    }
pub unsafe fn Is_Edit(this: *mut Self) -> i32 {
        return (((*this).IsEdit) as i32);
    }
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
                ((unsafe { GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass) }) as *mut TextLabelClass);
            {
                let mut __p = txtlabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            txtlabel = (*this).MessageList;
        }
        i = 0;
        'loop_: while ((i) < (14)) {
            'for_body: {
                (*this).BufferAvail[(i) as usize] = (1 as c_char);
            }
            i.postfix_inc();
        }
        if ((*this).IsEdit != 0) {
            {
                let mut __p = (*this).EditLabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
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
        (*this).EditBuf[(0) as usize] = (0 as c_char);
        (*this).OverflowBuf[(0) as usize] = (0 as c_char);
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        (*this).CursorChar = (0 as c_char);
        (*this).OverflowStart = over_start;
        (*this).OverflowEnd = over_end;
        if (((*this).OverflowEnd) >= ((*this).MaxChars)) {
            (*this).OverflowEnd = (((*this).MaxChars) - (1));
        }
        if (((*this).OverflowStart) >= ((*this).OverflowEnd)) {
            (*this).OverflowStart = (((*this).OverflowEnd) - (1));
        }
    }
pub unsafe fn Reset(this: *mut Self) {
        let mut txtlabel: *mut TextLabelClass = (*this).MessageList;
        'loop_: while !(txtlabel).is_null() {
            (*this).MessageList =
                ((unsafe { GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass) }) as *mut TextLabelClass);
            {
                let mut __p = txtlabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            txtlabel = (*this).MessageList;
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (14)) {
                'for_body: {
                    (*this).BufferAvail[(index) as usize] = (1 as c_char);
                }
                index.postfix_inc();
            }
        }
        if ((*this).IsEdit != 0) {
            {
                let mut __p = (*this).EditLabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).EditLabel = std::ptr::null_mut();
        }
        (*this).MessageList = std::ptr::null_mut();
        (*this).EditLabel = std::ptr::null_mut();
        (*this).IsEdit = 0_u32;
    }
pub unsafe fn Add_Message(
        this: *mut Self,
        mut name: *const c_char,
        mut id: i32,
        mut txt: *const c_char,
        mut color: i32,
        mut style: u16,
        mut timeout: i32,
    ) -> *mut TextLabelClass {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut message: [c_char; 150] = [(0 as c_char); 150];
        if !(name).is_null() {
            (unsafe {
                cnc_sprintf(
                    message.as_mut_ptr(),
                    c"%s:%s".as_ptr(),
                    Box::new([CrtArg::Str(name), CrtArg::Str(txt)]),
                )
            });
            id = -1_i32;
        } else {
            (unsafe { cnc_strcpy(message.as_mut_ptr(), txt) });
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
pub unsafe fn Get_Message(this: *mut Self, mut id: i32) -> *mut c_char {
        let mut gadg: *mut TextLabelClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                if (((*gadg).UserData2) == (id as u32)) {
                    return ((*gadg).Text);
                }
                gadg =
                    ((unsafe { GadgetClass::Get_Next((&raw const (*gadg)) as *const GadgetClass) }) as *mut TextLabelClass);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Label(this: *mut Self, mut id: i32) -> *mut TextLabelClass {
        let mut gadg: *mut TextLabelClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = (*this).MessageList;
            'loop_: while !(gadg).is_null() {
                if (((*gadg).UserData2) == (id as u32)) {
                    return (gadg);
                }
                gadg =
                    ((unsafe { GadgetClass::Get_Next((&raw const (*gadg)) as *const GadgetClass) }) as *mut TextLabelClass);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Concat_Message(
        this: *mut Self,
        mut name: *const c_char,
        mut id: i32,
        mut txt: *const c_char,
        mut timeout: i32,
    ) -> i32 {
        let mut min_chars: i32 = 0_i32;
        let mut max_chars: i32 = 0_i32;
        let mut msg: *mut c_char = std::ptr::null_mut();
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
                        let mut __tmp_0 = { cnc_strlen(name) };
                        let mut sa = core::slice::from_raw_parts(
                            ((*tlabel).Text as *const c_void) as *const u8,
                            __tmp_0,
                        );
                        let mut sb = core::slice::from_raw_parts(
                            (name as *const c_void) as *const u8,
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
                tlabel = ((unsafe { GadgetClass::Get_Next((&raw const (*tlabel)) as *const GadgetClass) })
                    as *mut TextLabelClass);
            }
        }
        if !(found != 0) {
            return (0);
        }
        msg = (*tlabel)
            .Text
            .offset((cnc_strlen(name)) as isize)
            .offset((1) as isize);
        if ((((cnc_strlen((msg).cast_const())).wrapping_add(cnc_strlen(txt))) as i32)
            < ((*this).MaxChars))
        {
            let mut concat_test: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((*this).MaxChars) + (1)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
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
            (unsafe { cnc_strcpy(concat_test, (msg).cast_const()) });
            (unsafe { cnc_strncat(concat_test, txt, usize::MAX) });
            width = (((unsafe { String_Pixel_Width_11((concat_test).cast_const()) })
                .wrapping_add((name_width as u32))) as i32);
            min_chars = 10;
            'loop_: while ((width) >= (((*this).Width) - (8))) {
                max_chars = ((cnc_strlen((msg).cast_const())) as i32);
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
                (unsafe { cnc_strcpy(concat_test, (msg).cast_const()) });
                (unsafe { cnc_strncat(concat_test, txt, usize::MAX) });
                width = (((unsafe { String_Pixel_Width_11((concat_test).cast_const()) })
                    .wrapping_add((name_width as u32))) as i32);
            }
            {
                let mut __p = concat_test;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            (unsafe { cnc_strncat(msg, txt, usize::MAX) });
        } else {
            min_chars = ((((cnc_strlen((msg).cast_const())).wrapping_add(cnc_strlen(txt)))
                .wrapping_sub(((*this).MaxChars as usize))) as i32);
            max_chars = ((cnc_strlen((msg).cast_const())) as i32);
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
            (unsafe { cnc_strncat(msg, txt, usize::MAX) });
        }
        if ((timeout) == (-1_i32)) {
            (*tlabel).UserData1 = 0_u32;
        } else {
            (*tlabel).UserData1 = (*TickCount_2_get_mut())
                .wrapping_add((timeout as u32));
        }
        return (1);
    }
pub unsafe fn Set_Edit_Focus(this: *mut Self) {
        if ((*this).IsEdit != 0) {
            (unsafe { GadgetClass::Set_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
        }
    }
pub unsafe fn Has_Edit_Focus(this: *mut Self) -> bool {
        if ((*this).IsEdit != 0) {
            return (unsafe { GadgetClass::Has_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Add_Edit(
        this: *mut Self,
        mut color: i32,
        mut style: u16,
        mut to: *mut c_char,
        mut cursor: c_char,
        mut width: i32,
    ) -> *mut TextLabelClass {
        let mut i: i32 = 0_i32;
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        if ((*this).IsEdit != 0) {
            (unsafe { GadgetClass::Set_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
            return std::ptr::null_mut();
        }
        if ((*this).AdjustEdit != 0)
            && (((unsafe { MessageListClass::Num_Messages(this) }) + (1)) > ((*this).MaxMessages))
        {
            txtlabel = (*this).MessageList;
            (*this).MessageList =
                ((unsafe { GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass) }) as *mut TextLabelClass);
            i = 0;
            'loop_: while ((i) < (14)) {
                'for_body: {
                    if (((*txtlabel).Text) == ((*this).MessageBuffers[(i) as usize].as_mut_ptr())) {
                        (*this).BufferAvail[(i) as usize] = (1 as c_char);
                    }
                }
                i.postfix_inc();
            }
            {
                let mut __p = txtlabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        if !(!(to).is_null()) {
            to = (c"".as_ptr()).cast_mut();
        }
        (*this).CursorChar = cursor;
        {
            let mut __tmp_1 = { ((*this).EditBuf.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[c_char; 150]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        (unsafe { cnc_strcpy((*this).EditBuf.as_mut_ptr(), (to).cast_const()) });
        (*this).OverflowBuf[(0) as usize] = (0 as c_char);
        (*this).EditCurPos = {
            (*this).EditInitPos = ((cnc_strlen((to).cast_const())) as i32);
            (*this).EditInitPos
        };
        (*this).EditLabel = {
            let mut __p: *mut TextLabelClass = Box::leak(Box::new(std::mem::zeroed()));
            TextLabelClass::construct(
                __p,
                (*this).EditBuf.as_mut_ptr(),
                (*this).EditX,
                (*this).EditY,
                (&mut (*ColorRemaps_0_get_mut())
                    [(color) as usize] as *mut RemapControlType),
                style,
            );
            __p
        };
        (*this).Width = width;
        if !((*this).EditLabel).is_null() {
            (*this).IsEdit = 1_u32;
            (unsafe { GadgetClass::Set_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
        } else {
            (*this).IsEdit = 0_u32;
        }
        if ((*this).AdjustEdit != 0) {
            (unsafe { MessageListClass::Compute_Y(this) });
            (*this).MaxMessages.postfix_dec();
        }
        return ((*this).EditLabel);
    }
pub unsafe fn Remove_Edit(this: *mut Self) {
        if ((*this).IsEdit != 0) {
            (*this).IsEdit = 0_u32;
            {
                let mut __p = (*this).EditLabel;
                if !__p.is_null() {
                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            if ((*this).AdjustEdit != 0) {
                (unsafe { MessageListClass::Compute_Y(this) });
                (*this).MaxMessages.postfix_inc();
            }
        }
    }
pub unsafe fn Get_Edit_Buf(this: *mut Self) -> *mut c_char {
        return ((*this)
            .EditBuf
            .as_mut_ptr()
            .offset(((*this).EditInitPos) as isize));
    }
pub unsafe fn Set_Edit_Color(this: *mut Self, mut color: i32) {
        if ((*this).IsEdit != 0) {
            (*(*this).EditLabel).Color =
                (&mut (*ColorRemaps_0_get_mut())
                    [(color) as usize] as *mut RemapControlType);
        }
    }
pub unsafe fn Manage(this: *mut Self) -> i32 {
        let mut txtlabel: *mut TextLabelClass = std::ptr::null_mut();
        let mut next: *mut TextLabelClass = std::ptr::null_mut();
        let mut changed: i32 = 0;
        let mut i: i32 = 0_i32;
        txtlabel = (*this).MessageList;
        'loop_: while !(txtlabel).is_null() {
            if (((*txtlabel).UserData1) != (0_u32))
                && ((*TickCount_2_get_mut())
                    > ((*txtlabel).UserData1))
            {
                next = ((unsafe { GadgetClass::Get_Next((&raw const (*txtlabel)) as *const GadgetClass) })
                    as *mut TextLabelClass);
                (*this).MessageList =
                    ((unsafe { GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass) }) as *mut TextLabelClass);
                i = 0;
                'loop__2: while ((i) < (14)) {
                    'for_body: {
                        if (((*txtlabel).Text)
                            == ((*this).MessageBuffers[(i) as usize].as_mut_ptr()))
                        {
                            (*this).BufferAvail[(i) as usize] = (1 as c_char);
                        }
                    }
                    i.postfix_inc();
                }
                {
                    let mut __p = txtlabel;
                    if !__p.is_null() {
                        (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                changed = 1;
                txtlabel = next;
            } else {
                txtlabel = ((unsafe { GadgetClass::Get_Next((&raw const (*txtlabel)) as *const GadgetClass) })
                    as *mut TextLabelClass);
            }
        }
        if (changed != 0) {
            (unsafe { MessageListClass::Compute_Y(this) });
        }
        return (changed);
    }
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
                    &raw mut (*(&raw mut (*KeyboardInstance_1_get_mut()) as *mut KeyboardClass)),
                    (*input),
                )
            }) & (255)) as i32);
            if ((((*input) & (4096)) != 0) && ((ascii) >= (('0' as c_char) as i32)))
                && ((ascii) <= (('9' as c_char) as i32))
            {
                (*input) = (((*input) & (!4096)) as i32);
            } else {
                if ((((((!(((*input) & (4096)) != 0)) && (!(((*input) & (32768)) != 0)))
                    && ((ascii) >= ((' ' as c_char) as i32)))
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
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (' ' as c_char);
                            (*this).EditCurPos.postfix_inc();
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (0 as c_char);
                        }
                        (unsafe { MessageListClass::Remove_Edit(this) });
                        retcode = 3;
                        (*input) = 0;
                        break 'switch;
                    }
                    __v if __v == ((4104) & (255)) => {
                        if (((*this).EditCurPos) > ((*this).EditInitPos)) {
                            (*this).EditCurPos.postfix_dec();
                            (*this).EditBuf[((*this).EditCurPos) as usize] = (0 as c_char);
                            retcode = 2;
                        }
                        (*input) = 0;
                        (unsafe { GadgetClass::Set_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
                        break 'switch;
                    }
                    _ => {
                        (unsafe { GadgetClass::Set_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) });
                        let mut overflowed: bool = false;
                        if ((ascii) >= ((' ' as c_char) as i32)) && ((ascii) <= (127)) {
                            if ((((*this).EditCurPos) - ((*this).EditInitPos))
                                < (((*this).MaxChars) - (1)))
                            {
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (ascii as c_char);
                                (*this).EditCurPos.postfix_inc();
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (0 as c_char);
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
                                        (0 as c_char);
                                    retcode = 0;
                                }
                            } else {
                                overflowed = true;
                            }
                            if overflowed {
                                numchars = (unsafe {
                                    let _dest: *mut c_char = (*this).OverflowBuf.as_mut_ptr();
                                    let _src: *mut c_char = (*this)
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
                                    (ascii as c_char);
                                (*this).EditCurPos.postfix_inc();
                                (*this).EditBuf[((*this).EditCurPos) as usize] =
                                    (0 as c_char);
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
pub unsafe fn Draw(this: *mut Self) {
        let mut txt: [c_char; 2] = [(0 as c_char), (0 as c_char)];
        if ((*this).IsEdit != 0) {
            if ((*LogicPage_3_get_mut())
                == (&raw mut (*SeenBuff_4_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Hide_Mouse_13() });
            }
            (unsafe { (*(*this).EditLabel).Draw_Me((true as i32)) });
            if (((*this).CursorChar != 0)
                && ((((*this).EditCurPos) - ((*this).EditInitPos)) < (((*this).MaxChars) - (1))))
                && (unsafe { GadgetClass::Has_Focus((&raw mut (*(*this).EditLabel)) as *mut GadgetClass) })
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
            if ((*LogicPage_3_get_mut())
                == (&raw mut (*SeenBuff_4_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_15() });
            }
        }
        if !((*this).MessageList).is_null() {
            if ((*LogicPage_3_get_mut())
                == (&raw mut (*SeenBuff_4_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Hide_Mouse_13() });
            }
            (unsafe { GadgetClass::Draw_All((&raw mut (*(*this).MessageList)) as *mut GadgetClass, true) });
            if ((*LogicPage_3_get_mut())
                == (&raw mut (*SeenBuff_4_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_15() });
            }
        }
    }
pub unsafe fn Num_Messages(this: *mut Self) -> i32 {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut num: i32 = 0_i32;
        num = 0;
        if !((*this).MessageList).is_null() {
            gadg = ((*this).MessageList) as *mut GadgetClass;
            'loop_: while !(gadg).is_null() {
                num.postfix_inc();
                gadg = (unsafe { GadgetClass::Get_Next((&raw const (*(gadg).cast_const())) as *const GadgetClass) });
            }
        }
        if ((*this).IsEdit != 0) && ((*this).AdjustEdit != 0) {
            num.postfix_inc();
        }
        return (num);
    }
pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        if !((*this).MessageList).is_null() {
            gadg = ((*this).MessageList) as *mut GadgetClass;
            'loop_: while !(gadg).is_null() {
                (*(gadg as *mut TextLabelClass)).PixWidth = width;
                gadg = (unsafe { GadgetClass::Get_Next((&raw const (*(gadg).cast_const())) as *const GadgetClass) });
            }
        }
        if ((*this).IsEdit != 0) {
            (*(*this).EditLabel).PixWidth = width;
        }
    }
unsafe fn Trim_Message(
        this: *mut Self,
        mut dest: *mut c_char,
        mut src: *mut c_char,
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
        len = ((cnc_strlen((src).cast_const())) as i32);
        if ((max_chars) > (len)) {
            max_chars = len;
        }
        found = 0;
        if ((scandir) == (0)) {
            i = min_chars;
            'loop_: while ((i) <= (max_chars)) {
                'for_body: {
                    if ((unsafe { cnc_isspace(((*src.offset(((i) - (1)) as isize)) as i32)) }) != 0)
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
                    if ((unsafe { cnc_isspace(((*src.offset(((i) - (1)) as isize)) as i32)) }) != 0)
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
                let mut __tmp_2 = { (dest as *mut c_void) };
                let mut __tmp_3 = { (src as *const c_void) };
                let mut __tmp_4 = { (i as usize) };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                }
                __tmp_2
            };
            (*dest.offset((i) as isize)) = ('\0' as c_char);
        }
        {
            let mut __tmp_5 = { (src as *mut c_void) };
            let mut __tmp_6 = { (src.offset((i) as isize) as *const c_void) };
            let mut __tmp_7 = { ((((len) - (i)) + (1)) as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
        return (i);
    }
unsafe fn Compute_Y(this: *mut Self) {
        let mut gadg: *mut GadgetClass = std::ptr::null_mut();
        let mut y: i32 = 0_i32;
        if ((*this).IsEdit != 0) && ((*this).AdjustEdit != 0) {
            y = (((*this).MessageY) + ((*this).Height));
        } else {
            y = (*this).MessageY;
        }
        if !((*this).MessageList).is_null() {
            gadg = ((*this).MessageList) as *mut GadgetClass;
            'loop_: while !(gadg).is_null() {
                (*gadg).Y = y;
                gadg = (unsafe { GadgetClass::Get_Next((&raw const (*(gadg).cast_const())) as *const GadgetClass) });
                y += (*this).Height;
            }
        }
    }
}

impl TextLabelClass {
pub unsafe fn construct(
        this: *mut Self,
        mut txt: *mut c_char,
        mut x: i32,
        mut y: i32,
        mut color: *mut RemapControlType,
        mut style: u16,
    ) {
        GadgetClass::construct_1(
            this as *mut TextLabelClass as *mut GadgetClass,
            x, y, 1_i32, 1_i32, 0_u32, 0_i32);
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
unsafe fn Set_Text(&mut self, txt: *mut c_char) {
        self.Text = txt;
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {
            if ((self.PixWidth) == (-1_i32)) {
                (unsafe {
                    let _text: *const c_char = (self.Text).cast_const();
                    let _x: u32 = (self.X as u32);
                    let _y: u32 = (self.Y as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = self.Style;
                    Simple_Text_Print_23(_text, _x, _y, _fore, 0_u32, _flag)
                });
            } else {
                (unsafe {
                    let _text: *const c_char = (self.Text).cast_const();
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_17_SyncCell<T> {}
unsafe impl<T> Send for Record_17_SyncCell<T> {}

unsafe fn __static_init_Record_17() -> Record_17_SyncCell<CNC_Msg_Record> {
    Record_17_SyncCell(unsafe {  <CNC_Msg_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_17: std::sync::OnceLock<Record_17_SyncCell<CNC_Msg_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_17_get() -> &'static CNC_Msg_Record {
    &Record_17.get_or_init(|| unsafe { __static_init_Record_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_17_get_mut() -> &'static mut CNC_Msg_Record {
    let cell = Record_17.get_or_init(|| unsafe { __static_init_Record_17() });
    &mut (*(cell as *const Record_17_SyncCell<CNC_Msg_Record> as *mut Record_17_SyncCell<CNC_Msg_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_2_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_2_SyncCell<T> {}
unsafe impl<T> Send for TickCount_2_SyncCell<T> {}

unsafe fn __static_init_TickCount_2() -> TickCount_2_SyncCell<u32> {
    TickCount_2_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static TickCount_2: std::sync::OnceLock<TickCount_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_2_get() -> &'static u32 {
    &TickCount_2.get_or_init(|| unsafe { __static_init_TickCount_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_2_get_mut() -> &'static mut u32 {
    let cell = TickCount_2.get_or_init(|| unsafe { __static_init_TickCount_2() });
    &mut (*(cell as *const TickCount_2_SyncCell<u32> as *mut TickCount_2_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_0_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_0_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_0_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_0() -> ColorRemaps_0_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_0_SyncCell(unsafe {  [<RemapControlType>::default(); 11] 
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_0: std::sync::OnceLock<ColorRemaps_0_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_0_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_0.get_or_init(|| unsafe { __static_init_ColorRemaps_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_0_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_0.get_or_init(|| unsafe { __static_init_ColorRemaps_0() });
    &mut (*(cell as *const ColorRemaps_0_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_0_SyncCell<[RemapControlType; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_1_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_1_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_1_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_1() -> KeyboardInstance_1_SyncCell<KeyboardClass> {
    KeyboardInstance_1_SyncCell(unsafe {  <KeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_1: std::sync::OnceLock<KeyboardInstance_1_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_1_get() -> &'static KeyboardClass {
    &KeyboardInstance_1.get_or_init(|| unsafe { __static_init_KeyboardInstance_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_1_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_1.get_or_init(|| unsafe { __static_init_KeyboardInstance_1() });
    &mut (*(cell as *const KeyboardInstance_1_SyncCell<KeyboardClass> as *mut KeyboardInstance_1_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_4_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_4_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_4_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_4() -> SeenBuff_4_SyncCell<GraphicViewPortClass> {
    SeenBuff_4_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_4: std::sync::OnceLock<SeenBuff_4_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_4_get() -> &'static GraphicViewPortClass {
    &SeenBuff_4.get_or_init(|| unsafe { __static_init_SeenBuff_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_4_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_4.get_or_init(|| unsafe { __static_init_SeenBuff_4() });
    &mut (*(cell as *const SeenBuff_4_SyncCell<GraphicViewPortClass> as *mut SeenBuff_4_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_3_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_3_SyncCell<T> {}

unsafe fn __static_init_LogicPage_3() -> LogicPage_3_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_3_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_4_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_3: std::sync::OnceLock<LogicPage_3_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_3_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_3.get_or_init(|| unsafe { __static_init_LogicPage_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_3_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_3.get_or_init(|| unsafe { __static_init_LogicPage_3() });
    &mut (*(cell as *const LogicPage_3_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_3_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_5_SyncCell<T> {}
unsafe impl<T> Send for Focused_5_SyncCell<T> {}

unsafe fn __static_init_Focused_5() -> Focused_5_SyncCell<*mut GadgetClass> {
    Focused_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Focused_5: std::sync::OnceLock<Focused_5_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_5_get() -> &'static *mut GadgetClass {
    &Focused_5.get_or_init(|| unsafe { __static_init_Focused_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_5_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_5.get_or_init(|| unsafe { __static_init_Focused_5() });
    &mut (*(cell as *const Focused_5_SyncCell<*mut GadgetClass> as *mut Focused_5_SyncCell<*mut GadgetClass>)).0
}
pub unsafe fn CNC_Msg_Record_Get_18() -> *const CNC_Msg_Record {
    return (&raw mut (*Record_17_get_mut())
        as *mut CNC_Msg_Record)
        .cast_const();
}
pub unsafe fn CNC_Msg_Record_Reset_19() {
    {
        let mut byte_0 = ((&raw mut (*Record_17_get_mut())
            as *mut CNC_Msg_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Msg_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_17_get_mut())
            as *mut CNC_Msg_Record) as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (11)) {
            'for_body: {
                (*ColorRemaps_0_get_mut())[(i) as usize]
                    .Color = (i as u8);
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn cnc_draw_one_6(mut gadget: *mut GadgetClass, mut forced: i32) -> i32 {
    return (unsafe { (*(gadget as *mut TextLabelClass)).Draw_Me(forced) });
}
pub unsafe fn record_text_20(mut text: *const c_char) {
    if !(!(text).is_null()) {
        (*Record_17_get_mut()).PrintText[(0) as usize] =
            (0 as c_char);
        return;
    }
    (unsafe {
        let ___dest: *mut c_char =
            (*Record_17_get_mut())
                .PrintText
                .as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(___dest, text, ___n)
    });
    (*Record_17_get_mut()).PrintText
        [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        (0 as c_char);
}
pub unsafe fn record_fore_22(mut fore: *mut RemapControlType) -> u32 {
    return (if !(fore).is_null() {
        ((*fore).Color as u32)
    } else {
        0_u32
    });
}
pub unsafe fn Simple_Text_Print_23(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
) {
    (*Record_17_get_mut())
        .PrintCalls
        .postfix_inc();
    (*Record_17_get_mut()).PrintKind = 1;
    (*Record_17_get_mut()).PrintX = x;
    (*Record_17_get_mut()).PrintY = y;
    (*Record_17_get_mut()).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*Record_17_get_mut()).PrintBack = back;
    (*Record_17_get_mut()).PrintFlag = flag;
    (*Record_17_get_mut()).PrintWidth = 0_u32;
    (unsafe { record_text_20(text) });
}
pub unsafe fn Conquer_Clip_Text_Print_24(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
) {
    (*Record_17_get_mut())
        .PrintCalls
        .postfix_inc();
    (*Record_17_get_mut()).PrintKind = 2;
    (*Record_17_get_mut()).PrintX = x;
    (*Record_17_get_mut()).PrintY = y;
    (*Record_17_get_mut()).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*Record_17_get_mut()).PrintBack = back;
    (*Record_17_get_mut()).PrintFlag = flag;
    (*Record_17_get_mut()).PrintWidth = (width as u32);
    (unsafe { record_text_20(text) });
}
pub unsafe fn Fancy_Text_Print_14(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    (*Record_17_get_mut())
        .PrintCalls
        .postfix_inc();
    (*Record_17_get_mut()).PrintKind = 1;
    (*Record_17_get_mut()).PrintX = x;
    (*Record_17_get_mut()).PrintY = y;
    (*Record_17_get_mut()).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*Record_17_get_mut()).PrintBack = back;
    (*Record_17_get_mut()).PrintFlag = flag;
    (*Record_17_get_mut()).PrintWidth = 0_u32;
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
    (*Record_17_get_mut())
        .PrintCalls
        .postfix_inc();
    (*Record_17_get_mut()).PrintKind = 1;
    (*Record_17_get_mut()).PrintX = x;
    (*Record_17_get_mut()).PrintY = y;
    (*Record_17_get_mut()).PrintFore =
        (unsafe { record_fore_22(fore) });
    (*Record_17_get_mut()).PrintBack = back;
    (*Record_17_get_mut()).PrintFlag = flag;
    (*Record_17_get_mut()).PrintWidth = 0_u32;
    (unsafe { record_text_20(std::ptr::null()) });
}
pub unsafe fn String_Pixel_Width_11(mut string: *const c_char) -> u32 {
    (*Record_17_get_mut())
        .StringWidthCalls
        .postfix_inc();
    return (if !(string).is_null() {
        (((cnc_strlen(string)).wrapping_mul(8_usize)) as u32)
    } else {
        0_u32
    });
}
pub unsafe fn Hide_Mouse_13() {
    (*Record_17_get_mut())
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_15() {
    (*Record_17_get_mut())
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn On_Message_9(
    mut message: *const c_char,
    mut timeout_seconds: f32,
    mut message_id: i64,
) {
    (*Record_17_get_mut())
        .OnMessageCalls
        .postfix_inc();
    (*Record_17_get_mut()).OnMessageTimeout = timeout_seconds;
    (*Record_17_get_mut()).OnMessageId = message_id;
    if !(!(message).is_null()) {
        (*Record_17_get_mut()).OnMessageText[(0) as usize] =
            (0 as c_char);
    } else {
        (unsafe {
            let ___dest: *mut c_char =
                (*Record_17_get_mut())
                    .OnMessageText
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, message, ___n)
        });
        (*Record_17_get_mut()).OnMessageText
            [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *Record_17_get();
    *TickCount_2_get();
    *ColorRemaps_0_get();
    *KeyboardInstance_1_get();
    *SeenBuff_4_get();
    *LogicPage_3_get();
    *Focused_5_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgliststub.cpp` fills, the tick
// the timeout arithmetic reads, the remap table the labels point into, and
// the logic page the mouse-hide gate compares.
// ---------------------------------------------------------------------------

pub unsafe fn msglist_record_get() -> *const CNC_Msg_Record {
    CNC_Msg_Record_Get_18() as *const CNC_Msg_Record
}

pub unsafe fn msglist_record_reset() {
    CNC_Msg_Record_Reset_19();
}

pub unsafe fn msglist_set_tick(value: u32) {
    *TickCount_2_get_mut() = value;
}

pub unsafe fn msglist_color_remap(index: i32) -> u32 {
    (*ColorRemaps_0_get())[index as usize].Color as u32
}

pub unsafe fn msglist_set_logic_page(visible: bool) {
    if visible {
        *LogicPage_3_get_mut() = (&raw mut (*SeenBuff_4_get_mut()) as *mut GraphicViewPortClass);
    } else {
        *LogicPage_3_get_mut() = std::ptr::null_mut();
    }
}
