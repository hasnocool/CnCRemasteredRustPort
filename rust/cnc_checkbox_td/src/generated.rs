pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_BLUE_UP: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_RAISED_ARROW: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_DOWN: BoxStyleEnum = 8;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED: BoxStyleEnum = 9;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 12;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).IsOn).write(0_u32);
        (&raw mut (*this).IsToggleType).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = (((1) | (4)) as u32);
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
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
pub struct CheckBoxClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl CheckBoxClass {
pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        // `CheckBoxClass(unsigned id, int x, int y) : ToggleClass(id, x, y, 7, 7)`
        // from `CHECKBOX.H:43-45`; the flattened layout is identical.
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, 7, 7);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ToggleClass::Draw_Me(&mut *(self as *mut CheckBoxClass as *mut ToggleClass), forced) }) != 0) {
            (unsafe { Hide_Mouse_1() });
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_2(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_DOWN, false)
            });
            (unsafe {
                let _sx: i32 = ((self.X) + (1));
                let _sy: i32 = ((self.Y) + (1));
                let _dx: i32 = (((self.X) + (self.Width)) - (2));
                let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                GraphicViewPortClass::Fill_Rect(
                    checkbox_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    13_u8,
                )
            });
            if (self.IsOn != 0) {
                (unsafe {
                    let _sx: i32 = ((self.X) + (1));
                    let _sy: i32 = ((self.Y) + (1));
                    let _dx: i32 = (((self.X) + (self.Width)) - (2));
                    let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                    GraphicViewPortClass::Draw_Line(
                        checkbox_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        12_u8,
                    )
                });
                (unsafe {
                    let _sx: i32 = (((self.X) + (self.Width)) - (2));
                    let _sy: i32 = ((self.Y) + (1));
                    let _dx: i32 = ((self.X) + (1));
                    let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                    GraphicViewPortClass::Draw_Line(
                        checkbox_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        12_u8,
                    )
                });
            }
            (unsafe { Show_Mouse_3() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// The display layer the checkbox paints through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `txtlabelstub.h` routes the text label's printers.
// ---------------------------------------------------------------------------

unsafe fn checkbox_logic_page() -> *mut GraphicViewPortClass {
    // The shipped `LogicPage` global is a `GraphicViewPortClass *`; the member
    // calls need a valid address, and nothing reads the object itself.
    static mut PAGE: GraphicViewPortClass = GraphicViewPortClass {};
    &raw mut PAGE
}

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(_this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }

    pub unsafe fn Draw_Line(_this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_1() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_3() {
    crate::rec_show_mouse();
}

unsafe fn Draw_Box_2(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}

