use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BoxStyleType {
    pub Filler: i32,
    pub Shadow: i32,
    pub Highlight: i32,
    pub Corner: i32,
}
pub type BoxStyleEnum = u8;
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
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { crate::rec_fill_rect(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { crate::rec_draw_rect(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { crate::rec_draw_line(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (unsafe { crate::rec_put_pixel(x, y, color) });
    }
    pub unsafe fn Print(
        this: *mut Self,
        mut text: *const c_char,
        mut x: u32,
        mut y: u32,
        mut fore: i32,
        mut back: i32,
    ) {
        (unsafe { crate::rec_print(text, x, y, fore, back) });
    }
    pub unsafe fn Blit(
        this: *mut Self,
        mut source: *mut GraphicViewPortClass,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut w: i32,
        mut h: i32,
        mut has_source: i32,
    ) {
        (unsafe { crate::rec_blit(x1, y1, x2, y2, w, h, has_source) });
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMouseClass {}
impl WWMouseClass {
    pub unsafe fn Draw_Mouse(this: *mut Self, mut _a0: *mut GraphicViewPortClass) {
        (unsafe { crate::rec_draw_mouse() });
    }
    pub unsafe fn Erase_Mouse(
        this: *mut Self,
        mut _a0: *mut GraphicViewPortClass,
        mut forced: i32,
    ) {
        (unsafe { crate::rec_erase_mouse(forced) });
    }
}
pub unsafe fn Set_Logic_Page_15(page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (unsafe { crate::rec_logic_page() });
    let mut old: *mut GraphicViewPortClass =
        (*crate::logic_page_slot());
    (*crate::logic_page_slot()) = (page);
    return old;
}
pub unsafe fn Set_Logic_Page_17(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (unsafe { crate::rec_logic_page() });
    let mut old: *mut GraphicViewPortClass =
        (*crate::logic_page_slot());
    (*crate::logic_page_slot()) = page;
    return old;
}
pub unsafe fn Conditional_Hide_Mouse_18(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (unsafe { crate::rec_hide_mouse(x1, y1, x2, y2) });
}
pub unsafe fn Conditional_Show_Mouse_20() {
    (unsafe { crate::rec_show_mouse() });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (unsafe { crate::rec_retrieve(filename) });
        return (1 as *const c_void);
    }
}
pub unsafe fn CC_Draw_Shape_23(
    mut shape: *const c_void,
    mut shape_num: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
) {
    (unsafe { crate::rec_draw_shape(shape, shape_num, x, y, (window as i32), flags) });
}
pub unsafe fn CC_Draw_Shape_25(
    mut shape: *const c_void,
    mut shape_num: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut _a6: *const c_void,
    mut _a7: *const c_void,
    mut _a8: i32,
) {
    (unsafe { crate::rec_draw_shape(shape, shape_num, x, y, (window as i32), flags) });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*grey_26_get_mut())
            as *mut RemapControlType);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct grey_26_SyncCell<T>(T);
impl<T> std::ops::Deref for grey_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for grey_26_SyncCell<T> {}
unsafe impl<T> Send for grey_26_SyncCell<T> {}

unsafe fn __static_init_grey_26() -> grey_26_SyncCell<RemapControlType> {
    grey_26_SyncCell(unsafe { 
    RemapControlType {
        BrightColor: 15_u8,
        Color: 0_u8,
        RemapTable: [0; 256],
        FontRemap: [0; 16],
        Shadow: 0_u8,
        Background: 0_u8,
        Corners: 0_u8,
        Highlight: 0_u8,
        Box: 0_u8,
        Bright: 0_u8,
        Underline: 0_u8,
        Bar: 0_u8,
    }

    })
}

/// The static, initialised exactly once.
pub static grey_26: std::sync::OnceLock<grey_26_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn grey_26_get() -> &'static RemapControlType {
    &grey_26.get_or_init(|| unsafe { __static_init_grey_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn grey_26_get_mut() -> &'static mut RemapControlType {
    let cell = grey_26.get_or_init(|| unsafe { __static_init_grey_26() });
    &mut (*(cell as *const grey_26_SyncCell<RemapControlType> as *mut grey_26_SyncCell<RemapControlType>)).0
}
pub unsafe fn Set_Font_42(mut font: *const c_void) {
    (unsafe { crate::rec_set_font(font) });
}
pub unsafe fn Set_Font_Palette_44(mut palette: *mut u8) {
    (unsafe { crate::rec_set_font_palette((palette).cast_const()) });
}
pub unsafe fn Char_Pixel_Width_46(mut _a0: c_char) -> i32 {
    return 6;
}
pub unsafe fn String_Pixel_Width_47(mut text: *const c_char) -> i32 {
    let mut width: i32 = 0;
    'loop_: while ((*text.postfix_inc()) != 0) {
        width += 6;
    }
    return width;
}
pub unsafe fn Text_String_48(mut string: i32) -> *const c_char {
    let mut out: *mut c_char =
        (*buffer_49_get_mut()).as_mut_ptr();
    let mut value: i32 = string;
    if ((value) < (0)) {
        (*out.postfix_inc()) = ('-' as c_char);
        value = -value;
    }
    let mut digits: [c_char; 12] = [(0 as c_char); 12];
    let mut count: i32 = 0;
    if ((value) == (0)) {
        digits[(count.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while (value != 0) {
        digits[(count.postfix_inc()) as usize] =
            (((('0' as c_char) as i32) + ((value) % (10))) as c_char);
        value /= 10;
    }
    'loop_: while (count != 0) {
        (*out.postfix_inc()) = digits[((count.prefix_dec_deref())) as usize];
    }
    (*out) = ('\0' as c_char);
    return ((*buffer_49_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_49_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_49_SyncCell<T> {}
unsafe impl<T> Send for buffer_49_SyncCell<T> {}

unsafe fn __static_init_buffer_49() -> buffer_49_SyncCell<[c_char; 32]> {
    buffer_49_SyncCell(unsafe {  [(0 as c_char); 32] 
    })
}

/// The static, initialised exactly once.
pub static buffer_49: std::sync::OnceLock<buffer_49_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_49_get() -> &'static [c_char; 32] {
    &buffer_49.get_or_init(|| unsafe { __static_init_buffer_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_49_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_49.get_or_init(|| unsafe { __static_init_buffer_49() });
    &mut (*(cell as *const buffer_49_SyncCell<[c_char; 32]> as *mut buffer_49_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn Dialog_Box_50(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*crate::window_list())
        [(WindowNumberType_WINDOW_PARTIAL) as usize][(WindowIndexType_WINDOWX) as usize] = x;
    (*crate::window_list())
        [(WindowNumberType_WINDOW_PARTIAL) as usize][(WindowIndexType_WINDOWY) as usize] = y;
    (*crate::window_list())
        [(WindowNumberType_WINDOW_PARTIAL) as usize][(WindowIndexType_WINDOWWIDTH) as usize] = w;
    (*crate::window_list())
        [(WindowNumberType_WINDOW_PARTIAL) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] = h;
    let mut oldpage: *mut GraphicViewPortClass = (unsafe {
        Set_Logic_Page_15(&mut (*crate::hid_page()))
    });
    let mut cx: i32 = ((w) / (2));
    let mut cy: i32 = ((h) / (2));
    let mut shapedata: *const c_void =
        (unsafe { MFCD::Retrieve(c"DD-BKGND.SHP".as_ptr()) });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            ((cx) - (312)),
            ((cy) - (192)),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            1,
            cx,
            ((cy) - (192)),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            2,
            ((cx) - (312)),
            cy,
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe { CC_Draw_Shape_23(shapedata, 3, cx, cy, WindowNumberType_WINDOW_PARTIAL, 16) });
    shapedata = (unsafe { MFCD::Retrieve(c"DD-EDGE.SHP".as_ptr()) });
    {
        let mut yy: i32 = 0;
        'loop_: while ((yy) < (h)) {
            'for_body: {
                (unsafe {
                    CC_Draw_Shape_23(
                        shapedata,
                        0,
                        ((7) * (2)),
                        yy,
                        WindowNumberType_WINDOW_PARTIAL,
                        16,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_23(
                        shapedata,
                        1,
                        ((w) - (((7) + (8)) * (2))),
                        yy,
                        WindowNumberType_WINDOW_PARTIAL,
                        16,
                    )
                });
            }
            yy += 6;
        }
    }
    shapedata = (unsafe { MFCD::Retrieve(c"DD-LEFT.SHP".as_ptr()) });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            0,
            ((cy) - ((100) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe { CC_Draw_Shape_23(shapedata, 0, 0, cy, WindowNumberType_WINDOW_PARTIAL, 16) });
    shapedata = (unsafe { MFCD::Retrieve(c"DD-RIGHT.SHP".as_ptr()) });
    let mut rightx: i32 = ((w) - ((7) * (2)));
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            rightx,
            ((cy) - ((100) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            rightx,
            cy,
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    shapedata = (unsafe { MFCD::Retrieve(c"DD-BOTM.SHP".as_ptr()) });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            ((cx) - ((160) * (2))),
            ((h) - ((8) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            cx,
            ((h) - ((8) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    shapedata = (unsafe { MFCD::Retrieve(c"DD-TOP.SHP".as_ptr()) });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            0,
            ((cx) - ((160) * (2))),
            0,
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe { CC_Draw_Shape_23(shapedata, 0, cx, 0, WindowNumberType_WINDOW_PARTIAL, 16) });
    shapedata = (unsafe { MFCD::Retrieve(c"DD-CRNR.SHP".as_ptr()) });
    (unsafe { CC_Draw_Shape_23(shapedata, 0, 0, 0, WindowNumberType_WINDOW_PARTIAL, 16) });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            1,
            ((w) - (((12) * (2)) - (1))),
            0,
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            2,
            0,
            ((h) - ((12) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        CC_Draw_Shape_23(
            shapedata,
            3,
            ((w) - (((12) * (2)) - (1))),
            ((h) - ((12) * (2))),
            WindowNumberType_WINDOW_PARTIAL,
            16,
        )
    });
    (unsafe {
        WWMouseClass::Draw_Mouse(
            &raw mut (*(crate::wwmouse())),
            (&raw mut (*crate::hid_page())
                as *mut GraphicViewPortClass),
        )
    });
    (unsafe {
        let _x1: i32 = x;
        let _y1: i32 = y;
        let _x2: i32 = x;
        let _y2: i32 = y;
        GraphicViewPortClass::Blit(
            &raw mut (*crate::hid_page()),
            &mut (*crate::seen_buff()),
            _x1,
            _y1,
            _x2,
            _y2,
            w,
            h,
            (false as i32),
        )
    });
    (unsafe {
        WWMouseClass::Erase_Mouse(
            &raw mut (*(crate::wwmouse())),
            (&raw mut (*crate::hid_page())
                as *mut GraphicViewPortClass),
            0,
        )
    });
    (unsafe { Set_Logic_Page_17(oldpage) });
}
pub unsafe fn Draw_Box_51(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
    let ButtonColors: [BoxStyleType; 6] = [
        BoxStyleType {
            Filler: ((*scheme).Background as i32),
            Shadow: ((*scheme).Highlight as i32),
            Highlight: ((*scheme).Shadow as i32),
            Corner: ((*scheme).Corners as i32),
        },
        BoxStyleType {
            Filler: ((*scheme).Background as i32),
            Shadow: ((*scheme).Shadow as i32),
            Highlight: ((*scheme).Highlight as i32),
            Corner: ((*scheme).Corners as i32),
        },
        BoxStyleType {
            Filler: 13,
            Shadow: 15,
            Highlight: 12,
            Corner: 13,
        },
        BoxStyleType {
            Filler: 13,
            Shadow: 12,
            Highlight: 14,
            Corner: 13,
        },
        BoxStyleType {
            Filler: 12,
            Shadow: ((*scheme).Box as i32),
            Highlight: ((*scheme).Box as i32),
            Corner: 12,
        },
        BoxStyleType {
            Filler: 12,
            Shadow: ((*scheme).Box as i32),
            Highlight: ((*scheme).Box as i32),
            Corner: 12,
        },
    ];
    w.postfix_dec();
    h.postfix_dec();
    let style: *const BoxStyleType = &ButtonColors[(up) as usize];
    if filled {
        (unsafe {
            let _x1: i32 = x;
            let _y1: i32 = y;
            let _x2: i32 = ((x) + (w));
            let _y2: i32 = ((y) + (h));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*crate::logic_page_slot())),
                _x1,
                _y1,
                _x2,
                _y2,
                (*style).Filler,
            )
        });
    }
    'switch: {
        match { (up as i32) } {
            __v if __v == ((BoxStyleEnum_BOXSTYLE_BOX) as i32) => {
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                break 'switch;
            }
            __v if __v == ((BoxStyleEnum_BOXSTYLE_BORDER) as i32) => {
                (unsafe {
                    let _x1: i32 = ((x) + (1));
                    let _y1: i32 = ((y) + (1));
                    let _x2: i32 = (((x) + (w)) - (1));
                    let _y2: i32 = (((y) + (h)) - (1));
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = ((y) + (h));
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Shadow,
                    )
                });
                (unsafe {
                    let _x1: i32 = ((x) + (w));
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Shadow,
                    )
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = y;
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = x;
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*crate::logic_page_slot())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*(*crate::logic_page_slot())),
                        x,
                        ((y) + (h)),
                        (*style).Corner,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*(*crate::logic_page_slot())),
                        ((x) + (w)),
                        y,
                        (*style).Corner,
                    )
                });
                break 'switch;
            }
        }
    };
}
pub unsafe fn Format_Window_String_52(
    mut string: *mut c_char,
    mut maxlinelen: i32,
    mut width: *mut i32,
    height: *mut i32,
) -> i32 {
    let mut linelen: i32 = 0_i32;
    let mut lines: i32 = 0;
    (*width) = 0;
    (*height) = 0;
    if !(!(string).is_null()) {
        return (0);
    }
    'loop_: while ((*string) != 0) {
        linelen = 0;
        (*height) += (((*crate::font_height()) as i32)
            + (*crate::font_y_spacing()));
        lines.postfix_inc();
        if (((*string) as i32) == (('@' as c_char) as i32)) {
            (*string) = ('\r' as c_char);
        }
        'loop__2: while ((((linelen) < (maxlinelen))
            && (((*string) as i32) != (('\r' as c_char) as i32)))
            && (((*string) as i32) != (('\0' as c_char) as i32)))
            && (((*string) as i32) != (('@' as c_char) as i32))
        {
            linelen += (unsafe { Char_Pixel_Width_46((*string.postfix_inc())) });
        }
        if ((linelen) >= (maxlinelen)) {
            'loop__3: while (((((*string) as i32) != ((' ' as c_char) as i32))
                && (((*string) as i32) != (('\r' as c_char) as i32)))
                && (((*string) as i32) != (('\0' as c_char) as i32)))
                && (((*string) as i32) != (('@' as c_char) as i32))
            {
                linelen -= (unsafe { Char_Pixel_Width_46((*string.postfix_dec())) });
            }
        }
        if ((linelen) > (*width)) {
            (*width) = linelen;
        }
        if ((*string) != 0) {
            (*string.postfix_inc()) = ('\r' as c_char);
        }
    }
    return (lines);
}
pub unsafe fn Window_Box_53(mut window: WindowNumberType, mut style: BoxStyleEnum) {
    let mut x: i32 = (*crate::window_list())
        [(window) as usize][(WindowIndexType_WINDOWX) as usize];
    let mut y: i32 = (*crate::window_list())
        [(window) as usize][(WindowIndexType_WINDOWY) as usize];
    let mut w: i32 = (*crate::window_list())
        [(window) as usize][(WindowIndexType_WINDOWWIDTH) as usize];
    let mut h: i32 = (*crate::window_list())
        [(window) as usize][(WindowIndexType_WINDOWHEIGHT) as usize];
    if ((*crate::logic_page_slot())
        == (&raw mut (*crate::seen_buff())
            as *mut GraphicViewPortClass))
    {
        (unsafe {
            let _x1: i32 = x;
            let _y1: i32 = y;
            let _x2: i32 = ((x) + (w));
            let _y2: i32 = ((y) + (h));
            Conditional_Hide_Mouse_18(_x1, _y1, _x2, _y2)
        });
    }
    (unsafe { Draw_Box_51(x, y, w, h, style, true) });
    if ((*crate::logic_page_slot())
        == (&raw mut (*crate::seen_buff())
            as *mut GraphicViewPortClass))
    {
        (unsafe { Conditional_Show_Mouse_20() });
    }
}
pub unsafe fn Simple_Text_Print_54(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
) {
    let mut font: *const c_void = std::ptr::null();
    let mut shadow: i32 = 0_i32;
    let mut fontpalette: [u8; 16] = [0_u8; 16];
    let mut forecolor: i32 = 0_i32;
    if (fore).is_null() {
        fore = (&mut (*crate::color_remaps())[(2) as usize]
            as *mut RemapControlType);
    }
    {
        let mut __tmp_0 = { ((&mut fontpalette[(0) as usize] as *mut u8) as *mut c_void) };
        let mut __tmp_1 = { (back as i32) };
        let mut byte_0 = __tmp_0 as *mut u8;
        for offset in 0..16_usize {
            *byte_0.offset(offset as isize) = __tmp_1 as u8;
        }
        __tmp_0
    };
    forecolor = ((*fore).Color as i32);
    let mut point: i32 = ((flag as i32) & (15_u16 as i32));
    if (((((point) == (5)) || ((point) == (6))) || ((point) == (8))) || ((point) == (9)))
        || ((point) == (10))
    {
        if (((flag as i32) & (16384)) != 0) {
            {
                let mut __tmp_2 = { (fontpalette.as_mut_ptr() as *mut c_void) };
                let mut __tmp_3 = { ((*fore).FontRemap.as_mut_ptr() as *const c_void) };
                if 16_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 16_usize)
                }
                __tmp_2
            };
            forecolor = ((*fore).Color as i32);
            if ((point) == (10)) {
                forecolor = (fontpalette[(1) as usize] as i32);
            }
        } else {
            {
                let mut __tmp_4 =
                    { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut c_void) };
                let mut __tmp_5 = { ((*fore).Color as i32) };
                let mut byte_0 = __tmp_4 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = __tmp_5 as u8;
                }
                __tmp_4
            };
            forecolor = ((*fore).Color as i32);
        }
        if (((flag as i32) & (4096)) != 0) {
            forecolor = ((*fore).Color as i32);
            {
                let mut __tmp_6 =
                    { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut c_void) };
                let mut __tmp_7 = { ((*fore).Color as i32) };
                let mut byte_0 = __tmp_6 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = __tmp_7 as u8;
                }
                __tmp_6
            };
        }
        if (((flag as i32) & (8192)) != 0) {
            forecolor = ((*fore).Bright as i32);
            {
                let mut __tmp_8 =
                    { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut c_void) };
                let mut __tmp_9 = { ((*fore).BrightColor as i32) };
                let mut byte_0 = __tmp_8 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = __tmp_9 as u8;
                }
                __tmp_8
            };
        }
    }
    (*xspace_56_get_mut()) = 1;
    (*yspace_55_get_mut()) = 0;
    'switch: {
        match { point } {
            __v if __v == 11 => {
                font = (crate::font_token(1));
                break 'switch;
            }
            __v if __v == 8 => {
                font = (crate::font_token(2));
                break 'switch;
            }
            __v if __v == 7 => {
                font = (crate::font_token(3));
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 5 => {
                font = (crate::font_token(4));
                break 'switch;
            }
            __v if __v == 6 => {
                font = (crate::font_token(5));
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 3 => {
                (*xspace_56_get_mut()) += 1;
                font = (crate::font_token(6));
                flag = (((flag as i32) & (!(((32) | (64)) | (16)))) as u16);
                break 'switch;
            }
            __v if __v == 1 => {
                font = (crate::font_token(7));
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 9 => {
                font = (crate::font_token(11));
                (*yspace_55_get_mut()) += 1;
                (*xspace_56_get_mut()) -= 1;
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 2 => {
                font = (crate::font_token(8));
                (*xspace_56_get_mut()) -= 2;
                (*yspace_55_get_mut()) -= 4;
                break 'switch;
            }
            __v if __v == 4 => {
                (*xspace_56_get_mut()) -= 4;
                font = (crate::font_token(9));
                break 'switch;
            }
            __v if __v == 10 => {
                font = (crate::font_token(10));
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            _ => {
                font = (crate::font_token(0));
                break 'switch;
            }
        }
    };
    shadow = ((flag as i32) & ((((16) | (32)) | (64)) | (128)));
    'switch: {
        match { shadow } {
            __v if __v == 16 => {
                fontpalette[(2) as usize] = (back as u8);
                fontpalette[(3) as usize] = (back as u8);
                (*xspace_56_get_mut()) -= 1;
                (*yspace_55_get_mut()) -= 2;
                break 'switch;
            }
            __v if __v == 32 => {
                fontpalette[(2) as usize] = 12_u8;
                fontpalette[(3) as usize] = (back as u8);
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 128 => {
                fontpalette[(2) as usize] = (((((14) * (16)) + (7)) + (1)) as u8);
                fontpalette[(3) as usize] = (back as u8);
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            __v if __v == 64 => {
                fontpalette[(2) as usize] = 12_u8;
                fontpalette[(3) as usize] = 12_u8;
                (*xspace_56_get_mut()) -= 1;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if ((point) != (10)) {
        fontpalette[(0) as usize] = (back as u8);
        fontpalette[(1) as usize] = (*fore).Color;
    }
    (*crate::font_x_spacing()) =
        (*xspace_56_get_mut());
    (*crate::font_y_spacing()) =
        (*yspace_55_get_mut());
    (unsafe { Set_Font_42(font) });
    (unsafe { Set_Font_Palette_44(fontpalette.as_mut_ptr()) });
    if (!(text).is_null()) && ((*text) != 0) {
        'switch: {
            match { ((flag as i32) & ((256) | (512))) } {
                __v if __v == 256 => {
                    x = (x)
                        .wrapping_sub((((unsafe { String_Pixel_Width_47(text) }) >> (1)) as u32));
                    break 'switch;
                }
                __v if __v == 512 => {
                    x = (x).wrapping_sub(((unsafe { String_Pixel_Width_47(text) }) as u32));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if ((x)
            < ((unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw const (*(*crate::logic_page_slot())
                        .cast_const()),
                )
            }) as u32))
            && ((y)
                < ((unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw const (*(*crate::logic_page_slot())
                        .cast_const()),
                    )
                }) as u32))
        {
            (unsafe {
                GraphicViewPortClass::Print(
                    &raw mut (*(*crate::logic_page_slot())),
                    text,
                    x,
                    y,
                    forecolor,
                    (back as i32),
                )
            });
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct yspace_55_SyncCell<T>(T);
impl<T> std::ops::Deref for yspace_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for yspace_55_SyncCell<T> {}
unsafe impl<T> Send for yspace_55_SyncCell<T> {}

unsafe fn __static_init_yspace_55() -> yspace_55_SyncCell<i32> {
    yspace_55_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static yspace_55: std::sync::OnceLock<yspace_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn yspace_55_get() -> &'static i32 {
    &yspace_55.get_or_init(|| unsafe { __static_init_yspace_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn yspace_55_get_mut() -> &'static mut i32 {
    let cell = yspace_55.get_or_init(|| unsafe { __static_init_yspace_55() });
    &mut (*(cell as *const yspace_55_SyncCell<i32> as *mut yspace_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct xspace_56_SyncCell<T>(T);
impl<T> std::ops::Deref for xspace_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for xspace_56_SyncCell<T> {}
unsafe impl<T> Send for xspace_56_SyncCell<T> {}

unsafe fn __static_init_xspace_56() -> xspace_56_SyncCell<i32> {
    xspace_56_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static xspace_56: std::sync::OnceLock<xspace_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn xspace_56_get() -> &'static i32 {
    &xspace_56.get_or_init(|| unsafe { __static_init_xspace_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn xspace_56_get_mut() -> &'static mut i32 {
    let cell = xspace_56.get_or_init(|| unsafe { __static_init_xspace_56() });
    &mut (*(cell as *const xspace_56_SyncCell<i32> as *mut xspace_56_SyncCell<i32>)).0
}
pub unsafe fn Fancy_Text_Print_57(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut buffer: [c_char; 512] = [(0 as c_char); 512];
    let mut arg: *const VaArg = ::std::ptr::null();
    if ((text) != (0)) {
        arg = __args.as_ptr();
        let mut tptr: *const c_char = (unsafe { Text_String_48(text) });
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), tptr, arg) });
        (unsafe {
            Simple_Text_Print_54((buffer.as_mut_ptr()).cast_const(), x, y, fore, back, flag)
        });
    } else {
        (unsafe { Simple_Text_Print_54(std::ptr::null(), x, y, fore, back, flag) });
    }
}
pub unsafe fn Fancy_Text_Print_59(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut buffer: [c_char; 512] = [(0 as c_char); 512];
    let mut arg: *const VaArg = ::std::ptr::null();
    if !(text).is_null() {
        arg = __args.as_ptr();
        (unsafe { cnc_vsprintf(buffer.as_mut_ptr(), text, arg) });
        (unsafe {
            Simple_Text_Print_54((buffer.as_mut_ptr()).cast_const(), x, y, fore, back, flag)
        });
    } else {
        (unsafe { Simple_Text_Print_54(std::ptr::null(), x, y, fore, back, flag) });
    }
}
pub unsafe fn Conquer_Clip_Text_Print_60(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    let mut buffer: [c_char; 512] = [(0 as c_char); 512];
    if !(text).is_null() {
        (unsafe { cnc_strcpy(buffer.as_mut_ptr(), text) });
        let mut source: *mut c_char = (&mut buffer[(0) as usize] as *mut c_char);
        let mut offset: u32 = 0_u32;
        let mut processing: i32 = (true as i32);
        'loop_: while (processing != 0) && ((offset) < (width as u32)) {
            let mut ptr: *mut c_char =
                (unsafe { cnc_strchr(source, (('\t' as c_char) as i32)) });
            if !(ptr).is_null() {
                (*ptr) = ('\0' as c_char);
            }
            if ((*source) != 0) {
                let mut w: i32 = 0;
                let mut bptr: *mut c_char = source;
                let mut __do_while = true;
                'loop__4: while __do_while
                    || (((*bptr) != 0) && (((offset).wrapping_add((w as u32))) < (width as u32)))
                {
                    __do_while = false;
                    w += (unsafe { Char_Pixel_Width_46((*bptr.postfix_inc())) });
                }
                if (((offset).wrapping_add((w as u32))) >= (width as u32)) {
                    bptr.postfix_dec();
                    w -= (unsafe { Char_Pixel_Width_46((*bptr)) });
                    (*bptr) = ('\0' as c_char);
                    processing = 0;
                }
                (unsafe {
                    Simple_Text_Print_54(
                        (source).cast_const(),
                        (x).wrapping_add(offset),
                        y,
                        fore,
                        back,
                        flag,
                    )
                });
                offset = (offset).wrapping_add((w as u32));
            }
            if !(ptr).is_null() {
                if !(tabs).is_null() {
                    'loop__5: while ((offset as i32) > (*tabs)) {
                        tabs.postfix_inc();
                    }
                    offset = ((*tabs) as u32);
                } else {
                    offset = (((offset).wrapping_add((((1) / (50)) as u32))).wrapping_add(1_u32))
                        .wrapping_mul(50_u32);
                }
                source = ptr.offset((1) as isize);
            } else {
                break;
            }
        }
    }
}
pub unsafe fn Plain_Text_Print_63(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut scheme: RemapControlType = <RemapControlType>::default();
    {
        let mut __tmp_10 = { ((&mut scheme as *mut RemapControlType) as *mut c_void) };
        let mut byte_0 = __tmp_10 as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_10
    };
    {
        let mut __tmp_11 =
            { ((&mut (scheme.FontRemap[(4) as usize]) as *mut u8) as *mut c_void) };
        let mut __tmp_12 = { (fore as i32) };
        let mut byte_0 = __tmp_11 as *mut u8;
        for offset in 0..12_usize {
            *byte_0.offset(offset as isize) = __tmp_12 as u8;
        }
        __tmp_11
    };
    scheme.BrightColor = (fore as u8);
    scheme.Color = (fore as u8);
    scheme.Shadow = (fore as u8);
    scheme.Background = (fore as u8);
    scheme.Corners = (fore as u8);
    scheme.Highlight = (fore as u8);
    scheme.Box = (fore as u8);
    scheme.Bright = (fore as u8);
    scheme.Underline = (fore as u8);
    scheme.Bar = (fore as u8);
    (unsafe {
        Fancy_Text_Print_57(
            text,
            x,
            y,
            (&mut scheme as *mut RemapControlType),
            back,
            flag,
            Box::new([]),
        )
    });
}
pub unsafe fn Plain_Text_Print_64(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut scheme: RemapControlType = <RemapControlType>::default();
    {
        let mut __tmp_13 = { ((&mut scheme as *mut RemapControlType) as *mut c_void) };
        let mut byte_0 = __tmp_13 as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_13
    };
    {
        let mut __tmp_14 =
            { ((&mut (scheme.FontRemap[(4) as usize]) as *mut u8) as *mut c_void) };
        let mut __tmp_15 = { (fore as i32) };
        let mut byte_0 = __tmp_14 as *mut u8;
        for offset in 0..12_usize {
            *byte_0.offset(offset as isize) = __tmp_15 as u8;
        }
        __tmp_14
    };
    scheme.BrightColor = (fore as u8);
    scheme.Color = (fore as u8);
    scheme.Shadow = (fore as u8);
    scheme.Background = (fore as u8);
    scheme.Corners = (fore as u8);
    scheme.Highlight = (fore as u8);
    scheme.Box = (fore as u8);
    scheme.Bright = (fore as u8);
    scheme.Underline = (fore as u8);
    scheme.Bar = (fore as u8);
    (unsafe {
        Fancy_Text_Print_59(
            text,
            x,
            y,
            (&mut scheme as *mut RemapControlType),
            back,
            flag,
            Box::new([]),
        )
    });
}
pub unsafe fn Font_Palette_65(mut color: i32) -> *mut u8 {
    {
        let mut byte_0 = ((*_fpalette_66_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 16]>() {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        ((*_fpalette_66_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&mut (*_fpalette_66_get_mut())
            [(11) as usize] as *mut u8) as *mut c_void) as *mut u8;
        for offset in 0..5_usize {
            *byte_0.offset(offset as isize) = color as u8;
        }
        ((&mut (*_fpalette_66_get_mut())[(11) as usize]
            as *mut u8) as *mut c_void)
    };
    return (*_fpalette_66_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _fpalette_66_SyncCell<T>(T);
impl<T> std::ops::Deref for _fpalette_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _fpalette_66_SyncCell<T> {}
unsafe impl<T> Send for _fpalette_66_SyncCell<T> {}

unsafe fn __static_init__fpalette_66() -> _fpalette_66_SyncCell<[u8; 16]> {
    _fpalette_66_SyncCell(unsafe {  [0_u8; 16] 
    })
}

/// The static, initialised exactly once.
pub static _fpalette_66: std::sync::OnceLock<_fpalette_66_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _fpalette_66_get() -> &'static [u8; 16] {
    &_fpalette_66.get_or_init(|| unsafe { __static_init__fpalette_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _fpalette_66_get_mut() -> &'static mut [u8; 16] {
    let cell = _fpalette_66.get_or_init(|| unsafe { __static_init__fpalette_66() });
    &mut (*(cell as *const _fpalette_66_SyncCell<[u8; 16]> as *mut _fpalette_66_SyncCell<[u8; 16]>)).0
}
pub unsafe fn Draw_Caption_67(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (unsafe { Draw_Caption_68((unsafe { Text_String_48(text) }), x, y, w) });
}
pub unsafe fn Draw_Caption_68(mut text: *const c_char, mut x: i32, mut y: i32, mut w: i32) {
    if (!((text).is_null())) && (((*text) as i32) != (('\0' as c_char) as i32)) {
        if crate::debug_map() {
            (unsafe {
                Fancy_Text_Print_59(
                    text,
                    ((((w) / (2)) + (x)) as u32),
                    ((((2) * (2)) + (y)) as u32),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((((256) | (9)) | (16384)) | (16)) as u16),
                    Box::new([]),
                )
            });
        } else {
            (unsafe {
                Fancy_Text_Print_59(
                    text,
                    ((((w) / (2)) + (x)) as u32),
                    ((((8) * (2)) + (y)) as u32),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((256) | ((6) | (16))) as u16),
                    Box::new([]),
                )
            });
            let mut length: i32 = (unsafe { String_Pixel_Width_47(text) });
            (unsafe {
                let _x1: i32 = (((x) + ((w) / (2))) - ((length) / (2)));
                let _y1: i32 = ((((y)
                    + ((*crate::font_height()) as i32))
                    + (*crate::font_y_spacing()))
                    + ((8) * (2)));
                let _x2: i32 = (((x) + ((w) / (2))) + ((length) / (2)));
                let _y2: i32 = ((((y)
                    + ((*crate::font_height()) as i32))
                    + (*crate::font_y_spacing()))
                    + ((8) * (2)));
                GraphicViewPortClass::Draw_Line(
                    &raw mut (*(*crate::logic_page_slot())),
                    _x1,
                    _y1,
                    _x2,
                    _y2,
                    ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Box as i32),
                )
            });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
