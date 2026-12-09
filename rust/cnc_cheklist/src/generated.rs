use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_const_char_ptr_ {
    Items: [*const c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_const_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *const c_char) -> i32 {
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
    pub unsafe fn ID(this: *mut Self, object: *const *const c_char) -> i32 {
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
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *const c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_7(
        this: *const Self,
        mut index: i32,
    ) -> *const *const c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_char_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return crate::color_scheme();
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
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            CNC_STUCK_ON =
                (self as *mut ControlClass);
        }
        if (CNC_STUCK_ON
            == (self as *mut ControlClass))
            && (((flags) & (anon_1_LEFTRELEASE as u32)) != 0)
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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS | LEFTRELEASE | KEYBOARD, false)` from `LIST.CPP:96-97`.
        ControlClass::construct(
            this as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) | (anon_1_KEYBOARD as i32)) as u32,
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
pub unsafe fn Add_Item_3(&mut self, text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
pub unsafe fn Add_Item_4(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { CheckListClass::Add_Item_4(&mut *(self as *mut ListClass as *mut CheckListClass), (unsafe { crate::text_string(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
pub unsafe fn Remove_Item_6(&mut self, mut index: i32) {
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
pub unsafe fn Remove_Item_5(&mut self, text: *const c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_6(_index)
            });
        }
    }
pub unsafe fn Get_Item_10(&self, mut index: i32) -> *const c_char {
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
pub unsafe fn Current_Item(&self) -> *const c_char {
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
pub unsafe fn Set_View_Index(&mut self, mut index: i32) -> i32 {
        index = (unsafe {
            crate::bound(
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
pub unsafe fn Set_Selected_Index_10(&mut self, mut index: i32) {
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
pub unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index_10(((old) + (step))) });
        return (old);
    }
pub unsafe fn Set_Selected_Index_11(&mut self, text: *const c_char) {
        if (!(text).is_null())
            && ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) > (0))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
                {
                    'for_body: {
                        if ((unsafe {
                            crate::stricmp(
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
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key) });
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
                let mut index: i32 = ((unsafe { crate::mouse_y() }) - ((self.Y) + (1)));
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
        return (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key) });
    }
pub unsafe fn Count(&self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) });
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        (unsafe {
            ControlClass::Flag_To_Redraw(&mut *(self as *mut ListClass as *mut ControlClass))
        });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CheckObject {
    pub Text: *const c_char,
    pub IsChecked: bool,
}
impl CheckObject {
    pub unsafe fn construct(this: *mut Self, mut text: *const c_char, mut checked: bool) {
        (&raw mut (*this).Text).write(text);
        (&raw mut (*this).IsChecked).write(checked);
    }
}
impl Default for CheckObject {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CheckObject = std::mem::zeroed();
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
    pub List: DynamicVectorClass_const_char_ptr_,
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
        // from `CHEKLIST.CPP:64-66`; the flattened layout is identical.
        ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);
        (&raw mut (*this).IsReadOnly).write(false);
    }
pub unsafe fn Set_Read_Only(this: *mut Self, mut rdonly: i32) {
        (*this).IsReadOnly = (rdonly != 0);
    }
pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut checked: bool) {
        let mut obj: *mut CheckObject =
            ((unsafe { ListClass::Get_Item_10(&*(this.cast_const() as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
        if (!(obj).is_null()) && (((*obj).IsChecked as i32) != (checked as i32)) {
            (*obj).IsChecked = checked;
            (unsafe { ListClass::Flag_To_Redraw(&mut *(this as *mut CheckListClass as *mut ListClass)) });
        }
    }
pub unsafe fn Is_Checked(this: *const Self, mut index: i32) -> bool {
        let mut obj: *mut CheckObject =
            ((unsafe { ListClass::Get_Item_10(&*(this.cast_const() as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).IsChecked);
        }
        return (false);
    }
pub unsafe fn Draw_Entry(&mut self, mut index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if ((index) >= (unsafe { ListClass::Count(&*(self as *const CheckListClass as *const ListClass)) })) {
            return;
        }
        let obj: *mut CheckObject = ((unsafe { ListClass::Get_Item_10(&*(self as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
        if !(obj).is_null() {
            let mut buffer: [c_char; 100] = [0 as c_char; 100];
            if (*obj).IsChecked {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_CHECK_CHAR as c_char);
            } else {
                buffer[(0) as usize] =
                    (CheckListClass_CheckListClassEnum_UNCHECK_CHAR as c_char);
            }
            buffer[(1) as usize] = (' ' as c_char);
            (unsafe {
                crate::sprintf(
                    (&mut buffer[(2) as usize] as *mut c_char),
                    (*obj).Text,
                )
            });
            let mut flags: u16 = self.TextFlags;
            let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    crate::fill_rect(_sx, _sy, _dx, _dy, (*scheme).Shadow)
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                crate::print_text(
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
pub unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        return (unsafe { ListClass::Add_Item_4(&mut *(self as *mut CheckListClass as *mut ListClass), text) });
    }
pub unsafe fn Add_Item_4(&mut self, text: *const c_char) -> i32 {
        let obj: *mut CheckObject = {
            let mut __p: *mut CheckObject = Box::leak(Box::new(std::mem::zeroed()));
            CheckObject::construct(__p, text, false);
            __p
        };
        return (unsafe { ListClass::Add_Item_3(&mut *(self as *mut CheckListClass as *mut ListClass), (obj as *const c_char)) });
    }
pub unsafe fn Current_Item(&self) -> *const c_char {
        let obj: *mut CheckObject = ((unsafe { ListClass::Current_Item(&*(self as *const CheckListClass as *const ListClass)) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
pub unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {
        let obj: *mut CheckObject = ((unsafe { ListClass::Get_Item_10(&*(self as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
        if !(obj).is_null() {
            return ((*obj).Text);
        }
        return std::ptr::null();
    }
pub unsafe fn Remove_Item_7(&mut self, text: *const c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { ListClass::Count(&*(self as *const CheckListClass as *const ListClass)) })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { ListClass::Get_Item_10(&*(self as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { crate::stricmp((*obj).Text, text) }) == (0)) {
                        (unsafe { ListClass::Remove_Item_6(&mut *(self as *mut CheckListClass as *mut ListClass), index) });
                        {
                            let mut __p = obj;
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
pub unsafe fn Remove_Item_8(&mut self, text: i32) {
        (unsafe { ListClass::Remove_Item_6(&mut *(self as *mut CheckListClass as *mut ListClass), text) });
    }
pub unsafe fn Set_Selected_Index_9(&mut self, text: *const c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { ListClass::Count(&*(self as *const CheckListClass as *const ListClass)) })) {
                'for_body: {
                    let obj: *mut CheckObject =
                        ((unsafe { ListClass::Get_Item_10(&*(self as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);
                    if (!(obj).is_null()) && ((unsafe { crate::stricmp((*obj).Text, text) }) == (0)) {
                        (unsafe {
                            ListClass::Set_Selected_Index_10(&mut *(self as *mut CheckListClass as *mut ListClass), index)
                        });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Selected_Index_10(&mut self, mut index: i32) {
        (unsafe {
            ListClass::Set_Selected_Index_10(&mut *(self as *mut CheckListClass as *mut ListClass), index)
        });
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut rc: i32 = 0_i32;
        if self.IsReadOnly {
            return ((false) as i32);
        }
        rc = (unsafe { ListClass::Action(&mut *(self as *mut CheckListClass as *mut ListClass), flags, key) });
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

impl CheckListClass {
    /// `~CheckListClass` (`CHEKLIST.CPP:93-100`): the shipped destructor
    /// deletes every entry still attached to the list.
    pub unsafe fn destroy(this: *mut Self) {
        while ListClass::Count(&*(this as *mut CheckListClass as *const ListClass)) > 0 {
            let obj: *mut CheckObject = (ListClass::Get_Item_10(
                &*(this as *mut CheckListClass as *const ListClass),
                0,
            )) as *mut CheckObject;
            ListClass::Remove_Item_6(&mut *(this as *mut CheckListClass as *mut ListClass), 0);
            if !obj.is_null() {
                ::std::mem::drop(Box::from_raw(obj));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The base's static sticky pointer (`GADGET.H`'s `StuckOn`), which
// `Sticky_Process` writes. The closure inputs (`line_height`, `mouse_y`,
// `bound`) are the crate's; the shipped bodies call them where the vendor
// library used to.
// ---------------------------------------------------------------------------

pub static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();

