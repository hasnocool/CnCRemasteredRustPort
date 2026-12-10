use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_UP: KeyNumType = 38;
pub const KeyNumType_KN_DOWN: KeyNumType = 40;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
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
pub unsafe fn min_6(mut value1: i32, mut value2: i32) -> i32 {
    return if ((value1) < (value2)) {
        value1
    } else {
        value2
    };
}
pub unsafe fn max_7(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_List_Record {
    pub PrintCalls: i32,
    pub PrintX: i32,
    pub PrintY: i32,
    pub PrintForeShadow: u32,
    pub PrintForeIsScheme: i32,
    pub PrintBack: u32,
    pub PrintFlag: u16,
    pub PrintWidth: i32,
    pub PrintTabsIsNull: i32,
    pub PrintText: [c_char; 128],
    pub FillCalls: i32,
    pub FillX0: i32,
    pub FillY0: i32,
    pub FillX1: i32,
    pub FillY1: i32,
    pub FillColor: i32,
    pub DrawBoxCalls: i32,
    pub DrawBoxX: i32,
    pub DrawBoxY: i32,
    pub DrawBoxW: i32,
    pub DrawBoxH: i32,
    pub DrawBoxStyle: i32,
    pub DrawBoxFilled: i32,
    pub HideCalls: i32,
    pub HideX0: i32,
    pub HideY0: i32,
    pub HideX1: i32,
    pub HideY1: i32,
    pub ShowCalls: i32,
    pub FrameWidthCalls: i32,
    pub FrameHeightCalls: i32,
    pub TextStringCalls: i32,
    pub LastTextStringArg: i32,
}
impl Default for CNC_List_Record {
    fn default() -> Self {
        unsafe {
            CNC_List_Record {
                PrintCalls: 0_i32,
                PrintX: 0_i32,
                PrintY: 0_i32,
                PrintForeShadow: 0_u32,
                PrintForeIsScheme: 0_i32,
                PrintBack: 0_u32,
                PrintFlag: 0_u16,
                PrintWidth: 0_i32,
                PrintTabsIsNull: 0_i32,
                PrintText: [(0 as c_char); 128],
                FillCalls: 0_i32,
                FillX0: 0_i32,
                FillY0: 0_i32,
                FillX1: 0_i32,
                FillY1: 0_i32,
                FillColor: 0_i32,
                DrawBoxCalls: 0_i32,
                DrawBoxX: 0_i32,
                DrawBoxY: 0_i32,
                DrawBoxW: 0_i32,
                DrawBoxH: 0_i32,
                DrawBoxStyle: 0_i32,
                DrawBoxFilled: 0_i32,
                HideCalls: 0_i32,
                HideX0: 0_i32,
                HideY0: 0_i32,
                HideX1: 0_i32,
                HideY1: 0_i32,
                ShowCalls: 0_i32,
                FrameWidthCalls: 0_i32,
                FrameHeightCalls: 0_i32,
                TextStringCalls: 0_i32,
                LastTextStringArg: 0_i32,
            }
        }
    }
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

pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
}
impl Default for LinkClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LinkClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl LinkClass {

pub unsafe fn construct(this: *mut Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
}
pub unsafe fn construct_copy(this: *mut Self, link: *const Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
    (unsafe { LinkClass::Add(this, link as *mut LinkClass) });
}
pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
    }
pub unsafe fn Head_Of_List_5(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Head_Of_List_6(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Head_Of_List_5(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
pub unsafe fn Tail_Of_List_7(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Tail_Of_List_8(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Tail_Of_List_7(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
pub unsafe fn Add(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = this;
        (*this).Prev = (list);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List_6(this) }));
    }
pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Head_Of_List_6(&raw mut (*list)) });
        (*ptr).Prev = this;
        (*this).Next = ptr;
        (*this).Prev = std::ptr::null_mut();
        return &mut (*this);
    }
pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List_8(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List_6(this) }));
    }
pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List_6(this) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List_8(this) });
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
            return (unsafe { LinkClass::Head_Of_List_6(&raw mut (*tail)) });
        }
        return (head);
    }
}

#[repr(C)]
#[derive(Default)]
pub struct GadgetClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (unsafe { LinkClass::construct(this as *mut LinkClass) });
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).IsToRepaint).write((false as u32));
        (&raw mut (*this).IsSticky).write((sticky as u32));
        (&raw mut (*this).IsDisabled).write((false as u32));
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
    }

pub unsafe fn construct_copy(this: *mut Self, gadget: *const Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
    (*this).X = (*gadget).X;
    (*this).Y = (*gadget).Y;
    (*this).Width = (*gadget).Width;
    (*this).Height = (*gadget).Height;
    (*this).IsToRepaint = (*gadget).IsToRepaint;
    (*this).IsSticky = (*gadget).IsSticky;
    (*this).IsDisabled = (*gadget).IsDisabled;
    (*this).Flags = (*gadget).Flags;
}
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*ColorScheme_8_get_mut());
    }
pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*ColorScheme_8_get_mut()) = scheme;
    }
pub unsafe fn Action(this: *mut Self, mut flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            (*this).IsToRepaint = (true as u32);
            (unsafe { GadgetClass::Sticky_Process(this, flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            (*StuckOn_11_get_mut()) = this;
        }
        if ((*StuckOn_11_get_mut()) == (this))
            && (((flags) & (anon_1_LEFTRELEASE as u32)) != 0)
        {
            (*StuckOn_11_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = x;
        (*this).Y = y;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Next(this as *const LinkClass) }) as *mut GadgetClass);
    }
pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Prev(this as *const LinkClass) }) as *mut GadgetClass);
    }
pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        (unsafe { GadgetClass::Clear_Focus(this) });
        return ((unsafe { LinkClass::Remove(this as *mut LinkClass) }) as *mut GadgetClass);
    }
pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*Focused_10_get_mut()).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*Focused_10_get_mut())),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*Focused_10_get_mut())),
                )
            });
        }
        (*this).Flags |= (anon_1_KEYBOARD as u32);
        (*Focused_10_get_mut()) = this;
    }
pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*Focused_10_get_mut()) == (this)) {
            (*this).Flags &= (!(anon_1_KEYBOARD as i32) as u32);
            (*Focused_10_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == (*Focused_10_get_mut()));
    }
pub unsafe fn Peer_To_Peer(
        this: *mut Self,
        mut _a0: u32,
        _a1: *mut KeyNumType,
        _a2: *mut ControlClass,
    ) {
    }
}

#[repr(C)]
#[derive(Default)]
pub struct ControlClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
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
        (unsafe { GadgetClass::construct(this as *mut GadgetClass, x, y, w, h, flags, sticky) });
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
pub unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if ((*this).ID != 0) {
                (*key) = ((((*this).ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !((*this).Peer).is_null() {
            (unsafe {
                let _arg2: *mut ControlClass = &mut (*this);
                GadgetClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)
            });
        }
        return (unsafe { GadgetClass::Action(this as *mut GadgetClass, flags, key) });
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if !((*this).Peer).is_null() {
            (unsafe { GadgetClass::Draw_Me(&raw mut (*(*this).Peer), (false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(this as *mut GadgetClass, forced) });
    }

pub unsafe fn construct_copy(this: *mut Self, control: *const Self) {
    (unsafe { GadgetClass::construct_copy(this as *mut GadgetClass, control as *const GadgetClass) });
    (*this).ID = (*control).ID;
    (*this).Peer = (*control).Peer;
}
pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).Peer = (gadget);
    }
pub unsafe fn Get_ID(this: *const Self) -> u32 {
        return ((*this).ID);
    }
}

#[repr(C)]
#[derive(Default)]
pub struct ToggleClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (unsafe { ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, ((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32, (true as i32)) });
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }

pub unsafe fn construct_copy(this: *mut Self, toggle: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, toggle as *const ControlClass) });
    (*this).IsPressed = (*toggle).IsPressed;
    (*this).IsOn = (*toggle).IsOn;
    (*this).IsToggleType = (*toggle).IsToggleType;
}
}
#[repr(C)]
#[derive(Default)]
pub struct ShapeButtonClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub ShapeData: *const c_void,
    pub ReflectButtonState: u32,
}
impl ShapeButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (unsafe { ToggleClass::construct(this as *mut ToggleClass, id, x, y, 0, 0) });
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (unsafe { ShapeButtonClass::Set_Shape(this, shape) });
    }

pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
    (unsafe { ToggleClass::construct_copy(this as *mut ToggleClass, other as *const ToggleClass) });
    (*this).ShapeData = (*other).ShapeData;
    (*this).ReflectButtonState = (*other).ReflectButtonState;
}
pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {
        (*this).ShapeData = data;
        if !((*this).ShapeData).is_null() {
            (*this).Width = ((unsafe { Get_Build_Frame_Width_12((*this).ShapeData) }) as i32);
            (*this).Height = ((unsafe { Get_Build_Frame_Height_13((*this).ShapeData) }) as i32);
        }
    }
}

#[repr(C)]
#[derive(Default)]
pub struct GaugeClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub IsColorized: u32,
    pub ClickDiff: i32,
    pub MaxValue: i32,
    pub CurValue: i32,
}
impl GaugeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (unsafe { ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, (((anon_1_LEFTHELD as i32) | (anon_1_LEFTPRESS as i32)) | (anon_1_LEFTRELEASE as i32)) as u32, (true as i32)) });
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (unsafe { GaugeClass::Set_Maximum(this as *mut GaugeClass, 255) });
        (unsafe { GaugeClass::Set_Value(this as *mut GaugeClass, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }

pub unsafe fn construct_copy(this: *mut Self, gauge: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, gauge as *const ControlClass) });
    (*this).HasThumb = (*gauge).HasThumb;
    (*this).IsHorizontal = (*gauge).IsHorizontal;
    (*this).IsColorized = (*gauge).IsColorized;
    (*this).ClickDiff = (*gauge).ClickDiff;
    (*this).MaxValue = (*gauge).MaxValue;
    (*this).CurValue = (*gauge).CurValue;
}
pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return ((*this).CurValue);
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { Bound_14(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Default)]
pub struct SliderClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub IsColorized: u32,
    pub ClickDiff: i32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub BelongToList: u32,
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
}
impl SliderClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut belong_to_list: i32,
    ) {
        (unsafe { GaugeClass::construct(this as *mut GaugeClass, id, x, y, w, h) });
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }

