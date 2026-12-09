extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_KEYBOARD: anon_1 = 256;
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
    pub unsafe fn Delete_3(this: *mut Self, object: *const *const libc::c_char) -> i32 {
        let mut index: i32 = (unsafe { DynamicVectorClass_const_char_ptr_::ID(this, object) });
        if ((index) != (-1_i32)) {
            return (unsafe { DynamicVectorClass_const_char_ptr_::Delete_4(this, index) });
        }
        return ((false) as i32);
    }
    pub unsafe fn Delete_4(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < ((*this).ActiveCount)) {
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
    pub unsafe fn operator_index_8(this: *mut Self, mut index: u32) -> *mut *const libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ {
    Items: [libc::c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_char_ {
    pub unsafe fn Add(this: *mut Self, object: *const libc::c_char) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Delete_4(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < ((*this).ActiveCount)) {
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
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn operator_index_8(this: *mut Self, mut index: u32) -> *mut libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
    }
}
impl Default for DynamicVectorClass_char_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ = <DynamicVectorClass_char_>::zero_init();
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorList_LineHeight_3));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
}
impl ListClass {}
impl ListClass {
    unsafe fn Add_Item_2(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_2((unsafe { Text_String_4(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Remove_Item(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete_3(&raw mut self.List, &text) });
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
pub type ColorListClass_SelectEnum = u32;
pub const ColorListClass_SelectEnum_SELECT_NONE: ColorListClass_SelectEnum = 0;
pub const ColorListClass_SelectEnum_SELECT_HIGHLIGHT: ColorListClass_SelectEnum = 1;
pub const ColorListClass_SelectEnum_SELECT_BOX: ColorListClass_SelectEnum = 2;
pub const ColorListClass_SelectEnum_SELECT_BAR: ColorListClass_SelectEnum = 3;
pub const ColorListClass_SelectEnum_SELECT_INVERT: ColorListClass_SelectEnum = 4;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ColorListClass {
    pub Colors: DynamicVectorClass_char_,
    Style: ColorListClass_SelectEnum,
    SelectColor: i32,
}
impl ColorListClass {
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
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Colors);
        (&raw mut (*this).Style).write(0_u32);
        (&raw mut (*this).SelectColor).write(0_i32);
        (*this).Style = ColorListClass_SelectEnum_SELECT_HIGHLIGHT;
        (*this).SelectColor = -1_i32;
    }
}
impl ColorListClass {}
impl DestructibleUnsafe for ColorListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { DynamicVectorClass_char_::Clear(&raw mut (*this).Colors) });
    }
}
impl ColorListClass {
    unsafe fn Add_Item_3(&mut self, text: *const libc::c_char, color: libc::c_char) -> i32 {
        (unsafe { DynamicVectorClass_char_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_2(text) });
    }
}
impl ColorListClass {
    unsafe fn Add_Item_4(&mut self, text: i32, color: libc::c_char) -> i32 {
        (unsafe { DynamicVectorClass_char_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_3(text) });
    }
}
impl ColorListClass {
    unsafe fn Set_Selected_Style(&mut self, style: ColorListClass_SelectEnum, color: i32) {
        self.Style = style;
        self.SelectColor = color;
    }
}
impl ColorListClass {
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let color: i32 = 0_i32;
        if !(selected != 0) {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_8(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _fore: u32 = ((*(unsafe {
                    DynamicVectorClass_char_::operator_index_8(&raw mut self.Colors, (index as u32))
                })) as u32);
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_5(
                    _text,
                    (x as u32),
                    (y as u32),
                    _fore,
                    0_u32,
                    _flag,
                    (width as u32),
                    _tabs,
                )
            });
            return;
        }
        if ((self.SelectColor) == (-1_i32)) {
            color = ((*(unsafe {
                DynamicVectorClass_char_::operator_index_8(&raw mut self.Colors, (index as u32))
            })) as i32);
        } else {
            color = self.SelectColor;
        }
        'switch: {
            match { (self.Style as i32) } {
                __v if __v == (ColorListClass_SelectEnum_SELECT_NONE as i32) => {
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_8(
                                &raw mut self.List,
                                (index as u32),
                            )
                        }));
                        let _fore: u32 = ((*(unsafe {
                            DynamicVectorClass_char_::operator_index_8(
                                &raw mut self.Colors,
                                (index as u32),
                            )
                        })) as u32);
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            (width as u32),
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_HIGHLIGHT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = (((self.TextFlags as i32)
                                | (anon_0_TPF_BRIGHT_COLOR as i32))
                                as u16);
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                (color as u32),
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                (color as u32),
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_BOX as i32) => {
                    (unsafe {
                        let _sx: i32 = x;
                        let _sy: i32 = y;
                        let _dx: i32 = (((x) + (width)) - (2));
                        let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            (color as u8),
                        )
                    });
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_8(
                                &raw mut self.List,
                                (index as u32),
                            )
                        }));
                        let _fore: u32 = ((*(unsafe {
                            DynamicVectorClass_char_::operator_index_8(
                                &raw mut self.Colors,
                                (index as u32),
                            )
                        })) as u32);
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            (width as u32),
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_BAR as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (1));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                            let _color: u8 = (self.SelectColor as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _fore: u32 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u32);
                            let _flag: u16 = (((self.TextFlags as i32)
                                | (anon_0_TPF_BRIGHT_COLOR as i32))
                                as u16);
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            let _color: u8 = (self.SelectColor as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _fore: u32 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u32);
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_INVERT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (1));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                            let _color: u8 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                12_u32,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            let _color: u8 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                14_u32,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
unsafe impl ControlClass for ListClass {
    unsafe fn Add_Item_2(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_2((unsafe { Text_String_4(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Remove_Item(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete_3(&raw mut self.List, &text) });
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
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
unsafe impl ListClass for ColorListClass {
    unsafe fn Add_Item_3(&mut self, text: *const libc::c_char, color: libc::c_char) -> i32 {
        (unsafe { DynamicVectorClass_char_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_2(text) });
    }
    unsafe fn Add_Item_4(&mut self, text: i32, color: libc::c_char) -> i32 {
        (unsafe { DynamicVectorClass_char_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_3(text) });
    }
    unsafe fn Remove_Item(&mut self, text: *const libc::c_char) {
        let index: i32 =
            (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
        if ((index) != (-1_i32)) {
            (unsafe { DynamicVectorClass_char_::Delete_4(&raw mut self.Colors, index) });
            (unsafe { self.Remove_Item(text) });
        }
    }
    unsafe fn Set_Selected_Style(&mut self, style: ColorListClass_SelectEnum, color: i32) {
        self.Style = style;
        self.SelectColor = color;
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let color: i32 = 0_i32;
        if !(selected != 0) {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_8(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _fore: u32 = ((*(unsafe {
                    DynamicVectorClass_char_::operator_index_8(&raw mut self.Colors, (index as u32))
                })) as u32);
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_5(
                    _text,
                    (x as u32),
                    (y as u32),
                    _fore,
                    0_u32,
                    _flag,
                    (width as u32),
                    _tabs,
                )
            });
            return;
        }
        if ((self.SelectColor) == (-1_i32)) {
            color = ((*(unsafe {
                DynamicVectorClass_char_::operator_index_8(&raw mut self.Colors, (index as u32))
            })) as i32);
        } else {
            color = self.SelectColor;
        }
        'switch: {
            match { (self.Style as i32) } {
                __v if __v == (ColorListClass_SelectEnum_SELECT_NONE as i32) => {
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_8(
                                &raw mut self.List,
                                (index as u32),
                            )
                        }));
                        let _fore: u32 = ((*(unsafe {
                            DynamicVectorClass_char_::operator_index_8(
                                &raw mut self.Colors,
                                (index as u32),
                            )
                        })) as u32);
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            (width as u32),
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_HIGHLIGHT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = (((self.TextFlags as i32)
                                | (anon_0_TPF_BRIGHT_COLOR as i32))
                                as u16);
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                (color as u32),
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                (color as u32),
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_BOX as i32) => {
                    (unsafe {
                        let _sx: i32 = x;
                        let _sy: i32 = y;
                        let _dx: i32 = (((x) + (width)) - (2));
                        let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            (color as u8),
                        )
                    });
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_8(
                                &raw mut self.List,
                                (index as u32),
                            )
                        }));
                        let _fore: u32 = ((*(unsafe {
                            DynamicVectorClass_char_::operator_index_8(
                                &raw mut self.Colors,
                                (index as u32),
                            )
                        })) as u32);
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            (width as u32),
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_BAR as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (1));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                            let _color: u8 = (self.SelectColor as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _fore: u32 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u32);
                            let _flag: u16 = (((self.TextFlags as i32)
                                | (anon_0_TPF_BRIGHT_COLOR as i32))
                                as u16);
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            let _color: u8 = (self.SelectColor as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _fore: u32 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u32);
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_INVERT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (1));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                            let _color: u8 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                12_u32,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            let _color: u8 = ((*(unsafe {
                                DynamicVectorClass_char_::operator_index_8(
                                    &raw mut self.Colors,
                                    (index as u32),
                                )
                            })) as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_8(
                                    &raw mut self.List,
                                    (index as u32),
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                14_u32,
                                0_u32,
                                _flag,
                                (width as u32),
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    unsafe fn Remove_Item(&mut self, text: *const libc::c_char) {
        let index: i32 =
            (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
        if ((index) != (-1_i32)) {
            (unsafe { DynamicVectorClass_char_::Delete_4(&raw mut self.Colors, index) });
            (unsafe { self.Remove_Item(text) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
