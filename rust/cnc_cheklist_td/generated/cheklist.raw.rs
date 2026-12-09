extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_LEFTPRESS: anon_0 = 1;
pub const anon_0_LEFTHELD: anon_0 = 2;
pub const anon_0_LEFTRELEASE: anon_0 = 4;
pub const anon_0_RIGHTPRESS: anon_0 = 16;
pub const anon_0_KEYBOARD: anon_0 = 256;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_UP: KeyNumType = 4134;
pub const KeyNumType_KN_DOWN: KeyNumType = 4136;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub unsafe fn MIN_2(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass {
    Items: [*const libc::c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass {
    pub unsafe fn Add(this: *mut Self, mut ptr: *const libc::c_char) -> i32 {
        if (((*this).ActiveCount) < (64)) {
            (*this).Items[((*this).ActiveCount) as usize] = ptr;
        }
        return ((*this).ActiveCount.postfix_inc());
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: i32) -> *const libc::c_char {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *const libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
    }
}
impl Default for DynamicVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass = <DynamicVectorClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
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
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_0_LEFTPRESS as i32) | (anon_0_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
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
        if (self.IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) =
                (self as *mut ControlClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3))
            == (self as *mut ControlClass))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_3)) = std::ptr::null_mut();
        }
    }
}
impl ControlClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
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
pub struct ListClass {
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).List);
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).IsScrollActive).write(0_u32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).TextFlags = flags;
        (*this).IsScrollActive = (false as u32);
        (*this).Tabs = std::ptr::null();
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ChekList_LineHeight_1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
}
impl ListClass {}
impl ListClass {
    unsafe fn Set_Selected_Index(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass::Count(&raw const self.List) })) {
            self.SelectedIndex = index;
            (unsafe { self.Flag_To_Redraw() });
            if ((self.SelectedIndex) < (self.CurrentTopIndex)) {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    self.Set_View_Index(_index)
                });
            }
            if ((self.SelectedIndex) >= ((self.CurrentTopIndex) + (self.LineCount))) {
                (unsafe {
                    let _index: i32 = ((self.SelectedIndex) - ((self.LineCount) - (1)));
                    self.Set_View_Index(_index)
                });
            }
        }
    }
}
impl ListClass {
    unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index(((old) + (step))) });
        return (old);
    }
}
impl ListClass {
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
        index = (unsafe {
            Bound_5(
                index,
                0,
                ((unsafe { DynamicVectorClass::Count(&raw const self.List) }) - (self.LineCount)),
            )
        });
        if ((index) != (self.CurrentTopIndex)) {
            self.CurrentTopIndex = index;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub type CheckListClass_CheckListClassEnum = u32;
pub const CheckListClass_CheckListClassEnum_CHECK_CHAR: CheckListClass_CheckListClassEnum = 3;
pub const CheckListClass_CheckListClassEnum_UNCHECK_CHAR: CheckListClass_CheckListClassEnum = 32;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct CheckListClass {
    IsReadOnly: bool,
}
impl CheckListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).IsReadOnly).write(false);
        (*this).IsReadOnly = false;
    }
    pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = if (rdonly != 0) { true } else { false };
    }
}
impl DestructibleUnsafe for CheckListClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl CheckListClass {}
impl CheckListClass {
    pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut checked: i32) {
        if !(*(unsafe { DynamicVectorClass::operator_index_5(&raw mut (*this).List, index) }))
            .is_null()
        {
            (*(&raw const (*(*(unsafe {
                DynamicVectorClass::operator_index_5(&raw mut (*this).List, index)
            }))
            .offset((0) as isize)))
                .cast_mut()) = (if (checked != 0) {
                CheckListClass_CheckListClassEnum_CHECK_CHAR
            } else {
                CheckListClass_CheckListClassEnum_UNCHECK_CHAR
            } as libc::c_char);
        }
    }
}
impl CheckListClass {
    pub unsafe fn Is_Checked(this: *const Self, mut index: i32) -> i32 {
        if !(unsafe { DynamicVectorClass::operator_index_4(&raw const (*this).List, index) })
            .is_null()
        {
            return ((((*(unsafe {
                DynamicVectorClass::operator_index_4(&raw const (*this).List, index)
            })
            .offset((0) as isize)) as i32)
                == (CheckListClass_CheckListClassEnum_CHECK_CHAR as i32))
                as i32);
        }
        return ((false) as i32);
    }
}
unsafe impl ControlClass for ListClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_0_LEFTRELEASE as i32)) as u32);
            (unsafe { self.Action(flags, key) });
            return ((true) as i32);
        } else {
            if (((flags) & (anon_0_KEYBOARD as u32)) != 0) {
                if (((*key) as i32) == (KeyNumType_KN_UP as i32)) {
                    (unsafe { self.Step_Selected_Index(-1_i32) });
                    (*key) = KeyNumType_KN_NONE;
                } else if (((*key) as i32) == (KeyNumType_KN_DOWN as i32)) {
                    (unsafe { self.Step_Selected_Index(1) });
                    (*key) = KeyNumType_KN_NONE;
                } else {
                    flags &= (!(anon_0_KEYBOARD as i32) as u32);
                }
            } else {
                let index: i32 = ((unsafe { Get_Mouse_Y_4() }) - ((self.Y) + (1)));
                index = ((index) / (self.LineHeight));
                self.SelectedIndex = ((self.CurrentTopIndex) + (index));
                self.SelectedIndex = (unsafe {
                    let _a: i32 = self.SelectedIndex;
                    let _b: i32 =
                        ((unsafe { DynamicVectorClass::Count(&raw const self.List) }) - (1));
                    MIN_2(_a, _b)
                });
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Set_Selected_Index(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass::Count(&raw const self.List) })) {
            self.SelectedIndex = index;
            (unsafe { self.Flag_To_Redraw() });
            if ((self.SelectedIndex) < (self.CurrentTopIndex)) {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    self.Set_View_Index(_index)
                });
            }
            if ((self.SelectedIndex) >= ((self.CurrentTopIndex) + (self.LineCount))) {
                (unsafe {
                    let _index: i32 = ((self.SelectedIndex) - ((self.LineCount) - (1)));
                    self.Set_View_Index(_index)
                });
            }
        }
    }
    unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index(((old) + (step))) });
        return (old);
    }
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
        index = (unsafe {
            Bound_5(
                index,
                0,
                ((unsafe { DynamicVectorClass::Count(&raw const self.List) }) - (self.LineCount)),
            )
        });
        if ((index) != (self.CurrentTopIndex)) {
            self.CurrentTopIndex = index;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_0_LEFTRELEASE as i32)) as u32);
            (unsafe { self.Action(flags, key) });
            return ((true) as i32);
        } else {
            if (((flags) & (anon_0_KEYBOARD as u32)) != 0) {
                if (((*key) as i32) == (KeyNumType_KN_UP as i32)) {
                    (unsafe { self.Step_Selected_Index(-1_i32) });
                    (*key) = KeyNumType_KN_NONE;
                } else if (((*key) as i32) == (KeyNumType_KN_DOWN as i32)) {
                    (unsafe { self.Step_Selected_Index(1) });
                    (*key) = KeyNumType_KN_NONE;
                } else {
                    flags &= (!(anon_0_KEYBOARD as i32) as u32);
                }
            } else {
                let index: i32 = ((unsafe { Get_Mouse_Y_4() }) - ((self.Y) + (1)));
                index = ((index) / (self.LineHeight));
                self.SelectedIndex = ((self.CurrentTopIndex) + (index));
                self.SelectedIndex = (unsafe {
                    let _a: i32 = self.SelectedIndex;
                    let _b: i32 =
                        ((unsafe { DynamicVectorClass::Count(&raw const self.List) }) - (1));
                    MIN_2(_a, _b)
                });
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
}
unsafe impl ListClass for CheckListClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { self.Action(flags, key) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            if ((unsafe {
                let _index: i32 = self.SelectedIndex;
                CheckListClass::Is_Checked((self as *mut CheckListClass).cast_const(), _index)
            }) != 0)
            {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Check_Item((self as *mut CheckListClass), _index, 0)
                });
            } else {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Check_Item((self as *mut CheckListClass), _index, 1)
                });
            }
        }
        return (rc);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { self.Action(flags, key) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            if ((unsafe {
                let _index: i32 = self.SelectedIndex;
                CheckListClass::Is_Checked((self as *mut CheckListClass).cast_const(), _index)
            }) != 0)
            {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Check_Item((self as *mut CheckListClass), _index, 0)
                });
            } else {
                (unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Check_Item((self as *mut CheckListClass), _index, 1)
                });
            }
        }
        return (rc);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
