extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct KeyFrameHeaderType {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
}
pub unsafe fn Get_Build_Frame_Width_7(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_8(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
    pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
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
impl DestructibleUnsafe for LinkClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { LinkClass::Remove(this) });
    }
}
impl LinkClass {
    pub unsafe fn Zap(this: *mut Self) {
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
    }
}
impl CopyAssignableUnsafe for LinkClass {
    unsafe fn copy_assign(this: *mut Self, link: *const LinkClass) -> *mut LinkClass {
        if ((link) == ((this).cast_const())) {
            return &mut (*this);
        }
        (unsafe { LinkClass::Remove(this) });
        (unsafe { LinkClass::Add(this, (link).cast_mut()) });
        return &mut (*this);
    }
}
impl LinkClass {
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
}
impl LinkClass {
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
        return &mut (*(unsafe { LinkClass::Head_Of_List(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Head_Of_List(&raw mut (*list)) });
        (*ptr).Prev = this;
        (*this).Next = ptr;
        (*this).Prev = std::ptr::null_mut();
        return &mut (*this);
    }
}
impl LinkClass {
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List(this) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List(this) });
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
            return (unsafe { LinkClass::Head_Of_List(&raw mut (*tail)) });
        }
        return (head);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, MoveConstructibleUnsafe,
)]
pub struct GadgetClass {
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
}
impl CopyConstructibleUnsafe for GadgetClass {
    unsafe fn copy_constructor(this: *mut Self, gadget: *const GadgetClass) {
        (&raw mut (*this).X).write((*gadget).X);
        (&raw mut (*this).Y).write((*gadget).Y);
        (&raw mut (*this).Width).write((*gadget).Width);
        (&raw mut (*this).Height).write((*gadget).Height);
        (&raw mut (*this).Flags).write((*gadget).Flags);
        (&raw mut (*this).IsToRepaint).write((*gadget).IsToRepaint);
        (&raw mut (*this).IsSticky).write((*gadget).IsSticky);
        (&raw mut (*this).IsDisabled).write((*gadget).IsDisabled);
    }
}
impl DestructibleUnsafe for GadgetClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
}
impl GadgetClass {
    pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = x;
        (*this).Y = y;
    }
}
impl GadgetClass {
    pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9)).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9))),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9))),
                )
            });
        }
        (*this).Flags |= (anon_1_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9)) = this;
    }
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9)) == (this)) {
            (*this).Flags &= (!(anon_1_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9)));
    }
}
impl GadgetClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        (unsafe { GadgetClass::Clear_Focus(this) });
        return ((unsafe { LinkClass::Remove(this) }) as *mut GadgetClass);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MoveConstructibleUnsafe, Default,
)]
pub struct ControlClass {
    pub ID: u32,
    Peer: *mut GadgetClass,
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
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
}
impl CopyConstructibleUnsafe for ControlClass {
    unsafe fn copy_constructor(this: *mut Self, control: *const ControlClass) {
        (&raw mut (*this).ID).write((*control).ID);
        (&raw mut (*this).Peer).write((*control).Peer);
    }
}
impl ControlClass {}
impl ControlClass {
    pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).Peer = (gadget);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct ToggleClass {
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
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
impl ToggleClass {}
pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe)]
pub struct EditClass {
    TextFlags: u16,
    EditFlags: EditClass_EditStyle,
    String: *mut libc::c_char,
    MaxLength: i32,
    Length: i32,
    Color: *mut RemapControlType,
    IsReadOnly: i32,
}
impl EditClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut libc::c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut style: EditClass_EditStyle,
    ) {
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
    pub unsafe fn Get_Text(this: *mut Self) -> *mut libc::c_char {
        return ((*this).String);
    }
}
impl EditClass {}
impl DestructibleUnsafe for EditClass {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { GadgetClass::Has_Focus(this) }) {
            (unsafe { GadgetClass::Clear_Focus(this) });
        }
    }
}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *mut libc::c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = ((max_len) - (1));
        (*this).Length = ((libc::strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ShapeButtonClass {
    pub ReflectButtonState: u32,
    ShapeData: *const ::libc::c_void,
}
impl ShapeButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const ::libc::c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (unsafe { ShapeButtonClass::Set_Shape(this, shape) });
    }
    pub unsafe fn Get_Shape_Data(this: *mut Self) -> *const ::libc::c_void {
        return ((*this).ShapeData);
    }
}
impl DefaultConstructibleUnsafe for ShapeButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (&raw mut (*this).ShapeData).write(std::ptr::null());
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ShapeButtonClass {}
impl ShapeButtonClass {
    pub unsafe fn Set_Shape(this: *mut Self, mut data: *const ::libc::c_void) {
        (*this).ShapeData = data;
        if !((*this).ShapeData).is_null() {
            (*this).Width = ((unsafe { Get_Build_Frame_Width_7((*this).ShapeData) }) as i32);
            (*this).Height = ((unsafe { Get_Build_Frame_Height_8((*this).ShapeData) }) as i32);
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct GaugeClass {
    pub IsColorized: u32,
    HasThumb: u32,
    IsHorizontal: u32,
    MaxValue: i32,
    CurValue: i32,
    ClickDiff: i32,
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
        (&raw mut (*this).IsColorized).write(0_u32);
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
}
impl GaugeClass {}
impl GaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct SliderClass {
    BelongToList: u32,
    Thumb: i32,
    ThumbSize: i32,
    ThumbStart: i32,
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
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
}
impl SliderClass {}
impl SliderClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(this, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl SliderClass {
    pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (unsafe { min_2(value, (*this).MaxValue) });
        (*this).Thumb = (unsafe { max_3((*this).Thumb, 1) });
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
}
impl SliderClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { min_2(value, (((*this).MaxValue) - ((*this).Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(this, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl SliderClass {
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
impl SliderClass {
    unsafe fn Recalc_Thumb(this: *mut Self) {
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
    FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, MoveConstructibleUnsafe,
)]
pub struct ListClass {
    TextFlags: u16,
    Tabs: *const i32,
    List: DynamicVectorClass,
    LineHeight: i32,
    LineCount: i32,
    IsScrollActive: u32,
    UpGadget: ShapeButtonClass,
    DownGadget: ShapeButtonClass,
    ScrollGadget: SliderClass,
    SelectedIndex: i32,
    CurrentTopIndex: i32,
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
        ShapeButtonClass::construct_2(&raw mut (*this).UpGadget, 0_u32, up, ((x) + (w)), y);
        ShapeButtonClass::construct_2(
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
        (*this).LineHeight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_5))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (unsafe { DynamicVectorClass::Count(&raw const (*this).List) });
    }
}
impl CopyConstructibleUnsafe for ListClass {
    unsafe fn copy_constructor(this: *mut Self, list: *const ListClass) {
        (&raw mut (*this).TextFlags).write((*list).TextFlags);
        (&raw mut (*this).Tabs).write((*list).Tabs);
        (&raw mut (*this).List).write((*list).List);
        (&raw mut (*this).LineHeight).write((*list).LineHeight);
        (&raw mut (*this).LineCount).write((*list).LineCount);
        (&raw mut (*this).IsScrollActive).write((*list).IsScrollActive);
        (&raw mut (*this).UpGadget).write(unsafe { copy_constructed_unsafe(&(*list).UpGadget) });
        (&raw mut (*this).DownGadget)
            .write(unsafe { copy_constructed_unsafe(&(*list).DownGadget) });
        (&raw mut (*this).ScrollGadget)
            .write(unsafe { copy_constructed_unsafe(&(*list).ScrollGadget) });
        (&raw mut (*this).SelectedIndex).write((*list).SelectedIndex);
        (&raw mut (*this).CurrentTopIndex).write((*list).CurrentTopIndex);
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).UpGadget, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).DownGadget, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).ScrollGadget, _gadget)
        });
    }
}
impl ListClass {}
impl DestructibleUnsafe for ListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { ListClass::Remove_Scroll_Bar(this) });
    }
}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut text: *const libc::c_char) -> i32 {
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
}
impl ListClass {
    pub unsafe fn Current_Index(this: *const Self) -> i32 {
        return ((*this).SelectedIndex);
    }
}
impl ListClass {
    pub unsafe fn Current_Item(this: *const Self) -> *const libc::c_char {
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
}
impl ListClass {
    pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const libc::c_char {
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
}
impl ListClass {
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
}
impl ListClass {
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
}
impl ListClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        if ((*this).IsScrollActive != 0) {
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).ScrollGadget) });
        }
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl ListClass {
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
}
impl ListClass {
    pub unsafe fn Add(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add(&raw mut (*this).ScrollGadget, list) });
            (unsafe { LinkClass::Add(&raw mut (*this).DownGadget, list) });
            (unsafe { LinkClass::Add(&raw mut (*this).UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add(this, list) }));
    }
}
impl ListClass {
    pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Head(&raw mut (*this).ScrollGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut (*this).DownGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut (*this).UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add_Head(this, list) }));
    }
}
impl ListClass {
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Add_Tail(this, list) });
        if ((*this).IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Tail(&raw mut (*this).UpGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut (*this).DownGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut (*this).ScrollGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List(this) }));
    }
}
impl ListClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        if ((*this).IsScrollActive != 0) {
            (unsafe { GadgetClass::Remove(&raw mut (*this).ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut (*this).DownGadget) });
            (unsafe { GadgetClass::Remove(&raw mut (*this).UpGadget) });
        }
        return (unsafe { GadgetClass::Remove(this) });
    }
}
impl ListClass {
    pub unsafe fn Add_Scroll_Bar(this: *mut Self) -> i32 {
        if !((*this).IsScrollActive != 0) {
            (*this).IsScrollActive = (true as u32);
            (unsafe { ListClass::Flag_To_Redraw(this) });
            (*this).Width -= (*this).ScrollGadget.Width;
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*this);
                ControlClass::Make_Peer(&raw mut (*this).UpGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*this);
                ControlClass::Make_Peer(&raw mut (*this).DownGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*this);
                ControlClass::Make_Peer(&raw mut (*this).ScrollGadget, _gadget)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*this);
                LinkClass::Add(&raw mut (*this).UpGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*this);
                LinkClass::Add(&raw mut (*this).DownGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*this);
                LinkClass::Add(&raw mut (*this).ScrollGadget, _list)
            });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*this).ScrollGadget) });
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
}
impl ListClass {
    pub unsafe fn Remove_Scroll_Bar(this: *mut Self) -> i32 {
        if ((*this).IsScrollActive != 0) {
            (*this).IsScrollActive = (false as u32);
            (*this).Width += (*this).ScrollGadget.Width;
            (unsafe { GadgetClass::Remove(&raw mut (*this).ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut (*this).UpGadget) });
            (unsafe { GadgetClass::Remove(&raw mut (*this).DownGadget) });
            (unsafe { ListClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct DropListClass {
    pub IsDropped: u32,
    pub ListHeight: i32,
    pub DropButton: ShapeButtonClass,
    pub List: ListClass,
}
impl DropListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut libc::c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).IsDropped).write((false as u32));
        (&raw mut (*this).ListHeight).write(h);
        ShapeButtonClass::construct_2(&raw mut (*this).DropButton, 0_u32, down, ((x) + (w)), y);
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
            Fancy_Text_Print_10(
                c"".as_ptr(),
                0_u32,
                0_u32,
                std::ptr::null_mut(),
                0_u32,
                flags,
            )
        });
        (*this).Height = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_5)) + (1));
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).List, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).DropButton, _gadget)
        });
    }
}
impl DestructibleUnsafe for DropListClass {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).List);
    }
}
impl CopyConstructibleUnsafe for DropListClass {
    unsafe fn copy_constructor(this: *mut Self, list: *const DropListClass) {
        (&raw mut (*this).IsDropped).write((*list).IsDropped);
        (&raw mut (*this).ListHeight).write((*list).ListHeight);
        (&raw mut (*this).DropButton)
            .write(unsafe { copy_constructed_unsafe(&(*list).DropButton) });
        ConstructFromUnsafe::construct_from(&raw mut (*this).List, &(*list).List);
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).List, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).DropButton, _gadget)
        });
    }
}
impl DropListClass {}
impl DropListClass {
    unsafe fn Zap(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        (unsafe { LinkClass::Zap(&raw mut self.List) });
        (unsafe { LinkClass::Zap(&raw mut self.DropButton) });
        (unsafe { LinkClass::Zap((self as *mut DropListClass)) });
    }
}
impl DropListClass {
    unsafe fn Add(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add((self as *mut DropListClass), object) }));
    }
}
impl DropListClass {
    unsafe fn Add_Tail(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Tail(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add_Tail((self as *mut DropListClass), object) }));
    }
}
impl DropListClass {
    unsafe fn Add_Head(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Head(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add_Head((self as *mut DropListClass), object) }));
    }
}
impl DropListClass {
    unsafe fn Remove(&mut self) -> *mut DropListClass {
        if (self.IsDropped != 0) {
            (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        }
        (unsafe { GadgetClass::Remove(&raw mut self.DropButton) });
        return ((unsafe { GadgetClass::Remove((self as *mut DropListClass)) })
            as *mut DropListClass);
    }
}
impl DropListClass {
    unsafe fn Add_Item(&mut self, text: *const libc::c_char) -> i32 {
        (unsafe {
            let ___dest: *mut libc::c_char = self.String;
            let ___n: usize = (self.MaxLength as usize);
            strncpy_11(___dest, text, ___n)
        });
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass)) });
        return (unsafe { ListClass::Add_Item(&raw mut self.List, text) });
    }
}
impl DropListClass {
    unsafe fn Current_Item(&mut self) -> *const libc::c_char {
        return (unsafe { ListClass::Current_Item(&raw const self.List) });
    }
}
impl DropListClass {
    unsafe fn Current_Index(&mut self) -> i32 {
        return (unsafe { ListClass::Current_Index(&raw const self.List) });
    }
}
impl DropListClass {
    unsafe fn Set_Selected_Index_11(&mut self, index: i32) {
        if ((index) < (unsafe { ListClass::Count(&raw const self.List) })) {
            (unsafe { ListClass::Set_Selected_Index(&raw mut self.List, index) });
            (unsafe {
                let ___dest: *mut libc::c_char = self.String;
                let ___src: *const libc::c_char = (unsafe {
                    let _index: i32 = (unsafe { self.Current_Index() });
                    ListClass::Get_Item(&raw const self.List, _index)
                });
                strcpy_12(___dest, ___src)
            });
        } else {
            (*self.String.offset((0) as isize)) = ('\0' as libc::c_char);
        }
    }
}
impl DropListClass {
    unsafe fn Clear_Focus(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
    }
}
impl DropListClass {
    unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut KeyNumType, whom: *mut ControlClass) {
        if ((whom) == (&mut self.DropButton as *mut ShapeButtonClass)) {
            if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
                if (self.IsDropped != 0) {
                    (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
                    (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
                } else {
                    (unsafe { DropListClass::Expand((self as *mut DropListClass)) });
                }
            }
        }
        if ((whom) == (&mut self.List as *mut ListClass)) {
            (unsafe {
                let ___dest: *mut libc::c_char = self.String;
                let ___src: *const libc::c_char =
                    (unsafe { ListClass::Current_Item(&raw const self.List) });
                let ___n: usize = (self.MaxLength as usize);
                strncpy_11(___dest, ___src, ___n)
            });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass)) });
            (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
        }
    }
}
impl DropListClass {
    pub unsafe fn Expand(this: *mut Self) {
        if !((*this).IsDropped != 0) {
            (*this).List.X = (*this).X;
            (*this).List.Y = (((*this).Y) + ((9) * (2)));
            (*this).List.Width = (*this).Width;
            (*this).List.Height = (*this).ListHeight;
            (unsafe {
                let _list: *mut LinkClass = (unsafe { LinkClass::Head_Of_List(this) });
                ListClass::Add(&raw mut (*this).List, _list)
            });
            (unsafe { ListClass::Flag_To_Redraw(&raw mut (*this).List) });
            (*this).IsDropped = (true as u32);
        }
    }
}
impl DropListClass {
    pub unsafe fn Collapse(this: *mut Self) {
        if ((*this).IsDropped != 0) {
            (unsafe { ListClass::Remove(&raw mut (*this).List) });
            (*this).IsDropped = (false as u32);
        }
    }
}
impl CopyAssignableUnsafe for DropListClass {
    unsafe fn copy_assign(this: *mut Self, list: *const DropListClass) -> *mut DropListClass {
        if (((this).cast_const()) == (list)) {
            return &mut (*this);
        }
        this = (*list).clone();
        (*this).List = ((*list).List).clone();
        (*this).IsDropped = (*list).IsDropped;
        (*this).ListHeight = (*list).ListHeight;
        (*this).DropButton = ((*list).DropButton).clone();
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).List, _gadget)
        });
        (unsafe {
            let _gadget: *mut GadgetClass = &mut (*this);
            ControlClass::Make_Peer(&raw mut (*this).DropButton, _gadget)
        });
        return &mut (*this);
    }
}
impl DropListClass {
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        (unsafe { GadgetClass::Set_Position((self as *mut DropListClass), x, y) });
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
            GadgetClass::Set_Position(&raw mut self.DropButton, _x, y)
        });
    }
}
impl DropListClass {
    unsafe fn Set_Selected_Index_12(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            {
                let index: i32 = 0;
                'loop_: while ((index) < (unsafe { self.Count() })) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_13(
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
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct RemapControlType;
unsafe impl EditClass for DropListClass {
    unsafe fn Add(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add((self as *mut DropListClass), object) }));
    }
    unsafe fn Add_Tail(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Tail(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add_Tail((self as *mut DropListClass), object) }));
    }
    unsafe fn Add_Head(&mut self, object: *mut LinkClass) -> *mut DropListClass {
        (unsafe { LinkClass::Add_Head(&raw mut self.DropButton, object) });
        return &mut (*(unsafe { LinkClass::Add_Head((self as *mut DropListClass), object) }));
    }
    unsafe fn Remove(&mut self) -> *mut DropListClass {
        if (self.IsDropped != 0) {
            (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        }
        (unsafe { GadgetClass::Remove(&raw mut self.DropButton) });
        return ((unsafe { GadgetClass::Remove((self as *mut DropListClass)) })
            as *mut DropListClass);
    }
    unsafe fn Zap(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
        (unsafe { LinkClass::Zap(&raw mut self.List) });
        (unsafe { LinkClass::Zap(&raw mut self.DropButton) });
        (unsafe { LinkClass::Zap((self as *mut DropListClass)) });
    }
    unsafe fn Add_Item(&mut self, text: *const libc::c_char) -> i32 {
        (unsafe {
            let ___dest: *mut libc::c_char = self.String;
            let ___n: usize = (self.MaxLength as usize);
            strncpy_11(___dest, text, ___n)
        });
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass)) });
        return (unsafe { ListClass::Add_Item(&raw mut self.List, text) });
    }
    unsafe fn Current_Item(&mut self) -> *const libc::c_char {
        return (unsafe { ListClass::Current_Item(&raw const self.List) });
    }
    unsafe fn Current_Index(&mut self) -> i32 {
        return (unsafe { ListClass::Current_Index(&raw const self.List) });
    }
    unsafe fn Set_Selected_Index_11(&mut self, index: i32) {
        if ((index) < (unsafe { ListClass::Count(&raw const self.List) })) {
            (unsafe { ListClass::Set_Selected_Index(&raw mut self.List, index) });
            (unsafe {
                let ___dest: *mut libc::c_char = self.String;
                let ___src: *const libc::c_char = (unsafe {
                    let _index: i32 = (unsafe { self.Current_Index() });
                    ListClass::Get_Item(&raw const self.List, _index)
                });
                strcpy_12(___dest, ___src)
            });
        } else {
            (*self.String.offset((0) as isize)) = ('\0' as libc::c_char);
        }
    }
    unsafe fn Set_Selected_Index_12(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            {
                let index: i32 = 0;
                'loop_: while ((index) < (unsafe { self.Count() })) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_13(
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
    unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut KeyNumType, whom: *mut ControlClass) {
        if ((whom) == (&mut self.DropButton as *mut ShapeButtonClass)) {
            if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
                if (self.IsDropped != 0) {
                    (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
                    (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
                } else {
                    (unsafe { DropListClass::Expand((self as *mut DropListClass)) });
                }
            }
        }
        if ((whom) == (&mut self.List as *mut ListClass)) {
            (unsafe {
                let ___dest: *mut libc::c_char = self.String;
                let ___src: *const libc::c_char =
                    (unsafe { ListClass::Current_Item(&raw const self.List) });
                let ___n: usize = (self.MaxLength as usize);
                strncpy_11(___dest, ___src, ___n)
            });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut DropListClass)) });
            (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
        }
    }
    unsafe fn Clear_Focus(&mut self) {
        (unsafe { DropListClass::Collapse((self as *mut DropListClass)) });
    }
    unsafe fn Count(&self) -> i32 {
        return (unsafe { ListClass::Count(&raw const self.List) });
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        return (unsafe { ListClass::Get_Item(&raw const self.List, index) });
    }
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
        (unsafe { GadgetClass::Set_Position((self as *mut DropListClass), x, y) });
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
            GadgetClass::Set_Position(&raw mut self.DropButton, _x, y)
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