pub unsafe fn construct_copy(this: *mut Self, slider: *const Self) {
    (unsafe { GaugeClass::construct_copy(this as *mut GaugeClass, slider as *const GaugeClass) });
    (*this).BelongToList = (*slider).BelongToList;
    (*this).Thumb = (*slider).Thumb;
    (*this).ThumbSize = (*slider).ThumbSize;
    (*this).ThumbStart = (*slider).ThumbStart;
}
pub unsafe fn Thumb_Pixels(this: *mut Self) -> i32 {
        return ((*this).ThumbSize);
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(this as *mut GaugeClass, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (unsafe { min_6(value, (*this).MaxValue) });
        (*this).Thumb = (unsafe { max_7((*this).Thumb, 1) });
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { min_6(value, (((*this).MaxValue) - ((*this).Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(this as *mut GaugeClass, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = (unsafe {
            let _numerator: i32 = (*this).Thumb;
            let _denominator: i32 = (*this).MaxValue;
            CNC_Fixed_Ratio_15(length, _numerator, _denominator)
        });
        (*this).ThumbSize = (unsafe { max_7(size, 4) });
        let mut start: i32 = (unsafe {
            let _numerator: i32 = (*this).CurValue;
            let _denominator: i32 = (*this).MaxValue;
            CNC_Fixed_Ratio_15(length, _numerator, _denominator)
        });
        (*this).ThumbStart = (unsafe { min_6(start, ((length) - ((*this).ThumbSize))) });
    }
pub unsafe fn Bump(this: *mut Self, mut up: i32) -> i32 {
        if (up != 0) {
            return (unsafe {
                let _value: i32 = (((*this).CurValue) - ((*this).Thumb));
                SliderClass::Set_Value(this, _value)
            });
        }
        return (unsafe {
            let _value: i32 = (((*this).CurValue) + ((*this).Thumb));
            SliderClass::Set_Value(this, _value)
        });
    }
pub unsafe fn Step(this: *mut Self, mut up: i32) -> i32 {
        if (up != 0) {
            return (unsafe {
                let _value: i32 = (((*this).CurValue) - (1));
                SliderClass::Set_Value(this, _value)
            });
        }
        return (unsafe {
            let _value: i32 = (((*this).CurValue) + (1));
            SliderClass::Set_Value(this, _value)
        });
    }
}
pub unsafe fn CNC_Fixed_Ratio_15(mut length: i32, mut numerator: i32, mut denominator: i32) -> i32 {
    let mut raw_: u32 = 0_u32;
    let mut product: u32 = 0_u32;
    if ((denominator) == (0)) {
        raw_ = 0_u32;
    } else {
        raw_ = (((((numerator as u32) as u64).wrapping_mul((65536_u64 as u64)))
            .wrapping_div(((denominator as u32) as u64))) as u32);
    }
    product = (((((length as u32) as u64).wrapping_mul((raw_ as u64)))
        .wrapping_div((65536_u64 as u64))) as u32);
    return ((((product as u64).wrapping_add((32768_u64 as u64))).wrapping_div((65536_u64 as u64)))
        as i32);
}

#[repr(C)]

pub struct ListClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub UpGadget: ShapeButtonClass,
    pub DownGadget: ShapeButtonClass,
    pub ScrollGadget: SliderClass,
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
        (unsafe { ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h, (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) | (anon_1_KEYBOARD as i32)) as u32, (false as i32)) });
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).IsScrollActive).write(0_u32);
        ShapeButtonClass::construct(&raw mut (*this).UpGadget, 0_u32, up, ((x) + (w)), y);
        ShapeButtonClass::construct(
            &raw mut (*this).DownGadget,
            0_u32,
            down,
            ((x) + (w)),
            ((y) + (h)),
        );
        SliderClass::construct(
            &raw mut (*this).ScrollGadget,
            0_u32,
            ((x) + (w)),
            y,
            0,
            h,
            (true as i32),
        );
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).UpGadget.X -= (*this).UpGadget.Width;
        (*this).DownGadget.X -= (*this).DownGadget.Width;
        (*this).DownGadget.Y -= (*this).DownGadget.Height;
        (*this).ScrollGadget.X -= (unsafe {
            let _value1: i32 = (*this).UpGadget.Width;
            let _value2: i32 = (*this).DownGadget.Width;
            max_7(_value1, _value2)
        });
        (*this).ScrollGadget.Y = (((*this).Y) + ((*this).UpGadget.Height));
        (*this).ScrollGadget.Height -= (((*this).UpGadget.Height) + ((*this).DownGadget.Height));
        (*this).ScrollGadget.Width = (unsafe {
            let _value1: i32 = (*this).UpGadget.Width;
            let _value2: i32 = (*this).DownGadget.Width;
            max_7(_value1, _value2)
        });
        (*this).TextFlags = flags;
        (*this).IsScrollActive = (false as u32);
        (*this).Tabs = std::ptr::null();
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight = ((((*FontHeight_4_get_mut())
            as i32)
            + (*FontYSpacing_5_get_mut()))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
pub unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        self.UpGadget.X = (((x) + (self.Width)) - (self.UpGadget.Width));
        self.UpGadget.Y = y;
        self.DownGadget.X = (((x) + (self.Width)) - (self.DownGadget.Width));
        self.DownGadget.Y = (((y) + (self.Height)) - (self.DownGadget.Height));
        self.ScrollGadget.X = (((x) + (self.Width))
            - (unsafe {
                let _value1: i32 = self.UpGadget.Width;
                let _value2: i32 = self.DownGadget.Width;
                max_7(_value1, _value2)
            }));
        self.ScrollGadget.Y = ((y) + (self.UpGadget.Height));
        self.ScrollGadget.Height =
            ((self.Height) - ((self.UpGadget.Height) + (self.DownGadget.Height)));
        self.ScrollGadget.Width = (unsafe {
            let _value1: i32 = self.UpGadget.Width;
            let _value2: i32 = self.DownGadget.Width;
            max_7(_value1, _value2)
        });
    }
pub unsafe fn Add_Item_4(&mut self, text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { self.Flag_To_Redraw() });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
                > (self.LineCount))
            {
                (unsafe { self.Add_Scroll_Bar() });
            }
            if (self.IsScrollActive != 0) {
                (unsafe {
                    let _value: i32 = (unsafe {
                        DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                    });
                    SliderClass::Set_Maximum(&raw mut self.ScrollGadget, _value)
                });
            }
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
pub unsafe fn Add_Item_5(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_4((unsafe { Text_String_16(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
pub unsafe fn Remove_Item_17(&mut self, mut index: i32) {
        if ((index) < (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }))
        {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete(&raw mut self.List, index) });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
                <= (self.LineCount))
            {
                (unsafe { self.Remove_Scroll_Bar() });
            }
            if (self.IsScrollActive != 0) {
                (unsafe {
                    let _value: i32 = (unsafe {
                        DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                    });
                    SliderClass::Set_Maximum(&raw mut self.ScrollGadget, _value)
                });
            }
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
                if (self.IsScrollActive != 0) {
                    (unsafe { SliderClass::Step(&raw mut self.ScrollGadget, 1) });
                }
            }
        }
    }
