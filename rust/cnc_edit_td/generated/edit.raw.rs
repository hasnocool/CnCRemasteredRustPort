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
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 4;
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub type CCPaletteType = u32;
pub const CCPaletteType_CC_GREEN: CCPaletteType = 3;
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
pub struct Keyboard {}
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
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_9));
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Set_Focus(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)) = (self as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8))
            == (self as *mut GadgetClass))
        {
            self.Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)));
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
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write((id as u32));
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
    Color: i32,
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
        (&raw mut (*this).Color).write(0_i32);
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags = flags;
        (*this).EditFlags = style;
        (*this).Color = (CCPaletteType_CC_GREEN as i32);
        (unsafe { (*this).Set_Text(text, max_len) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe {
                Fancy_Text_Print_10(
                    0,
                    0_u32,
                    0_u32,
                    (ColorType_TBLACK as u32),
                    (ColorType_TBLACK as u32),
                    (*this).TextFlags,
                    Box::new([]),
                )
            });
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32) + (2));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        (((unsafe { String_Pixel_Width_11(((*this).String).cast_const()) })
                            .wrapping_add(6_u32)) as i32);
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_12(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_3)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).IsReadOnly = 0;
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = color;
    }
    pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = rdonly;
    }
}
pub unsafe fn operator_bitor_22(
    mut a: EditClass_EditStyle,
    mut b: EditClass_EditStyle,
) -> EditClass_EditStyle {
    return (((a as i32) | (b as i32)) as EditClass_EditStyle);
}
pub unsafe fn operator_bitand_18(
    mut a: EditClass_EditStyle,
    mut b: EditClass_EditStyle,
) -> EditClass_EditStyle {
    return (((a as i32) & (b as i32)) as EditClass_EditStyle);
}
pub unsafe fn operator_bitnot_23(mut a: EditClass_EditStyle) -> EditClass_EditStyle {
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
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_5))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_6)))
        {
            let flags: u16 = 0_u16;
            if (unsafe { self.Has_Focus() }) {
                flags = (anon_0_TPF_BRIGHT_COLOR as u16);
            } else {
                flags = 0_u16;
            }
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: i32 = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_16(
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
                && ((((unsafe { String_Pixel_Width_11(text) }) as i32)
                    + ((unsafe { String_Pixel_Width_11(c"_".as_ptr()) }) as i32))
                    < ((self.Width) - (2)))
            {
                (unsafe {
                    let _x: u32 = (((self.X) + (1)) as u32)
                        .wrapping_add((unsafe { String_Pixel_Width_11(text) }));
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: i32 = self.Color;
                    let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                    Conquer_Clip_Text_Print_16(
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
        } else {
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: i32 = (if (unsafe { self.Has_Focus() }) {
                    ColorType_BLUE
                } else {
                    ColorType_WHITE
                } as i32);
                let _flag: u16 = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_16(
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
                && ((((unsafe { String_Pixel_Width_11(text) }) as i32)
                    + ((unsafe { String_Pixel_Width_11(c"_".as_ptr()) }) as i32))
                    < ((self.Width) - (2)))
            {
                (unsafe {
                    let _x: u32 = (((self.X) + (1)) as u32)
                        .wrapping_add((unsafe { String_Pixel_Width_11(text) }));
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = self.TextFlags;
                    Conquer_Clip_Text_Print_16(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (ColorType_BLUE as i32),
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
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
                    if ((((unsafe { String_Pixel_Width_11((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_12((ascii as libc::c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_17((ascii as i32)) }) != 0))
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
                        operator_bitand_18(_a, EditClass_EditStyle_UPPERCASE)
                    }) != 0)
                        && ((unsafe { isalpha_19((ascii as i32)) }) != 0)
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
                        operator_bitand_18(_a, EditClass_EditStyle_NUMERIC)
                    }) != 0))
                        || (!((unsafe { isdigit_20((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { isalpha_19((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_MISC)
                        }) != 0))
                            || ((unsafe { isalnum_21((ascii as i32)) }) != 0)))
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
    pub DrawMeForced: i32,
    pub DrawMeResult: i32,
    pub DrawBgCalls: i32,
    pub DrawTextCalls: i32,
    pub DrawTextLen: i32,
    pub DrawTextX: i32,
    pub DrawTextY: i32,
    pub DrawTextColor: i32,
    pub DrawTextFlags: i32,
    pub DrawTextWidth: i32,
    pub HideMouseCalls: i32,
    pub HideMouseX1: i32,
    pub HideMouseY1: i32,
    pub HideMouseX2: i32,
    pub HideMouseY2: i32,
    pub ShowCalls: i32,
    pub DrawBoxCalls: i32,
    pub DrawBoxX: i32,
    pub DrawBoxY: i32,
    pub DrawBoxW: i32,
    pub DrawBoxH: i32,
    pub DrawBoxStyle: i32,
    pub DrawBoxFilled: i32,
    pub StringWidthCalls: i32,
    pub StringWidthLast: i32,
    pub StringWidthResult: i32,
    pub CharWidthCalls: i32,
    pub CharWidthLast: i32,
    pub CharWidthResult: i32,
    pub FontHeight: i32,
    pub FontXSpacing: i32,
}
pub static mut Record_24: std::cell::LazyCell<CNC_Edit_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Edit_Record>::default() });
pub static mut SeenBuff_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut OtherPage_25: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_1: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
            as *mut GraphicViewPortClass)
    });
pub static mut StuckOn_7: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Focused_8: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ColorScheme_9: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FontXSpacing_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut FontHeight_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (12 as libc::c_char) });
pub static mut FontPtr_5: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GradFont6Ptr_6: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut EditStubAscii_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl Keyboard {
    pub unsafe fn Get() -> KeyNumType {
        return KeyNumType_KN_NONE;
    }
}
impl Keyboard {
    pub unsafe fn Check() -> KeyNumType {
        return KeyNumType_KN_NONE;
    }
}
impl Keyboard {
    pub unsafe fn To_ASCII(mut key: KeyNumType) -> KeyASCIIType {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut EditStubAscii_26)) & (255))
            as KeyASCIIType);
    }
}
impl Keyboard {
    pub unsafe fn Clear() {}
}
impl Keyboard {
    pub unsafe fn Stuff(mut key: KeyNumType) {}
}
impl Keyboard {
    pub unsafe fn Down(mut key: KeyNumType) -> i32 {
        return 0;
    }
}
impl Keyboard {
    pub unsafe fn Mouse_X() -> i32 {
        return 0;
    }
}
impl Keyboard {
    pub unsafe fn Mouse_Y() -> i32 {
        return 0;
    }
}
pub unsafe fn Conditional_Hide_Mouse_13(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .HideMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).HideMouseX1 = x1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).HideMouseY1 = y1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).HideMouseX2 = x2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).HideMouseY2 = y2;
}
pub unsafe fn Conditional_Show_Mouse_14() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn Draw_Box_15(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxH = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxStyle = (up as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawBoxFilled = (filled as i32);
}
pub unsafe fn Conquer_Clip_Text_Print_16(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: i32,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .DrawTextCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextLen =
        ((libc::strlen(text)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextX = (x as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextY = (y as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextColor = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextFlags = (flag as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawTextWidth = width;
}
pub unsafe fn Fancy_Text_Print_10(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
}
pub unsafe fn String_Pixel_Width_11(mut string: *const libc::c_char) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .StringWidthCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).StringWidthLast =
        if !(string).is_null() {
            ((*string.offset((0) as isize)) as i32)
        } else {
            0
        };
    let mut w: u32 = ((if !(string).is_null() {
        (libc::strlen(string)).wrapping_mul(7_usize)
    } else {
        0_usize
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).StringWidthResult = (w as i32);
    return w;
}
pub unsafe fn Char_Pixel_Width_12(mut chr: libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        .CharWidthCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).CharWidthLast = (chr as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).CharWidthResult = 7;
    return 7;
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
    }
}
pub unsafe fn CNC_Edit_Record_Get_27() -> *const CNC_Edit_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
        as *mut CNC_Edit_Record)
        .cast_const();
}
pub unsafe fn CNC_Edit_Record_Reset_28() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
            as *mut CNC_Edit_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Edit_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24))
            as *mut CNC_Edit_Record) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawMeForced = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_24)).DrawMeResult = -1_i32;
}
pub unsafe fn CNC_Edit_Set_Logic_Page_29(mut on_seen: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1)) = if (on_seen != 0) {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OtherPage_25))
            as *mut GraphicViewPortClass)
    };
}
pub unsafe fn CNC_Edit_Set_Color_Scheme_30(mut scheme: *mut RemapControlType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_9)) = scheme;
}
pub unsafe fn CNC_Edit_Set_Font_31(mut height: i32, mut x_spacing: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) = (height as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_3)) = x_spacing;
}
pub unsafe fn CNC_Edit_Set_Keyboard_Ascii_32(mut ascii: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EditStubAscii_26)) = ascii;
}
pub unsafe fn CNC_Edit_Reset_Focus_33() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)) = std::ptr::null_mut();
}
pub unsafe fn CNC_Edit_Get_Focused_34() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_8)) as *mut ::libc::c_void);
}
unsafe impl ControlClass for EditClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_13(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_14() });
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
                let ascii: KeyASCIIType =
                    ((((unsafe { Keyboard::To_ASCII((*key)) }) as i32) & (255)) as KeyASCIIType);
                if (((((*key) as i32) & (4096)) != 0)
                    && ((ascii as i32) >= (('0' as libc::c_char) as i32)))
                    && ((ascii as i32) <= (('9' as libc::c_char) as i32))
                {
                    (*key) = ((((*key) as i32) & (!4096)) as KeyNumType);
                    if (!(((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0))
                        && (!(((flags) & (GadgetClass_FlagEnum_RIGHTRELEASE as u32)) != 0))
                    {
                        if (unsafe { self.Handle_Key(ascii) }) {
                            flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                            (*key) = KeyNumType_KN_NONE;
                        }
                    }
                } else {
                    if ((((!((((*key) as i32) & (4096)) != 0))
                        && ((ascii as i32) >= ((' ' as libc::c_char) as i32)))
                        && ((ascii as i32) <= (127)))
                        || (((*key) as i32) == (KeyNumType_KN_RETURN as i32)))
                        || (((*key) as i32) == (KeyNumType_KN_BACKSPACE as i32))
                    {
                        if (!(((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0))
                            && (!(((flags) & (GadgetClass_FlagEnum_RIGHTRELEASE as u32)) != 0))
                        {
                            if (unsafe { self.Handle_Key((unsafe { Keyboard::To_ASCII((*key)) })) })
                            {
                                flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                                (*key) = KeyNumType_KN_NONE;
                            }
                        }
                    } else {
                        flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                        (*key) = KeyNumType_KN_NONE;
                    }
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
            Draw_Box_15(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_BOX, true)
        });
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_5))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_6)))
        {
            let flags: u16 = 0_u16;
            if (unsafe { self.Has_Focus() }) {
                flags = (anon_0_TPF_BRIGHT_COLOR as u16);
            } else {
                flags = 0_u16;
            }
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: i32 = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_16(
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
                && ((((unsafe { String_Pixel_Width_11(text) }) as i32)
                    + ((unsafe { String_Pixel_Width_11(c"_".as_ptr()) }) as i32))
                    < ((self.Width) - (2)))
            {
                (unsafe {
                    let _x: u32 = (((self.X) + (1)) as u32)
                        .wrapping_add((unsafe { String_Pixel_Width_11(text) }));
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: i32 = self.Color;
                    let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                    Conquer_Clip_Text_Print_16(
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
        } else {
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: i32 = (if (unsafe { self.Has_Focus() }) {
                    ColorType_BLUE
                } else {
                    ColorType_WHITE
                } as i32);
                let _flag: u16 = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_16(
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
                && ((((unsafe { String_Pixel_Width_11(text) }) as i32)
                    + ((unsafe { String_Pixel_Width_11(c"_".as_ptr()) }) as i32))
                    < ((self.Width) - (2)))
            {
                (unsafe {
                    let _x: u32 = (((self.X) + (1)) as u32)
                        .wrapping_add((unsafe { String_Pixel_Width_11(text) }));
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = self.TextFlags;
                    Conquer_Clip_Text_Print_16(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (ColorType_BLUE as i32),
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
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
                    if ((((unsafe { String_Pixel_Width_11((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_12((ascii as libc::c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_17((ascii as i32)) }) != 0))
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
                        operator_bitand_18(_a, EditClass_EditStyle_UPPERCASE)
                    }) != 0)
                        && ((unsafe { isalpha_19((ascii as i32)) }) != 0)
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
                        operator_bitand_18(_a, EditClass_EditStyle_NUMERIC)
                    }) != 0))
                        || (!((unsafe { isdigit_20((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { isalpha_19((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_MISC)
                        }) != 0))
                            || ((unsafe { isalnum_21((ascii as i32)) }) != 0)))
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_13(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_14() });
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
                let ascii: KeyASCIIType =
                    ((((unsafe { Keyboard::To_ASCII((*key)) }) as i32) & (255)) as KeyASCIIType);
                if (((((*key) as i32) & (4096)) != 0)
                    && ((ascii as i32) >= (('0' as libc::c_char) as i32)))
                    && ((ascii as i32) <= (('9' as libc::c_char) as i32))
                {
                    (*key) = ((((*key) as i32) & (!4096)) as KeyNumType);
                    if (!(((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0))
                        && (!(((flags) & (GadgetClass_FlagEnum_RIGHTRELEASE as u32)) != 0))
                    {
                        if (unsafe { self.Handle_Key(ascii) }) {
                            flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                            (*key) = KeyNumType_KN_NONE;
                        }
                    }
                } else {
                    if ((((!((((*key) as i32) & (4096)) != 0))
                        && ((ascii as i32) >= ((' ' as libc::c_char) as i32)))
                        && ((ascii as i32) <= (127)))
                        || (((*key) as i32) == (KeyNumType_KN_RETURN as i32)))
                        || (((*key) as i32) == (KeyNumType_KN_BACKSPACE as i32))
                    {
                        if (!(((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0))
                            && (!(((flags) & (GadgetClass_FlagEnum_RIGHTRELEASE as u32)) != 0))
                        {
                            if (unsafe { self.Handle_Key((unsafe { Keyboard::To_ASCII((*key)) })) })
                            {
                                flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                                (*key) = KeyNumType_KN_NONE;
                            }
                        }
                    } else {
                        flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
                        (*key) = KeyNumType_KN_NONE;
                    }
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
            Draw_Box_15(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_BOX, true)
        });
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
            } else {
            }
            return (unsafe { self.Action(flags, key) });
        }
        return ((false) as i32);
    }
    unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
            } else {
            }
            return (unsafe { self.Action(flags, key) });
        }
        return ((false) as i32);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_24);
    std::cell::LazyCell::force(&*&raw const SeenBuff_2);
    std::cell::LazyCell::force(&*&raw const OtherPage_25);
    std::cell::LazyCell::force(&*&raw const LogicPage_1);
    std::cell::LazyCell::force(&*&raw const StuckOn_7);
    std::cell::LazyCell::force(&*&raw const Focused_8);
    std::cell::LazyCell::force(&*&raw const ColorScheme_9);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_3);
    std::cell::LazyCell::force(&*&raw const FontHeight_4);
    std::cell::LazyCell::force(&*&raw const FontPtr_5);
    std::cell::LazyCell::force(&*&raw const GradFont6Ptr_6);
    std::cell::LazyCell::force(&*&raw const EditStubAscii_26);
}
