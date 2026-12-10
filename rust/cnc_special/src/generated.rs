use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;
pub const anon_0_TPF_NOSHADOW: anon_0 = 16;
pub const anon_0_TPF_DROPSHADOW: anon_0 = 32;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_RIGHT: anon_0 = 512;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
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
pub type PlayerColorType = i32;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type EditStyle = u32;
pub const EditStyle_ALPHA: EditStyle = 1;
pub const EditStyle_NUMERIC: EditStyle = 2;
pub const EditStyle_MISC: EditStyle = 4;
pub const EditStyle_UPPERCASE: EditStyle = 8;
pub const EditStyle_ALPHANUMERIC: EditStyle = 7;
pub unsafe fn operator_bitor_2(mut a: EditStyle, mut b: EditStyle) -> EditStyle {
    return (((a as i32) | (b as i32)) as EditStyle);
}
pub type CNC_Special_EventKind = u32;
pub const CNC_Special_EventKind_CNC_EV_FILE_QUERY: CNC_Special_EventKind = 1;
pub const CNC_Special_EventKind_CNC_EV_GADGET: CNC_Special_EventKind = 3;
pub const CNC_Special_EventKind_CNC_EV_LINK: CNC_Special_EventKind = 4;
pub const CNC_Special_EventKind_CNC_EV_DRAW_ALL: CNC_Special_EventKind = 6;
pub const CNC_Special_EventKind_CNC_EV_VISIT: CNC_Special_EventKind = 7;
pub const CNC_Special_EventKind_CNC_EV_PRINT: CNC_Special_EventKind = 8;
pub const CNC_Special_EventKind_CNC_EV_WINDOW: CNC_Special_EventKind = 10;
pub const CNC_Special_EventKind_CNC_EV_INPUT: CNC_Special_EventKind = 11;
pub const CNC_Special_EventKind_CNC_EV_TEXT_STRING: CNC_Special_EventKind = 12;
pub const CNC_Special_EventKind_CNC_EV_INIT: CNC_Special_EventKind = 13;
pub const CNC_Special_EventKind_CNC_EV_FORMAT: CNC_Special_EventKind = 14;
pub const CNC_Special_EventKind_CNC_EV_SLIDER: CNC_Special_EventKind = 15;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Special_Event {
    pub Kind: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
    pub F: i32,
    pub G: i32,
    pub H: i32,
    pub TextLength: i32,
    pub Text: [c_char; 192],
}
impl Default for CNC_Special_Event {
    fn default() -> Self {
        unsafe {
            CNC_Special_Event {
                Kind: 0_i32,
                A: 0_i32,
                B: 0_i32,
                C: 0_i32,
                D: 0_i32,
                E: 0_i32,
                F: 0_i32,
                G: 0_i32,
                H: 0_i32,
                TextLength: 0_i32,
                Text: [(0 as c_char); 192],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Special_Record {
    pub Count: i32,
    pub Event: [CNC_Special_Event; 1024],
}
impl Default for CNC_Special_Record {
    fn default() -> Self {
        unsafe {
            CNC_Special_Record {
                Count: 0_i32,
                Event: [<CNC_Special_Event>::default(); 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RuleClass {
    pub IsFineDifficulty: bool,
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).IsFocused).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).IsFocused = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        (*this).IsFocused != 0
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*crate::color_scheme())
            as *mut RemapControlType);
    }
pub unsafe fn Add(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        let mut ptr: *mut GadgetClass = std::ptr::null_mut();
        ptr = (*object).Next;
        (*object).Next = this;
        (*this).Prev = (object);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        (unsafe {
            let _a: i32 = ((*this).CNC_Kind as i32);
            let _b: i32 = ((*object).CNC_Kind as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_LINK as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                _f,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return &mut (*(unsafe { GadgetClass::Head_Of_List(this) }));
    }
pub unsafe fn Head_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return (link);
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe {
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_DRAW_ALL as i32),
                if forced { 1 } else { 0 },
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe {
                if (*gadget).CNC_Kind == 6 {
                    (*(gadget as *mut EditClass)).Draw_Me((forced as i32))
                } else if (*gadget).CNC_Kind == 3 {
                    (*(gadget as *mut TextButtonClass)).Draw_Me((forced as i32))
                } else {
                    (*gadget).Draw_Me((forced as i32))
                }
            });
            (unsafe {
                let _a: i32 = ((*gadget).CNC_Kind as i32);
                let _c: i32 = (*gadget).X;
                let _d: i32 = (*gadget).Y;
                let _e: i32 = (*gadget).Width;
                let _f: i32 = (*gadget).Height;
                let _h: i32 = ((*gadget).IsToRepaint as i32);
                crate::push_event(
                    (CNC_Special_EventKind_CNC_EV_VISIT as i32),
                    _a,
                    0,
                    _c,
                    _d,
                    _e,
                    _f,
                    redrew,
                    _h,
                    std::ptr::null(),
                    0,
                )
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Input(&mut self) -> i32 {
        let key: i32 = (unsafe { crate::next_input() });
        (unsafe {
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_INPUT as i32),
                (key as i32),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return (key);
    }
pub unsafe fn Set_Focus(&mut self) {
        self.Flags |= (anon_1_KEYBOARD as u32);
        self.IsFocused = (true as u32);
    }
unsafe fn Clear_Focus(&mut self) {
        self.Flags &= (!(anon_1_KEYBOARD as i32) as u32);
        self.IsFocused = (false as u32);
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
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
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
        (&raw mut (*this).ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).IsFocused = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 1_u32;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TextButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
}
impl TextButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        ControlClass::construct(this as *mut TextButtonClass as *mut ControlClass,
            id, x, y, w, h, 5_u32, 1_i32);
        (*this).IsPressed = 0_u32;
        (*this).IsOn = 0_u32;
        (*this).IsToggleType = 0_u32;
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).TextID).write(0_i32);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((unsafe { crate::special_font_height() })
                    + (unsafe { crate::special_font_yspacing() }))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_GADGET as i32),
                3,
                _b,
                _c,
                _d,
                _e,
                _f,
                text,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (*this).TextID = text;
            (*this).String = (unsafe { crate::text_string(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
                (*this).Height = (((unsafe { crate::special_font_height() })
                    + (unsafe { crate::special_font_yspacing() }))
                    + (2));
            }
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { (*(self as *mut Self as *mut GadgetClass)).Draw_Me(forced) }) != 0) {
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EditClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
    pub TextFlags: u16,
    pub EditFlags: EditStyle,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: *mut RemapControlType,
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
        mut style: EditStyle,
    ) {
        ControlClass::construct(this as *mut EditClass as *mut ControlClass,
            id as u32, x, y, w, h, 1_u32, 0_i32);
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).EditFlags).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (*this).String = text;
        (*this).TextFlags = (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16);
        (*this).EditFlags = style;
        (unsafe { (*this).Set_Text(text, max_len) });
        (*this).Color = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height = ((unsafe { crate::special_font_height() }) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((cnc_strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { crate::string_pixel_width(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { crate::char_pixel_width(('X' as c_char)) })
                        + (unsafe { crate::special_font_xspacing() }))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).CNC_Kind = 6_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            let _g: i32 = ((*this).TextFlags as i32);
            let _h: i32 = (*this).MaxLength;
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_GADGET as i32),
                6,
                _b,
                _c,
                _d,
                _e,
                _f,
                _g,
                _h,
                std::ptr::null(),
                0,
            )
        });
    }
    pub unsafe fn Get_Text(this: *mut Self) -> *mut c_char {
        return (*this).String;
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: *mut RemapControlType) {
        (*this).Color = color;
    }
unsafe fn Set_Text(&mut self, text: *mut c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((cnc_strlen((self.String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(self as *mut EditClass as *mut GadgetClass) });
    }
unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            crate::draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        let mut flags: u16 = 0_u16;
        if (unsafe { GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass) }) {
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
            crate::conquer_clip_text_print(text, _x, _y, _fore, 0_u32, _flag, _width, std::ptr::null())
        });
    }
pub unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((cnc_strlen((self.String).cast_const())) as i32);
        }
        (unsafe { (*(self as *mut Self as *mut GadgetClass)).Set_Focus() });
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { (*(self as *mut Self as *mut GadgetClass)).Draw_Me(forced) }) != 0) {
            if ((*crate::logic_page())
                == (&raw mut (*crate::seen_buff())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    crate::conditional_hide_mouse(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const c_char = (self.String).cast_const();
                (*(self as *mut Self as *mut PWEditClass)).Draw_Text(_text)
            });
            if ((*crate::logic_page())
                == (&raw mut (*crate::seen_buff())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { crate::conditional_show_mouse() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GaugeClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
}
impl GaugeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,
            id, x, y, w, h, 7_u32, 1_i32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (*this).MaxValue = 0;
        (*this).CurValue = 0;
        (unsafe { (*this).Set_Maximum(255) });
        (unsafe { (*this).Set_Value(0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).CNC_Kind = 7_u32;
    }
unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(self as *mut GaugeClass as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        if ((value) < (0)) {
            value = 0;
        }
        if ((value) > (self.MaxValue)) {
            value = self.MaxValue;
        }
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(self as *mut GaugeClass as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Get_Value(&self) -> i32 {
        return self.CurValue;
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SliderClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
}
impl SliderClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut belong_to_list: i32,
    ) {
        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,
            id, x, y, w, h);
        (*this).IsColorized = 0_u32;
        (unsafe {
            let _a: i32 = ((*this).ID as i32);
            let _b: i32 = (*this).X;
            let _c: i32 = (*this).Y;
            let _d: i32 = (*this).Width;
            let _e: i32 = (*this).Height;
            crate::push_event(
                (CNC_Special_EventKind_CNC_EV_SLIDER as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        return (unsafe { (*(self as *mut Self as *mut GaugeClass)).Set_Maximum(value) });
    }
unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        return (unsafe { (*(self as *mut Self as *mut GaugeClass)).Set_Value(value) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsShadowGrow: u32,
    pub IsSpeedBuild: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsInert: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsFromWChat: u32,
    pub UseMCVDeploy: u32,
    pub IsMCVDeploy: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 128],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsShadowGrow: 0_u32,
                IsSpeedBuild: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsInert: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsFromWChat: 0_u32,
                UseMCVDeploy: 0_u32,
                IsMCVDeploy: 0_u32,
                IsEarlyWin: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 128],
            }
        }
    }
}
impl SpecialClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).IsShadowGrow = (false as u32);
        (*this).IsSpeedBuild = (false as u32);
        (*this).IsFromInstall = (false as u32);
        (*this).IsCaptureTheFlag = (false as u32);
        (*this).IsInert = (false as u32);
        (*this).IsThreePoint = (false as u32);
        (*this).IsTGrowth = (true as u32);
        (*this).IsTSpread = (true as u32);
        (*this).UseMCVDeploy = (false as u32);
        (*this).IsMCVDeploy = (false as u32);
        (*this).IsEarlyWin = (false as u32);
        (*this).ModernBalance = (false as u32);
    }
}
pub unsafe fn Special_Dialog(mut simple: bool) {
    simple;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PWEditClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub ID: u32,
    pub TextFlags: u16,
    pub EditFlags: EditStyle,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: *mut RemapControlType,
}
impl PWEditClass {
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
    ) {
        EditClass::construct(this as *mut PWEditClass as *mut EditClass,
            id, text, max_len, flags, x, y, w, h,
            EditStyle_ALPHANUMERIC);
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        let mut buffer: [c_char; 80] = [(0 as c_char); 80];
        {
            let mut __tmp_2 = { (buffer.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[c_char; 80]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_2
        };
        {
            let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_3 as *mut u8;
            for offset in 0..cnc_strlen(text) {
                *byte_0.offset(offset as isize) = (('*' as c_char) as i32) as u8;
            }
            __tmp_3
        };
        if ((*crate::font_ptr())
            == (*crate::grad_font6_ptr()))
        {
            let mut flags: u16 = 0_u16;
            if (unsafe { GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass) }) {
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
                crate::conquer_clip_text_print(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass) })
                && (((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { crate::string_pixel_width((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                    crate::conquer_clip_text_print(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        0_u32,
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
                let _fore: *mut RemapControlType = if (unsafe { GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass) }) {
                    (&mut (*crate::color_remaps())
                        [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                        as *mut RemapControlType)
                } else {
                    (&mut (*crate::color_remaps())
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType)
                };
                let _flag: u16 = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                crate::conquer_clip_text_print(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus(self as *mut Self as *mut GadgetClass) })
                && (((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { crate::string_pixel_width((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = self.TextFlags;
                    crate::conquer_clip_text_print(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (&mut (*crate::color_remaps())
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType),
                        0_u32,
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        }
    }
}
pub unsafe fn Fetch_Password(
    mut caption: i32,
    mut message: i32,
    mut btext: i32,
) -> *const c_char {
    let mut buffer: [c_char; 511] = [(0 as c_char); 511];
    let mut process: bool = false;
    let mut input: i32 = 0_i32;
    let mut pressed: bool = false;
    let mut curbutton: i32 = 0_i32;
    let mut ok: TextButtonClass = std::mem::zeroed();
    if ((btext) == (0)) {
        btext = 37;
    }
    let mut bwidth: i32 = 0_i32;
    let mut bheight: i32 = 0_i32;
    bheight = (((*crate::font_height())
        + (*crate::font_y_spacing()))
        + ((2) * (2)));
    bwidth = (if (((unsafe { crate::string_pixel_width((unsafe { crate::text_string(btext) })) })
        + ((8) * (2)))
        > ((30) * (2)))
    {
        ((unsafe { crate::string_pixel_width((unsafe { crate::text_string(btext) })) }) + ((8) * (2)))
    } else {
        ((30) * (2))
    });
    buffer[((511) - (1)) as usize] = (0 as c_char);
    (unsafe {
        cnc_strncpy(
            buffer.as_mut_ptr(),
            (unsafe { crate::text_string(message) }),
            (((511) - (1)) as usize),
        )
    });
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe { crate::format_window_string(buffer.as_mut_ptr(), 255, &mut width, &mut height) });
    width = (if ((width) > ((50) * (2))) {
        (width)
    } else {
        ((50) * (2))
    });
    width += ((40) * (2));
    height += (((60) + (25)) * (2));
    let mut x: i32 = (((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*crate::seen_buff()),
        )
    }) - (width))
        / (2));
    let mut y: i32 = (((unsafe {
        GraphicViewPortClass::Get_Height(
            &raw mut (*crate::seen_buff()),
        )
    }) - (height))
        / (2));
    let mut button1: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut button1, 
            1_u32,
            btext,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            ((x) + (((width) - (bwidth)) >> (1))),
            (((y) + (height)) - ((bheight) + ((5) * (2)))),
            bwidth,
            -1_i32,
            (false as i32)
        );
    {
        let mut byte_0 = ((*pbuffer_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 45]>() {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        ((*pbuffer_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    let mut editx: i32 = ((x) + ((26) * (2)));
    let mut editwidth: i32 = ((((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*crate::seen_buff()),
        )
    }) / (2))
        - (editx))
        * (2));
    let mut button2: PWEditClass = std::mem::zeroed();
    PWEditClass::construct(&raw mut button2, 
            2,
            (&mut (*pbuffer_get_mut())[(0) as usize]
                as *mut c_char),
            (::std::mem::size_of::<[c_char; 45]>() as i32),
            (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_NOSHADOW as i32)) as u16),
            editx,
            (((y) + (height)) - ((35) * (2))),
            editwidth,
            ((10) * (2))
        );
    let mut buttonlist: *mut GadgetClass = std::ptr::null_mut();
    curbutton = 0;
    buttonlist = (&mut button1 as *mut TextButtonClass as *mut GadgetClass);
    (unsafe { GadgetClass::Add(&raw mut button2 as *mut PWEditClass as *mut GadgetClass, &mut (*buttonlist)) });
    (unsafe { crate::hide_mouse() });
    (unsafe {
        crate::set_logic_page(&mut (*crate::seen_buff()))
    });
    (unsafe { crate::dialog_box(x, y, width, height) });
    (unsafe { crate::draw_caption(caption, x, y, width) });
    (unsafe {
        crate::fancy_text_print(
            (buffer.as_mut_ptr()).cast_const(),
            (((x) + ((20) * (2))) as u32),
            (((y) + ((25) * (2))) as u32),
            (unsafe { GadgetClass::Get_Color_Scheme() }),
            0_u32,
            ((((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_USE_GRAD_PAL as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            
        )
    });
    if !(buttonlist).is_null() {
        (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
    }
    (unsafe { crate::show_mouse() });
    process = true;
    pressed = false;
    let mut first: bool = true;
    'loop_: while process {
        (unsafe { crate::call_back() });
        input = (unsafe { (*buttonlist).Input() });
        if first {
            (unsafe { (*( &raw mut button2 as *mut EditClass)).Set_Focus() });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut button2 as *mut PWEditClass as *mut GadgetClass) });
            first = false;
        }
        'switch: {
            match { input } {
                __v if __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (27) || __v == ((2) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((*pbuffer_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct pbuffer_30_SyncCell<T>(T);
impl<T> std::ops::Deref for pbuffer_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for pbuffer_30_SyncCell<T> {}
unsafe impl<T> Send for pbuffer_30_SyncCell<T> {}

unsafe fn __static_init_pbuffer_30() -> pbuffer_30_SyncCell<[c_char; 45]> {
    pbuffer_30_SyncCell(unsafe {  [(0 as c_char); 45] 
    })
}

/// The static, initialised exactly once.
pub static pbuffer_30: std::sync::OnceLock<pbuffer_30_SyncCell<[c_char; 45]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn pbuffer_get() -> &'static [c_char; 45] {
    &pbuffer_30.get_or_init(|| unsafe { __static_init_pbuffer_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn pbuffer_get_mut() -> &'static mut [c_char; 45] {
    let cell = pbuffer_30.get_or_init(|| unsafe { __static_init_pbuffer_30() });
    &mut (*(cell as *const pbuffer_30_SyncCell<[c_char; 45]> as *mut pbuffer_30_SyncCell<[c_char; 45]>)).0
}
pub unsafe fn Fetch_Difficulty() -> i32 {
    let w: i32 = ((250) * (2));
    let h: i32 = ((80) * (2));
    let x: i32 = ((((320) * (2)) / (2)) - ((w) / (2)));
    let y: i32 = ((((200) * (2)) / (2)) - ((h) / (2)));
    let mut bwidth: i32 = ((30) * (2));
    let mut buffer: [c_char; 512] = [(0 as c_char); 512];
    (unsafe {
        let ___dest: *mut c_char = buffer.as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(___dest, (unsafe { crate::text_string(472) }), ___n)
    });
    buffer[((::std::mem::size_of::<[c_char; 512]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe {
        crate::format_window_string(
            buffer.as_mut_ptr(),
            ((w) - ((60) * (2))),
            &mut width,
            &mut height,
        )
    });
    let mut okbutton: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbutton, 
            1_u32,
            37,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (((x) + (w)) - ((bwidth) + ((20) * (2)))),
            (((y) + (h)) - ((18) * (2))),
            bwidth,
            -1_i32,
            (false as i32)
        );
    let mut buttonlist: *mut GadgetClass = (&mut okbutton as *mut TextButtonClass as *mut GadgetClass);
    let mut slider: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut slider, 
            2_u32,
            ((x) + ((20) * (2))),
            (((y) + (h)) - ((29) * (2))),
            ((w) - ((40) * (2))),
            ((8) * (2)),
            (true as i32)
        );
    if (*crate::rule()).IsFineDifficulty {
        (unsafe { slider.Set_Maximum(5) });
        (unsafe { slider.Set_Value(2) });
    } else {
        (unsafe { slider.Set_Maximum(3) });
        (unsafe { slider.Set_Value(1) });
    }
    (unsafe { GadgetClass::Add(&raw mut slider as *mut SliderClass as *mut GadgetClass, &mut (*buttonlist)) });
    (unsafe {
        crate::set_logic_page(&mut (*crate::seen_buff()))
    });
    let mut redraw: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if redraw {
            redraw = false;
            (unsafe { crate::hide_mouse() });
            (unsafe { crate::dialog_box(x, y, w, h) });
            (unsafe {
                crate::fancy_text_print(
                    (buffer.as_mut_ptr()).cast_const(),
                    (((x) + ((20) * (2))) as u32),
                    (((y) + ((15) * (2))) as u32),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_NOSHADOW as i32)) as u16),
                    
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + (slider.Width)) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                crate::fancy_text_print_int(
                    470,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((anon_0_TPF_RIGHT as i32) | (anon_0_TPF_6PT_GRAD as i32))
                        | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    
                )
            });
            (unsafe {
                let _x: u32 = (slider.X as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                crate::fancy_text_print_int(
                    469,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + ((slider.Width) / (2))) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                crate::fancy_text_print_int(
                    471,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                        | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    
                )
            });
            if !(buttonlist).is_null() {
                (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
            }
            (unsafe { crate::show_mouse() });
        }
        (unsafe { crate::call_back() });
        let mut input: i32 = (unsafe { (*buttonlist).Input() });
        'switch: {
            match { input } {
                __v if __v == 13 || __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((unsafe { (*( &raw mut slider as *mut GaugeClass)).Get_Value() })
        * (if (*crate::rule()).IsFineDifficulty {
            1
        } else {
            2
        }));
}

pub unsafe fn __cpp2rust_init_globals() {}
