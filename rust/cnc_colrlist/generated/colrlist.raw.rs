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
    pub unsafe fn operator_index_7(this: *mut Self, mut index: i32) -> *mut *const libc::c_char {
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
pub struct DynamicVectorClass_RemapControlType_ptr_ {
    Items: [*mut RemapControlType; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_RemapControlType_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *mut RemapControlType) -> i32 {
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
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn operator_index_7(this: *mut Self, mut index: i32) -> *mut *mut RemapControlType {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_RemapControlType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
    }
}
impl Default for DynamicVectorClass_RemapControlType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_RemapControlType_ptr_ =
                    <DynamicVectorClass_RemapControlType_ptr_>::zero_init();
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
    unsafe fn Remove_Item_4(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_5(_index)
            });
        }
    }
}
impl ListClass {
    unsafe fn Remove_Item_5(&mut self, index: i32) {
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
pub type ColorListClass_SelectEnum = u32;
pub const ColorListClass_SelectEnum_SELECT_NORMAL: ColorListClass_SelectEnum = 0;
pub const ColorListClass_SelectEnum_SELECT_HIGHLIGHT: ColorListClass_SelectEnum = 1;
pub const ColorListClass_SelectEnum_SELECT_BOX: ColorListClass_SelectEnum = 2;
pub const ColorListClass_SelectEnum_SELECT_BAR: ColorListClass_SelectEnum = 3;
pub const ColorListClass_SelectEnum_SELECT_INVERT: ColorListClass_SelectEnum = 4;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ColorListClass {
    pub Colors: DynamicVectorClass_RemapControlType_ptr_,
    Style: ColorListClass_SelectEnum,
    SelectColor: *mut RemapControlType,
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
        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_HIGHLIGHT);
        (&raw mut (*this).SelectColor).write(std::ptr::null_mut());
    }
}
impl ColorListClass {}
impl DestructibleUnsafe for ColorListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { DynamicVectorClass_RemapControlType_ptr_::Clear(&raw mut (*this).Colors) });
        (*this).SelectColor = std::ptr::null_mut();
    }
}
impl ColorListClass {
    unsafe fn Add_Item_3(
        &mut self,
        text: *const libc::c_char,
        color: *mut RemapControlType,
    ) -> i32 {
        (unsafe { DynamicVectorClass_RemapControlType_ptr_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_2(text) });
    }
}
impl ColorListClass {
    unsafe fn Add_Item_4(&mut self, text: i32, color: *mut RemapControlType) -> i32 {
        (unsafe { DynamicVectorClass_RemapControlType_ptr_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_3(text) });
    }
}
impl ColorListClass {
    unsafe fn Set_Selected_Style(
        &mut self,
        style: ColorListClass_SelectEnum,
        color: *mut RemapControlType,
    ) {
        self.Style = style;
        self.SelectColor = color;
    }
}
impl ColorListClass {
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let color: *mut RemapControlType = std::ptr::null_mut();
        if !(selected != 0) {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_7(&raw mut self.List, index)
                }));
                let _fore: *mut RemapControlType = (*(unsafe {
                    DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                        &raw mut self.Colors,
                        index,
                    )
                }));
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_5(
                    _text,
                    (x as u32),
                    (y as u32),
                    _fore,
                    0_u32,
                    _flag,
                    width,
                    _tabs,
                )
            });
            return;
        }
        if (self.SelectColor).is_null() {
            color = (*(unsafe {
                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                    &raw mut self.Colors,
                    index,
                )
            }));
        } else {
            color = self.SelectColor;
        }
        'switch: {
            match { (self.Style as i32) } {
                __v if __v == (ColorListClass_SelectEnum_SELECT_NORMAL as i32) => {
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_7(
                                &raw mut self.List,
                                index,
                            )
                        }));
                        let _fore: *mut RemapControlType = (*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        }));
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            width,
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_HIGHLIGHT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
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
                                color,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                color,
                                0_u32,
                                _flag,
                                width,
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
                            (*color).Color,
                        )
                    });
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_7(
                                &raw mut self.List,
                                index,
                            )
                        }));
                        let _fore: *mut RemapControlType = (*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        }));
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            width,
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
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                (*color).Color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _fore: *mut RemapControlType = (*(unsafe {
                                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                    &raw mut self.Colors,
                                    index,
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
                                _fore,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                (*color).Color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _fore: *mut RemapControlType = (*(unsafe {
                                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                    &raw mut self.Colors,
                                    index,
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_INVERT as i32) => {
                    (unsafe {
                        let _sx: i32 = x;
                        let _sy: i32 = y;
                        let _dx: i32 = (((x) + (width)) - (1));
                        let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                        let _color: u8 = (*(*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        })))
                        .Color;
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
    unsafe fn Remove_Item_4(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_5(_index)
            });
        }
    }
    unsafe fn Remove_Item_5(&mut self, index: i32) {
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
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
unsafe impl ListClass for ColorListClass {
    unsafe fn Add_Item_3(
        &mut self,
        text: *const libc::c_char,
        color: *mut RemapControlType,
    ) -> i32 {
        (unsafe { DynamicVectorClass_RemapControlType_ptr_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_2(text) });
    }
    unsafe fn Add_Item_4(&mut self, text: i32, color: *mut RemapControlType) -> i32 {
        (unsafe { DynamicVectorClass_RemapControlType_ptr_::Add(&raw mut self.Colors, &color) });
        return (unsafe { self.Add_Item_3(text) });
    }
    unsafe fn Remove_Item(&mut self, text: *const libc::c_char) {
        let index: i32 =
            (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
        if ((index) != (-1_i32)) {
            (unsafe {
                DynamicVectorClass_RemapControlType_ptr_::Delete(&raw mut self.Colors, index)
            });
            (unsafe { self.Remove_Item_4(text) });
        }
    }
    unsafe fn Set_Selected_Style(
        &mut self,
        style: ColorListClass_SelectEnum,
        color: *mut RemapControlType,
    ) {
        self.Style = style;
        self.SelectColor = color;
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let color: *mut RemapControlType = std::ptr::null_mut();
        if !(selected != 0) {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_7(&raw mut self.List, index)
                }));
                let _fore: *mut RemapControlType = (*(unsafe {
                    DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                        &raw mut self.Colors,
                        index,
                    )
                }));
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_5(
                    _text,
                    (x as u32),
                    (y as u32),
                    _fore,
                    0_u32,
                    _flag,
                    width,
                    _tabs,
                )
            });
            return;
        }
        if (self.SelectColor).is_null() {
            color = (*(unsafe {
                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                    &raw mut self.Colors,
                    index,
                )
            }));
        } else {
            color = self.SelectColor;
        }
        'switch: {
            match { (self.Style as i32) } {
                __v if __v == (ColorListClass_SelectEnum_SELECT_NORMAL as i32) => {
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_7(
                                &raw mut self.List,
                                index,
                            )
                        }));
                        let _fore: *mut RemapControlType = (*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        }));
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            width,
                            _tabs,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_HIGHLIGHT as i32) => {
                    if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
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
                                color,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                color,
                                0_u32,
                                _flag,
                                width,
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
                            (*color).Color,
                        )
                    });
                    (unsafe {
                        let _text: *const libc::c_char = (*(unsafe {
                            DynamicVectorClass_const_char_ptr_::operator_index_7(
                                &raw mut self.List,
                                index,
                            )
                        }));
                        let _fore: *mut RemapControlType = (*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        }));
                        let _flag: u16 = self.TextFlags;
                        let _tabs: *const i32 = self.Tabs;
                        Conquer_Clip_Text_Print_5(
                            _text,
                            (x as u32),
                            (y as u32),
                            _fore,
                            0_u32,
                            _flag,
                            width,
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
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                (*color).Color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _fore: *mut RemapControlType = (*(unsafe {
                                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                    &raw mut self.Colors,
                                    index,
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
                                _fore,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    } else {
                        (unsafe {
                            let _sx: i32 = x;
                            let _sy: i32 = y;
                            let _dx: i32 = (((x) + (width)) - (2));
                            let _dy: i32 = (((y) + (self.LineHeight)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                (*color).Color,
                            )
                        });
                        (unsafe {
                            let _text: *const libc::c_char = (*(unsafe {
                                DynamicVectorClass_const_char_ptr_::operator_index_7(
                                    &raw mut self.List,
                                    index,
                                )
                            }));
                            let _fore: *mut RemapControlType = (*(unsafe {
                                DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                    &raw mut self.Colors,
                                    index,
                                )
                            }));
                            let _flag: u16 = self.TextFlags;
                            let _tabs: *const i32 = self.Tabs;
                            Conquer_Clip_Text_Print_5(
                                _text,
                                (x as u32),
                                (y as u32),
                                _fore,
                                0_u32,
                                _flag,
                                width,
                                _tabs,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ColorListClass_SelectEnum_SELECT_INVERT as i32) => {
                    (unsafe {
                        let _sx: i32 = x;
                        let _sy: i32 = y;
                        let _dx: i32 = (((x) + (width)) - (1));
                        let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                        let _color: u8 = (*(*(unsafe {
                            DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                                &raw mut self.Colors,
                                index,
                            )
                        })))
                        .Color;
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
            (unsafe {
                DynamicVectorClass_RemapControlType_ptr_::Delete(&raw mut self.Colors, index)
            });
            (unsafe { self.Remove_Item_4(text) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
