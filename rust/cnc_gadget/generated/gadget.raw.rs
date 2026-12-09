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
pub struct NoInitClass {}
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
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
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
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl CopyConstructibleUnsafe for LinkClass {
    unsafe fn copy_constructor(this: *mut Self, link: *const LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { LinkClass::Add(this, (link).cast_mut()) });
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
    pub unsafe fn Head_Of_List_6(this: *const Self) -> *const LinkClass {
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
    pub unsafe fn Head_Of_List_7(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Head_Of_List_6(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
}
impl LinkClass {
    pub unsafe fn Tail_Of_List_8(this: *const Self) -> *const LinkClass {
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
    pub unsafe fn Tail_Of_List_9(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Tail_Of_List_8(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
}
impl LinkClass {
    pub unsafe fn Add(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = this;
        (*this).Prev = (list);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List_7(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List_9(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List_7(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List_7(this) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List_9(this) });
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
            return (unsafe { LinkClass::Head_Of_List_7(&raw mut (*tail)) });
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, MoveConstructibleUnsafe)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
    pub unsafe fn construct_2(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).IsToRepaint).write((false as u32));
        (&raw mut (*this).IsSticky).write((sticky as u32));
        (&raw mut (*this).IsDisabled).write((false as u32));
        (&raw mut (*this).Flags).write(flags);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= ((unsafe {
                operator_bitor_5(
                    GadgetClass_FlagEnum_LEFTPRESS,
                    GadgetClass_FlagEnum_LEFTRELEASE,
                )
            }) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
    }
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_4)) = scheme;
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_4));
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
impl CopyConstructibleUnsafe for GadgetClass {
    unsafe fn copy_constructor(this: *mut Self, gadget: *const GadgetClass) {
        (&raw mut (*this).X).write((*gadget).X);
        (&raw mut (*this).Y).write((*gadget).Y);
        (&raw mut (*this).Width).write((*gadget).Width);
        (&raw mut (*this).Height).write((*gadget).Height);
        (&raw mut (*this).IsToRepaint).write((*gadget).IsToRepaint);
        (&raw mut (*this).IsSticky).write((*gadget).IsSticky);
        (&raw mut (*this).IsDisabled).write((*gadget).IsDisabled);
        (&raw mut (*this).Flags).write((*gadget).Flags);
    }
}
pub unsafe fn operator_bitor_5(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) | (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitand_9(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) & (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitnot_8(mut a: GadgetClass_FlagEnum) -> GadgetClass_FlagEnum {
    return ((!(a as i32)) as GadgetClass_FlagEnum);
}
pub static mut StuckOn_3: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut LastList_1: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut Focused_2: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut _GreyScheme_10: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut ColorScheme_4: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _GreyScheme_10))
            as *mut RemapControlType)
    });
