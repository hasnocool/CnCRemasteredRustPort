use std::ffi::{c_char};
pub type anon_0 = u32;
pub const anon_0_TPF_8POINT: anon_0 = 2;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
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
pub const ColorType_BLACK: ColorType = 12;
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
pub struct GraphicViewPortClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,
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
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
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
        return TEXTBTN_COLOR_SCHEME;
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,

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
        (*this).ID = id;
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) });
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
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,

    pub ID: u32,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub IsBlackBorder: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
}
impl TextButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut text: *const c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = (((GadgetClass_FlagEnum_LEFTPRESS as i32)
            | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        (*this).ID = id;
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (*this).IsBlackBorder = (blackborder as u32);
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = (((unsafe { String_Pixel_Width_6((*this).String) })
                    .wrapping_add(8_u32)) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((TEXTBTN_FONT_HEIGHT
                    as i32)
                    + TEXTBTN_FONT_Y_SPACING)
                    + (2));
            }
        }
    }
pub unsafe fn construct_2(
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
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = (((GadgetClass_FlagEnum_LEFTPRESS as i32)
            | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        (*this).ID = id;
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { (*this).Set_Text_6(text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = (((unsafe { String_Pixel_Width_6((*this).String) })
                    .wrapping_add(8_u32)) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((TEXTBTN_FONT_HEIGHT
                    as i32)
                    + TEXTBTN_FONT_Y_SPACING)
                    + (2));
            }
        }
    }
pub unsafe fn Set_Text_5(&mut self, text: *const c_char, resize: bool) {
        self.String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *((self as *mut Self) as *mut GadgetClass)) });
        if (resize) && (!(self.String).is_null()) {
            self.Width =
                (((unsafe { String_Pixel_Width_6(self.String) }).wrapping_add(8_u32)) as i32);
            self.Height = (((TEXTBTN_FONT_HEIGHT
                as i32)
                + TEXTBTN_FONT_Y_SPACING)
                + (2));
        }
    }
pub unsafe fn Set_Text_6(&mut self, text: i32, resize: bool) {
        if ((text) != (0)) {
            (unsafe { self.Set_Text_5((unsafe { Text_String_9(text) }), resize) });
        }
    }
