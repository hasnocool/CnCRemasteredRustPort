use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub unsafe fn min_2(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_3(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn Bound_4(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((original) < (minval)) {
        original = minval;
    }
    if ((original) > (maxval)) {
        original = maxval;
    }
    return (original);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyFrameHeaderType {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
}
pub unsafe fn Get_Build_Frame_Width_7(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_8(mut dataptr: *const c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
}
impl LinkClass {
pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
    }
pub unsafe fn Zap(this: *mut Self) {
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
    }
pub unsafe fn Head_Of_List(this: *mut Self) -> *mut LinkClass {
        let mut link: *mut LinkClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
            if ((link) == (this)) {
                break;
            }
        }
        return &mut (*link);
    }
pub unsafe fn Tail_Of_List(this: *mut Self) -> *mut LinkClass {
        let mut link: *mut LinkClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = (*link).Next;
            if ((link) == (this)) {
                break;
            }
        }
        return &mut (*link);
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
        return &mut (*(unsafe { LinkClass::Head_Of_List((this) as *mut LinkClass) }));
    }
pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Head_Of_List((&raw mut (*list)) as *mut LinkClass) });
        (*ptr).Prev = this;
        (*this).Next = ptr;
        (*this).Prev = std::ptr::null_mut();
        return &mut (*this);
    }
pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List((&raw mut (*list)) as *mut LinkClass) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List((this) as *mut LinkClass) }));
    }
pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List((this) as *mut LinkClass) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List((this) as *mut LinkClass) });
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
            return (unsafe { LinkClass::Head_Of_List((&raw mut (*tail)) as *mut LinkClass) });
        }
        return (head);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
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
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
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
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = x;
        (*this).Y = y;
    }
pub unsafe fn Set_Focus(this: *mut Self) {
        if !CNC_FOCUSED.is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw((&raw mut (*CNC_FOCUSED)) as *mut GadgetClass,
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus((&raw mut (*CNC_FOCUSED)) as *mut GadgetClass,
                )
            });
        }
        (*this).Flags |= (anon_1_KEYBOARD as u32);
        CNC_FOCUSED = this;
    }
pub unsafe fn Clear_Focus(this: *mut Self) {
        if (CNC_FOCUSED == (this)) {
            (*this).Flags &= (!(anon_1_KEYBOARD as i32) as u32);
            CNC_FOCUSED = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == CNC_FOCUSED);
    }
pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        (unsafe { GadgetClass::Clear_Focus((this) as *mut GadgetClass) });
        return ((unsafe { LinkClass::Remove((this) as *mut LinkClass) }) as *mut GadgetClass);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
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
        // `ControlClass(...) : GadgetClass(x, y, w, h, flags, sticky)`
        // from `CONTROL.CPP:70-72`; the flattened layout is identical.
        GadgetClass::construct(this as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).Peer = (gadget);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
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
        // `ToggleClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:63-67`.
        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, (1_u32 | 4_u32), 1);
        (*this).IsPressed = (false as u32);
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EditClass {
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
    pub EditFlags: EditClass_EditStyle,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: *mut RemapControlType,
    pub IsReadOnly: i32,
}
impl EditClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut style: EditClass_EditStyle,
    ) {
        // `EditClass(...) : ControlClass(id, x, y, w, h, LEFTPRESS)`
        // from `EDIT.CPP:80-81`.
        ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h, 1_u32, 0);
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).EditFlags).write(0_u32);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags = (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16);
        (*this).EditFlags = style;
        (unsafe { EditClass::Set_Text(this, text, max_len) });
        (*this).Color = std::ptr::null_mut();
        (*this).IsReadOnly = 0;
    }
pub unsafe fn Get_Text(this: *mut Self) -> *mut c_char {
        return ((*this).String);
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *mut c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = ((max_len) - (1));
        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw((this) as *mut GadgetClass) });
    }
}

pub type ShapeButtonClass_ShapeButtonClassEnums = u32;
pub const ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE: ShapeButtonClass_ShapeButtonClassEnums =
    0;
