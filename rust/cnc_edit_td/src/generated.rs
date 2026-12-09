use std::ffi::{c_char, c_void};
use cnc_support::libcshim::cnc_strlen;
use cnc_support::postfix::*;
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
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    /// `GADGET.H:138`'s empty base body, which cpp2rust dropped because the
    /// stub declares it inline.
    pub unsafe fn Peer_To_Peer(&mut self, _flags: u32, _key: *mut KeyNumType,
                               _from: *mut ControlClass) {}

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
        return (*ColorScheme_9_get_mut());
    }
pub unsafe fn Action(&mut self, mut flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            (*StuckOn_7_get_mut()) =
                (self as *mut GadgetClass);
        }
        if ((*StuckOn_7_get_mut())
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*StuckOn_7_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Set_Focus(&mut self) {
        if !(*Focused_8_get_mut()).is_null() {
            (unsafe {
                (*(*Focused_8_get_mut())).Flag_To_Redraw()
            });
            (unsafe {
                (*(*Focused_8_get_mut())).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*Focused_8_get_mut()) = (self as *mut GadgetClass);
    }
pub unsafe fn Clear_Focus(&mut self) {
        if ((*Focused_8_get_mut())
            == (self as *mut GadgetClass))
        {
            self.Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*Focused_8_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*Focused_8_get_mut()));
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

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
        // `CONTROL.CPP:70-74`: the flattened base is
        // `GadgetClass(x, y, w, h, flags, sticky)` over an identical layout.
        GadgetClass::construct(
            this as *mut GadgetClass, x, y, w, h, flags, sticky,
        );
        (&raw mut (*this).ID).write((id as u32));
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
pub unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });;
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
            } else {
            }
            return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });
        }
        return ((false) as i32);
    }
}

pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
#[repr(C)]
#[derive(Clone)]
pub struct EditClass {
    // The shipped bases, flattened in C++ order: GadgetClass's region first,
    // then ControlClass's ID and Peer link.
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    Peer: *mut GadgetClass,

