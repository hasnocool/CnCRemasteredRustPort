extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_UP: KeyNumType = 38;
pub const KeyNumType_KN_DOWN: KeyNumType = 40;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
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
pub unsafe fn min_4(mut value1: i32, mut value2: i32) -> i32 {
    return if ((value1) < (value2)) {
        value1
    } else {
        value2
    };
}
pub unsafe fn max_5(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_const_char_ptr_ {
    Items: [*const libc::c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_const_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *const libc::c_char) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) -> i32 {
        if ((index) >= (0)) && ((index) < ((*this).ActiveCount)) {
            (*this).ActiveCount.postfix_dec();
            {
                let mut i: i32 = index;
                'loop_: while ((i) < ((*this).ActiveCount)) {
                    'for_body: {
                        (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                    }
                    i.postfix_inc();
                }
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *mut Self, object: *const *const libc::c_char) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe { DynamicVectorClass_const_char_ptr_::Count((this).cast_const()) }))
            {
                'for_body: {
                    if (((*this).Items[(index) as usize]) == (*object)) {
                        return (index);
                    }
                }
                index.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *const libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_7(
        this: *const Self,
        mut index: i32,
    ) -> *const *const libc::c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_const_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
    }
}
impl Default for DynamicVectorClass_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_char_ptr_ =
                    <DynamicVectorClass_const_char_ptr_>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_6));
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
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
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
        if (self.IsSticky != 0) && (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7)) =
                (self as *mut ControlClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7))
            == (self as *mut ControlClass))
            && (((flags) & (anon_1_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7)) = std::ptr::null_mut();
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
    pub List: DynamicVectorClass_const_char_ptr_,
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ChekList_LineHeight_3));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
}
impl ListClass {}
impl ListClass {
    unsafe fn Add_Item_3(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Add_Item_4(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_3((unsafe { Text_String_9(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Remove_Item_6(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
        {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete(&raw mut self.List, index) });
            if ((self.SelectedIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
            {
                self.SelectedIndex.postfix_dec();
                if ((self.SelectedIndex) < (0)) {
                    self.SelectedIndex = 0;
                }
            }
            if ((self.CurrentTopIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
            {
                self.CurrentTopIndex.postfix_dec();
                if ((self.CurrentTopIndex) < (0)) {
                    self.CurrentTopIndex = 0;
                }
            }
        }
    }
}
impl ListClass {
    unsafe fn Remove_Item_5(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_6(_index)
            });
        }
    }
}
impl ListClass {
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) == (0)) {
            return std::ptr::null();
        }
        index = (unsafe {
            min_4(
                index,
                ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
                    - (1)),
            )
        });
        return (*(unsafe {
            DynamicVectorClass_const_char_ptr_::operator_index_7(&raw const self.List, index)
        }));
    }
}
impl ListClass {
    unsafe fn Current_Item(&self) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            <= (self.SelectedIndex))
        {
            return std::ptr::null();
        }
        return (*(unsafe {
            let _index: i32 = self.SelectedIndex;
            DynamicVectorClass_const_char_ptr_::operator_index_7(&raw const self.List, _index)
        }));
    }
}
impl ListClass {
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
        index = (unsafe {
            Bound_11(
                index,
                0,
                (unsafe {
                    max_5(
                        0,
                        ((unsafe {
                            DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                        }) - (self.LineCount)),
                    )
                }),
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
impl ListClass {
    unsafe fn Set_Selected_Index_10(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
        {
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
        } else {
            self.SelectedIndex = 0;
        }
    }
}
impl ListClass {
    unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index_10(((old) + (step))) });
        return (old);
    }
}
impl ListClass {
    unsafe fn Set_Selected_Index_11(&mut self, text: *const libc::c_char) {
        if (!(text).is_null())
            && ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) > (0))
        {
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
                {
                    'for_body: {
                        if ((unsafe {
                            stricmp_10(
                                (*(unsafe {
                                    DynamicVectorClass_const_char_ptr_::operator_index_6(
                                        &raw mut self.List,
                                        index,
                                    )
                                })),
                                text,
                            )
                        }) == (0))
                        {
                            (unsafe { self.Set_Selected_Index_10(index) });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CheckObject {
    pub Text: *const libc::c_char,
    pub IsChecked: bool,
}
impl CheckObject {
    pub unsafe fn construct(this: *mut Self, mut text: *const libc::c_char, mut checked: bool) {
        (&raw mut (*this).Text).write(text);
        (&raw mut (*this).IsChecked).write(checked);
    }
}
impl DefaultConstructibleUnsafe for CheckObject {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CheckObject::construct(this, std::ptr::null(), false);
        }
    }
}
impl Default for CheckObject {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CheckObject = <CheckObject>::zero_init();
                CheckObject::construct(&raw mut __v, std::ptr::null(), false);
                __v
            }
        }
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
    }
    pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = (rdonly != 0);
    }
}
impl CheckListClass {}
impl DestructibleUnsafe for CheckListClass {
    unsafe fn destroy(this: *mut Self) {
        'loop_: while ((unsafe { (*this).Count() }) != 0) {
            let mut obj: *mut CheckObject =
                ((unsafe { (*(this).cast_const()).Get_Item(0) }) as *mut CheckObject);
            (unsafe { (*this).Remove_Item_6(0) });
            {
                let __p = obj;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl CheckListClass {
    pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut checked: bool) {
        let mut obj: *mut CheckObject =
            ((unsafe { (*(this).cast_const()).Get_Item(index) }) as *mut CheckObject);
        if (!(obj).is_null()) && (((*obj).IsChecked as i32) != (checked as i32)) {
            (*obj).IsChecked = checked;
            (unsafe { (*this).Flag_To_Redraw() });
        }
    }
}
impl CheckListClass {
    pub unsafe fn Is_Checked(this: *const Self, mut index: i32) -> bool {
        let mut obj: *mut CheckObject =
            ((unsafe { (*(this).cast_const()).Get_Item(index) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).IsChecked);
        }
        return (false);
    }
}
impl CheckListClass {
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if ((index) >= (unsafe { self.Count() })) {
            return;
        }
        let obj: *mut CheckObject = ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
        if !(obj).is_null() {
            let buffer: [libc::c_char; 100] = [0 as libc::c_char; 100];
            if (*obj).IsChecked {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_CHECK_CHAR as libc::c_char);
            } else {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_UNCHECK_CHAR as libc::c_char);
            }
            buffer[(1) as usize] = (' ' as libc::c_char);
            (unsafe {
                sprintf_12(
                    (&mut buffer[(2) as usize] as *mut libc::c_char),
                    (*obj).Text,
                    Box::new([]),
                )
            });
            let flags: u16 = self.TextFlags;
            let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_13(
                    (buffer.as_mut_ptr()).cast_const(),
                    (x as u32),
                    (y as u32),
                    scheme,
                    0_u32,
                    flags,
                    width,
                    self.Tabs,
                )
            });
        }
    }
}
unsafe impl ControlClass for ListClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { self.Action(flags, key) });
            return ((true) as i32);
        } else {
            if (((flags) & (anon_1_KEYBOARD as u32)) != 0) {
                if (((*key) as i32) == (KeyNumType_KN_UP as i32)) {
                    (unsafe { self.Step_Selected_Index(-1_i32) });
                    (*key) = KeyNumType_KN_NONE;
                } else if (((*key) as i32) == (KeyNumType_KN_DOWN as i32)) {
                    (unsafe { self.Step_Selected_Index(1) });
                    (*key) = KeyNumType_KN_NONE;
                } else {
                    flags &= (!(anon_1_KEYBOARD as i32) as u32);
                }
            } else {
                let index: i32 = ((unsafe { Get_Mouse_Y_8() }) - ((self.Y) + (1)));
                index = ((index) / (self.LineHeight));
                self.SelectedIndex = ((self.CurrentTopIndex) + (index));
                self.SelectedIndex = (unsafe {
                    let _value1: i32 = self.SelectedIndex;
                    let _value2: i32 = ((unsafe {
                        DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                    }) - (1));
                    min_4(_value1, _value2)
                });
                if ((self.SelectedIndex) == (-1_i32)) {
                    self.SelectedIndex = 0;
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Add_Item_3(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Add_Item_4(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_3((unsafe { Text_String_9(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Remove_Item_5(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_6(_index)
            });
        }
    }
    unsafe fn Remove_Item_6(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
        {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete(&raw mut self.List, index) });
            if ((self.SelectedIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
            {
                self.SelectedIndex.postfix_dec();
                if ((self.SelectedIndex) < (0)) {
                    self.SelectedIndex = 0;
                }
            }
            if ((self.CurrentTopIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
            {
                self.CurrentTopIndex.postfix_dec();
                if ((self.CurrentTopIndex) < (0)) {
                    self.CurrentTopIndex = 0;
                }
            }
        }
    }
    unsafe fn Count(&self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) });
    }
    unsafe fn Current_Item(&self) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            <= (self.SelectedIndex))
        {
            return std::ptr::null();
        }
        return (*(unsafe {
            let _index: i32 = self.SelectedIndex;
            DynamicVectorClass_const_char_ptr_::operator_index_7(&raw const self.List, _index)
        }));
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) == (0)) {
            return std::ptr::null();
        }
        index = (unsafe {
            min_4(
                index,
                ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
                    - (1)),
            )
        });
        return (*(unsafe {
            DynamicVectorClass_const_char_ptr_::operator_index_7(&raw const self.List, index)
        }));
    }
    unsafe fn Set_Selected_Index_10(&mut self, index: i32) {
        if ((index) < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
        {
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
        } else {
            self.SelectedIndex = 0;
        }
    }
    unsafe fn Set_Selected_Index_11(&mut self, text: *const libc::c_char) {
        if (!(text).is_null())
            && ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) > (0))
        {
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
                {
                    'for_body: {
                        if ((unsafe {
                            stricmp_10(
                                (*(unsafe {
                                    DynamicVectorClass_const_char_ptr_::operator_index_6(
                                        &raw mut self.List,
                                        index,
                                    )
                                })),
                                text,
                            )
                        }) == (0))
                        {
                            (unsafe { self.Set_Selected_Index_10(index) });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index_10(((old) + (step))) });
        return (old);
    }
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
        index = (unsafe {
            Bound_11(
                index,
                0,
                (unsafe {
                    max_5(
                        0,
                        ((unsafe {
                            DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                        }) - (self.LineCount)),
                    )
                }),
            )
        });
        if ((index) != (self.CurrentTopIndex)) {
            self.CurrentTopIndex = index;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        (unsafe { self.Flag_To_Redraw() });
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        (unsafe { self.Flag_To_Redraw() });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { self.Action(flags, key) });
            return ((true) as i32);
        } else {
            if (((flags) & (anon_1_KEYBOARD as u32)) != 0) {
                if (((*key) as i32) == (KeyNumType_KN_UP as i32)) {
                    (unsafe { self.Step_Selected_Index(-1_i32) });
                    (*key) = KeyNumType_KN_NONE;
                } else if (((*key) as i32) == (KeyNumType_KN_DOWN as i32)) {
                    (unsafe { self.Step_Selected_Index(1) });
                    (*key) = KeyNumType_KN_NONE;
                } else {
                    flags &= (!(anon_1_KEYBOARD as i32) as u32);
                }
            } else {
                let index: i32 = ((unsafe { Get_Mouse_Y_8() }) - ((self.Y) + (1)));
                index = ((index) / (self.LineHeight));
                self.SelectedIndex = ((self.CurrentTopIndex) + (index));
                self.SelectedIndex = (unsafe {
                    let _value1: i32 = self.SelectedIndex;
                    let _value2: i32 = ((unsafe {
                        DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                    }) - (1));
                    min_4(_value1, _value2)
                });
                if ((self.SelectedIndex) == (-1_i32)) {
                    self.SelectedIndex = 0;
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
}
unsafe impl ListClass for CheckListClass {
    unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        return (unsafe { self.Add_Item_4(text) });
    }
    unsafe fn Add_Item_4(&mut self, text: *const libc::c_char) -> i32 {
        let obj: *mut CheckObject = {
            let __p: *mut CheckObject = Box::leak(Box::new(<CheckObject>::zero_init()));
            CheckObject::construct(__p, text, false);
            __p
        };
        return (unsafe { self.Add_Item_3((obj as *const libc::c_char)) });
    }
    unsafe fn Current_Item(&self) -> *const libc::c_char {
        let obj: *mut CheckObject = ((unsafe { self.Current_Item() }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        let obj: *mut CheckObject = ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
    unsafe fn Remove_Item_7(&mut self, text: *const libc::c_char) {
        {
            let index: i32 = 0;
            'loop_: while ((index) < (unsafe { self.Count() })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { stricmp_10((*obj).Text, text) }) == (0)) {
                        (unsafe { self.Remove_Item_6(index) });
                        {
                            let __p = obj;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
    unsafe fn Remove_Item_8(&mut self, text: i32) {
        (unsafe { self.Remove_Item_6(text) });
    }
    unsafe fn Set_Selected_Index_9(&mut self, text: *const libc::c_char) {
        {
            let index: i32 = 0;
            'loop_: while ((index) < (unsafe { self.Count() })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { stricmp_10((*obj).Text, text) }) == (0)) {
                        (unsafe { self.Set_Selected_Index_10(index) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
    unsafe fn Set_Selected_Index_10(&mut self, index: i32) {
        (unsafe { self.Set_Selected_Index_10(index) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { self.Action(flags, key) });
        if (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            (unsafe {
                let _index: i32 = self.SelectedIndex;
                let _checked: bool = !(unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Is_Checked((self as *mut CheckListClass).cast_const(), _index)
                });
                CheckListClass::Check_Item((self as *mut CheckListClass), _index, _checked)
            });
        }
        return (rc);
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if ((index) >= (unsafe { self.Count() })) {
            return;
        }
        let obj: *mut CheckObject = ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
        if !(obj).is_null() {
            let buffer: [libc::c_char; 100] = [0 as libc::c_char; 100];
            if (*obj).IsChecked {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_CHECK_CHAR as libc::c_char);
            } else {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_UNCHECK_CHAR as libc::c_char);
            }
            buffer[(1) as usize] = (' ' as libc::c_char);
            (unsafe {
                sprintf_12(
                    (&mut buffer[(2) as usize] as *mut libc::c_char),
                    (*obj).Text,
                    Box::new([]),
                )
            });
            let flags: u16 = self.TextFlags;
            let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_13(
                    (buffer.as_mut_ptr()).cast_const(),
                    (x as u32),
                    (y as u32),
                    scheme,
                    0_u32,
                    flags,
                    width,
                    self.Tabs,
                )
            });
        }
    }
    unsafe fn Add_Item_4(&mut self, text: *const libc::c_char) -> i32 {
        let obj: *mut CheckObject = {
            let __p: *mut CheckObject = Box::leak(Box::new(<CheckObject>::zero_init()));
            CheckObject::construct(__p, text, false);
            __p
        };
        return (unsafe { self.Add_Item_3((obj as *const libc::c_char)) });
    }
    unsafe fn Current_Item(&self) -> *const libc::c_char {
        let obj: *mut CheckObject = ((unsafe { self.Current_Item() }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        let obj: *mut CheckObject = ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
    unsafe fn Remove_Item_7(&mut self, text: *const libc::c_char) {
        {
            let index: i32 = 0;
            'loop_: while ((index) < (unsafe { self.Count() })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { stricmp_10((*obj).Text, text) }) == (0)) {
                        (unsafe { self.Remove_Item_6(index) });
                        {
                            let __p = obj;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
    unsafe fn Set_Selected_Index_9(&mut self, text: *const libc::c_char) {
        {
            let index: i32 = 0;
            'loop_: while ((index) < (unsafe { self.Count() })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { self.Get_Item(index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { stricmp_10((*obj).Text, text) }) == (0)) {
                        (unsafe { self.Set_Selected_Index_10(index) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { self.Action(flags, key) });
        if (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            (unsafe {
                let _index: i32 = self.SelectedIndex;
                let _checked: bool = !(unsafe {
                    let _index: i32 = self.SelectedIndex;
                    CheckListClass::Is_Checked((self as *mut CheckListClass).cast_const(), _index)
                });
                CheckListClass::Check_Item((self as *mut CheckListClass), _index, _checked)
            });
        }
        return (rc);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