pub const ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 1;
pub const ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 2;
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub ReflectButtonState: u32,
    pub ShapeData: *const c_void,
}
impl ShapeButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        // `ShapeButtonClass(id, shape, x, y) : ToggleClass(id, x, y, 0, 0)`
        // from `SHAPEBTN.CPP:85-88`.
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, 0, 0);
        (*this).ReflectButtonState = (false as u32);
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (unsafe { ShapeButtonClass::Set_Shape(this, shape) });
    }
pub unsafe fn Get_Shape_Data(this: *mut Self) -> *const c_void {
        return ((*this).ShapeData);
    }
pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {
        (*this).ShapeData = data;
        if !((*this).ShapeData).is_null() {
            (*this).Width = ((unsafe { Get_Build_Frame_Width_7((*this).ShapeData) }) as i32);
            (*this).Height = ((unsafe { Get_Build_Frame_Height_8((*this).ShapeData) }) as i32);
        }
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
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
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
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
        // `GaugeClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTHELD|LEFTPRESS|LEFTRELEASE, true)` from `GAUGE.CPP:59-61`.
        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, (2_u32 | 1_u32 | 4_u32), 1);
        (*this).IsColorized = 0_u32;
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (unsafe { GaugeClass::Set_Maximum(this, 255) });
        (unsafe { GaugeClass::Set_Value(this, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return ((*this).CurValue);
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((this) as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((this) as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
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
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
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
        // `SliderClass(...) : GaugeClass(id, x, y, w, h)` from
        // `SLIDER.CPP:63-64`.
        GaugeClass::construct(this as *mut GaugeClass, id, x, y, w, h);
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(this as *mut GaugeClass, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (unsafe { min_2(value, (*this).MaxValue) });
        (*this).Thumb = (unsafe { max_3((*this).Thumb, 1) });
        (unsafe { GadgetClass::Flag_To_Redraw((this) as *mut GadgetClass) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { min_2(value, (((*this).MaxValue) - ((*this).Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(this as *mut GaugeClass, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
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
pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = if (((*this).MaxValue) != (0)) {
            (((length) * ((*this).Thumb)) / ((*this).MaxValue))
        } else {
            0
        };
        (*this).ThumbSize = (unsafe { max_3(size, 4) });
        let mut start: i32 = if (((*this).MaxValue) != (0)) {
            (((length) * ((*this).CurValue)) / ((*this).MaxValue))
        } else {
            0
        };
        (*this).ThumbStart = (unsafe { min_2(start, ((length) - ((*this).ThumbSize))) });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass {
    pub Items: [*const c_char; 64],
    pub ActiveCount: i32,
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
#[derive(Copy, Clone)]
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
    pub List: DynamicVectorClass,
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
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` from `LIST.CPP:79-80`.
        ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h, (1_u32 | 4_u32 | 256_u32), 0);
        (*this).List = <DynamicVectorClass as Default>::default();
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).IsScrollActive).write(0_u32);
        ShapeButtonClass::construct_1(&raw mut (*this).UpGadget, 0_u32, up, ((x) + (w)), y);
        ShapeButtonClass::construct_1(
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
            max_3(_value1, _value2)
        });
        (*this).ScrollGadget.Y = (((*this).Y) + ((*this).UpGadget.Height));
        (*this).ScrollGadget.Height -= (((*this).UpGadget.Height) + ((*this).DownGadget.Height));
        (*this).ScrollGadget.Width = (unsafe {
            let _value1: i32 = (*this).UpGadget.Width;
            let _value2: i32 = (*this).DownGadget.Width;
            max_3(_value1, _value2)
        });
        (*this).TextFlags = flags;
        (*this).IsScrollActive = (false as u32);
        (*this).Tabs = std::ptr::null();
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight = ((crate::font_height()
            + crate::font_y_spacing())
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return (unsafe { DynamicVectorClass::Count(&raw const (*this).List) });
    }
pub unsafe fn Add_Item(this: *mut Self, mut text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass::Add(&raw mut (*this).List, text) });
            (unsafe { ListClass::Flag_To_Redraw(this) });
            if ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) })
                > ((*this).LineCount))
            {
                (unsafe { ListClass::Add_Scroll_Bar(this) });
            }
            if ((*this).IsScrollActive != 0) {
                (unsafe {
                    let _value: i32 =
                        (unsafe { DynamicVectorClass::Count(&raw const (*this).List) });
                    SliderClass::Set_Maximum(&raw mut (*this).ScrollGadget, _value)
                });
            }
        }
        return ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) - (1));
    }
pub unsafe fn Current_Index(this: *const Self) -> i32 {
        return ((*this).SelectedIndex);
    }
pub unsafe fn Current_Item(this: *const Self) -> *const c_char {
        if ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) })
            <= ((*this).SelectedIndex))
        {
            return std::ptr::null();
        }
        return (unsafe {
            let _index: i32 = (*this).SelectedIndex;
            DynamicVectorClass::operator_index_4(&raw const (*this).List, _index)
        });
    }
pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) == (0)) {
            return std::ptr::null();
        }
        index = (unsafe {
            min_2(
                index,
                ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) - (1)),
            )
        });
        return (unsafe { DynamicVectorClass::operator_index_4(&raw const (*this).List, index) });
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        if ((index) < (unsafe { DynamicVectorClass::Count(&raw const (*this).List) })) {
            (*this).SelectedIndex = index;
            (unsafe { ListClass::Flag_To_Redraw(this) });
            if (((*this).SelectedIndex) < ((*this).CurrentTopIndex)) {
                (unsafe {
                    let _index: i32 = (*this).SelectedIndex;
                    ListClass::Set_View_Index(this, _index)
                });
            }
            if (((*this).SelectedIndex) >= (((*this).CurrentTopIndex) + ((*this).LineCount))) {
                (unsafe {
                    let _index: i32 = (((*this).SelectedIndex) - (((*this).LineCount) - (1)));
                    ListClass::Set_View_Index(this, _index)
                });
            }
        } else {
            (*this).SelectedIndex = 0;
        }
    }
pub unsafe fn Set_View_Index(this: *mut Self, mut index: i32) -> i32 {
        index = (unsafe {
            Bound_4(
                index,
                0,
                ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) })
                    - ((*this).LineCount)),
            )
        });
        if ((index) != ((*this).CurrentTopIndex)) {
            (*this).CurrentTopIndex = index;
            (unsafe { ListClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        if ((*this).IsScrollActive != 0) {
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).UpGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).DownGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).ScrollGadget) as *mut GadgetClass) });
        }
        (unsafe { GadgetClass::Flag_To_Redraw((this) as *mut GadgetClass) });
    }
pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).UpGadget.X = (((x) + ((*this).Width)) - ((*this).UpGadget.Width));
        (*this).UpGadget.Y = y;
        (*this).DownGadget.X = (((x) + ((*this).Width)) - ((*this).DownGadget.Width));
        (*this).DownGadget.Y = (((y) + ((*this).Height)) - ((*this).DownGadget.Height));
        (*this).ScrollGadget.X = (((x) + ((*this).Width))
            - (unsafe {
                let _value1: i32 = (*this).UpGadget.Width;
                let _value2: i32 = (*this).DownGadget.Width;
                max_3(_value1, _value2)
            }));
        (*this).ScrollGadget.Y = ((y) + ((*this).UpGadget.Height));
        (*this).ScrollGadget.Height =
            (((*this).Height) - (((*this).UpGadget.Height) + ((*this).DownGadget.Height)));
        (*this).ScrollGadget.Width = (unsafe {
            let _value1: i32 = (*this).UpGadget.Width;
            let _value2: i32 = (*this).DownGadget.Width;
            max_3(_value1, _value2)
        });
    }
pub unsafe fn Add(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add((&raw mut (*this).ScrollGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add((&raw mut (*this).DownGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add((&raw mut (*this).UpGadget) as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Add((this) as *mut LinkClass, list) }));
    }
pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Head((&raw mut (*this).ScrollGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Head((&raw mut (*this).DownGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Head((&raw mut (*this).UpGadget) as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Add_Head((this) as *mut LinkClass, list) }));
    }
pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Add_Tail((this) as *mut LinkClass, list) });
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Tail((&raw mut (*this).UpGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Tail((&raw mut (*this).DownGadget) as *mut LinkClass, list) });
            (unsafe { LinkClass::Add_Tail((&raw mut (*this).ScrollGadget) as *mut LinkClass, list) });
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List((this) as *mut LinkClass) }));
    }
pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { GadgetClass::Remove((&raw mut (*this).ScrollGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove((&raw mut (*this).DownGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove((&raw mut (*this).UpGadget) as *mut GadgetClass) });
        }
        return (unsafe { GadgetClass::Remove((this) as *mut GadgetClass) });
    }
pub unsafe fn Add_Scroll_Bar(this: *mut Self) -> i32 {
        if !((*this).IsScrollActive != 0) {
            (*this).IsScrollActive = (true as u32);
            (unsafe { ListClass::Flag_To_Redraw(this) });
            (*this).Width -= (*this).ScrollGadget.Width;
            (unsafe {
                let _gadget: *mut GadgetClass = this as *mut GadgetClass;
                ControlClass::Make_Peer((&raw mut (*this).UpGadget) as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = this as *mut GadgetClass;
                ControlClass::Make_Peer((&raw mut (*this).DownGadget) as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = this as *mut GadgetClass;
                ControlClass::Make_Peer((&raw mut (*this).ScrollGadget) as *mut ControlClass, _gadget)
            });
            (unsafe {
                let _list: *mut LinkClass = this as *mut LinkClass;
                LinkClass::Add((&raw mut (*this).UpGadget) as *mut LinkClass, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = this as *mut LinkClass;
                LinkClass::Add((&raw mut (*this).DownGadget) as *mut LinkClass, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = this as *mut LinkClass;
                LinkClass::Add((&raw mut (*this).ScrollGadget) as *mut LinkClass, _list)
            });
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).UpGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).DownGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*this).ScrollGadget) as *mut GadgetClass) });
            (unsafe {
                let _value: i32 = (unsafe { DynamicVectorClass::Count(&raw const (*this).List) });
                SliderClass::Set_Maximum(&raw mut (*this).ScrollGadget, _value)
            });
            (unsafe {
                let _value: i32 = (*this).LineCount;
                SliderClass::Set_Thumb_Size(&raw mut (*this).ScrollGadget, _value)
            });
            (unsafe {
                let _value: i32 = (*this).CurrentTopIndex;
                SliderClass::Set_Value(&raw mut (*this).ScrollGadget, _value)
            });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Remove_Scroll_Bar(this: *mut Self) -> i32 {
        if ((*this).IsScrollActive != 0) {
            (*this).IsScrollActive = (false as u32);
            (*this).Width += (*this).ScrollGadget.Width;
            (unsafe { GadgetClass::Remove((&raw mut (*this).ScrollGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove((&raw mut (*this).UpGadget) as *mut GadgetClass) });
            (unsafe { GadgetClass::Remove((&raw mut (*this).DownGadget) as *mut GadgetClass) });
            (unsafe { ListClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DropListClass {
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
    pub EditFlags: EditClass_EditStyle,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: *mut RemapControlType,
    pub IsReadOnly: i32,
    pub IsDropped: u32,
    pub ListHeight: i32,
    pub DropButton: ShapeButtonClass,
    pub List: ListClass,
}
impl DropListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        // `DropListClass(...) : EditClass(id, text, max_len, flags, x, y, w,
        //   9*RESFACTOR, ALPHANUMERIC)` from `DROP.CPP:39-49`.
        EditClass::construct(this as *mut EditClass, id, text, max_len, flags, x, y, w, 18, 7);
        (*this).IsDropped = (false as u32);
        (&raw mut (*this).ListHeight).write(h);
        ShapeButtonClass::construct_1(&raw mut (*this).DropButton, 0_u32, down, ((x) + (w)), y);
        ListClass::construct(
            &raw mut (*this).List,
            0,
            x,
            ((y) + ((unsafe { Get_Build_Frame_Height_8(down) }) as i32)),
            ((w) + ((unsafe { Get_Build_Frame_Width_7(down) }) as i32)),
            h,
            flags,
            up,
            down,
        );
        (unsafe {
            crate::rec_fancy_text_print(
                c"".as_ptr(),
                0_u32,
                0_u32,
                std::ptr::null_mut(),
                0_u32,
                flags,
            )
        });
        (*this).Height = (crate::font_height() + (1));
        (unsafe {
            let _gadget: *mut GadgetClass = this as *mut GadgetClass;
            ControlClass::Make_Peer((&raw mut (*this).List) as *mut ControlClass, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = this as *mut GadgetClass;
            ControlClass::Make_Peer((&raw mut (*this).DropButton) as *mut ControlClass, _gadget)
        });
    }
pub unsafe fn Zap(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        (unsafe { LinkClass::Zap((&raw mut self.List) as *mut LinkClass) });
        (unsafe { LinkClass::Zap((&raw mut self.DropButton) as *mut LinkClass) });
        (unsafe { LinkClass::Zap((self as *mut DropListClass) as *mut LinkClass) });
    }
pub unsafe fn Add(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add((&raw mut self.DropButton) as *mut LinkClass, object) });
        return (unsafe { LinkClass::Add((self as *mut DropListClass) as *mut LinkClass, object) }) as *mut DropListClass;
    }
pub unsafe fn Add_Tail(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Tail((&raw mut self.DropButton) as *mut LinkClass, object) });
        return (unsafe { LinkClass::Add_Tail((self as *mut DropListClass) as *mut LinkClass, object) }) as *mut DropListClass;
    }
pub unsafe fn Add_Head(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Head((&raw mut self.DropButton) as *mut LinkClass, object) });
        return (unsafe { LinkClass::Add_Head((self as *mut DropListClass) as *mut LinkClass, object) }) as *mut DropListClass;
    }
pub unsafe fn Remove(&mut self) -> *mut DropListClass {
        if (self.IsDropped != 0) {
            (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        }
        (unsafe { GadgetClass::Remove((&raw mut self.DropButton) as *mut GadgetClass) });
        return ((unsafe { GadgetClass::Remove((self as *mut DropListClass) as *mut GadgetClass) })
            as *mut DropListClass);
    }
pub unsafe fn Add_Item(&mut self, text: *const c_char) -> i32 {
        (unsafe {
            let ___dest: *mut c_char = self.String;
            let ___n: usize = (self.MaxLength as usize);
            cnc_strncpy(___dest, text, ___n)
        });
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass) as *mut GadgetClass) });
        return (unsafe { ListClass::Add_Item(&raw mut self.List, text) });
    }
pub unsafe fn Current_Item(&mut self) -> *const c_char {
        return (unsafe { ListClass::Current_Item(&raw const self.List) });
    }
pub unsafe fn Current_Index(&mut self) -> i32 {
        return (unsafe { ListClass::Current_Index(&raw const self.List) });
    }
pub unsafe fn Set_Selected_Index_11(&mut self, mut index: i32) {
        if ((index) < (unsafe { ListClass::Count(&raw const self.List) })) {
            (unsafe { ListClass::Set_Selected_Index(&raw mut self.List, index) });
            (unsafe {
                let ___dest: *mut c_char = self.String;
                let ___src: *const c_char = (unsafe {
                    let _index: i32 = (unsafe { self.Current_Index() });
                    ListClass::Get_Item(&raw const self.List, _index)
                });
                cnc_strcpy(___dest, ___src)
            });
        } else {
            (*self.String.offset((0) as isize)) = ('\0' as c_char);
        }
    }
pub unsafe fn Clear_Focus(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
    }
pub unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut KeyNumType, whom: *mut ControlClass) {
        if ((whom) == (&mut self.DropButton as *mut ShapeButtonClass as *mut ControlClass)) {
            if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
                if (self.IsDropped != 0) {
                    (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
                    (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
                } else {
                    (unsafe { DropListClass::Expand((self as *mut DropListClass)) });
                }
            }
        }
        if ((whom) == (&mut self.List as *mut ListClass as *mut ControlClass)) {
            (unsafe {
                let ___dest: *mut c_char = self.String;
                let ___src: *const c_char =
                    (unsafe { ListClass::Current_Item(&raw const self.List) });
                let ___n: usize = (self.MaxLength as usize);
                cnc_strncpy(___dest, ___src, ___n)
            });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass) as *mut GadgetClass) });
            (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
        }
    }
pub unsafe fn Expand(this: *mut Self) {
        if !((*this).IsDropped != 0) {
            (*this).List.X = (*this).X;
            (*this).List.Y = (((*this).Y) + ((9) * (2)));
            (*this).List.Width = (*this).Width;
            (*this).List.Height = (*this).ListHeight;
            (unsafe {
                let _list: *mut LinkClass = (unsafe { LinkClass::Head_Of_List((this) as *mut LinkClass) });
                ListClass::Add(&raw mut (*this).List, _list)
            });
            (unsafe { ListClass::Flag_To_Redraw(&raw mut (*this).List) });
            (*this).IsDropped = (true as u32);
        }
    }
pub unsafe fn Collapse(this: *mut Self) {
        if ((*this).IsDropped != 0) {
            (unsafe { ListClass::Remove(&raw mut (*this).List) });
            (*this).IsDropped = (false as u32);
        }
    }
pub unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        (unsafe { GadgetClass::Set_Position((self as *mut DropListClass) as *mut GadgetClass, x, y) });
        (unsafe {
            let _y: i32 = ((y)
                + ((unsafe {
                    Get_Build_Frame_Height_8(
                        (unsafe { ShapeButtonClass::Get_Shape_Data(&raw mut self.DropButton) }),
                    )
                }) as i32));
            ListClass::Set_Position(&raw mut self.List, x, _y)
        });
        (unsafe {
            let _x: i32 = ((x) + (self.Width));
            GadgetClass::Set_Position((&raw mut self.DropButton) as *mut GadgetClass, _x, y)
        });
    }
pub unsafe fn Set_Selected_Index_12(&mut self, text: *const c_char) {
        if !(text).is_null() {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (unsafe { self.Count() })) {
                    'for_body: {
                        if ((unsafe {
                            cnc_strcasecmp(
                                text,
                                (unsafe { ListClass::Get_Item(&raw const self.List, index) }),
                            )
                        }) == (0))
                        {
                            (unsafe { self.Set_Selected_Index_11(index) });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Count(&self) -> i32 {
        return (unsafe { ListClass::Count(&raw const self.List) });
    }
pub unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {
        return (unsafe { ListClass::Get_Item(&raw const self.List, index) });
    }
}

#[derive(Clone, Copy, Default)]
pub struct RemapControlType;

pub unsafe fn __cpp2rust_init_globals() {}

// The shipped gadget focus pointer (`GADGET.H:199`). Nothing in this unit sets
// it (no `Set_Focus` call is reached), so it stays null; `Clear_Focus`'s guard
// and `Has_Focus` read it exactly as the shipped bodies do.
static mut CNC_FOCUSED: *mut GadgetClass = std::ptr::null_mut();

// ---------------------------------------------------------------------------
// The unit's own copy constructor and assignment operator (`DROP.CPP:163-187`).
//
// cpp2rust lowers both into `libcc2rs` trait impls, which the normaliser drops.
// They are restored here over the flattened layouts. The C++ semantics are the
// shipped ones: every implicit base copy *construction* zeroes the intrusive
// `LinkClass` pointers (the shipped `GadgetClass` copy constructor
// default-constructs `LinkClass`), while every implicit base copy
// *assignment* runs the shipped `LinkClass::operator=`, which removes the
// destination from its list and re-splices it after the source.
// ---------------------------------------------------------------------------

unsafe fn link_assign(dst: *mut LinkClass, src: *const LinkClass) {
    if (dst as *const LinkClass) == src {
        return;
    }
    LinkClass::Remove(dst);
    LinkClass::Add(dst, src as *mut LinkClass);
}

unsafe fn gadget_copy_construct(dst: *mut GadgetClass, src: *const GadgetClass) {
    (*dst).Next = std::ptr::null_mut();
    (*dst).Prev = std::ptr::null_mut();
    (*dst).X = (*src).X;
    (*dst).Y = (*src).Y;
    (*dst).Width = (*src).Width;
    (*dst).Height = (*src).Height;
    (*dst).Flags = (*src).Flags;
    (*dst).IsToRepaint = (*src).IsToRepaint;
    (*dst).IsSticky = (*src).IsSticky;
    (*dst).IsDisabled = (*src).IsDisabled;
}

unsafe fn gadget_assign(dst: *mut GadgetClass, src: *const GadgetClass) {
    link_assign(dst as *mut LinkClass, src as *const LinkClass);
    (*dst).X = (*src).X;
    (*dst).Y = (*src).Y;
    (*dst).Width = (*src).Width;
    (*dst).Height = (*src).Height;
    (*dst).Flags = (*src).Flags;
    (*dst).IsToRepaint = (*src).IsToRepaint;
    (*dst).IsSticky = (*src).IsSticky;
    (*dst).IsDisabled = (*src).IsDisabled;
}

unsafe fn control_copy_construct(dst: *mut ControlClass, src: *const ControlClass) {
    gadget_copy_construct(dst as *mut GadgetClass, src as *const GadgetClass);
    (*dst).ID = (*src).ID;
    (*dst).Peer = (*src).Peer;
}

unsafe fn control_assign(dst: *mut ControlClass, src: *const ControlClass) {
    gadget_assign(dst as *mut GadgetClass, src as *const GadgetClass);
    (*dst).ID = (*src).ID;
    (*dst).Peer = (*src).Peer;
}

unsafe fn toggle_copy_construct(dst: *mut ToggleClass, src: *const ToggleClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsPressed = (*src).IsPressed;
    (*dst).IsOn = (*src).IsOn;
    (*dst).IsToggleType = (*src).IsToggleType;
}

unsafe fn toggle_assign(dst: *mut ToggleClass, src: *const ToggleClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsPressed = (*src).IsPressed;
    (*dst).IsOn = (*src).IsOn;
    (*dst).IsToggleType = (*src).IsToggleType;
}

unsafe fn edit_copy_construct(dst: *mut EditClass, src: *const EditClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).EditFlags = (*src).EditFlags;
    (*dst).String = (*src).String;
    (*dst).MaxLength = (*src).MaxLength;
    (*dst).Length = (*src).Length;
    (*dst).Color = (*src).Color;
    (*dst).IsReadOnly = (*src).IsReadOnly;
}

unsafe fn edit_assign(dst: *mut EditClass, src: *const EditClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).EditFlags = (*src).EditFlags;
    (*dst).String = (*src).String;
    (*dst).MaxLength = (*src).MaxLength;
    (*dst).Length = (*src).Length;
    (*dst).Color = (*src).Color;
    (*dst).IsReadOnly = (*src).IsReadOnly;
}

unsafe fn shapebutton_copy_construct(dst: *mut ShapeButtonClass, src: *const ShapeButtonClass) {
    toggle_copy_construct(dst as *mut ToggleClass, src as *const ToggleClass);
    (*dst).ReflectButtonState = (*src).ReflectButtonState;
    (*dst).ShapeData = (*src).ShapeData;
}

unsafe fn shapebutton_assign(dst: *mut ShapeButtonClass, src: *const ShapeButtonClass) {
    toggle_assign(dst as *mut ToggleClass, src as *const ToggleClass);
    (*dst).ReflectButtonState = (*src).ReflectButtonState;
    (*dst).ShapeData = (*src).ShapeData;
}

unsafe fn gauge_copy_construct(dst: *mut GaugeClass, src: *const GaugeClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsColorized = (*src).IsColorized;
    (*dst).HasThumb = (*src).HasThumb;
    (*dst).IsHorizontal = (*src).IsHorizontal;
    (*dst).MaxValue = (*src).MaxValue;
    (*dst).CurValue = (*src).CurValue;
    (*dst).ClickDiff = (*src).ClickDiff;
}

unsafe fn gauge_assign(dst: *mut GaugeClass, src: *const GaugeClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsColorized = (*src).IsColorized;
    (*dst).HasThumb = (*src).HasThumb;
    (*dst).IsHorizontal = (*src).IsHorizontal;
    (*dst).MaxValue = (*src).MaxValue;
    (*dst).CurValue = (*src).CurValue;
    (*dst).ClickDiff = (*src).ClickDiff;
}

unsafe fn slider_copy_construct(dst: *mut SliderClass, src: *const SliderClass) {
    gauge_copy_construct(dst as *mut GaugeClass, src as *const GaugeClass);
    (*dst).BelongToList = (*src).BelongToList;
    (*dst).Thumb = (*src).Thumb;
    (*dst).ThumbSize = (*src).ThumbSize;
    (*dst).ThumbStart = (*src).ThumbStart;
}

unsafe fn slider_assign(dst: *mut SliderClass, src: *const SliderClass) {
    gauge_assign(dst as *mut GaugeClass, src as *const GaugeClass);
    (*dst).BelongToList = (*src).BelongToList;
    (*dst).Thumb = (*src).Thumb;
    (*dst).ThumbSize = (*src).ThumbSize;
    (*dst).ThumbStart = (*src).ThumbStart;
}

unsafe fn list_copy_construct(dst: *mut ListClass, src: *const ListClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).Tabs = (*src).Tabs;
    (*dst).List = (*src).List;
    (*dst).LineHeight = (*src).LineHeight;
    (*dst).LineCount = (*src).LineCount;
    (*dst).IsScrollActive = (*src).IsScrollActive;
    shapebutton_copy_construct(&raw mut (*dst).UpGadget, &raw const (*src).UpGadget);
    shapebutton_copy_construct(&raw mut (*dst).DownGadget, &raw const (*src).DownGadget);
    slider_copy_construct(&raw mut (*dst).ScrollGadget, &raw const (*src).ScrollGadget);
    (*dst).SelectedIndex = (*src).SelectedIndex;
    (*dst).CurrentTopIndex = (*src).CurrentTopIndex;
    ControlClass::Make_Peer(&raw mut (*dst).UpGadget as *mut ControlClass, dst as *mut GadgetClass);
    ControlClass::Make_Peer(&raw mut (*dst).DownGadget as *mut ControlClass, dst as *mut GadgetClass);
    ControlClass::Make_Peer(&raw mut (*dst).ScrollGadget as *mut ControlClass, dst as *mut GadgetClass);
}

unsafe fn list_assign(dst: *mut ListClass, src: *const ListClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).Tabs = (*src).Tabs;
    (*dst).List = (*src).List;
    (*dst).LineHeight = (*src).LineHeight;
    (*dst).LineCount = (*src).LineCount;
    (*dst).IsScrollActive = (*src).IsScrollActive;
    shapebutton_assign(&raw mut (*dst).UpGadget, &raw const (*src).UpGadget);
    shapebutton_assign(&raw mut (*dst).DownGadget, &raw const (*src).DownGadget);
    slider_assign(&raw mut (*dst).ScrollGadget, &raw const (*src).ScrollGadget);
    (*dst).SelectedIndex = (*src).SelectedIndex;
    (*dst).CurrentTopIndex = (*src).CurrentTopIndex;
}

