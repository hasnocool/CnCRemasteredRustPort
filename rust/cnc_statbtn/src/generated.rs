use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type anon_0 = u32;
pub const anon_0_TPF_8POINT: anon_0 = 2;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_RIGHT: anon_0 = 512;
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
#[repr(C)]

pub struct Buffer {
    pub BufferPtr: *mut c_void,
    pub Size: i32,
    pub IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut c_char {
        return ((*this).BufferPtr as *mut c_char);
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        STATBTN_COLOR_SCHEME = scheme;
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return STATBTN_COLOR_SCHEME;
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

pub struct StaticButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,

    pub Background: Buffer,
    pub String: *mut c_char,
    pub PrintFlags: u16,
}
impl StaticButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: u32,
        mut text: *const c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).PrintFlags).write(style);
        (unsafe { (*this).Set_Text(text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width =
                    ((unsafe { String_Pixel_Width_6(((*this).String).cast_const()) }) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (STATBTN_FONT_HEIGHT as i32);
            }
        }
    }
pub unsafe fn construct(this: *mut Self) {
        // `StaticButtonClass(void) : GadgetClass(0, 0, 0, 0, FlagEnum(0))`,
        // `String(NULL)`, `PrintFlags(TPF_8POINT)`
        // (`REDALERT/STATBTN.CPP:104-109`).
        (*this).X = 0_i32;
        (*this).Y = 0_i32;
        (*this).Width = 0_i32;
        (*this).Height = 0_i32;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);
        (*this).String = std::ptr::null_mut();
        (*this).PrintFlags = 2_u16;
    }
pub unsafe fn Set_Text(&mut self, text: *const c_char, resize: bool) {
        if !((self.String).is_null()) {
            {
                let mut __p = self.String;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            self.String = std::ptr::null_mut();
        }
        if !((text).is_null()) {
            self.String = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(cnc_strlen(text)).wrapping_add(1_usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            if !((self.String).is_null()) {
                (unsafe { cnc_strcpy(self.String, text) });
            }
        }
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *((self as *mut Self) as *mut GadgetClass)) });
        if (resize) && (!((self.String).is_null())) {
            (unsafe { self.Draw_Background() });
            self.Width = ((unsafe { String_Pixel_Width_6((self.String).cast_const()) }) as i32);
            self.Height = ((STATBTN_FONT_HEIGHT as i32)
                + STATBTN_FONT_Y_SPACING);
            (unsafe {
                let mut _buffer: Buffer = std::mem::zeroed();
                Buffer::construct_1(&raw mut _buffer, std::ptr::null_mut(), 0);
                self.Background = _buffer;
            });
        }
    }
pub unsafe fn Draw_Background(&mut self) {
        if (((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null())
            && ((self.Width) > (0)))
            && ((self.Height) > (0))
        {
            (unsafe {
                Buffer::construct_2(
                    &raw mut self.Background,
                    ((self.Width) * (self.Height)),
                )
            });
            if !((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()) {
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    let _buff: *mut c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                    let _size: i32 = (unsafe { Buffer::Get_Size(&raw const self.Background) });
                    GraphicViewPortClass::To_Buffer(
                        &raw mut (*statbtn_current_page()),
                        _x,
                        _y,
                        _w,
                        _h,
                        _buff,
                        _size,
                    )
                });
            }
        }
        if (!((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()))
            && ((unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*statbtn_current_page()),
                )
            }) != 0)
        {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                let _Buffer: *mut c_void =
                    (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                Buffer_To_Page_10(
                    _x,
                    _y,
                    _w,
                    _h,
                    _Buffer,
                    &mut (*statbtn_current_page()),
                )
            });
            (unsafe {
                GraphicViewPortClass::Unlock(
                    &raw mut (*statbtn_current_page()),
                )
            });
        }
    }