pub unsafe fn Remove_Item_16(&mut self, text: *const c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_17(_index)
            });
        }
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { ControlClass::Action(((self as *mut Self) as *mut ControlClass), flags, key) });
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
                let mut index: i32 = ((unsafe { Get_Mouse_Y_21() }) - ((self.Y) + (1)));
                index = ((index) / (self.LineHeight));
                self.SelectedIndex = ((self.CurrentTopIndex) + (index));
                self.SelectedIndex = (unsafe {
                    let _value1: i32 = self.SelectedIndex;
                    let _value2: i32 = ((unsafe {
                        DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                    }) - (1));
                    min_6(_value1, _value2)
                });
                if ((self.SelectedIndex) == (-1_i32)) {
                    self.SelectedIndex = 0;
                }
            }
        }
        return (unsafe { ControlClass::Action(((self as *mut Self) as *mut ControlClass), flags, key) });
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me(((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_17(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_18(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, (true as i32))
            });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) != 0) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (self.LineCount)) {
                        'for_body: {
                            let line: i32 = ((self.CurrentTopIndex) + (index));
                            if ((unsafe {
                                DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                            }) > (line))
                            {
                                (unsafe {
                                    let _index: i32 = line;
                                    let _x: i32 = ((self.X) + (1));
                                    let _y: i32 =
                                        (((self.Y) + ((self.LineHeight) * (index))) + (1));
                                    let _width: i32 = ((self.Width) - (2));
                                    let _selected: i32 = (((line) == (self.SelectedIndex)) as i32);
                                    self.Draw_Entry(_index, _x, _y, _width, _selected)
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_19() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Bump(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget as *const GaugeClass) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
pub unsafe fn Step(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget as *const GaugeClass) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
pub unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) == (0)) {
            return std::ptr::null();
        }
        index = (unsafe {
            min_6(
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
pub unsafe fn Current_Index(&self) -> i32 {
        return (self.SelectedIndex);
    }
pub unsafe fn Peer_To_Peer(&mut self, mut flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (&raw mut self.UpGadget as *mut ControlClass)) {
                (unsafe { self.Step((true as i32)) });
            }
            if ((whom) == (&raw mut self.DownGadget as *mut ControlClass)) {
                (unsafe { self.Step((false as i32)) });
            }
        }
        if ((whom) == (&raw mut self.ScrollGadget as *mut ControlClass)) {
            (unsafe {
                let _index: i32 = (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget as *const GaugeClass) });
                self.Set_View_Index(_index)
            });
        }
    }
pub unsafe fn Set_View_Index(&mut self, mut index: i32) -> i32 {
        index = (unsafe {
            Bound_14(
                index,
                0,
                (unsafe {
                    max_7(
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
            if (self.IsScrollActive != 0) {
                (unsafe {
                    let _value: i32 = self.CurrentTopIndex;
                    SliderClass::Set_Value(&raw mut self.ScrollGadget, _value)
                });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Add_Scroll_Bar(&mut self) -> i32 {
        if !(self.IsScrollActive != 0) {
            self.IsScrollActive = (true as u32);
            (unsafe { self.Flag_To_Redraw() });
            self.Width -= self.ScrollGadget.Width;
            (unsafe {
                let _gadget: *mut GadgetClass = ((self as *mut Self) as *mut GadgetClass);
                ControlClass::Make_Peer(&raw mut self.UpGadget as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = ((self as *mut Self) as *mut GadgetClass);
                ControlClass::Make_Peer(&raw mut self.DownGadget as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = ((self as *mut Self) as *mut GadgetClass);
                ControlClass::Make_Peer(&raw mut self.ScrollGadget as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _list: *mut LinkClass = (self as *mut Self) as *mut LinkClass;
                LinkClass::Add(&raw mut self.UpGadget as *mut LinkClass, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = (self as *mut Self) as *mut LinkClass;
                LinkClass::Add(&raw mut self.DownGadget as *mut LinkClass, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = (self as *mut Self) as *mut LinkClass;
                LinkClass::Add(&raw mut self.ScrollGadget as *mut LinkClass, _list)
            });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget as *mut GadgetClass) });
            (unsafe {
                let _value: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) });
                SliderClass::Set_Maximum(&raw mut self.ScrollGadget, _value)
            });
            (unsafe {
                let _value: i32 = self.LineCount;
                SliderClass::Set_Thumb_Size(&raw mut self.ScrollGadget, _value)
            });
            (unsafe {
                let _value: i32 = self.CurrentTopIndex;
                SliderClass::Set_Value(&raw mut self.ScrollGadget, _value)
            });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Remove_Scroll_Bar(&mut self) -> i32 {
        if (self.IsScrollActive != 0) {
            self.IsScrollActive = (false as u32);
            self.Width += self.ScrollGadget.Width;
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget as *mut GadgetClass) });
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Tabs(&mut self, tabs: *const i32) {
        self.Tabs = tabs;
    }
pub unsafe fn Draw_Entry(&mut self, mut index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let mut flags: u16 = self.TextFlags;
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if (selected != 0) {
            flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
            (unsafe {
                let _sx: i32 = x;
                let _sy: i32 = y;
                let _dx: i32 = (((x) + (width)) - (1));
                let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*LogicPage_2_get_mut())),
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
            let _text: *const c_char = (*(unsafe {
                DynamicVectorClass_const_char_ptr_::operator_index_6(&raw mut self.List, index)
            }));
            let _tabs: *const i32 = self.Tabs;
            Conquer_Clip_Text_Print_22(
                _text,
                (x as u32),
                (y as u32),
                scheme,
                0_u32,
                flags,
                width,
                _tabs,
            )
        });
    }
pub unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add(&raw mut self.ScrollGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add(&raw mut self.DownGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add(&raw mut self.UpGadget as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Add(((self as *mut Self) as *mut LinkClass), list) }));
    }
pub unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Head(&raw mut self.ScrollGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.DownGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.UpGadget as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Add_Head(((self as *mut Self) as *mut LinkClass), list) }));
    }
pub unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Add_Tail(((self as *mut Self) as *mut LinkClass), list) });
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Tail(&raw mut self.UpGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.DownGadget as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.ScrollGadget as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List_6(((self as *mut Self) as *mut LinkClass)) }));
    }
