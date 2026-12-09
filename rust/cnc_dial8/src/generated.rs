use std::ffi::{c_char};
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
pub unsafe fn Dir_Facing_2(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return dial8_color_scheme();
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
    pub Peer: *mut ControlClass,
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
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
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            StuckOn_4 =
                (self as *mut ControlClass);
        }
        if (StuckOn_4
            == (self as *mut ControlClass))
            && (((flags) & (4_u32)) != 0)
        {
            StuckOn_4 = std::ptr::null_mut();
        }
    }
pub unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Dial8Class {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut ControlClass,

    pub FaceX: i32,
    pub FaceY: i32,
    pub FacePoint: [[i32; 2]; 8],
    pub FaceLine: [[i32; 2]; 8],
    pub Direction: DirType,
    pub Facing: FacingType,
    pub OldFacing: FacingType,
}
impl Dial8Class {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut dir: DirType,
    ) {
        (&raw mut (*this).FaceX).write(0_i32);
        (&raw mut (*this).FaceY).write(0_i32);
        (&raw mut (*this).FacePoint).write([[0_i32; 2]; 8]);
        (&raw mut (*this).FaceLine).write([[0_i32; 2]; 8]);
        (&raw mut (*this).Direction).write(0_u8);
        (&raw mut (*this).Facing).write((0 as c_char));
        (&raw mut (*this).OldFacing).write((0 as c_char));
        // `Dial8Class(int id, int x, int y, int w, int h, DirType dir) :
        // ControlClass(id, x, y, w, h, LEFTPRESS|LEFTHELD|LEFTRELEASE, true)`
        // from `DIAL8.CPP`; the flattened layout is identical.
        ControlClass::construct(
            this as *mut Dial8Class as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            ((1) | (2) | (4)) as u32,
            1,
        );
        (*this).FaceX = (((*this).X) + (((*this).Width) / (2)));
        (*this).FaceY = (((*this).Y) + (((*this).Height) / (2)));
        (*this).Direction = dir;
        (*this).Facing = (unsafe { Dir_Facing_2((*this).Direction) });
        (*this).OldFacing = (*this).Facing;
        (*this).FacePoint[(0) as usize][(0) as usize] = (*this).FaceX;
        (*this).FacePoint[(0) as usize][(1) as usize] =
            (((*this).FaceY) - ((((h) * (8)) / (2)) / (10)));
        (*this).FacePoint[(1) as usize][(0) as usize] =
            (((*this).FaceX) + (((((w) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(1) as usize][(1) as usize] =
            (((*this).FaceY) - (((((h) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(2) as usize][(0) as usize] =
            (((*this).FaceX) + ((((w) * (8)) / (2)) / (10)));
        (*this).FacePoint[(2) as usize][(1) as usize] = (*this).FaceY;
        (*this).FacePoint[(3) as usize][(0) as usize] =
            (((*this).FaceX) + (((((w) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(3) as usize][(1) as usize] =
            (((*this).FaceY) + (((((h) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(4) as usize][(0) as usize] = (*this).FaceX;
        (*this).FacePoint[(4) as usize][(1) as usize] =
            (((*this).FaceY) + ((((h) * (8)) / (2)) / (10)));
        (*this).FacePoint[(5) as usize][(0) as usize] =
            (((*this).FaceX) - (((((w) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(5) as usize][(1) as usize] =
            (((*this).FaceY) + (((((h) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(6) as usize][(0) as usize] =
            (((*this).FaceX) - ((((w) * (8)) / (2)) / (10)));
        (*this).FacePoint[(6) as usize][(1) as usize] = (*this).FaceY;
        (*this).FacePoint[(7) as usize][(0) as usize] =
            (((*this).FaceX) - (((((w) * (7)) * (8)) / (2)) / (100)));
        (*this).FacePoint[(7) as usize][(1) as usize] =
            (((*this).FaceY) - (((((h) * (7)) * (8)) / (2)) / (100)));
        (*this).FaceLine[(0) as usize][(0) as usize] = (*this).FaceX;
        (*this).FaceLine[(0) as usize][(1) as usize] =
            (((*this).FaceY) - ((((h) * (6)) / (2)) / (10)));
        (*this).FaceLine[(1) as usize][(0) as usize] =
            (((*this).FaceX) + (((((w) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(1) as usize][(1) as usize] =
            (((*this).FaceY) - (((((h) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(2) as usize][(0) as usize] =
            (((*this).FaceX) + ((((w) * (6)) / (2)) / (10)));
        (*this).FaceLine[(2) as usize][(1) as usize] = (*this).FaceY;
        (*this).FaceLine[(3) as usize][(0) as usize] =
            (((*this).FaceX) + (((((w) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(3) as usize][(1) as usize] =
            (((*this).FaceY) + (((((h) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(4) as usize][(0) as usize] = (*this).FaceX;
        (*this).FaceLine[(4) as usize][(1) as usize] =
            (((*this).FaceY) + ((((h) * (6)) / (2)) / (10)));
        (*this).FaceLine[(5) as usize][(0) as usize] =
            (((*this).FaceX) - (((((w) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(5) as usize][(1) as usize] =
            (((*this).FaceY) + (((((h) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(6) as usize][(0) as usize] =
            (((*this).FaceX) - ((((w) * (6)) / (2)) / (10)));
        (*this).FaceLine[(6) as usize][(1) as usize] = (*this).FaceY;
        (*this).FaceLine[(7) as usize][(0) as usize] =
            (((*this).FaceX) - (((((w) * (7)) * (6)) / (2)) / (100)));
        (*this).FaceLine[(7) as usize][(1) as usize] =
            (((*this).FaceY) - (((((h) * (7)) * (6)) / (2)) / (100)));
    }
pub unsafe fn Get_Direction(this: *const Self) -> DirType {
        return ((*this).Direction);
    }
pub unsafe fn Set_Direction(this: *mut Self, mut dir: DirType) {
        (*this).Direction = dir;
        (*this).Facing = (unsafe { Dir_Facing_2((*this).Direction) });
        (*this).OldFacing = (*this).Facing;
        (unsafe { ControlClass::Flag_To_Redraw(&mut *((this as *mut Dial8Class) as *mut ControlClass)) });
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut Dial8Class as *mut ControlClass), forced) }) != 0) {
            if (crate::logic_page_is_seen_buff())
            {
                (unsafe { Hide_Mouse_5() });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_6(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
            });
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (8)) {
                    'for_body: {
                        (unsafe {
                            let _x: i32 = ((self.FacePoint[(i) as usize][(0) as usize]) - (1));
                            let _y: i32 = ((self.FacePoint[(i) as usize][(1) as usize]) - (1));
                            Draw_Box_6(_x, _y, 3, 3, BoxStyleEnum_BOXSTYLE_RAISED, false)
                        });
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _sx: i32 = ((self.FaceX) + (1));
                let _sy: i32 = ((self.FaceY) + (1));
                let _dx: i32 = ((self.FaceLine[(self.Facing) as usize][(0) as usize]) + (1));
                let _dy: i32 = ((self.FaceLine[(self.Facing) as usize][(1) as usize]) + (1));
                GraphicViewPortClass::Draw_Line(
                    crate::dial8_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (*scheme).Shadow,
                )
            });
            (unsafe {
                let _sx: i32 = self.FaceX;
                let _sy: i32 = self.FaceY;
                let _dx: i32 = self.FaceLine[(self.Facing) as usize][(0) as usize];
                let _dy: i32 = self.FaceLine[(self.Facing) as usize][(1) as usize];
                GraphicViewPortClass::Draw_Line(
                    crate::dial8_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (*scheme).Highlight,
                )
            });
            if (crate::logic_page_is_seen_buff())
            {
                (unsafe { Show_Mouse_7() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        (unsafe { ControlClass::Sticky_Process(&mut *(self as *mut Dial8Class as *mut ControlClass), flags) });
        if (((flags) & (1_u32)) != 0) {
            (*is_sel_8_get_mut()) = 1;
        }
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*is_sel_8_get_mut()) != 0))
        {
            self.Direction = ((unsafe {
                let _x1: i32 = self.FaceX;
                let _y1: i32 = self.FaceY;
                Desired_Facing8_9(
                    _x1,
                    _y1,
                    (unsafe { Get_Mouse_X_10() }),
                    (unsafe { Get_Mouse_Y_11() }),
                )
            }) as DirType);
            self.Facing = (unsafe { Dir_Facing_2(self.Direction) });
            if ((self.Facing as i32) != (self.OldFacing as i32)) {
                self.OldFacing = self.Facing;
                (unsafe { ControlClass::Action(&mut *(self as *mut Dial8Class as *mut ControlClass), flags, key) });
                return ((true) as i32);
            } else {
                (*key) = 0;
                (unsafe { ControlClass::Action(&mut *(self as *mut Dial8Class as *mut ControlClass), 0_u32, key) });
                return ((true) as i32);
            }
        } else {
            if (((flags) & (4_u32)) != 0) {
                (*key) = 0;
                (*is_sel_8_get_mut()) = 0;
            }
            return (unsafe { ControlClass::Action(&mut *(self as *mut Dial8Class as *mut ControlClass), 0_u32, key) });
        }
        panic!("ub: non-void function does not return a value")
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct is_sel_8_SyncCell<T>(T);
impl<T> std::ops::Deref for is_sel_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for is_sel_8_SyncCell<T> {}
unsafe impl<T> Send for is_sel_8_SyncCell<T> {}

unsafe fn __static_init_is_sel_8() -> is_sel_8_SyncCell<i32> {
    is_sel_8_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static is_sel_8: std::sync::OnceLock<is_sel_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn is_sel_8_get() -> &'static i32 {
    &is_sel_8.get_or_init(|| unsafe { __static_init_is_sel_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn is_sel_8_get_mut() -> &'static mut i32 {
    let cell = is_sel_8.get_or_init(|| unsafe { __static_init_is_sel_8() });
    &mut (*(cell as *const is_sel_8_SyncCell<i32> as *mut is_sel_8_SyncCell<i32>)).0
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// The closure the dial paints and faces through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `checkboxstub.h` routes the checkbox's painters.
// ---------------------------------------------------------------------------

/// `GADGET.CPP:65`: the gadget the input system is stuck on. The definition
/// lives in the untranslated `dial8stub.cpp` on the C++ side, so it is spelled
/// here exactly as the shipped null-initialised class static.
pub static mut StuckOn_4: *mut ControlClass = std::ptr::null_mut();

/// `GADGET.CPP:83`: `static RemapControlType _GreyScheme = {15};`. The dial
/// reads only `Shadow` and `Highlight`; both are zero in the shipped
/// initialiser and the harness overwrites them through the setter below.
static mut DIAL8_SCHEME: RemapControlType = RemapControlType {
    BrightColor: 15,
    Color: 0,
    RemapTable: [0; 256],
    FontRemap: [0; 16],
    Shadow: 0,
    Background: 0,
    Corners: 0,
    Highlight: 0,
    Box: 0,
    Bright: 0,
    Underline: 0,
    Bar: 0,
};

/// `GADGET.CPP:84`'s `GadgetClass::ColorScheme`.
static mut ColorScheme_3: *mut RemapControlType = std::ptr::null_mut();

/// The shipped scheme pointer, lazily bound to the `_GreyScheme` copy.
pub unsafe fn dial8_color_scheme() -> *mut RemapControlType {
    if ColorScheme_3.is_null() {
        ColorScheme_3 = &raw mut DIAL8_SCHEME;
    }
    ColorScheme_3
}

/// Set the two colours this unit reads.
pub unsafe fn dial8_set_scheme(shadow: u8, highlight: u8) {
    let scheme = dial8_color_scheme();
    (*scheme).Shadow = shadow;
    (*scheme).Highlight = highlight;
}

impl ControlClass {
    /// `GADGET.H:135`'s empty base, recording the notification the module sends
    /// through `Peer` (`CONTROL.CPP:122-142`).
    pub unsafe fn Peer_To_Peer(
        &mut self,
        flags: u32,
        key: *mut i32,
        from: *mut ControlClass,
    ) {
        let key_value = if key.is_null() { 0 } else { *key };
        let from_id = if from.is_null() { 0 } else { (*from).ID };
        crate::rec_peer(flags, key_value, from_id);
    }
}

impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_5() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_7() {
    crate::rec_show_mouse();
}

unsafe fn Draw_Box_6(x: i32, y: i32, w: i32, h: i32, style: u8, filled: bool) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}

unsafe fn Desired_Facing8_9(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    crate::rec_desired_facing8(x1, y1, x2, y2)
}

unsafe fn Get_Mouse_X_10() -> i32 {
    crate::dial8_mouse_x()
}

unsafe fn Get_Mouse_Y_11() -> i32 {
    crate::dial8_mouse_y()
}

/// The shipped `GADGET.CPP:65` sticky pointer, readable by the crate wrapper.
pub unsafe fn cnc_dial8_stuck_get() -> *mut ControlClass {
    StuckOn_4
}

pub unsafe fn cnc_dial8_stuck_reset() {
    StuckOn_4 = std::ptr::null_mut();
}

/// `DIAL8.CPP`'s function static `is_sel`; reset by the tests and harness.
pub unsafe fn cnc_dial8_is_sel_reset() {
    *is_sel_8_get_mut() = 0;
}

