use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass {
    Items: [*const c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass {
    pub unsafe fn Add(this: *mut Self, mut ptr: *const c_char) -> i32 {
        if (((*this).ActiveCount) < (64)) {
            (*this).Items[((*this).ActiveCount) as usize] = ptr;
        }
        return ((*this).ActiveCount.postfix_inc());
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: i32) -> *const c_char {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *const c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass = std::mem::zeroed();
                
                __v
            }
        }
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
unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            CNC_STUCK_ON =
                (self as *mut ControlClass);
        }
        if (CNC_STUCK_ON
            == (self as *mut ControlClass))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            CNC_STUCK_ON = std::ptr::null_mut();
        }
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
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
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS | LEFTRELEASE | KEYBOARD, false)` from `LIST.CPP:79-80`.
        ControlClass::construct(
            this as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            (((anon_0_LEFTPRESS as i32) | (anon_0_LEFTRELEASE as i32)) | (anon_0_KEYBOARD as i32)) as u32,
            false as i32,
        );
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        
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
            crate::line_height();
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
unsafe fn Set_Selected_Index(&mut self, mut index: i32) {
        if ((index) < (unsafe { DynamicVectorClass::Count(&raw const self.List) })) {
            self.SelectedIndex = index;
            (unsafe { ControlClass::Flag_To_Redraw(&mut *(self as *mut ListClass as *mut ControlClass)) });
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
unsafe fn Set_View_Index(&mut self, mut index: i32) -> i32 {
        index = (unsafe {
            crate::bound(
                index,
                0,
                ((unsafe { DynamicVectorClass::Count(&raw const self.List) }) - (self.LineCount)),
            )
        });
        if ((index) != (self.CurrentTopIndex)) {
            self.CurrentTopIndex = index;
            (unsafe { ControlClass::Flag_To_Redraw(&mut *(self as *mut ListClass as *mut ControlClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_0_LEFTRELEASE as i32)) as u32);
            (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key) });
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
                let mut index: i32 = ((unsafe { crate::mouse_y() }) - ((self.Y) + (1)));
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
        return (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key) });
    }
}

pub type CheckListClass_CheckListClassEnum = u32;
pub const CheckListClass_CheckListClassEnum_CHECK_CHAR: CheckListClass_CheckListClassEnum = 3;
pub const CheckListClass_CheckListClassEnum_UNCHECK_CHAR: CheckListClass_CheckListClassEnum = 32;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CheckListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub IsReadOnly: bool,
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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        // `CheckListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `CHEKLIST.CPP:64-67`; the flattened layout is identical.
        ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);
        (&raw mut (*this).IsReadOnly).write(false);
        (*this).IsReadOnly = false;
    }
pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = if (rdonly != 0) { true } else { false };
    }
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
            } as c_char);
        }
    }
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
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { ListClass::Action(&mut *(self as *mut CheckListClass as *mut ListClass), flags, key) });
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

// ---------------------------------------------------------------------------
// The base's static sticky pointer (`GADGET.H:222`), which `Sticky_Process`
// writes. The closure inputs (`line_height`, `mouse_y`, `bound`) are the
// crate's; the shipped bodies call them where the vendor library used to.
// ---------------------------------------------------------------------------

static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();