pub unsafe fn Remove(&mut self) -> *mut GadgetClass {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget as *mut GadgetClass) });
        }
        return (unsafe { GadgetClass::Remove(((self as *mut Self) as *mut GadgetClass)) });
    }
pub unsafe fn Set_Selected_Index_19(&mut self, mut index: i32) {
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
        (unsafe { self.Set_Selected_Index_19(((old) + (step))) });
        return (old);
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget as *mut GadgetClass) });
        }
        (unsafe { GadgetClass::Flag_To_Redraw(((self as *mut Self) as *mut GadgetClass)) });
    }
pub unsafe fn Set_Selected_Index_20(&mut self, text: *const c_char) {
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
                            stricmp_20(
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
                            (unsafe { self.Set_Selected_Index_19(index) });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }

pub unsafe fn construct_copy(this: *mut Self, list: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, list as *const ControlClass) });
    (*this).TextFlags = (*list).TextFlags;
    (*this).Tabs = (*list).Tabs;
    (*this).List = (*list).List;
    (*this).LineHeight = (*list).LineHeight;
    (*this).LineCount = (*list).LineCount;
    (*this).IsScrollActive = (*list).IsScrollActive;
    (unsafe { ShapeButtonClass::construct_copy(&raw mut (*this).UpGadget, &raw const (*list).UpGadget) });
    (unsafe { ShapeButtonClass::construct_copy(&raw mut (*this).DownGadget, &raw const (*list).DownGadget) });
    (unsafe { SliderClass::construct_copy(&raw mut (*this).ScrollGadget, &raw const (*list).ScrollGadget) });
    (*this).SelectedIndex = (*list).SelectedIndex;
    (*this).CurrentTopIndex = (*list).CurrentTopIndex;
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).UpGadget as *mut ControlClass, this as *mut GadgetClass) });
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).DownGadget as *mut ControlClass, this as *mut GadgetClass) });
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).ScrollGadget as *mut ControlClass, this as *mut GadgetClass) });
}
pub unsafe fn destruct(this: *mut Self) {
    (unsafe { (*this).Remove_Scroll_Bar() });
}
pub unsafe fn Count(&self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_23_SyncCell<T> {}
unsafe impl<T> Send for Record_23_SyncCell<T> {}

unsafe fn __static_init_Record_23() -> Record_23_SyncCell<CNC_List_Record> {
    Record_23_SyncCell(unsafe {  <CNC_List_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_23: std::sync::OnceLock<Record_23_SyncCell<CNC_List_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_23_get() -> &'static CNC_List_Record {
    &Record_23.get_or_init(|| unsafe { __static_init_Record_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_23_get_mut() -> &'static mut CNC_List_Record {
    let cell = Record_23.get_or_init(|| unsafe { __static_init_Record_23() });
    &mut (*(cell as *const Record_23_SyncCell<CNC_List_Record> as *mut Record_23_SyncCell<CNC_List_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ThePage_24_SyncCell<T>(T);
impl<T> std::ops::Deref for ThePage_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ThePage_24_SyncCell<T> {}
unsafe impl<T> Send for ThePage_24_SyncCell<T> {}

unsafe fn __static_init_ThePage_24() -> ThePage_24_SyncCell<GraphicViewPortClass> {
    ThePage_24_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static ThePage_24: std::sync::OnceLock<ThePage_24_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ThePage_24_get() -> &'static GraphicViewPortClass {
    &ThePage_24.get_or_init(|| unsafe { __static_init_ThePage_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ThePage_24_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = ThePage_24.get_or_init(|| unsafe { __static_init_ThePage_24() });
    &mut (*(cell as *const ThePage_24_SyncCell<GraphicViewPortClass> as *mut ThePage_24_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheScheme_25_SyncCell<T>(T);
impl<T> std::ops::Deref for TheScheme_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheScheme_25_SyncCell<T> {}
unsafe impl<T> Send for TheScheme_25_SyncCell<T> {}

unsafe fn __static_init_TheScheme_25() -> TheScheme_25_SyncCell<RemapControlType> {
    TheScheme_25_SyncCell(unsafe {  <RemapControlType>::default() 
    })
}

/// The static, initialised exactly once.
pub static TheScheme_25: std::sync::OnceLock<TheScheme_25_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheScheme_25_get() -> &'static RemapControlType {
    &TheScheme_25.get_or_init(|| unsafe { __static_init_TheScheme_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheScheme_25_get_mut() -> &'static mut RemapControlType {
    let cell = TheScheme_25.get_or_init(|| unsafe { __static_init_TheScheme_25() });
    &mut (*(cell as *const TheScheme_25_SyncCell<RemapControlType> as *mut TheScheme_25_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheMouseY_26_SyncCell<T>(T);
impl<T> std::ops::Deref for TheMouseY_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheMouseY_26_SyncCell<T> {}
unsafe impl<T> Send for TheMouseY_26_SyncCell<T> {}

unsafe fn __static_init_TheMouseY_26() -> TheMouseY_26_SyncCell<i32> {
    TheMouseY_26_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static TheMouseY_26: std::sync::OnceLock<TheMouseY_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheMouseY_26_get() -> &'static i32 {
    &TheMouseY_26.get_or_init(|| unsafe { __static_init_TheMouseY_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheMouseY_26_get_mut() -> &'static mut i32 {
    let cell = TheMouseY_26.get_or_init(|| unsafe { __static_init_TheMouseY_26() });
    &mut (*(cell as *const TheMouseY_26_SyncCell<i32> as *mut TheMouseY_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheFrameWidth_27_SyncCell<T>(T);
impl<T> std::ops::Deref for TheFrameWidth_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheFrameWidth_27_SyncCell<T> {}
unsafe impl<T> Send for TheFrameWidth_27_SyncCell<T> {}

unsafe fn __static_init_TheFrameWidth_27() -> TheFrameWidth_27_SyncCell<u16> {
    TheFrameWidth_27_SyncCell(unsafe {  12_u16 
    })
}

/// The static, initialised exactly once.
pub static TheFrameWidth_27: std::sync::OnceLock<TheFrameWidth_27_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheFrameWidth_27_get() -> &'static u16 {
    &TheFrameWidth_27.get_or_init(|| unsafe { __static_init_TheFrameWidth_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheFrameWidth_27_get_mut() -> &'static mut u16 {
    let cell = TheFrameWidth_27.get_or_init(|| unsafe { __static_init_TheFrameWidth_27() });
    &mut (*(cell as *const TheFrameWidth_27_SyncCell<u16> as *mut TheFrameWidth_27_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheFrameHeight_28_SyncCell<T>(T);
impl<T> std::ops::Deref for TheFrameHeight_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheFrameHeight_28_SyncCell<T> {}
unsafe impl<T> Send for TheFrameHeight_28_SyncCell<T> {}

unsafe fn __static_init_TheFrameHeight_28() -> TheFrameHeight_28_SyncCell<u16> {
    TheFrameHeight_28_SyncCell(unsafe {  9_u16 
    })
}

/// The static, initialised exactly once.
pub static TheFrameHeight_28: std::sync::OnceLock<TheFrameHeight_28_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheFrameHeight_28_get() -> &'static u16 {
    &TheFrameHeight_28.get_or_init(|| unsafe { __static_init_TheFrameHeight_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheFrameHeight_28_get_mut() -> &'static mut u16 {
    let cell = TheFrameHeight_28.get_or_init(|| unsafe { __static_init_TheFrameHeight_28() });
    &mut (*(cell as *const TheFrameHeight_28_SyncCell<u16> as *mut TheFrameHeight_28_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheTextStringBuf_29_SyncCell<T>(T);
impl<T> std::ops::Deref for TheTextStringBuf_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheTextStringBuf_29_SyncCell<T> {}
unsafe impl<T> Send for TheTextStringBuf_29_SyncCell<T> {}

unsafe fn __static_init_TheTextStringBuf_29() -> TheTextStringBuf_29_SyncCell<[c_char; 128]> {
    TheTextStringBuf_29_SyncCell(unsafe {  [(0 as c_char); 128] 
    })
}

/// The static, initialised exactly once.
pub static TheTextStringBuf_29: std::sync::OnceLock<TheTextStringBuf_29_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheTextStringBuf_29_get() -> &'static [c_char; 128] {
    &TheTextStringBuf_29.get_or_init(|| unsafe { __static_init_TheTextStringBuf_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheTextStringBuf_29_get_mut() -> &'static mut [c_char; 128] {
    let cell = TheTextStringBuf_29.get_or_init(|| unsafe { __static_init_TheTextStringBuf_29() });
    &mut (*(cell as *const TheTextStringBuf_29_SyncCell<[c_char; 128]> as *mut TheTextStringBuf_29_SyncCell<[c_char; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_4_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_4_SyncCell<T> {}

unsafe fn __static_init_FontHeight_4() -> FontHeight_4_SyncCell<c_char> {
    FontHeight_4_SyncCell(unsafe {  (10 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_4: std::sync::OnceLock<FontHeight_4_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get() -> &'static c_char {
    &FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get_mut() -> &'static mut c_char {
    let cell = FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() });
    &mut (*(cell as *const FontHeight_4_SyncCell<c_char> as *mut FontHeight_4_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_5_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_5_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_5() -> FontYSpacing_5_SyncCell<i32> {
    FontYSpacing_5_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_5: std::sync::OnceLock<FontYSpacing_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_5_get() -> &'static i32 {
    &FontYSpacing_5.get_or_init(|| unsafe { __static_init_FontYSpacing_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_5_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_5.get_or_init(|| unsafe { __static_init_FontYSpacing_5() });
    &mut (*(cell as *const FontYSpacing_5_SyncCell<i32> as *mut FontYSpacing_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_3_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_3_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_3() -> SeenBuff_3_SyncCell<GraphicViewPortClass> {
    SeenBuff_3_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_3: std::sync::OnceLock<SeenBuff_3_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get() -> &'static GraphicViewPortClass {
    &SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() });
    &mut (*(cell as *const SeenBuff_3_SyncCell<GraphicViewPortClass> as *mut SeenBuff_3_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_2_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_2_SyncCell<T> {}

unsafe fn __static_init_LogicPage_2() -> LogicPage_2_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_2_SyncCell(unsafe { 
        (&raw mut (*ThePage_24_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_2: std::sync::OnceLock<LogicPage_2_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() });
    &mut (*(cell as *const LogicPage_2_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_2_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorScheme_8_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorScheme_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorScheme_8_SyncCell<T> {}
unsafe impl<T> Send for ColorScheme_8_SyncCell<T> {}

unsafe fn __static_init_ColorScheme_8() -> ColorScheme_8_SyncCell<*mut RemapControlType> {
    ColorScheme_8_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ColorScheme_8: std::sync::OnceLock<ColorScheme_8_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get() -> &'static *mut RemapControlType {
    &ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get_mut() -> &'static mut *mut RemapControlType {
    let cell = ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() });
    &mut (*(cell as *const ColorScheme_8_SyncCell<*mut RemapControlType> as *mut ColorScheme_8_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastList_9_SyncCell<T>(T);
impl<T> std::ops::Deref for LastList_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastList_9_SyncCell<T> {}
unsafe impl<T> Send for LastList_9_SyncCell<T> {}

unsafe fn __static_init_LastList_9() -> LastList_9_SyncCell<*mut GadgetClass> {
    LastList_9_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LastList_9: std::sync::OnceLock<LastList_9_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastList_9_get() -> &'static *mut GadgetClass {
    &LastList_9.get_or_init(|| unsafe { __static_init_LastList_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastList_9_get_mut() -> &'static mut *mut GadgetClass {
    let cell = LastList_9.get_or_init(|| unsafe { __static_init_LastList_9() });
    &mut (*(cell as *const LastList_9_SyncCell<*mut GadgetClass> as *mut LastList_9_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_10_SyncCell<T> {}
unsafe impl<T> Send for Focused_10_SyncCell<T> {}

unsafe fn __static_init_Focused_10() -> Focused_10_SyncCell<*mut GadgetClass> {
    Focused_10_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Focused_10: std::sync::OnceLock<Focused_10_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_10_get() -> &'static *mut GadgetClass {
    &Focused_10.get_or_init(|| unsafe { __static_init_Focused_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_10_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_10.get_or_init(|| unsafe { __static_init_Focused_10() });
    &mut (*(cell as *const Focused_10_SyncCell<*mut GadgetClass> as *mut Focused_10_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_11_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_11_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_11_SyncCell<T> {}

unsafe fn __static_init_StuckOn_11() -> StuckOn_11_SyncCell<*mut GadgetClass> {
    StuckOn_11_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_11: std::sync::OnceLock<StuckOn_11_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_11_get() -> &'static *mut GadgetClass {
    &StuckOn_11.get_or_init(|| unsafe { __static_init_StuckOn_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_11_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_11.get_or_init(|| unsafe { __static_init_StuckOn_11() });
    &mut (*(cell as *const StuckOn_11_SyncCell<*mut GadgetClass> as *mut StuckOn_11_SyncCell<*mut GadgetClass>)).0
}
pub unsafe fn CNC_List_Mouse_Y_Set_30(mut y: i32) {
    (*TheMouseY_26_get_mut()) = y;
}
pub unsafe fn CNC_List_Font_Set_31(mut height: i32, mut spacing: i32) {
    (*FontHeight_4_get_mut()) = (height as c_char);
    (*FontYSpacing_5_get_mut()) = spacing;
}
pub unsafe fn CNC_List_Frame_Set_32(mut width: u16, mut height: u16) {
    (*TheFrameWidth_27_get_mut()) = width;
    (*TheFrameHeight_28_get_mut()) = height;
}
pub unsafe fn CNC_List_Scheme_Set_33(mut shadow: u8) {
    {
        let mut byte_0 = ((&raw mut (*TheScheme_25_get_mut())
            as *mut RemapControlType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*TheScheme_25_get_mut())
            as *mut RemapControlType) as *mut c_void)
    };
    (*TheScheme_25_get_mut()).Shadow = shadow;
    (*ColorScheme_8_get_mut()) =
        (&raw mut (*TheScheme_25_get_mut())
            as *mut RemapControlType);
}
pub unsafe fn CNC_List_LogicSeen_Set_34(mut seen: i32) {
    if (seen != 0) {
        (*LogicPage_2_get_mut()) =
            (&raw mut (*SeenBuff_3_get_mut())
                as *mut GraphicViewPortClass);
    } else {
        (*LogicPage_2_get_mut()) =
            (&raw mut (*ThePage_24_get_mut())
                as *mut GraphicViewPortClass);
    }
}
pub unsafe fn Get_Mouse_Y_21() -> i32 {
    return (*TheMouseY_26_get_mut());
}
pub unsafe fn Bound_14(mut original: i32, mut min: i32, mut max: i32) -> i32 {
    if ((original) < (min)) {
        return (min);
    }
    if ((original) > (max)) {
        return (max);
    }
    return (original);
}
pub unsafe fn Text_String_16(mut string: i32) -> *const c_char {
    (*Record_23_get_mut())
        .TextStringCalls
        .postfix_inc();
    (*Record_23_get_mut()).LastTextStringArg = string;
    {
        let mut digits: [c_char; 16] = [(0 as c_char); 16];
        let mut nd: i32 = 0;
        let mut v: i32 = if ((string) < (0)) { -string } else { string };
        let mut prefix: *const c_char = c"item".as_ptr();
        let mut pos: i32 = 0;
        'loop_: while ((*prefix) != 0) {
            (*TheTextStringBuf_29_get_mut())
                [(pos.postfix_inc()) as usize] = (*prefix.postfix_inc());
        }
        if ((string) < (0)) {
            (*TheTextStringBuf_29_get_mut())
                [(pos.postfix_inc()) as usize] = ('-' as c_char);
        }
        let mut __do_while = true;
        'loop_: while __do_while || (v != 0) {
            __do_while = false;
            digits[(nd.postfix_inc()) as usize] =
                (((('0' as c_char) as i32) + ((v) % (10))) as c_char);
            v /= 10;
        }
        'loop_: while ((nd) > (0)) {
            (*TheTextStringBuf_29_get_mut())
                [(pos.postfix_inc()) as usize] = digits[((nd.prefix_dec_deref())) as usize];
        }
        (*TheTextStringBuf_29_get_mut())[(pos) as usize] =
            (0 as c_char);
    }
    return ((*TheTextStringBuf_29_get_mut()).as_mut_ptr())
        .cast_const();
}
pub unsafe fn Get_Build_Frame_Width_12(mut _a0: *const c_void) -> u16 {
    (*Record_23_get_mut())
        .FrameWidthCalls
        .postfix_inc();
    return (*TheFrameWidth_27_get_mut());
}
pub unsafe fn Get_Build_Frame_Height_13(mut _a0: *const c_void) -> u16 {
    (*Record_23_get_mut())
        .FrameHeightCalls
        .postfix_inc();
    return (*TheFrameHeight_28_get_mut());
}
pub unsafe fn stricmp_20(mut first: *const c_char, mut second: *const c_char) -> i32 {
    if (!(!(first).is_null())) || (!(!(second).is_null())) {
        return if ((first) == (second)) { 0 } else { 1 };
    }
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (((*first) as u8) as i32);
        let mut b: i32 = (((*second) as u8) as i32);
        if ((a) >= (('A' as c_char) as i32)) && ((a) <= (('Z' as c_char) as i32)) {
            a += 32;
        }
        if ((b) >= (('A' as c_char) as i32)) && ((b) <= (('Z' as c_char) as i32)) {
            b += 32;
        }
        if ((a) != (b)) {
            return ((a) - (b));
        }
        first.postfix_inc();
        second.postfix_inc();
    }
    return ((((*first) as u8) as i32) - (((*second) as u8) as i32));
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        (*Record_23_get_mut())
            .FillCalls
            .postfix_inc();
        (*Record_23_get_mut()).FillX0 = sx;
        (*Record_23_get_mut()).FillY0 = sy;
        (*Record_23_get_mut()).FillX1 = dx;
        (*Record_23_get_mut()).FillY1 = dy;
        (*Record_23_get_mut()).FillColor = (color as i32);
    }
}
pub unsafe fn Conquer_Clip_Text_Print_22(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*Record_23_get_mut())
        .PrintCalls
        .postfix_inc();
    (*Record_23_get_mut()).PrintX = (x as i32);
    (*Record_23_get_mut()).PrintY = (y as i32);
    (*Record_23_get_mut()).PrintForeIsScheme =
        if ((fore) == (*ColorScheme_8_get_mut())) {
            1
        } else {
            0
        };
    (*Record_23_get_mut()).PrintForeShadow =
        (if !(fore).is_null() {
            ((*fore).Shadow as i32)
        } else {
            0
        } as u32);
    (*Record_23_get_mut()).PrintBack = back;
    (*Record_23_get_mut()).PrintFlag = flag;
    (*Record_23_get_mut()).PrintWidth = width;
    (*Record_23_get_mut()).PrintTabsIsNull =
        if !(tabs).is_null() { 0 } else { 1 };
    {
        let mut byte_0 = ((*Record_23_get_mut())
            .PrintText
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 128]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Record_23_get_mut())
            .PrintText
            .as_mut_ptr() as *mut c_void)
    };
    if !(text).is_null() {
        (unsafe {
            let ___dest: *mut c_char =
                (*Record_23_get_mut())
                    .PrintText
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, text, ___n)
        });
    }
}
pub unsafe fn Draw_Box_18(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: BoxStyleEnum,
    mut filled: i32,
) {
    (*Record_23_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*Record_23_get_mut()).DrawBoxX = x;
    (*Record_23_get_mut()).DrawBoxY = y;
    (*Record_23_get_mut()).DrawBoxW = w;
    (*Record_23_get_mut()).DrawBoxH = h;
    (*Record_23_get_mut()).DrawBoxStyle = (style as i32);
    (*Record_23_get_mut()).DrawBoxFilled = filled;
}
pub unsafe fn Conditional_Hide_Mouse_17(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*Record_23_get_mut())
        .HideCalls
        .postfix_inc();
    (*Record_23_get_mut()).HideX0 = x1;
    (*Record_23_get_mut()).HideY0 = y1;
    (*Record_23_get_mut()).HideX1 = x2;
    (*Record_23_get_mut()).HideY1 = y2;
}
pub unsafe fn Conditional_Show_Mouse_19() {
    (*Record_23_get_mut())
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn CNC_List_Record_Get_36() -> *const CNC_List_Record {
    return (&raw mut (*Record_23_get_mut())
        as *mut CNC_List_Record)
        .cast_const();
}
pub unsafe fn CNC_List_Record_Reset_37() {
    {
        let mut byte_0 = ((&raw mut (*Record_23_get_mut())
            as *mut CNC_List_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_List_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_23_get_mut())
            as *mut CNC_List_Record) as *mut c_void)
    };
}

pub unsafe fn __cpp2rust_init_globals() {
    *Record_23_get();
    *ThePage_24_get();
    *TheScheme_25_get();
    *TheMouseY_26_get();
    *TheFrameWidth_27_get();
    *TheFrameHeight_28_get();
    *TheTextStringBuf_29_get();
    *FontHeight_4_get();
    *FontYSpacing_5_get();
    *SeenBuff_3_get();
    *LogicPage_2_get();
    *ColorScheme_8_get();
    *LastList_9_get();
    *Focused_10_get();
    *StuckOn_11_get();
}
