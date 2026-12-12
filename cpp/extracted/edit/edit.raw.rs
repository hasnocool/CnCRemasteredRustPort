extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type KeyASCIIType = u32;
pub const KeyASCIIType_KA_ESC: KeyASCIIType = 4123;
pub const KeyASCIIType_KA_RETURN: KeyASCIIType = 4109;
pub const KeyASCIIType_KA_BACKSPACE: KeyASCIIType = 4104;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub const KeyNumType_KN_ESC: KeyNumType = 4123;
pub const KeyNumType_KN_RETURN: KeyNumType = 4109;
pub const KeyNumType_KN_BACKSPACE: KeyNumType = 4104;
pub type anon_0 = u32;
pub const anon_0_TPF_8POINT: anon_0 = 2;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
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
pub struct GraphicViewPortClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct GadgetClass {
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
    pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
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
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8));
    }
}
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Action(&mut self, flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl GadgetClass {
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_6)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_6))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_6)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Set_Focus(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)) = (self as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7))
            == (self as *mut GadgetClass))
        {
            self.Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)));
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
pub struct ControlClass {
    pub ID: u32,
    Peer: *mut GadgetClass,
}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
}
pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct EditClass {
    TextFlags: u16,
    EditFlags: EditClass_EditStyle,
    String: *mut libc::c_char,
    MaxLength: i32,
    Length: i32,
    Color: *mut RemapControlType,
    IsReadOnly: i32,
}
impl EditClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut libc::c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut style: EditClass_EditStyle,
    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).EditFlags).write(0_u32);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags = (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16);
        (*this).EditFlags = style;
        (unsafe { (*this).Set_Text(text, max_len) });
        (*this).Color = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_5)) as i32) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        (((unsafe { String_Pixel_Width_9(((*this).String).cast_const()) })
                            .wrapping_add(6_u32)) as i32);
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_10(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_4)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).IsReadOnly = 0;
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: *mut RemapControlType) {
        (*this).Color = color;
    }
    pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = rdonly;
    }
}
pub unsafe fn operator_bitor_20(
    mut a: EditClass_EditStyle,
    mut b: EditClass_EditStyle,
) -> EditClass_EditStyle {
    return (((a as i32) | (b as i32)) as EditClass_EditStyle);
}
pub unsafe fn operator_bitand_16(
    mut a: EditClass_EditStyle,
    mut b: EditClass_EditStyle,
) -> EditClass_EditStyle {
    return (((a as i32) & (b as i32)) as EditClass_EditStyle);
}
pub unsafe fn operator_bitnot_21(mut a: EditClass_EditStyle) -> EditClass_EditStyle {
    return ((!(a as i32)) as EditClass_EditStyle);
}
impl EditClass {}
impl DestructibleUnsafe for EditClass {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { (*this).Has_Focus() }) {
            (unsafe { (*this).Clear_Focus() });
        }
    }
}
impl EditClass {
    unsafe fn Set_Text(&mut self, text: *mut libc::c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        (unsafe { self.Flag_To_Redraw() });
    }
}
impl EditClass {
    unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_13(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
}
impl EditClass {
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let flags: u16 = 0_u16;
        if (unsafe { self.Has_Focus() }) {
            flags = (anon_0_TPF_BRIGHT_COLOR as u16);
        } else {
            flags = 0_u16;
        }
        (unsafe {
            let _x: u32 = (((self.X) + (1)) as u32);
            let _y: u32 = (((self.Y) + (1)) as u32);
            let _fore: *mut RemapControlType = self.Color;
            let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
            let _width: i32 = ((self.Width) - (2));
            Conquer_Clip_Text_Print_14(
                text,
                _x,
                _y,
                _fore,
                (ColorType_TBLACK as u32),
                _flag,
                _width,
                std::ptr::null(),
            )
        });
        if ((unsafe { self.Has_Focus() }) && (((libc::strlen(text)) as i32) < (self.MaxLength)))
            && ((((unsafe { String_Pixel_Width_9(text) }) as i32)
                + ((unsafe { String_Pixel_Width_9(c"_".as_ptr()) }) as i32))
                < ((self.Width) - (2)))
        {
            (unsafe {
                let _x: u32 =
                    (((self.X) + (1)) as u32).wrapping_add((unsafe { String_Pixel_Width_9(text) }));
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                Conquer_Clip_Text_Print_14(
                    c"_".as_ptr(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    -1_i32,
                    std::ptr::null(),
                )
            });
        }
    }
}
impl EditClass {
    unsafe fn Handle_Key(&mut self, ascii: KeyASCIIType) -> bool {
        'switch: {
            match { (ascii as i32) } {
                __v if __v == 0 => {
                    break 'switch;
                }
                __v if __v == (KeyASCIIType_KA_RETURN as i32) => {
                    (unsafe { self.Clear_Focus() });
                    return (false);
                }
                __v if __v == (KeyASCIIType_KA_BACKSPACE as i32) => {
                    if (self.Length != 0) {
                        self.Length.postfix_dec();
                        (*self.String.offset((self.Length) as isize)) = ('\0' as libc::c_char);
                        (unsafe { self.Flag_To_Redraw() });
                    }
                    break 'switch;
                }
                _ => {
                    if ((((unsafe { String_Pixel_Width_9((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_10((ascii as libc::c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_15((ascii as i32)) }) != 0))
                        && ((ascii as i32) != ((' ' as libc::c_char) as i32))
                    {
                        break 'switch;
                    }
                    if ((ascii as i32) == ((' ' as libc::c_char) as i32)) && ((self.Length) == (0))
                    {
                        break 'switch;
                    }
                    if ((unsafe {
                        let _a: EditClass_EditStyle = self.EditFlags;
                        operator_bitand_16(_a, EditClass_EditStyle_UPPERCASE)
                    }) != 0)
                        && ((unsafe { isalpha_17((ascii as i32)) }) != 0)
                    {
                        ascii = (({
                            let mut __tmp_1 = { (ascii as i32) };
                            if (0..=255).contains(&__tmp_1) {
                                (__tmp_1 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_1
                            }
                        }) as KeyASCIIType);
                    }
                    if ((((!((unsafe {
                        let _a: EditClass_EditStyle = self.EditFlags;
                        operator_bitand_16(_a, EditClass_EditStyle_NUMERIC)
                    }) != 0))
                        || (!((unsafe { isdigit_18((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { isalpha_17((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_MISC)
                        }) != 0))
                            || ((unsafe { isalnum_19((ascii as i32)) }) != 0)))
                        && ((ascii as i32) != ((' ' as libc::c_char) as i32))
                    {
                        break 'switch;
                    }
                    (*self.String.offset((self.Length.postfix_inc()) as isize)) =
                        (ascii as libc::c_char);
                    (*self.String.offset((self.Length) as isize)) = ('\0' as libc::c_char);
                    (unsafe { self.Flag_To_Redraw() });
                    break 'switch;
                }
            }
        };
        return (true);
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
pub struct CNC_Edit_Record {
    pub HideCalls: i32,
    pub HideX1: i32,
    pub HideY1: i32,
    pub HideX2: i32,
    pub HideY2: i32,
    pub ShowCalls: i32,
    pub BoxCalls: i32,
    pub BoxX: i32,
    pub BoxY: i32,
    pub BoxW: i32,
    pub BoxH: i32,
    pub BoxStyle: i32,
    pub BoxFilled: i32,
    pub PrintCalls: i32,
    pub PrintX: u32,
    pub PrintY: u32,
    pub PrintForeNull: i32,
    pub PrintForeIsScheme: i32,
    pub PrintBack: u32,
    pub PrintFlag: u16,
    pub PrintWidth: i32,
    pub PrintText: *const libc::c_char,
    pub PixelCalls: i32,
    pub PixelWidth: u32,
    pub PixelText: *const libc::c_char,
    pub CharPixelCalls: i32,
    pub CharPixelWidth: i32,
    pub CharPixelChar: i32,
    pub KeyboardCalls: i32,
    pub KeyboardKey: i32,
    pub KeyboardAscii: i32,
    pub RectCalls: i32,
    pub RectX1: i32,
    pub RectY1: i32,
    pub RectX2: i32,
    pub RectY2: i32,
    pub RectColor: i32,
}
pub static mut Record_22: std::cell::LazyCell<CNC_Edit_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Edit_Record>::default() });
pub static mut SeenBuff_3: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut OtherPage_23: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_2: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
            as *mut GraphicViewPortClass)
    });
pub static mut StuckOn_6: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Focused_7: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ColorScheme_8: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FontXSpacing_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut FontHeight_5: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (12 as libc::c_char) });
pub static mut EditStubAscii_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut KeyboardStub_25: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_1: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardStub_25))
            as *mut KeyboardClass)
    });
impl KeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: KeyNumType) -> KeyASCIIType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
            .KeyboardCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).KeyboardKey = (key as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).KeyboardAscii =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EditStubAscii_24));
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut EditStubAscii_24))
            as KeyASCIIType);
    }
}
pub unsafe fn Conditional_Hide_Mouse_11(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideCalls) < (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY2 = y2;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_12() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn Draw_Box_13(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxCalls) < (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxH = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxStyle = (up as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxFilled =
            if filled { 1 } else { 0 };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Conquer_Clip_Text_Print_14(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintCalls) < (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintForeNull =
            (((fore).is_null()) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintForeIsScheme =
            (((fore) == (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8))) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintBack = back;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintFlag = flag;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintWidth = width;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintText = text;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .PrintCalls
        .postfix_inc();
}
pub unsafe fn String_Pixel_Width_9(mut string: *const libc::c_char) -> u32 {
    let mut width: u32 = 0_u32;
    if !((string).is_null()) {
        width = (((libc::strlen(string)).wrapping_mul(6_usize)) as u32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .PixelCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PixelWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PixelText = string;
    return (width);
}
pub unsafe fn Char_Pixel_Width_10(mut chr: libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        .CharPixelCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).CharPixelWidth = 6;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).CharPixelChar =
        ((chr as u8) as i32);
    return (6);
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectCalls) < (1)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectX1 = sx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY1 = sy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectX2 = dx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY2 = dy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectColor = (color as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
            .RectCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Edit_Record_Get_26() -> *const CNC_Edit_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22))
        as *mut CNC_Edit_Record)
        .cast_const();
}
pub unsafe fn CNC_Edit_Record_Reset_27() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)) = <CNC_Edit_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideX1 = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY1 = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideX2 = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY2 = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY2
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideX2
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).HideY1
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxY = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxW = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxH = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxH
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxW
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxStyle = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxFilled = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).BoxFilled
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintForeIsScheme = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).PrintWidth = -2_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectX1 = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY1 = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectX2 = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY2 = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY2
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectX2
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectY1
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).RectColor = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).CharPixelChar = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).KeyboardKey = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_22)).KeyboardAscii = -1_i32;
}
pub unsafe fn CNC_Edit_Set_Logic_Page_28(mut on_seen: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) = if (on_seen != 0) {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OtherPage_23))
            as *mut GraphicViewPortClass)
    };
}
pub unsafe fn CNC_Edit_Set_Color_Scheme_29(mut scheme: *mut RemapControlType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8)) = scheme;
}
pub unsafe fn CNC_Edit_Set_Font_30(mut height: i32, mut x_spacing: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_5)) = (height as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_4)) = x_spacing;
}
pub unsafe fn CNC_Edit_Set_Keyboard_Ascii_31(mut ascii: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EditStubAscii_24)) = ascii;
}
pub unsafe fn CNC_Edit_Reset_Focus_32() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_6)) = std::ptr::null_mut();
}
pub unsafe fn CNC_Edit_Get_Focused_33() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_7)) as *mut ::libc::c_void);
}
unsafe impl ControlClass for EditClass {
    unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        }
        (unsafe { self.Set_Focus() });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_11(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_12() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Text(&mut self, text: *mut libc::c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        (unsafe { self.Flag_To_Redraw() });
    }
    unsafe fn Get_Text(&mut self) -> *mut libc::c_char {
        return (self.String);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (self.IsReadOnly != 0) {
            return ((false) as i32);
        }
        if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            flags &= (!(GadgetClass_FlagEnum_LEFTPRESS as i32) as u32);
            (unsafe { self.Set_Focus() });
            (unsafe { self.Flag_To_Redraw() });
        }
        if (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            && (unsafe { self.Has_Focus() })
        {
            if (((*key) as i32) == (KeyNumType_KN_ESC as i32)) {
                (unsafe { self.Clear_Focus() });
                flags = 0_u32;
            } else {
                if (unsafe {
                    self.Handle_Key(
                        (unsafe {
                            KeyboardClass::To_ASCII(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_1,
                                ))),
                                (*key),
                            )
                        }),
                    )
                }) {
                    flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                    (*key) = KeyNumType_KN_NONE;
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_13(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let flags: u16 = 0_u16;
        if (unsafe { self.Has_Focus() }) {
            flags = (anon_0_TPF_BRIGHT_COLOR as u16);
        } else {
            flags = 0_u16;
        }
        (unsafe {
            let _x: u32 = (((self.X) + (1)) as u32);
            let _y: u32 = (((self.Y) + (1)) as u32);
            let _fore: *mut RemapControlType = self.Color;
            let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
            let _width: i32 = ((self.Width) - (2));
            Conquer_Clip_Text_Print_14(
                text,
                _x,
                _y,
                _fore,
                (ColorType_TBLACK as u32),
                _flag,
                _width,
                std::ptr::null(),
            )
        });
        if ((unsafe { self.Has_Focus() }) && (((libc::strlen(text)) as i32) < (self.MaxLength)))
            && ((((unsafe { String_Pixel_Width_9(text) }) as i32)
                + ((unsafe { String_Pixel_Width_9(c"_".as_ptr()) }) as i32))
                < ((self.Width) - (2)))
        {
            (unsafe {
                let _x: u32 =
                    (((self.X) + (1)) as u32).wrapping_add((unsafe { String_Pixel_Width_9(text) }));
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                Conquer_Clip_Text_Print_14(
                    c"_".as_ptr(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    -1_i32,
                    std::ptr::null(),
                )
            });
        }
    }
    unsafe fn Handle_Key(&mut self, ascii: KeyASCIIType) -> bool {
        'switch: {
            match { (ascii as i32) } {
                __v if __v == 0 => {
                    break 'switch;
                }
                __v if __v == (KeyASCIIType_KA_RETURN as i32) => {
                    (unsafe { self.Clear_Focus() });
                    return (false);
                }
                __v if __v == (KeyASCIIType_KA_BACKSPACE as i32) => {
                    if (self.Length != 0) {
                        self.Length.postfix_dec();
                        (*self.String.offset((self.Length) as isize)) = ('\0' as libc::c_char);
                        (unsafe { self.Flag_To_Redraw() });
                    }
                    break 'switch;
                }
                _ => {
                    if ((((unsafe { String_Pixel_Width_9((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_10((ascii as libc::c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_15((ascii as i32)) }) != 0))
                        && ((ascii as i32) != ((' ' as libc::c_char) as i32))
                    {
                        break 'switch;
                    }
                    if ((ascii as i32) == ((' ' as libc::c_char) as i32)) && ((self.Length) == (0))
                    {
                        break 'switch;
                    }
                    if ((unsafe {
                        let _a: EditClass_EditStyle = self.EditFlags;
                        operator_bitand_16(_a, EditClass_EditStyle_UPPERCASE)
                    }) != 0)
                        && ((unsafe { isalpha_17((ascii as i32)) }) != 0)
                    {
                        ascii = (({
                            let mut __tmp_0 = { (ascii as i32) };
                            if (0..=255).contains(&__tmp_0) {
                                (__tmp_0 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_0
                            }
                        }) as KeyASCIIType);
                    }
                    if ((((!((unsafe {
                        let _a: EditClass_EditStyle = self.EditFlags;
                        operator_bitand_16(_a, EditClass_EditStyle_NUMERIC)
                    }) != 0))
                        || (!((unsafe { isdigit_18((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { isalpha_17((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_MISC)
                        }) != 0))
                            || ((unsafe { isalnum_19((ascii as i32)) }) != 0)))
                        && ((ascii as i32) != ((' ' as libc::c_char) as i32))
                    {
                        break 'switch;
                    }
                    (*self.String.offset((self.Length.postfix_inc()) as isize)) =
                        (ascii as libc::c_char);
                    (*self.String.offset((self.Length) as isize)) = ('\0' as libc::c_char);
                    (unsafe { self.Flag_To_Redraw() });
                    break 'switch;
                }
            }
        };
        return (true);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_11(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_12() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (self.IsReadOnly != 0) {
            return ((false) as i32);
        }
        if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            flags &= (!(GadgetClass_FlagEnum_LEFTPRESS as i32) as u32);
            (unsafe { self.Set_Focus() });
            (unsafe { self.Flag_To_Redraw() });
        }
        if (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            && (unsafe { self.Has_Focus() })
        {
            if (((*key) as i32) == (KeyNumType_KN_ESC as i32)) {
                (unsafe { self.Clear_Focus() });
                flags = 0_u32;
            } else {
                if (unsafe {
                    self.Handle_Key(
                        (unsafe {
                            KeyboardClass::To_ASCII(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_1,
                                ))),
                                (*key),
                            )
                        }),
                    )
                }) {
                    flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                    (*key) = KeyNumType_KN_NONE;
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        }
        (unsafe { self.Set_Focus() });
    }
}
unsafe impl GadgetClass for ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !(self.Peer).is_null() {
            (unsafe {
                let _arg2: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _arg2)
            });
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !(self.Peer).is_null() {
            (unsafe {
                let _arg2: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _arg2)
            });
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_22);
    std::cell::LazyCell::force(&*&raw const SeenBuff_3);
    std::cell::LazyCell::force(&*&raw const OtherPage_23);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const StuckOn_6);
    std::cell::LazyCell::force(&*&raw const Focused_7);
    std::cell::LazyCell::force(&*&raw const ColorScheme_8);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_4);
    std::cell::LazyCell::force(&*&raw const FontHeight_5);
    std::cell::LazyCell::force(&*&raw const EditStubAscii_24);
    std::cell::LazyCell::force(&*&raw const KeyboardStub_25);
    std::cell::LazyCell::force(&*&raw const Keyboard_1);
}
