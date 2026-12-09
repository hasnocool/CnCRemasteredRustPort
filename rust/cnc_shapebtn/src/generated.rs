use std::ffi::{c_void};
pub type WindowNumberType = u32;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type ShapeFlags_Type = u32;
pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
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
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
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
        GadgetClass::construct(
            this as *mut Self as *mut GadgetClass,
            x, y, w, h, flags, sticky,
        );
        (*this).ID = id;
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), forced) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,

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
        ControlClass::construct(
            this as *mut Self as *mut ControlClass,
            id, x, y, w, h, ((1) | (4)), (true as i32),
        );
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
pub type ShapeButtonClass_ShapeButtonClassEnums = u32;
pub const ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE: ShapeButtonClass_ShapeButtonClassEnums =
    0;
pub const ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 1;
pub const ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ShapeButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub ReflectButtonState: u32,
    pub ShapeData: *const c_void,
}
impl ShapeButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        ToggleClass::construct(
            this as *mut Self as *mut ToggleClass,
            id, x, y, 0, 0,
        );
        (*this).ReflectButtonState = (false as u32);
        (*this).ShapeData = std::ptr::null();
        (unsafe { (*this).Set_Shape(shape) });
    }
pub unsafe fn Get_Shape_Data(this: *mut Self) -> *const c_void {
        return ((*this).ShapeData);
    }

    pub unsafe fn construct(this: *mut Self) {
        // `ShapeButtonClass() : ToggleClass(0, 0, 0, 0, 0),
        // ReflectButtonState(false)`; `ShapeData` is left uninitialised by the
        // shipped constructor and is zeroed here like every other field.
        ToggleClass::construct(this as *mut Self as *mut ToggleClass, 0, 0, 0, 0, 0);
        (*this).ReflectButtonState = (false as u32);
        (*this).ShapeData = std::ptr::null();
    }
pub unsafe fn Set_Shape(&mut self, data: *const c_void) {
        self.ShapeData = data;
        if !(self.ShapeData).is_null() {
            self.Width = ((unsafe { Get_Build_Frame_Width_5(self.ShapeData) }) as i32);
            self.Height = ((unsafe { Get_Build_Frame_Height_6(self.ShapeData) }) as i32);
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *((self as *mut Self) as *mut ControlClass), forced) }) != 0) && (!(self.ShapeData).is_null()) {
            if (shapebtn_logic_page_is_seen())
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_2(_x1, _y1, _x2, _y2)
                });
            }
            let mut shapenum: i32 = 0;
            if (self.IsDisabled != 0) {
                shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE as i32);
            } else {
                if !(self.ReflectButtonState != 0) {
                    if (self.IsPressed != 0) {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE as i32);
                    } else {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE as i32);
                    }
                } else {
                    shapenum = (self.IsOn as i32);
                }
            }
            (unsafe {
                let _shapefile: *const c_void = self.ShapeData;
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                CC_Draw_Shape_3(
                    _shapefile,
                    shapenum,
                    _x,
                    _y,
                    WindowNumberType_WINDOW_MAIN,
                    ShapeFlags_Type_SHAPE_NORMAL,
                )
            });
            if (shapebtn_logic_page_is_seen())
            {
                (unsafe { Conditional_Show_Mouse_4() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// The closure globals and definitions. `LogicPage` and `SeenBuff` are not
// emitted by the translation; the shipped initial state is the seen buffer.
// `Get_Build_Frame_Width/Height` read the shipped `KeyFrameHeaderType`
// (`2KEYFRAM.CPP:46-54`): width at byte 6, height at byte 8. The runtime calls
// route onto the crate's recorders, the way `txtlabelstub.h` routes its
// printers.
// ---------------------------------------------------------------------------

static mut SHAPEBTN_LOGIC_PAGE: *mut GraphicViewPortClass = std::ptr::null_mut();
static mut SHAPEBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut SHAPEBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The shipped `LogicPage == &SeenBuff` gate. A null page is the stub's
/// untouched initial state, which is the seen buffer (`shapebtnstub.cpp`).
unsafe fn shapebtn_logic_page_is_seen() -> bool {
    SHAPEBTN_LOGIC_PAGE.is_null()
        || SHAPEBTN_LOGIC_PAGE == (&raw mut SHAPEBTN_SEEN_BUFF)
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn shapebtn_set_logic_page_raw(on_seen: i32) {
    SHAPEBTN_LOGIC_PAGE = if on_seen != 0 {
        &raw mut SHAPEBTN_SEEN_BUFF
    } else {
        &raw mut SHAPEBTN_OTHER_PAGE
    };
}

/// `2KEYFRAM.CPP:543`, reading `KeyFrameHeaderType::width` at byte offset 6.
pub unsafe fn Get_Build_Frame_Width_5(dataptr: *const c_void) -> u16 {
    if dataptr.is_null() {
        return 0;
    }
    ((dataptr as *const u8).add(6) as *const u16).read_unaligned()
}

/// `2KEYFRAM.CPP`'s twin, reading `KeyFrameHeaderType::height` at byte 8.
pub unsafe fn Get_Build_Frame_Height_6(dataptr: *const c_void) -> u16 {
    if dataptr.is_null() {
        return 0;
    }
    ((dataptr as *const u8).add(8) as *const u16).read_unaligned()
}

pub unsafe fn Conditional_Hide_Mouse_2(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_4() {
    crate::rec_show_mouse();
}

pub unsafe fn CC_Draw_Shape_3(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: u32,
    flags: u32,
) {
    crate::rec_draw_shape(shapefile, shapenum, x, y, window, flags);
}