pub unsafe fn Draw_Background(&mut self) {
        if (self.IsBlackBorder != 0) {
            (unsafe {
                let _sx: i32 = ((self.X) - (1));
                let _sy: i32 = ((self.Y) - (1));
                let _dx: i32 = (((self.X) + (self.Width)) + (2));
                let _dy: i32 = (((self.Y) + (self.Height)) + (2));
                GraphicViewPortClass::Draw_Rect(
                    &raw mut (*textbtn_current_page()),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (ColorType_BLACK as u8),
                )
            });
        }
        let mut style: BoxStyleEnum = 0_u32;
        if (self.IsDisabled != 0) {
            style = BoxStyleEnum_BOXSTYLE_DIS_RAISED;
        } else {
            if (self.IsPressed != 0) {
                style = BoxStyleEnum_BOXSTYLE_DOWN;
            } else {
                style = BoxStyleEnum_BOXSTYLE_RAISED;
            }
        }
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_10(_x, _y, _w, _h, style, true)
        });
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if !(self.String).is_null() {
            let mut flags: u16 = 0_u16;
            if (self.IsDisabled != 0) {
                flags = 0_u16;
            } else {
                if (self.IsPressed != 0) || (self.IsOn != 0) {
                    flags = (((anon_0_TPF_USE_GRAD_PAL as i32) | (anon_0_TPF_BRIGHT_COLOR as i32))
                        as u16);
                } else {
                    flags = (((anon_0_TPF_USE_GRAD_PAL as i32) | (anon_0_TPF_MEDIUM_COLOR as i32))
                        as u16);
                }
            }
            (unsafe {
                let _x: u32 = ((((self.X) + ((self.Width) >> (1))) - (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _flag: u16 = ((((self.PrintFlags as i32) | (flags as i32))
                    | (anon_0_TPF_CENTER as i32)) as u16);
                Fancy_Text_Print_11(
                    text,
                    _x,
                    _y,
                    scheme,
                    (ColorType_TBLACK as u32),
                    _flag,
                    Box::new([]),
                )
            });
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {
            if (textbtn_logic_page_is_seen())
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const c_char = self.String;
                self.Draw_Text(_text)
            });
            if (textbtn_logic_page_is_seen())
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Style(&mut self, mut style: u16) {
        self.PrintFlags = style;
    }
}
impl TextButtonClass {
pub unsafe fn construct(this: *mut Self) {
        // `TextButtonClass(void) : ToggleClass(0, 0, 0, 0, 0)`,
        // `IsBlackBorder(false)`, `String(NULL)`, `PrintFlags(TPF_8POINT)`
        // (`REDALERT/TEXTBTN.CPP:103-109`).
        (*this).X = 0_i32;
        (*this).Y = 0_i32;
        (*this).Width = 0_i32;
        (*this).Height = 0_i32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = (((GadgetClass_FlagEnum_LEFTPRESS as i32)
            | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        (*this).ID = 0_u32;
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
        (*this).IsBlackBorder = (false as u32);
        (*this).String = std::ptr::null();
        (*this).PrintFlags = (anon_0_TPF_8POINT as u16);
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

// ---------------------------------------------------------------------------
// The closure globals and definitions. cpp2rust does not emit `LogicPage`,
// `SeenBuff`, `FontHeight`, `FontYSpacing` or `GadgetClass::ColorScheme`; it
// leaves `LazyCell` references to statics that do not exist. They are spelled
// here with the shipped initial state, and the display, font and string calls
// route onto the crate's recorders the way `statbtnstub.cpp` records the
// sibling button.
// ---------------------------------------------------------------------------

static mut TEXTBTN_ON_SEEN_PAGE: bool = true;
static mut TEXTBTN_FONT_HEIGHT: i8 = 12;
static mut TEXTBTN_FONT_Y_SPACING: i32 = 3;
static mut TEXTBTN_COLOR_SCHEME: *mut RemapControlType = std::ptr::null_mut();

/// The shipped `LogicPage == &SeenBuff` gate. The stub's shipped initial state
/// is the seen buffer (`textbtnstub.cpp`), so one bool is the whole closure.
unsafe fn textbtn_logic_page_is_seen() -> bool {
    TEXTBTN_ON_SEEN_PAGE
}

static mut TEXTBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut TEXTBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The `LogicPage` the border call receives. The shipped global always points
/// at one of the two pages.
unsafe fn textbtn_current_page() -> *mut GraphicViewPortClass {
    if TEXTBTN_ON_SEEN_PAGE {
        &raw mut TEXTBTN_SEEN_BUFF
    } else {
        &raw mut TEXTBTN_OTHER_PAGE
    }
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn textbtn_set_logic_page_raw(on_seen: i32) {
    TEXTBTN_ON_SEEN_PAGE = on_seen != 0;
}

/// Set the shipped `FontHeight` (a `char`) and `FontYSpacing` (`int`).
pub unsafe fn textbtn_set_font(height: i8, y_spacing: i32) {
    TEXTBTN_FONT_HEIGHT = height;
    TEXTBTN_FONT_Y_SPACING = y_spacing;
}

/// Set the shipped `GadgetClass::ColorScheme`.
pub unsafe fn textbtn_set_color_scheme(scheme: *mut RemapControlType) {
    TEXTBTN_COLOR_SCHEME = scheme;
}

/// `INLINE.H:921`'s `Text_String`, routed onto the recorder. The shipped body
/// reads the string tables; the harness pins one deterministic per-id string
/// on both sides.
pub unsafe fn Text_String_9(string: i32) -> *const c_char {
    crate::rec_text_string(string)
}

/// `WIN32LIB/FONT.H:71`'s `String_Pixel_Width`, routed onto the recorder. The
/// display layer owns the metric; the harness pins one deterministic formula
/// on both sides.
pub unsafe fn String_Pixel_Width_6(string: *const c_char) -> u32 {
    crate::rec_string_pixel_width(string)
}

/// `FUNCTION.H:601`'s renderer, routed onto the recorder. The shipped call has
/// no varargs at this site; the translation passes an empty array.
pub unsafe fn Fancy_Text_Print_11(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
    _varargs: Box<[c_char; 0]>,
) {
    crate::rec_fancy_text_print(
        text,
        x,
        y,
        fore,
        TEXTBTN_COLOR_SCHEME,
        back,
        flag,
    );
}

/// `FUNCTION.H:598`'s `Draw_Box`, routed onto the recorder.
pub unsafe fn Draw_Box_10(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    style: BoxStyleEnum,
    filled: bool,
) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}

/// `MOUSE.H:116-117`, routed onto the recorders.
pub unsafe fn Conditional_Hide_Mouse_7(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_8() {
    crate::rec_show_mouse();
}

/// The display surface's border call, routed onto the recorder.
impl GraphicViewPortClass {
    pub unsafe fn Draw_Rect(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_draw_rect(sx, sy, dx, dy, color);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
