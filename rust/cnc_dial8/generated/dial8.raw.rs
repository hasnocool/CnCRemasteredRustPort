extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type FacingType = libc::c_char;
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
pub struct GraphicViewPortClass {}
pub unsafe fn Dir_Facing_2(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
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
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_3));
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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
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
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl ControlClass {
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) =
                (self as *mut ControlClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4))
            == (self as *mut ControlClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) = std::ptr::null_mut();
        }
    }
}
impl ControlClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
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
}
impl ControlClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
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
pub struct Dial8Class {
    FaceX: i32,
    FaceY: i32,
    FacePoint: [[i32; 2]; 8],
    FaceLine: [[i32; 2]; 8],
    Direction: DirType,
    Facing: FacingType,
    OldFacing: FacingType,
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
        (&raw mut (*this).Facing).write((0 as libc::c_char));
        (&raw mut (*this).OldFacing).write((0 as libc::c_char));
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
}
static mut is_sel_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl Dial8Class {}
impl Dial8Class {
    pub unsafe fn Get_Direction(this: *const Self) -> DirType {
        return ((*this).Direction);
    }
}
impl Dial8Class {
    pub unsafe fn Set_Direction(this: *mut Self, mut dir: DirType) {
        (*this).Direction = dir;
        (*this).Facing = (unsafe { Dir_Facing_2((*this).Direction) });
        (*this).OldFacing = (*this).Facing;
        (unsafe { (*this).Flag_To_Redraw() });
    }
}
unsafe impl ControlClass for Dial8Class {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                    as *mut GraphicViewPortClass))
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
                let i: i32 = 0;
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (*scheme).Highlight,
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_7() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) = 1;
        }
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) != 0))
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
                (unsafe { self.Action(flags, key) });
                return ((true) as i32);
            } else {
                (*key) = 0;
                (unsafe { self.Action(0_u32, key) });
                return ((true) as i32);
            }
        } else {
            if (((flags) & (4_u32)) != 0) {
                (*key) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) = 0;
            }
            return (unsafe { self.Action(0_u32, key) });
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) = 1;
        }
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) != 0))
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
                (unsafe { self.Action(flags, key) });
                return ((true) as i32);
            } else {
                (*key) = 0;
                (unsafe { self.Action(0_u32, key) });
                return ((true) as i32);
            }
        } else {
            if (((flags) & (4_u32)) != 0) {
                (*key) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut is_sel_8)) = 0;
            }
            return (unsafe { self.Action(0_u32, key) });
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                    as *mut GraphicViewPortClass))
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
                let i: i32 = 0;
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (*scheme).Highlight,
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Show_Mouse_7() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