    TextFlags: u16,
    EditFlags: EditClass_EditStyle,
    String: *mut c_char,
    MaxLength: i32,
    Length: i32,
    Color: i32,
    IsReadOnly: i32,
}
impl EditClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut c_char,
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
        // `EDIT.CPP:80-81`: `ControlClass(id, x, y, w, h, LEFTPRESS)` first.
        ControlClass::construct(
            this as *mut ControlClass,
            (id as u32),
            x,
            y,
            w,
            h,
            (GadgetClass_FlagEnum_LEFTPRESS as u32),
            0,
        );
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
                )
            });
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*FontHeight_4_get_mut()) as i32) + (2));
            }
            if ((w) == (-1_i32)) {
                if ((cnc_strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        (((unsafe { String_Pixel_Width_11(((*this).String).cast_const()) })
                            .wrapping_add(6_u32)) as i32);
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_12(('X' as c_char)) })
                        + (*FontXSpacing_3_get_mut()))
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
pub unsafe fn Set_Text(&mut self, text: *mut c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((cnc_strlen((self.String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        if ((*FontPtr_5_get_mut())
            == (*GradFont6Ptr_6_get_mut()))
        {
            let mut flags: u16 = 0_u16;
            if (unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) {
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
            if ((unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) && (((cnc_strlen(text)) as i32) < (self.MaxLength)))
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
                let _fore: i32 = (if (unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) {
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
            if ((unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) && (((cnc_strlen(text)) as i32) < (self.MaxLength)))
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
pub unsafe fn Handle_Key(&mut self, mut ascii: KeyASCIIType) -> bool {
        'switch: {
            match { (ascii as i32) } {
                __v if __v == 0 => {
                    break 'switch;
                }
                __v if __v == (KeyASCIIType_KA_RETURN as i32) => {
                    (unsafe { GadgetClass::Clear_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) });
                    return (false);
                }
                __v if __v == (KeyASCIIType_KA_BACKSPACE as i32) => {
                    if (self.Length != 0) {
                        self.Length.postfix_dec();
                        (*self.String.offset((self.Length) as isize)) = ('\0' as c_char);
                        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
                    }
                    break 'switch;
                }
                _ => {
                    if ((((unsafe { String_Pixel_Width_11((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_12((ascii as c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_17((ascii as i32)) }) != 0))
                        && ((ascii as i32) != ((' ' as c_char) as i32))
                    {
                        break 'switch;
                    }
                    if ((ascii as i32) == ((' ' as c_char) as i32)) && ((self.Length) == (0))
                    {
                        break 'switch;
                    }
                    if ((unsafe {
                        let _a: EditClass_EditStyle = self.EditFlags;
                        operator_bitand_18(_a, EditClass_EditStyle_UPPERCASE)
                    }) != 0)
                        && ((unsafe { cnc_isalpha((ascii as i32)) }) != 0)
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
                        || (!((unsafe { cnc_isdigit((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { cnc_isalpha((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_18(_a, EditClass_EditStyle_MISC)
                        }) != 0))
                            || ((unsafe { cnc_isalnum((ascii as i32)) }) != 0)))
                        && ((ascii as i32) != ((' ' as c_char) as i32))
                    {
                        break 'switch;
                    }
                    (*self.String.offset((self.Length.postfix_inc()) as isize)) =
                        (ascii as c_char);
                    (*self.String.offset((self.Length) as isize)) = ('\0' as c_char);
                    (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
                    break 'switch;
                }
            }
        };
        return (true);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut EditClass as *mut ControlClass), forced) }) != 0) {
            if ((*LogicPage_1_get_mut())
                == (&raw mut (*SeenBuff_2_get_mut())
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
                let _text: *const c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*LogicPage_1_get_mut())
                == (&raw mut (*SeenBuff_2_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_14() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (self.IsReadOnly != 0) {
            return ((false) as i32);
        }
        if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            flags &= (!(GadgetClass_FlagEnum_LEFTPRESS as i32) as u32);
            (unsafe { GadgetClass::Set_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) });
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
        }
        if (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            && (unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) })
        {
            if (((*key) as i32) == (KeyNumType_KN_ESC as i32)) {
                (unsafe { GadgetClass::Clear_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) });
                flags = 0_u32;
            } else {
                let mut ascii: KeyASCIIType =
                    ((((unsafe { Keyboard::To_ASCII((*key)) }) as i32) & (255)) as KeyASCIIType);
                if (((((*key) as i32) & (4096)) != 0)
                    && ((ascii as i32) >= (('0' as c_char) as i32)))
                    && ((ascii as i32) <= (('9' as c_char) as i32))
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
                        && ((ascii as i32) >= ((' ' as c_char) as i32)))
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
        return (unsafe { ControlClass::Action(&mut *(self as *mut EditClass as *mut ControlClass), flags, key) });
    }
pub unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_15(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_BOX, true)
        });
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_24_SyncCell<T> {}
unsafe impl<T> Send for Record_24_SyncCell<T> {}

unsafe fn __static_init_Record_24() -> Record_24_SyncCell<CNC_Edit_Record> {
    Record_24_SyncCell(unsafe {  <CNC_Edit_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_24: std::sync::OnceLock<Record_24_SyncCell<CNC_Edit_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_24_get() -> &'static CNC_Edit_Record {
    &Record_24.get_or_init(|| unsafe { __static_init_Record_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_24_get_mut() -> &'static mut CNC_Edit_Record {
    let cell = Record_24.get_or_init(|| unsafe { __static_init_Record_24() });
    &mut (*(cell as *const Record_24_SyncCell<CNC_Edit_Record> as *mut Record_24_SyncCell<CNC_Edit_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_2_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_2_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_2_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_2() -> SeenBuff_2_SyncCell<GraphicViewPortClass> {
    SeenBuff_2_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_2: std::sync::OnceLock<SeenBuff_2_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_2_get() -> &'static GraphicViewPortClass {
    &SeenBuff_2.get_or_init(|| unsafe { __static_init_SeenBuff_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_2_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_2.get_or_init(|| unsafe { __static_init_SeenBuff_2() });
    &mut (*(cell as *const SeenBuff_2_SyncCell<GraphicViewPortClass> as *mut SeenBuff_2_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_25_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_25_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_25_SyncCell<T> {}

unsafe fn __static_init_OtherPage_25() -> OtherPage_25_SyncCell<GraphicViewPortClass> {
    OtherPage_25_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OtherPage_25: std::sync::OnceLock<OtherPage_25_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_25_get() -> &'static GraphicViewPortClass {
    &OtherPage_25.get_or_init(|| unsafe { __static_init_OtherPage_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_25_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_25.get_or_init(|| unsafe { __static_init_OtherPage_25() });
    &mut (*(cell as *const OtherPage_25_SyncCell<GraphicViewPortClass> as *mut OtherPage_25_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_1_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_1_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_1_SyncCell<T> {}

unsafe fn __static_init_LogicPage_1() -> LogicPage_1_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_1_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_2_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_1: std::sync::OnceLock<LogicPage_1_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_1_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_1.get_or_init(|| unsafe { __static_init_LogicPage_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_1_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_1.get_or_init(|| unsafe { __static_init_LogicPage_1() });
    &mut (*(cell as *const LogicPage_1_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_1_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_7_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_7_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_7_SyncCell<T> {}

unsafe fn __static_init_StuckOn_7() -> StuckOn_7_SyncCell<*mut GadgetClass> {
    StuckOn_7_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_7: std::sync::OnceLock<StuckOn_7_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_7_get() -> &'static *mut GadgetClass {
    &StuckOn_7.get_or_init(|| unsafe { __static_init_StuckOn_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_7_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_7.get_or_init(|| unsafe { __static_init_StuckOn_7() });
    &mut (*(cell as *const StuckOn_7_SyncCell<*mut GadgetClass> as *mut StuckOn_7_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_8_SyncCell<T> {}
unsafe impl<T> Send for Focused_8_SyncCell<T> {}

unsafe fn __static_init_Focused_8() -> Focused_8_SyncCell<*mut GadgetClass> {
    Focused_8_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Focused_8: std::sync::OnceLock<Focused_8_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_8_get() -> &'static *mut GadgetClass {
    &Focused_8.get_or_init(|| unsafe { __static_init_Focused_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_8_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_8.get_or_init(|| unsafe { __static_init_Focused_8() });
    &mut (*(cell as *const Focused_8_SyncCell<*mut GadgetClass> as *mut Focused_8_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorScheme_9_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorScheme_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorScheme_9_SyncCell<T> {}
unsafe impl<T> Send for ColorScheme_9_SyncCell<T> {}

unsafe fn __static_init_ColorScheme_9() -> ColorScheme_9_SyncCell<*mut RemapControlType> {
    ColorScheme_9_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ColorScheme_9: std::sync::OnceLock<ColorScheme_9_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_9_get() -> &'static *mut RemapControlType {
    &ColorScheme_9.get_or_init(|| unsafe { __static_init_ColorScheme_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_9_get_mut() -> &'static mut *mut RemapControlType {
    let cell = ColorScheme_9.get_or_init(|| unsafe { __static_init_ColorScheme_9() });
    &mut (*(cell as *const ColorScheme_9_SyncCell<*mut RemapControlType> as *mut ColorScheme_9_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_3_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_3_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_3() -> FontXSpacing_3_SyncCell<i32> {
    FontXSpacing_3_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_3: std::sync::OnceLock<FontXSpacing_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_3_get() -> &'static i32 {
    &FontXSpacing_3.get_or_init(|| unsafe { __static_init_FontXSpacing_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_3_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_3.get_or_init(|| unsafe { __static_init_FontXSpacing_3() });
    &mut (*(cell as *const FontXSpacing_3_SyncCell<i32> as *mut FontXSpacing_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_4_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_4_SyncCell<T> {}

unsafe fn __static_init_FontHeight_4() -> FontHeight_4_SyncCell<c_char> {
    FontHeight_4_SyncCell(unsafe {  (12 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_4: std::sync::OnceLock<FontHeight_4_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get() -> &'static c_char {
    &FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get_mut() -> &'static mut c_char {
    let cell = FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() });
    &mut (*(cell as *const FontHeight_4_SyncCell<c_char> as *mut FontHeight_4_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontPtr_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontPtr_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontPtr_5_SyncCell<T> {}
unsafe impl<T> Send for FontPtr_5_SyncCell<T> {}

unsafe fn __static_init_FontPtr_5() -> FontPtr_5_SyncCell<*mut c_void> {
    FontPtr_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FontPtr_5: std::sync::OnceLock<FontPtr_5_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_5_get() -> &'static *mut c_void {
    &FontPtr_5.get_or_init(|| unsafe { __static_init_FontPtr_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontPtr_5_get_mut() -> &'static mut *mut c_void {
    let cell = FontPtr_5.get_or_init(|| unsafe { __static_init_FontPtr_5() });
    &mut (*(cell as *const FontPtr_5_SyncCell<*mut c_void> as *mut FontPtr_5_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GradFont6Ptr_6_SyncCell<T>(T);
impl<T> std::ops::Deref for GradFont6Ptr_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GradFont6Ptr_6_SyncCell<T> {}
unsafe impl<T> Send for GradFont6Ptr_6_SyncCell<T> {}

unsafe fn __static_init_GradFont6Ptr_6() -> GradFont6Ptr_6_SyncCell<*mut c_void> {
    GradFont6Ptr_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GradFont6Ptr_6: std::sync::OnceLock<GradFont6Ptr_6_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_6_get() -> &'static *mut c_void {
    &GradFont6Ptr_6.get_or_init(|| unsafe { __static_init_GradFont6Ptr_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_6_get_mut() -> &'static mut *mut c_void {
    let cell = GradFont6Ptr_6.get_or_init(|| unsafe { __static_init_GradFont6Ptr_6() });
    &mut (*(cell as *const GradFont6Ptr_6_SyncCell<*mut c_void> as *mut GradFont6Ptr_6_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditStubAscii_26_SyncCell<T>(T);
impl<T> std::ops::Deref for EditStubAscii_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditStubAscii_26_SyncCell<T> {}
unsafe impl<T> Send for EditStubAscii_26_SyncCell<T> {}

unsafe fn __static_init_EditStubAscii_26() -> EditStubAscii_26_SyncCell<i32> {
    EditStubAscii_26_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static EditStubAscii_26: std::sync::OnceLock<EditStubAscii_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditStubAscii_26_get() -> &'static i32 {
    &EditStubAscii_26.get_or_init(|| unsafe { __static_init_EditStubAscii_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditStubAscii_26_get_mut() -> &'static mut i32 {
    let cell = EditStubAscii_26.get_or_init(|| unsafe { __static_init_EditStubAscii_26() });
    &mut (*(cell as *const EditStubAscii_26_SyncCell<i32> as *mut EditStubAscii_26_SyncCell<i32>)).0
}
impl Keyboard {
pub unsafe fn Get() -> KeyNumType {
        return KeyNumType_KN_NONE;
    }
pub unsafe fn Check() -> KeyNumType {
        return KeyNumType_KN_NONE;
    }
pub unsafe fn To_ASCII(mut key: KeyNumType) -> KeyASCIIType {
        return (((*EditStubAscii_26_get_mut()) & (255))
            as KeyASCIIType);
    }
pub unsafe fn Clear() {}
pub unsafe fn Stuff(mut key: KeyNumType) {}
pub unsafe fn Down(mut key: KeyNumType) -> i32 {
        return 0;
    }
pub unsafe fn Mouse_X() -> i32 {
        return 0;
    }
pub unsafe fn Mouse_Y() -> i32 {
        return 0;
    }
}

pub unsafe fn Conditional_Hide_Mouse_13(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*Record_24_get_mut())
        .HideMouseCalls
        .postfix_inc();
    (*Record_24_get_mut()).HideMouseX1 = x1;
    (*Record_24_get_mut()).HideMouseY1 = y1;
    (*Record_24_get_mut()).HideMouseX2 = x2;
    (*Record_24_get_mut()).HideMouseY2 = y2;
}
pub unsafe fn Conditional_Show_Mouse_14() {
    (*Record_24_get_mut())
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
    (*Record_24_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*Record_24_get_mut()).DrawBoxX = x;
    (*Record_24_get_mut()).DrawBoxY = y;
    (*Record_24_get_mut()).DrawBoxW = w;
    (*Record_24_get_mut()).DrawBoxH = h;
    (*Record_24_get_mut()).DrawBoxStyle = (up as i32);
    (*Record_24_get_mut()).DrawBoxFilled = (filled as i32);
}
pub unsafe fn Conquer_Clip_Text_Print_16(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: i32,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*Record_24_get_mut())
        .DrawTextCalls
        .postfix_inc();
    (*Record_24_get_mut()).DrawTextLen =
        ((cnc_strlen(text)) as i32);
    (*Record_24_get_mut()).DrawTextX = (x as i32);
    (*Record_24_get_mut()).DrawTextY = (y as i32);
    (*Record_24_get_mut()).DrawTextColor = fore;
    (*Record_24_get_mut()).DrawTextFlags = (flag as i32);
    (*Record_24_get_mut()).DrawTextWidth = width;
}
pub unsafe fn Fancy_Text_Print_10(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    let _ = (text, x, y, fore, back, flag);
}
pub unsafe fn String_Pixel_Width_11(mut string: *const c_char) -> u32 {
    (*Record_24_get_mut())
        .StringWidthCalls
        .postfix_inc();
    (*Record_24_get_mut()).StringWidthLast =
        if !(string).is_null() {
            ((*string.offset((0) as isize)) as i32)
        } else {
            0
        };
    let mut w: u32 = ((if !(string).is_null() {
        (cnc_strlen(string)).wrapping_mul(7_usize)
    } else {
        0_usize
    }) as u32);
    (*Record_24_get_mut()).StringWidthResult = (w as i32);
    return w;
}
pub unsafe fn Char_Pixel_Width_12(mut chr: c_char) -> i32 {
    (*Record_24_get_mut())
        .CharWidthCalls
        .postfix_inc();
    (*Record_24_get_mut()).CharWidthLast = (chr as i32);
    (*Record_24_get_mut()).CharWidthResult = 7;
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
    return (&raw mut (*Record_24_get_mut())
        as *mut CNC_Edit_Record)
        .cast_const();
}
pub unsafe fn CNC_Edit_Record_Reset_28() {
    {
        let mut byte_0 = ((&raw mut (*Record_24_get_mut())
            as *mut CNC_Edit_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Edit_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_24_get_mut())
            as *mut CNC_Edit_Record) as *mut c_void)
    };
    (*Record_24_get_mut()).DrawMeForced = -1_i32;
    (*Record_24_get_mut()).DrawMeResult = -1_i32;
}
pub unsafe fn CNC_Edit_Set_Logic_Page_29(mut on_seen: i32) {
    (*LogicPage_1_get_mut()) = if (on_seen != 0) {
        (&raw mut (*SeenBuff_2_get_mut())
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*OtherPage_25_get_mut())
            as *mut GraphicViewPortClass)
    };
}
pub unsafe fn CNC_Edit_Set_Color_Scheme_30(mut scheme: *mut RemapControlType) {
    (*ColorScheme_9_get_mut()) = scheme;
}
pub unsafe fn CNC_Edit_Set_Font_31(mut height: i32, mut x_spacing: i32) {
    (*FontHeight_4_get_mut()) = (height as c_char);
    (*FontXSpacing_3_get_mut()) = x_spacing;
}
pub unsafe fn CNC_Edit_Set_Keyboard_Ascii_32(mut ascii: i32) {
    (*EditStubAscii_26_get_mut()) = ascii;
}
pub unsafe fn CNC_Edit_Reset_Focus_33() {
    (*Focused_8_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_Edit_Get_Focused_34() -> *mut c_void {
    return ((*Focused_8_get_mut()) as *mut c_void);
}

pub unsafe fn __cpp2rust_init_globals() {
    *Record_24_get();
    *SeenBuff_2_get();
    *OtherPage_25_get();
    *LogicPage_1_get();
    *StuckOn_7_get();
    *Focused_8_get();
    *ColorScheme_9_get();
    *FontXSpacing_3_get();
    *FontHeight_4_get();
    *FontPtr_5_get();
    *GradFont6Ptr_6_get();
    *EditStubAscii_26_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the libc predicates, the stable state
// accessors the crate wrapper needs, and the harness knobs for the closure
// recorders defined in `editstub.cpp`.
// ---------------------------------------------------------------------------

/// `isgraph` over the shipped ASCII range: printable and not a space.
pub unsafe fn isgraph_17(c: i32) -> i32 {
    (((0x21..=0x7e).contains(&c)) as i32)
}

/// `isalpha`, ASCII.
pub unsafe fn cnc_isalpha(c: i32) -> i32 {
    (((0x41..=0x5a).contains(&c) || (0x61..=0x7a).contains(&c)) as i32)
}

/// `isdigit`, ASCII.
pub unsafe fn cnc_isdigit(c: i32) -> i32 {
    (((0x30..=0x39).contains(&c)) as i32)
}

/// `isalnum`, ASCII.
pub unsafe fn cnc_isalnum(c: i32) -> i32 {
    ((cnc_isalpha(c) != 0 || cnc_isdigit(c) != 0) as i32)
}

pub unsafe fn cnc_edit_record_ptr() -> *const CNC_Edit_Record {
    Record_24_get()
}

/// Clear the recorder and put a sentinel in every argument slot, mirroring
/// `CNC_Edit_Record_Reset` in `editstub.cpp`.
pub unsafe fn cnc_edit_record_reset() {
    *Record_24_get_mut() = CNC_Edit_Record::default();
    let r = Record_24_get_mut();
    r.DrawMeForced = -1;
    r.DrawMeResult = -1;
}

pub unsafe fn cnc_edit_set_logic_page(on_seen: i32) {
    *LogicPage_1_get_mut() = if on_seen != 0 {
        &raw mut (*SeenBuff_2_get_mut())
    } else {
        &raw mut (*OtherPage_25_get_mut())
    };
}

pub unsafe fn cnc_edit_set_color_scheme(scheme: *mut RemapControlType) {
    *ColorScheme_9_get_mut() = scheme;
}

pub unsafe fn cnc_edit_set_font(height: i32, x_spacing: i32) {
    *FontHeight_4_get_mut() = (height as c_char);
    *FontXSpacing_3_get_mut() = x_spacing;
}

pub unsafe fn cnc_edit_set_keyboard_ascii(ascii: i32) {
    *EditStubAscii_26_get_mut() = ascii;
}

pub unsafe fn cnc_edit_reset_focus() {
    *Focused_8_get_mut() = std::ptr::null_mut();
    *StuckOn_7_get_mut() = std::ptr::null_mut();
}

pub unsafe fn cnc_edit_get_focused() -> *mut GadgetClass {
    *Focused_8_get_mut()
}

pub unsafe fn cnc_edit_get_x(this: *const EditClass) -> i32 { (*this).X }
pub unsafe fn cnc_edit_get_y(this: *const EditClass) -> i32 { (*this).Y }
pub unsafe fn cnc_edit_get_width(this: *const EditClass) -> i32 { (*this).Width }
pub unsafe fn cnc_edit_get_height(this: *const EditClass) -> i32 { (*this).Height }
pub unsafe fn cnc_edit_get_flags(this: *const EditClass) -> u32 { (*this).Flags }
pub unsafe fn cnc_edit_get_id(this: *const EditClass) -> u32 { (*this).ID }
pub unsafe fn cnc_edit_get_to_repaint(this: *const EditClass) -> u32 {
    (*this).IsToRepaint
}
pub unsafe fn cnc_edit_get_text(this: *const EditClass) -> *mut c_char {
    (*this).String
}
pub unsafe fn cnc_edit_get_max_length(this: *const EditClass) -> i32 {
    (*this).MaxLength
}
pub unsafe fn cnc_edit_get_length(this: *const EditClass) -> i32 {
    (*this).Length
}
pub unsafe fn cnc_edit_get_edit_flags(this: *const EditClass) -> u32 {
    (*this).EditFlags
}
pub unsafe fn cnc_edit_get_text_flags(this: *const EditClass) -> u16 {
    (*this).TextFlags
}
pub unsafe fn cnc_edit_get_color(this: *const EditClass) -> i32 {
    (*this).Color
}
pub unsafe fn cnc_edit_get_read_only(this: *const EditClass) -> i32 {
    (*this).IsReadOnly
}
pub unsafe fn cnc_edit_set_edit_flags(this: *mut EditClass, flags: u32) {
    (*this).EditFlags = flags;
}
pub unsafe fn cnc_edit_set_text_flags(this: *mut EditClass, flags: u16) {
    (*this).TextFlags = flags;
}