impl DropListClass {
    /// `DropListClass(DropListClass const & list)` (`DROP.CPP:169-180`): the
    /// `EditClass` copy, the three own members, the two child copy
    /// constructions, then both peers rebound to the new object.
    pub unsafe fn copy_construct(dst: *mut Self, src: *const DropListClass) {
        edit_copy_construct(dst as *mut EditClass, src as *const EditClass);
        (*dst).IsDropped = (*src).IsDropped;
        (*dst).ListHeight = (*src).ListHeight;
        shapebutton_copy_construct(&raw mut (*dst).DropButton, &raw const (*src).DropButton);
        list_copy_construct(&raw mut (*dst).List, &raw const (*src).List);
        ControlClass::Make_Peer(&raw mut (*dst).List as *mut ControlClass, dst as *mut GadgetClass);
        ControlClass::Make_Peer(&raw mut (*dst).DropButton as *mut ControlClass, dst as *mut GadgetClass);
    }

    /// `DropListClass::operator=(DropListClass const & list)` (`DROP.CPP:163-169`
    /// and the copy at `:183-187`): the `EditClass` assignment, `List` and
    /// `DropButton` assignments, then both peers rebound.
    pub unsafe fn operator_assign(dst: *mut Self, src: *const DropListClass) -> *mut Self {
        if (dst as *const DropListClass) == src {
            return dst;
        }
        edit_assign(dst as *mut EditClass, src as *const EditClass);
        list_assign(&raw mut (*dst).List, &raw const (*src).List);
        (*dst).IsDropped = (*src).IsDropped;
        (*dst).ListHeight = (*src).ListHeight;
        shapebutton_assign(&raw mut (*dst).DropButton, &raw const (*src).DropButton);
        ControlClass::Make_Peer(&raw mut (*dst).List as *mut ControlClass, dst as *mut GadgetClass);
        ControlClass::Make_Peer(&raw mut (*dst).DropButton as *mut ControlClass, dst as *mut GadgetClass);
        dst
    }
}
