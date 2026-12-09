use std::ffi::{c_char, c_void};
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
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
        return (*ColorScheme_8_get_mut());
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
            (*StuckOn_6_get_mut()) =
                (self as *mut GadgetClass);
        }
        if ((*StuckOn_6_get_mut())
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*StuckOn_6_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Set_Focus(&mut self) {
        if !(*Focused_7_get_mut()).is_null() {
            (unsafe {
                (*(*Focused_7_get_mut())).Flag_To_Redraw()
            });
            (unsafe {
                (*(*Focused_7_get_mut())).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*Focused_7_get_mut()) = (self as *mut GadgetClass);
    }
pub unsafe fn Clear_Focus(&mut self) {
        if ((*Focused_7_get_mut())
            == (self as *mut GadgetClass))
        {
            self.Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*Focused_7_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*Focused_7_get_mut()));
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
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
pub unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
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
        return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });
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
    Color: *mut RemapControlType,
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
        (&raw mut (*this).Color).write(std::ptr::null_mut());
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
        (*this).TextFlags = (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16);
        (*this).EditFlags = style;
        (unsafe { (*this).Set_Text(text, max_len) });
        (*this).Color = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*FontHeight_5_get_mut()) as i32) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((cnc_strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        (((unsafe { String_Pixel_Width_9(((*this).String).cast_const()) })
                            .wrapping_add(6_u32)) as i32);
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_10(('X' as c_char)) })
                        + (*FontXSpacing_4_get_mut()))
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
pub unsafe fn Set_Text(&mut self, text: *mut c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((cnc_strlen((self.String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
    }
pub unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_13(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        let mut flags: u16 = 0_u16;
        if (unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) {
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
        if ((unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) }) && (((cnc_strlen(text)) as i32) < (self.MaxLength)))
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
                    if ((((unsafe { String_Pixel_Width_9((self.String).cast_const()) }) as i32)
                        + (unsafe { Char_Pixel_Width_10((ascii as c_char)) }))
                        >= ((self.Width) - (2)))
                    {
                        break 'switch;
                    }
                    if ((self.Length) >= (self.MaxLength)) {
                        break 'switch;
                    }
                    if (!((unsafe { isgraph_15((ascii as i32)) }) != 0))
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
                        operator_bitand_16(_a, EditClass_EditStyle_UPPERCASE)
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
                        operator_bitand_16(_a, EditClass_EditStyle_NUMERIC)
                    }) != 0))
                        || (!((unsafe { cnc_isdigit((ascii as i32)) }) != 0)))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_ALPHA)
                        }) != 0))
                            || (!((unsafe { cnc_isalpha((ascii as i32)) }) != 0))))
                        && ((!((unsafe {
                            let _a: EditClass_EditStyle = self.EditFlags;
                            operator_bitand_16(_a, EditClass_EditStyle_MISC)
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
pub unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((cnc_strlen((self.String).cast_const())) as i32);
        }
        (unsafe { GadgetClass::Set_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) });
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut EditClass as *mut ControlClass), forced) }) != 0) {
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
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
                let _text: *const c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_12() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Get_Text(&mut self) -> *mut c_char {
        return (self.String);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (self.IsReadOnly != 0) {
            return ((false) as i32);
        }
        if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            flags &= (!(GadgetClass_FlagEnum_LEFTPRESS as i32) as u32);
            (unsafe { EditClass::Set_Focus(self) });
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut EditClass as *mut GadgetClass)) });
        }
        if (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            && (unsafe { GadgetClass::Has_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) })
        {
            if (((*key) as i32) == (KeyNumType_KN_ESC as i32)) {
                (unsafe { GadgetClass::Clear_Focus(&mut *(self as *mut EditClass as *mut GadgetClass)) });
                flags = 0_u32;
            } else {
                if (unsafe {
                    self.Handle_Key(
                        (unsafe {
                            KeyboardClass::To_ASCII(
                                &raw mut (*(*Keyboard_1_get_mut())),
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
        return (unsafe { ControlClass::Action(&mut *(self as *mut EditClass as *mut ControlClass), flags, key) });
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    pub PrintText: *const c_char,
    pub PixelCalls: i32,
    pub PixelWidth: u32,
    pub PixelText: *const c_char,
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_22_SyncCell<T> {}
unsafe impl<T> Send for Record_22_SyncCell<T> {}

unsafe fn __static_init_Record_22() -> Record_22_SyncCell<CNC_Edit_Record> {
    Record_22_SyncCell(unsafe {  <CNC_Edit_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_22: std::sync::OnceLock<Record_22_SyncCell<CNC_Edit_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_22_get() -> &'static CNC_Edit_Record {
    &Record_22.get_or_init(|| unsafe { __static_init_Record_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_22_get_mut() -> &'static mut CNC_Edit_Record {
    let cell = Record_22.get_or_init(|| unsafe { __static_init_Record_22() });
    &mut (*(cell as *const Record_22_SyncCell<CNC_Edit_Record> as *mut Record_22_SyncCell<CNC_Edit_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_3_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_3_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_3() -> SeenBuff_3_SyncCell<GraphicViewPortClass> {
    SeenBuff_3_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_3: std::sync::OnceLock<SeenBuff_3_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get() -> &'static GraphicViewPortClass {
    &SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() });
    &mut (*(cell as *const SeenBuff_3_SyncCell<GraphicViewPortClass> as *mut SeenBuff_3_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_23_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_23_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_23_SyncCell<T> {}

unsafe fn __static_init_OtherPage_23() -> OtherPage_23_SyncCell<GraphicViewPortClass> {
    OtherPage_23_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OtherPage_23: std::sync::OnceLock<OtherPage_23_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_23_get() -> &'static GraphicViewPortClass {
    &OtherPage_23.get_or_init(|| unsafe { __static_init_OtherPage_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_23_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_23.get_or_init(|| unsafe { __static_init_OtherPage_23() });
    &mut (*(cell as *const OtherPage_23_SyncCell<GraphicViewPortClass> as *mut OtherPage_23_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_2_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_2_SyncCell<T> {}

unsafe fn __static_init_LogicPage_2() -> LogicPage_2_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_2_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_3_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_2: std::sync::OnceLock<LogicPage_2_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() });
    &mut (*(cell as *const LogicPage_2_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_2_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_6_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_6_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_6_SyncCell<T> {}

unsafe fn __static_init_StuckOn_6() -> StuckOn_6_SyncCell<*mut GadgetClass> {
    StuckOn_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_6: std::sync::OnceLock<StuckOn_6_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_6_get() -> &'static *mut GadgetClass {
    &StuckOn_6.get_or_init(|| unsafe { __static_init_StuckOn_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_6_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_6.get_or_init(|| unsafe { __static_init_StuckOn_6() });
    &mut (*(cell as *const StuckOn_6_SyncCell<*mut GadgetClass> as *mut StuckOn_6_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_7_SyncCell<T> {}
unsafe impl<T> Send for Focused_7_SyncCell<T> {}

unsafe fn __static_init_Focused_7() -> Focused_7_SyncCell<*mut GadgetClass> {
    Focused_7_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Focused_7: std::sync::OnceLock<Focused_7_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_7_get() -> &'static *mut GadgetClass {
    &Focused_7.get_or_init(|| unsafe { __static_init_Focused_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_7_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_7.get_or_init(|| unsafe { __static_init_Focused_7() });
    &mut (*(cell as *const Focused_7_SyncCell<*mut GadgetClass> as *mut Focused_7_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorScheme_8_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorScheme_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorScheme_8_SyncCell<T> {}
unsafe impl<T> Send for ColorScheme_8_SyncCell<T> {}

unsafe fn __static_init_ColorScheme_8() -> ColorScheme_8_SyncCell<*mut RemapControlType> {
    ColorScheme_8_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ColorScheme_8: std::sync::OnceLock<ColorScheme_8_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get() -> &'static *mut RemapControlType {
    &ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get_mut() -> &'static mut *mut RemapControlType {
    let cell = ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() });
    &mut (*(cell as *const ColorScheme_8_SyncCell<*mut RemapControlType> as *mut ColorScheme_8_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_4_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_4_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_4() -> FontXSpacing_4_SyncCell<i32> {
    FontXSpacing_4_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_4: std::sync::OnceLock<FontXSpacing_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_4_get() -> &'static i32 {
    &FontXSpacing_4.get_or_init(|| unsafe { __static_init_FontXSpacing_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_4_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_4.get_or_init(|| unsafe { __static_init_FontXSpacing_4() });
    &mut (*(cell as *const FontXSpacing_4_SyncCell<i32> as *mut FontXSpacing_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_5_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_5_SyncCell<T> {}

unsafe fn __static_init_FontHeight_5() -> FontHeight_5_SyncCell<c_char> {
    FontHeight_5_SyncCell(unsafe {  (12 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_5: std::sync::OnceLock<FontHeight_5_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_5_get() -> &'static c_char {
    &FontHeight_5.get_or_init(|| unsafe { __static_init_FontHeight_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_5_get_mut() -> &'static mut c_char {
    let cell = FontHeight_5.get_or_init(|| unsafe { __static_init_FontHeight_5() });
    &mut (*(cell as *const FontHeight_5_SyncCell<c_char> as *mut FontHeight_5_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditStubAscii_24_SyncCell<T>(T);
impl<T> std::ops::Deref for EditStubAscii_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditStubAscii_24_SyncCell<T> {}
unsafe impl<T> Send for EditStubAscii_24_SyncCell<T> {}

unsafe fn __static_init_EditStubAscii_24() -> EditStubAscii_24_SyncCell<i32> {
    EditStubAscii_24_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static EditStubAscii_24: std::sync::OnceLock<EditStubAscii_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditStubAscii_24_get() -> &'static i32 {
    &EditStubAscii_24.get_or_init(|| unsafe { __static_init_EditStubAscii_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditStubAscii_24_get_mut() -> &'static mut i32 {
    let cell = EditStubAscii_24.get_or_init(|| unsafe { __static_init_EditStubAscii_24() });
    &mut (*(cell as *const EditStubAscii_24_SyncCell<i32> as *mut EditStubAscii_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardStub_25_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardStub_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardStub_25_SyncCell<T> {}
unsafe impl<T> Send for KeyboardStub_25_SyncCell<T> {}

unsafe fn __static_init_KeyboardStub_25() -> KeyboardStub_25_SyncCell<KeyboardClass> {
    KeyboardStub_25_SyncCell(unsafe {  <KeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static KeyboardStub_25: std::sync::OnceLock<KeyboardStub_25_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardStub_25_get() -> &'static KeyboardClass {
    &KeyboardStub_25.get_or_init(|| unsafe { __static_init_KeyboardStub_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardStub_25_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardStub_25.get_or_init(|| unsafe { __static_init_KeyboardStub_25() });
    &mut (*(cell as *const KeyboardStub_25_SyncCell<KeyboardClass> as *mut KeyboardStub_25_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_1_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_1_SyncCell<T> {}

unsafe fn __static_init_Keyboard_1() -> Keyboard_1_SyncCell<*mut KeyboardClass> {
    Keyboard_1_SyncCell(unsafe { 
        (&raw mut (*KeyboardStub_25_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_1: std::sync::OnceLock<Keyboard_1_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_1_get() -> &'static *mut KeyboardClass {
    &Keyboard_1.get_or_init(|| unsafe { __static_init_Keyboard_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_1_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_1.get_or_init(|| unsafe { __static_init_Keyboard_1() });
    &mut (*(cell as *const Keyboard_1_SyncCell<*mut KeyboardClass> as *mut Keyboard_1_SyncCell<*mut KeyboardClass>)).0
}
impl KeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: KeyNumType) -> KeyASCIIType {
        (*Record_22_get_mut())
            .KeyboardCalls
            .postfix_inc();
        (*Record_22_get_mut()).KeyboardKey = (key as i32);
        (*Record_22_get_mut()).KeyboardAscii =
            (*EditStubAscii_24_get_mut());
        return ((*EditStubAscii_24_get_mut())
            as KeyASCIIType);
    }
}
pub unsafe fn Conditional_Hide_Mouse_11(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    if (((*Record_22_get_mut()).HideCalls) < (1)) {
        (*Record_22_get_mut()).HideX1 = x1;
        (*Record_22_get_mut()).HideY1 = y1;
        (*Record_22_get_mut()).HideX2 = x2;
        (*Record_22_get_mut()).HideY2 = y2;
    }
    (*Record_22_get_mut())
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_12() {
    (*Record_22_get_mut())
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
    if (((*Record_22_get_mut()).BoxCalls) < (1)) {
        (*Record_22_get_mut()).BoxX = x;
        (*Record_22_get_mut()).BoxY = y;
        (*Record_22_get_mut()).BoxW = w;
        (*Record_22_get_mut()).BoxH = h;
        (*Record_22_get_mut()).BoxStyle = (up as i32);
        (*Record_22_get_mut()).BoxFilled =
            if filled { 1 } else { 0 };
    }
    (*Record_22_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Conquer_Clip_Text_Print_14(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    if (((*Record_22_get_mut()).PrintCalls) < (1)) {
        (*Record_22_get_mut()).PrintX = x;
        (*Record_22_get_mut()).PrintY = y;
        (*Record_22_get_mut()).PrintForeNull =
            (((fore).is_null()) as i32);
        (*Record_22_get_mut()).PrintForeIsScheme =
            (((fore) == (*ColorScheme_8_get_mut())) as i32);
        (*Record_22_get_mut()).PrintBack = back;
        (*Record_22_get_mut()).PrintFlag = flag;
        (*Record_22_get_mut()).PrintWidth = width;
        (*Record_22_get_mut()).PrintText = text;
    }
    (*Record_22_get_mut())
        .PrintCalls
        .postfix_inc();
}
pub unsafe fn String_Pixel_Width_9(mut string: *const c_char) -> u32 {
    let mut width: u32 = 0_u32;
    if !((string).is_null()) {
        width = (((cnc_strlen(string)).wrapping_mul(6_usize)) as u32);
    }
    (*Record_22_get_mut())
        .PixelCalls
        .postfix_inc();
    (*Record_22_get_mut()).PixelWidth = width;
    (*Record_22_get_mut()).PixelText = string;
    return (width);
}
pub unsafe fn Char_Pixel_Width_10(mut chr: c_char) -> i32 {
    (*Record_22_get_mut())
        .CharPixelCalls
        .postfix_inc();
    (*Record_22_get_mut()).CharPixelWidth = 6;
    (*Record_22_get_mut()).CharPixelChar =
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
        if (((*Record_22_get_mut()).RectCalls) < (1)) {
            (*Record_22_get_mut()).RectX1 = sx;
            (*Record_22_get_mut()).RectY1 = sy;
            (*Record_22_get_mut()).RectX2 = dx;
            (*Record_22_get_mut()).RectY2 = dy;
            (*Record_22_get_mut()).RectColor = (color as i32);
        }
        (*Record_22_get_mut())
            .RectCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Edit_Record_Get_26() -> *const CNC_Edit_Record {
    return (&raw mut (*Record_22_get_mut())
        as *mut CNC_Edit_Record)
        .cast_const();
}
pub unsafe fn CNC_Edit_Record_Reset_27() {
    (*Record_22_get_mut()) = <CNC_Edit_Record>::default();
    (*Record_22_get_mut()).HideX1 = {
        (*Record_22_get_mut()).HideY1 = {
            (*Record_22_get_mut()).HideX2 = {
                (*Record_22_get_mut()).HideY2 = -1_i32;
                (*Record_22_get_mut()).HideY2
            };
            (*Record_22_get_mut()).HideX2
        };
        (*Record_22_get_mut()).HideY1
    };
    (*Record_22_get_mut()).BoxX = {
        (*Record_22_get_mut()).BoxY = {
            (*Record_22_get_mut()).BoxW = {
                (*Record_22_get_mut()).BoxH = -1_i32;
                (*Record_22_get_mut()).BoxH
            };
            (*Record_22_get_mut()).BoxW
        };
        (*Record_22_get_mut()).BoxY
    };
    (*Record_22_get_mut()).BoxStyle = {
        (*Record_22_get_mut()).BoxFilled = -1_i32;
        (*Record_22_get_mut()).BoxFilled
    };
    (*Record_22_get_mut()).PrintForeIsScheme = -1_i32;
    (*Record_22_get_mut()).PrintWidth = -2_i32;
    (*Record_22_get_mut()).RectX1 = {
        (*Record_22_get_mut()).RectY1 = {
            (*Record_22_get_mut()).RectX2 = {
                (*Record_22_get_mut()).RectY2 = -1_i32;
                (*Record_22_get_mut()).RectY2
            };
            (*Record_22_get_mut()).RectX2
        };
        (*Record_22_get_mut()).RectY1
    };
    (*Record_22_get_mut()).RectColor = -1_i32;
    (*Record_22_get_mut()).CharPixelChar = -1_i32;
    (*Record_22_get_mut()).KeyboardKey = -1_i32;
    (*Record_22_get_mut()).KeyboardAscii = -1_i32;
}
pub unsafe fn CNC_Edit_Set_Logic_Page_28(mut on_seen: i32) {
    (*LogicPage_2_get_mut()) = if (on_seen != 0) {
        (&raw mut (*SeenBuff_3_get_mut())
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*OtherPage_23_get_mut())
            as *mut GraphicViewPortClass)
    };
}
pub unsafe fn CNC_Edit_Set_Color_Scheme_29(mut scheme: *mut RemapControlType) {
    (*ColorScheme_8_get_mut()) = scheme;
}
pub unsafe fn CNC_Edit_Set_Font_30(mut height: i32, mut x_spacing: i32) {
    (*FontHeight_5_get_mut()) = (height as c_char);
    (*FontXSpacing_4_get_mut()) = x_spacing;
}
pub unsafe fn CNC_Edit_Set_Keyboard_Ascii_31(mut ascii: i32) {
    (*EditStubAscii_24_get_mut()) = ascii;
}
pub unsafe fn CNC_Edit_Reset_Focus_32() {
    (*Focused_7_get_mut()) = std::ptr::null_mut();
    (*StuckOn_6_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_Edit_Get_Focused_33() -> *mut c_void {
    return ((*Focused_7_get_mut()) as *mut c_void);
}

pub unsafe fn __cpp2rust_init_globals() {
    *Record_22_get();
    *SeenBuff_3_get();
    *OtherPage_23_get();
    *LogicPage_2_get();
    *StuckOn_6_get();
    *Focused_7_get();
    *ColorScheme_8_get();
    *FontXSpacing_4_get();
    *FontHeight_5_get();
    *EditStubAscii_24_get();
    *KeyboardStub_25_get();
    *Keyboard_1_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the libc predicate, the stable state
// accessors the crate wrapper needs, and the harness knobs for the closure
// recorders defined in `editstub.cpp`.
// ---------------------------------------------------------------------------

/// `isgraph` over the shipped ASCII range: printable and not a space.
pub unsafe fn isgraph_15(c: i32) -> i32 {
    (((0x21..=0x7e).contains(&c)) as i32)
}

/// `isalpha`, ASCII.
pub unsafe fn cnc_isalpha(c: i32) -> i32 {
    (((0x41..=0x5a).contains(&c) || (0x61..=0x7a).contains(&c)) as i32)
}

/// `isalnum`, ASCII.
pub unsafe fn cnc_isalnum(c: i32) -> i32 {
    ((cnc_isalpha(c) != 0 || (0x30..=0x39).contains(&c)) as i32)
}

pub unsafe fn cnc_edit_record_ptr() -> *const CNC_Edit_Record {
    Record_22_get()
}

/// Clear the recorder and put a sentinel in every argument slot, mirroring
/// `CNC_Edit_Record_Reset` in `editstub.cpp`.
pub unsafe fn cnc_edit_record_reset() {
    *Record_22_get_mut() = CNC_Edit_Record::default();
    let r = Record_22_get_mut();
    r.HideX1 = -1; r.HideY1 = -1; r.HideX2 = -1; r.HideY2 = -1;
    r.BoxX = -1; r.BoxY = -1; r.BoxW = -1; r.BoxH = -1;
    r.BoxStyle = -1; r.BoxFilled = -1;
    r.PrintForeIsScheme = -1;
    r.PrintWidth = -2;
    r.RectX1 = -1; r.RectY1 = -1; r.RectX2 = -1; r.RectY2 = -1;
    r.RectColor = -1;
    r.CharPixelChar = -1;
    r.KeyboardKey = -1;
    r.KeyboardAscii = -1;
}

pub unsafe fn cnc_edit_set_logic_page(on_seen: i32) {
    *LogicPage_2_get_mut() = if on_seen != 0 {
        &raw mut (*SeenBuff_3_get_mut())
    } else {
        &raw mut (*OtherPage_23_get_mut())
    };
}

pub unsafe fn cnc_edit_set_color_scheme(scheme: *mut RemapControlType) {
    *ColorScheme_8_get_mut() = scheme;
}

pub unsafe fn cnc_edit_set_font(height: i32, x_spacing: i32) {
    *FontHeight_5_get_mut() = (height as c_char);
    *FontXSpacing_4_get_mut() = x_spacing;
}

pub unsafe fn cnc_edit_set_keyboard_ascii(ascii: i32) {
    *EditStubAscii_24_get_mut() = ascii;
}

pub unsafe fn cnc_edit_reset_focus() {
    *Focused_7_get_mut() = std::ptr::null_mut();
    *StuckOn_6_get_mut() = std::ptr::null_mut();
}

pub unsafe fn cnc_edit_get_focused() -> *mut GadgetClass {
    *Focused_7_get_mut()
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
pub unsafe fn cnc_edit_get_color(this: *const EditClass) -> *mut RemapControlType {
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