impl GadgetClass {}
impl DestructibleUnsafe for GadgetClass {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { (*this).Has_Focus() }) {
            (unsafe { (*this).Clear_Focus() });
        }
        if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3))) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
        }
        if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1))) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1)) = std::ptr::null_mut();
        }
        if ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Clicked_On(&mut self, key: *mut i32, flags: u32, mousex: i32, mousey: i32) -> i32 {
        flags &= self.Flags;
        if (((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1))
            != (self as *mut GadgetClass))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1)) =
                (self as *mut GadgetClass);
            forced = (true as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = std::ptr::null_mut();
        }
        key = (unsafe {
            KeyboardClass::Check(
                &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CNC_Keyboard_Instance_0,
                )) as *mut KeyboardClass)),
            )
        });
        if ((key) != (0)) {
            key = (unsafe {
                KeyboardClass::Get(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                )
            });
        }
        if (((key) & (255)) == (1)) || (((key) & (255)) == (2)) {
            mousex = (*(&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut CNC_Keyboard_Instance_0,
            )) as *mut KeyboardClass))
                .MouseQX;
            mousey = (*(&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut CNC_Keyboard_Instance_0,
            )) as *mut KeyboardClass))
                .MouseQY;
        } else {
            mousex = (unsafe { Get_Mouse_X_6() });
            mousey = (unsafe { Get_Mouse_Y_7() });
        }
        flags = 0_u32;
        if (key != 0) {
            if ((key) == (1)) {
                flags |= (GadgetClass_FlagEnum_LEFTPRESS as u32);
            }
            if ((key) == (2)) {
                flags |= (GadgetClass_FlagEnum_RIGHTPRESS as u32);
            }
            if ((key) == ((1) | (2048))) {
                flags |= (GadgetClass_FlagEnum_LEFTRELEASE as u32);
            }
            if ((key) == ((2) | (2048))) {
                flags |= (GadgetClass_FlagEnum_RIGHTRELEASE as u32);
            }
        }
        if (key != 0) && (!(flags != 0)) {
            flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        }
        if !(key != 0) {
            if ((unsafe {
                KeyboardClass::Down(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                    1,
                )
            }) != 0)
            {
                flags |= (GadgetClass_FlagEnum_LEFTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_LEFTUP as u32);
            }
            if ((unsafe {
                KeyboardClass::Down(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                    2,
                )
            }) != 0)
            {
                flags |= (GadgetClass_FlagEnum_RIGHTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_RIGHTUP as u32);
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                    .Draw_Me((false as i32))
            });
            let oldstuck: *mut GadgetClass =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3));
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                    .Clicked_On(&mut key, flags, mousex, mousey)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)).is_null() {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                        .Draw_Me((false as i32))
                });
            } else {
                (unsafe { (*oldstuck).Draw_Me((false as i32)) });
            }
        } else {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null())
                && (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
                        .Draw_Me((false as i32))
                });
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
                        .Clicked_On(&mut key, flags, mousex, mousey)
                });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null() {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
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
        if ((id) != (0_u32)) {
            'loop_: while !((g).is_null()) {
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Set_Focus(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = (self as *mut GadgetClass);
    }
}
impl GadgetClass {
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))
            == (self as *mut GadgetClass))
        {
            self.Flags &= ((unsafe { operator_bitnot_8(GadgetClass_FlagEnum_KEYBOARD) }) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)));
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
impl GadgetClass {
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        self.X = x;
        self.Y = y;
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1))
            != (self as *mut GadgetClass))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1)) =
                (self as *mut GadgetClass);
            forced = (true as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = std::ptr::null_mut();
        }
        key = (unsafe {
            KeyboardClass::Check(
                &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CNC_Keyboard_Instance_0,
                )) as *mut KeyboardClass)),
            )
        });
        if ((key) != (0)) {
            key = (unsafe {
                KeyboardClass::Get(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                )
            });
        }
        if (((key) & (255)) == (1)) || (((key) & (255)) == (2)) {
            mousex = (*(&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut CNC_Keyboard_Instance_0,
            )) as *mut KeyboardClass))
                .MouseQX;
            mousey = (*(&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut CNC_Keyboard_Instance_0,
            )) as *mut KeyboardClass))
                .MouseQY;
        } else {
            mousex = (unsafe { Get_Mouse_X_6() });
            mousey = (unsafe { Get_Mouse_Y_7() });
        }
        flags = 0_u32;
        if (key != 0) {
            if ((key) == (1)) {
                flags |= (GadgetClass_FlagEnum_LEFTPRESS as u32);
            }
            if ((key) == (2)) {
                flags |= (GadgetClass_FlagEnum_RIGHTPRESS as u32);
            }
            if ((key) == ((1) | (2048))) {
                flags |= (GadgetClass_FlagEnum_LEFTRELEASE as u32);
            }
            if ((key) == ((2) | (2048))) {
                flags |= (GadgetClass_FlagEnum_RIGHTRELEASE as u32);
            }
        }
        if (key != 0) && (!(flags != 0)) {
            flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        }
        if !(key != 0) {
            if ((unsafe {
                KeyboardClass::Down(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                    1,
                )
            }) != 0)
            {
                flags |= (GadgetClass_FlagEnum_LEFTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_LEFTUP as u32);
            }
            if ((unsafe {
                KeyboardClass::Down(
                    &raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CNC_Keyboard_Instance_0,
                    )) as *mut KeyboardClass)),
                    2,
                )
            }) != 0)
            {
                flags |= (GadgetClass_FlagEnum_RIGHTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_RIGHTUP as u32);
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                    .Draw_Me((false as i32))
            });
            let oldstuck: *mut GadgetClass =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3));
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                    .Clicked_On(&mut key, flags, mousex, mousey)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)).is_null() {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
                        .Draw_Me((false as i32))
                });
            } else {
                (unsafe { (*oldstuck).Draw_Me((false as i32)) });
            }
        } else {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null())
                && (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            {
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
                        .Draw_Me((false as i32))
                });
                (unsafe {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
                        .Clicked_On(&mut key, flags, mousex, mousey)
                });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null() {
                    (unsafe {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)))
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
        if ((id) != (0_u32)) {
            'loop_: while !((g).is_null()) {
                if ((unsafe { (*(g).cast_const()).Get_ID() }) == (id)) {
                    return (g as *mut ControlClass);
                }
                g = (unsafe { (*(g).cast_const()).Get_Next() });
            }
        }
        return std::ptr::null_mut();
    }
    unsafe fn Flag_List_To_Redraw(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastList_1)) = std::ptr::null_mut();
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
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)).is_null() {
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))).Flag_To_Redraw()
            });
            (unsafe {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = (self as *mut GadgetClass);
    }
    unsafe fn Clear_Focus(&mut self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2))
            == (self as *mut GadgetClass))
        {
            self.Flags &= ((unsafe { operator_bitnot_8(GadgetClass_FlagEnum_KEYBOARD) }) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)) = std::ptr::null_mut();
        }
    }
    unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_2)));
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
    unsafe fn Is_To_Redraw(&mut self) -> bool {
        return ((self.IsToRepaint) != 0);
    }
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        self.X = x;
        self.Y = y;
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3))
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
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
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)))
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
    std::cell::LazyCell::force(&*&raw const StuckOn_3);
    std::cell::LazyCell::force(&*&raw const LastList_1);
    std::cell::LazyCell::force(&*&raw const Focused_2);
    std::cell::LazyCell::force(&*&raw const _GreyScheme_10);
    std::cell::LazyCell::force(&*&raw const ColorScheme_4);
}