pub unsafe fn Draw_Text(&mut self, text: *const c_char) {
        if !((self.String).is_null()) {
            let mut x: i32 = self.X;
            if (((self.PrintFlags as i32) & (anon_0_TPF_CENTER as i32)) != 0) {
                x += ((self.Width) / (2));
            }
            if (((self.PrintFlags as i32) & (anon_0_TPF_RIGHT as i32)) != 0) {
                x += ((self.Width) - (1));
            }
            (unsafe {
                let _y: u32 = (self.Y as u32);
                let _flag: u16 = self.PrintFlags;
                Fancy_Text_Print_11(
                    text,
                    (x as u32),
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    _flag,
                    Box::new([]),
                )
            });
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {
            if (statbtn_logic_page_is_seen())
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
                let _text: *const c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if (statbtn_logic_page_is_seen())
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

// ---------------------------------------------------------------------------
// The closure globals and definitions. cpp2rust does not emit `LogicPage`,
// `SeenBuff`, `FontHeight`, `FontYSpacing` or `GadgetClass::ColorScheme`; it
// leaves `LazyCell` references to statics that do not exist. They are spelled
// here with the shipped initial state, and the display calls route onto the
// crate's recorders the way `txtlabelstub.h` routes its printers.
// ---------------------------------------------------------------------------

static mut STATBTN_ON_SEEN_PAGE: bool = true;
static mut STATBTN_FONT_HEIGHT: i8 = 12;
static mut STATBTN_FONT_Y_SPACING: i32 = 3;
static mut STATBTN_COLOR_SCHEME: *mut RemapControlType = std::ptr::null_mut();

/// The shipped `LogicPage == &SeenBuff` gate. The stub's shipped initial state
/// is the seen buffer (`statbtnstub.cpp`), so one bool is the whole closure.
unsafe fn statbtn_logic_page_is_seen() -> bool {
    STATBTN_ON_SEEN_PAGE
}

static mut STATBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut STATBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The `LogicPage` the capture calls receive. The shipped global always points
/// at one of the two pages.
unsafe fn statbtn_current_page() -> *mut GraphicViewPortClass {
    if STATBTN_ON_SEEN_PAGE {
        &raw mut STATBTN_SEEN_BUFF
    } else {
        &raw mut STATBTN_OTHER_PAGE
    }
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn statbtn_set_logic_page_raw(on_seen: i32) {
    STATBTN_ON_SEEN_PAGE = on_seen != 0;
}

/// Set the shipped `FontHeight` (a `char`) and `FontYSpacing` (`int`).
pub unsafe fn statbtn_set_font(height: i8, y_spacing: i32) {
    STATBTN_FONT_HEIGHT = height;
    STATBTN_FONT_Y_SPACING = y_spacing;
}

/// Set the shipped `GadgetClass::ColorScheme`.
pub unsafe fn statbtn_set_color_scheme(scheme: *mut RemapControlType) {
    STATBTN_COLOR_SCHEME = scheme;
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
        STATBTN_COLOR_SCHEME,
        back,
        flag,
    );
}

/// `DRAWBUFF.H:42`'s `Buffer_To_Page`, routed onto the recorder.
pub unsafe fn Buffer_To_Page_10(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    buffer: *mut c_void,
    _view: &mut GraphicViewPortClass,
) {
    crate::rec_buffer_to_page(x, y, w, h, buffer);
}

/// `MOUSE.H:116-117`, routed onto the recorders.
pub unsafe fn Conditional_Hide_Mouse_7(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_8() {
    crate::rec_show_mouse();
}

/// The display surface's capture calls, routed onto the recorders.
impl GraphicViewPortClass {
    pub unsafe fn To_Buffer(
        _this: *mut Self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        buff: *mut c_void,
        size: i32,
    ) -> i32 {
        crate::rec_to_buffer(x, y, w, h, buff, size);
        0
    }

    pub unsafe fn Lock(_this: *mut Self) -> i32 {
        crate::rec_lock()
    }

    pub unsafe fn Unlock(_this: *mut Self) -> i32 {
        crate::rec_unlock()
    }
}

/// `BUFF.H:58`'s constructors, which cpp2rust declared but could not emit (the
/// bodies are the stub TU's). The observable contract is the one this unit
/// reads: `Get_Buffer` is null exactly when nothing is allocated, and
/// `Get_Size` is the requested byte count. The memory itself is display-layer
/// work, so an allocated buffer gets a non-null sentinel.
impl Buffer {
    pub unsafe fn construct_1(this: *mut Self, ptr: *mut c_void, size: i32) {
        (*this).BufferPtr = ptr;
        (*this).Size = size;
        (*this).IsAllocated = false;
    }

    pub unsafe fn construct_2(this: *mut Self, size: i32) {
        if size > 0 {
            (*this).BufferPtr = 1_usize as *mut c_void;
            (*this).Size = size;
            (*this).IsAllocated = true;
        } else {
            (*this).BufferPtr = std::ptr::null_mut();
            (*this).Size = size;
            (*this).IsAllocated = false;
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
