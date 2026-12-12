extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Get() -> i32 {
        return (unsafe { CNC_Keyboard_Get_0() });
    }
    pub unsafe fn Check() -> i32 {
        return (unsafe { CNC_Keyboard_Check_1() });
    }
    pub unsafe fn Down(mut key: i32) -> i32 {
        return (unsafe { CNC_Keyboard_Down_2(key) });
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
pub struct KeyboardState {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
    }
}
impl Default for LinkClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LinkClass = <LinkClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl LinkClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
}
impl LinkClass {
    pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
    }
}
impl LinkClass {
    pub unsafe fn Head_Of_List_4(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
}
impl LinkClass {
    pub unsafe fn Head_Of_List_5(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Head_Of_List_4(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
}
impl LinkClass {
    pub unsafe fn Tail_Of_List_6(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
}
impl LinkClass {
    pub unsafe fn Tail_Of_List_7(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Tail_Of_List_6(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
}
impl LinkClass {
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List_7(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List_5(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List_5(this) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List_7(this) });
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (*this).Next;
        }
        if !((*this).Next).is_null() {
            (*(*this).Next).Prev = (*this).Prev;
        }
        (*this).Prev = std::ptr::null_mut();
        (*this).Next = std::ptr::null_mut();
        if ((head) == (this)) {
            if ((tail) == (this)) {
                return std::ptr::null_mut();
            }
            return (unsafe { LinkClass::Head_Of_List_5(&raw mut (*tail)) });
        }
        return (head);
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    IsToRepaint: u32,
    pub IsSticky: u32,
    IsDisabled: u32,
    Flags: u32,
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
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= ((unsafe {
                operator_bitor_7(
                    GadgetClass_FlagEnum_LEFTPRESS,
                    GadgetClass_FlagEnum_LEFTRELEASE,
                )
            }) as u32);
        }
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
    }
}
pub unsafe fn operator_bitor_7(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) | (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitand_11(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) & (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitnot_10(mut a: GadgetClass_FlagEnum) -> GadgetClass_FlagEnum {
    return ((!(a as i32)) as GadgetClass_FlagEnum);
}
static mut StuckOn_4: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut LastList_5: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut Focused_6: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl GadgetClass {}
impl DestructibleUnsafe for GadgetClass {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { (*this).Has_Focus() }) {
            (unsafe { (*this).Clear_Focus() });
        }
    }
}
impl GadgetClass {
    unsafe fn Clicked_On(&mut self, key: *mut i32, flags: u32, mousex: i32, mousey: i32) -> i32 {
        flags &= self.Flags;
        if (((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
            || (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0))
            || (((flags != 0) && (((mousex) - (self.X)) < (self.Width)))
                && (((mousey) - (self.Y)) < (self.Height)))
        {
            return (unsafe { self.Action(flags, key) });
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Enable(&mut self) {
        self.IsDisabled = (false as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
}
impl GadgetClass {
    unsafe fn Disable(&mut self) {
        self.IsDisabled = (true as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
}
impl GadgetClass {
    unsafe fn Remove(&mut self) -> *mut GadgetClass {
        (unsafe { self.Clear_Focus() });
        return ((unsafe { LinkClass::Remove((self as *mut GadgetClass)) }) as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Get_Next(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Next((self as *const GadgetClass).cast_const()) })
            as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Get_Prev(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Prev((self as *const GadgetClass).cast_const()) })
            as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Delete_List(&mut self) {
        let g: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !(unsafe { (*(g).cast_const()).Get_Prev() }).is_null() {
            g = (unsafe { (*(g).cast_const()).Get_Prev() });
        }
        'loop_: while !(g).is_null() {
            (unsafe { (*g).Clear_Focus() });
            let temp: *mut GadgetClass = g;
            g = (unsafe { (*(g).cast_const()).Get_Next() });
            {
                let __p = temp;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl GadgetClass {
    unsafe fn Action(&mut self, flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Draw_All(&mut self, forced: bool) {
        let gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            (unsafe { (*gadget).Draw_Me((forced as i32)) });
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
    }
}
impl GadgetClass {
    unsafe fn Input(&mut self) -> i32 {
        let mousex: i32 = 0_i32;
        let mousey: i32 = 0_i32;
        let key: i32 = 0_i32;
        let flags: u32 = 0_u32;
        let forced: i32 = (false as i32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_5))
            != (self as *mut GadgetClass))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_5)) =
                (self as *mut GadgetClass);
            forced = (true as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) = std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = std::ptr::null_mut();
        }
        key = (unsafe { Keyboard::Check() });
        if (key != 0) {
            key = (unsafe { Keyboard::Get() });
        }
        if (((key) & (4351)) == (4097)) || (((key) & (4351)) == (4098)) {
            mousex = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQX;
            mousey = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQY;
        } else {
            mousex = (unsafe { Get_Mouse_X_8() });
            mousey = (unsafe { Get_Mouse_Y_9() });
        }
        flags = 0_u32;
        if (key != 0) {
            if ((key) == (4097)) {
                flags |= (GadgetClass_FlagEnum_LEFTPRESS as u32);
            }
            if ((key) == (4098)) {
                flags |= (GadgetClass_FlagEnum_RIGHTPRESS as u32);
            }
            if ((key) == ((4097) | (2048))) {
                flags |= (GadgetClass_FlagEnum_LEFTRELEASE as u32);
            }
            if ((key) == ((4098) | (2048))) {
                flags |= (GadgetClass_FlagEnum_RIGHTRELEASE as u32);
            }
        }
        if (key != 0) && (!(flags != 0)) {
            flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        }
        if !(key != 0) {
            if ((unsafe { Keyboard::Down(4097) }) != 0) {
                flags |= (GadgetClass_FlagEnum_LEFTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_LEFTUP as u32);
            }
            if ((unsafe { Keyboard::Down(4098) }) != 0) {
                flags |= (GadgetClass_FlagEnum_RIGHTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_RIGHTUP as u32);
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                    .Draw_Me((false as i32))
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                    .Clicked_On(&mut key, flags, mousex, mousey)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)).is_null() {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                        .Draw_Me((false as i32))
                });
            }
        } else {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null())
                && (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                        .Draw_Me((false as i32))
                });
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                        .Clicked_On(&mut key, flags, mousex, mousey)
                });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null() {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                            .Draw_Me((false as i32))
                    });
                }
            } else {
                let next_button: *mut GadgetClass = (self as *mut GadgetClass);
                'loop_: while !((next_button).is_null()) {
                    (unsafe { (*next_button).Draw_Me(forced) });
                    if !((*next_button).IsDisabled != 0) {
                        if ((unsafe { (*next_button).Clicked_On(&mut key, flags, mousex, mousey) })
                            != 0)
                        {
                            (unsafe { (*next_button).Draw_Me((false as i32)) });
                            break;
                        }
                    }
                    next_button = (unsafe { (*(next_button).cast_const()).Get_Next() });
                }
            }
        }
        return (key);
    }
}
impl GadgetClass {
    unsafe fn Extract_Gadget(&mut self, id: u32) -> *mut ControlClass {
        let g: *mut GadgetClass = (self as *mut GadgetClass);
        if (id != 0) {
            'loop_: while !(g).is_null() {
                if ((unsafe { (*(g).cast_const()).Get_ID() }) == (id)) {
                    return (g as *mut ControlClass);
                }
                g = (unsafe { (*(g).cast_const()).Get_Next() });
            }
        }
        return std::ptr::null_mut();
    }
}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl GadgetClass {
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Set_Focus(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = (self as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))
            == (self as *mut GadgetClass))
        {
            self.Flags &= ((unsafe { operator_bitnot_10(GadgetClass_FlagEnum_KEYBOARD) }) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)));
    }
}
impl GadgetClass {
    unsafe fn Is_List_To_Redraw(&mut self) -> i32 {
        let gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            if ((*gadget).IsToRepaint != 0) {
                return ((true) as i32);
            }
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
        return ((false) as i32);
    }
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct ControlClass;
unsafe impl LinkClass for GadgetClass {
    unsafe fn Input(&mut self) -> i32 {
        let mousex: i32 = 0_i32;
        let mousey: i32 = 0_i32;
        let key: i32 = 0_i32;
        let flags: u32 = 0_u32;
        let forced: i32 = (false as i32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_5))
            != (self as *mut GadgetClass))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_5)) =
                (self as *mut GadgetClass);
            forced = (true as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) = std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = std::ptr::null_mut();
        }
        key = (unsafe { Keyboard::Check() });
        if (key != 0) {
            key = (unsafe { Keyboard::Get() });
        }
        if (((key) & (4351)) == (4097)) || (((key) & (4351)) == (4098)) {
            mousex = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQX;
            mousey = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_3))).MouseQY;
        } else {
            mousex = (unsafe { Get_Mouse_X_8() });
            mousey = (unsafe { Get_Mouse_Y_9() });
        }
        flags = 0_u32;
        if (key != 0) {
            if ((key) == (4097)) {
                flags |= (GadgetClass_FlagEnum_LEFTPRESS as u32);
            }
            if ((key) == (4098)) {
                flags |= (GadgetClass_FlagEnum_RIGHTPRESS as u32);
            }
            if ((key) == ((4097) | (2048))) {
                flags |= (GadgetClass_FlagEnum_LEFTRELEASE as u32);
            }
            if ((key) == ((4098) | (2048))) {
                flags |= (GadgetClass_FlagEnum_RIGHTRELEASE as u32);
            }
        }
        if (key != 0) && (!(flags != 0)) {
            flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        }
        if !(key != 0) {
            if ((unsafe { Keyboard::Down(4097) }) != 0) {
                flags |= (GadgetClass_FlagEnum_LEFTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_LEFTUP as u32);
            }
            if ((unsafe { Keyboard::Down(4098) }) != 0) {
                flags |= (GadgetClass_FlagEnum_RIGHTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_RIGHTUP as u32);
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                    .Draw_Me((false as i32))
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                    .Clicked_On(&mut key, flags, mousex, mousey)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)).is_null() {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
                        .Draw_Me((false as i32))
                });
            }
        } else {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null())
                && (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                        .Draw_Me((false as i32))
                });
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                        .Clicked_On(&mut key, flags, mousex, mousey)
                });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null() {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)))
                            .Draw_Me((false as i32))
                    });
                }
            } else {
                let next_button: *mut GadgetClass = (self as *mut GadgetClass);
                'loop_: while !((next_button).is_null()) {
                    (unsafe { (*next_button).Draw_Me(forced) });
                    if !((*next_button).IsDisabled != 0) {
                        if ((unsafe { (*next_button).Clicked_On(&mut key, flags, mousex, mousey) })
                            != 0)
                        {
                            (unsafe { (*next_button).Draw_Me((false as i32)) });
                            break;
                        }
                    }
                    next_button = (unsafe { (*(next_button).cast_const()).Get_Next() });
                }
            }
        }
        return (key);
    }
    unsafe fn Draw_All(&mut self, forced: bool) {
        let gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            (unsafe { (*gadget).Draw_Me((forced as i32)) });
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
    }
    unsafe fn Delete_List(&mut self) {
        let g: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !(unsafe { (*(g).cast_const()).Get_Prev() }).is_null() {
            g = (unsafe { (*(g).cast_const()).Get_Prev() });
        }
        'loop_: while !(g).is_null() {
            (unsafe { (*g).Clear_Focus() });
            let temp: *mut GadgetClass = g;
            g = (unsafe { (*(g).cast_const()).Get_Next() });
            {
                let __p = temp;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
    unsafe fn Extract_Gadget(&mut self, id: u32) -> *mut ControlClass {
        let g: *mut GadgetClass = (self as *mut GadgetClass);
        if (id != 0) {
            'loop_: while !(g).is_null() {
                if ((unsafe { (*(g).cast_const()).Get_ID() }) == (id)) {
                    return (g as *mut ControlClass);
                }
                g = (unsafe { (*(g).cast_const()).Get_Next() });
            }
        }
        return std::ptr::null_mut();
    }
    unsafe fn Flag_List_To_Redraw(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_5)) = std::ptr::null_mut();
    }
    unsafe fn Remove(&mut self) -> *mut GadgetClass {
        (unsafe { self.Clear_Focus() });
        return ((unsafe { LinkClass::Remove((self as *mut GadgetClass)) }) as *mut GadgetClass);
    }
    unsafe fn Get_Next(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Next((self as *const GadgetClass).cast_const()) })
            as *mut GadgetClass);
    }
    unsafe fn Get_Prev(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Prev((self as *const GadgetClass).cast_const()) })
            as *mut GadgetClass);
    }
    unsafe fn Disable(&mut self) {
        self.IsDisabled = (true as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
    unsafe fn Enable(&mut self) {
        self.IsDisabled = (false as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
    unsafe fn Get_ID(&self) -> u32 {
        return 0_u32;
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
    unsafe fn Peer_To_Peer(&mut self, _a0: u32, _a1: *mut i32, _a2: *mut ControlClass) {}
    unsafe fn Set_Focus(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = (self as *mut GadgetClass);
    }
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6))
            == (self as *mut GadgetClass))
        {
            self.Flags &= ((unsafe { operator_bitnot_10(GadgetClass_FlagEnum_KEYBOARD) }) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)) = std::ptr::null_mut();
        }
    }
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_6)));
    }
    unsafe fn Is_List_To_Redraw(&mut self) -> i32 {
        let gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            if ((*gadget).IsToRepaint != 0) {
                return ((true) as i32);
            }
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
        return ((false) as i32);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)) = std::ptr::null_mut();
        }
    }
    unsafe fn Action(&mut self, flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Clicked_On(&mut self, key: *mut i32, flags: u32, mousex: i32, mousey: i32) -> i32 {
        flags &= self.Flags;
        if (((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_4)))
            || (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0))
            || (((flags != 0) && (((mousex) - (self.X)) < (self.Width)))
                && (((mousey) - (self.Y)) < (self.Height)))
        {
            return (unsafe { self.Action(flags, key) });
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StuckOn_4);
    std::cell::LazyCell::force(&*&raw const LastList_5);
    std::cell::LazyCell::force(&*&raw const Focused_6);
}
