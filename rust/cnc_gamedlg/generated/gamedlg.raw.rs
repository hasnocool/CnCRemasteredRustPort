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
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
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
pub struct SessionClass {
    pub Type: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct MouseClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct WWMessageBox {
    pub Caption: i32,
}
impl WWMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(0_i32);
        (*this).Caption = caption;
    }
}
impl DefaultConstructibleUnsafe for WWMessageBox {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            WWMessageBox::construct(this, 0);
        }
    }
}
impl Default for WWMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMessageBox = <WWMessageBox>::zero_init();
                WWMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
pub unsafe fn Bound_3(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((minval) >= (maxval)) {
        let mut temp: i32 = minval;
        minval = maxval;
        maxval = temp;
    }
    if ((original) < (minval)) {
        return (minval);
    }
    if ((original) > (maxval)) {
        return (maxval);
    }
    return (original);
}
pub unsafe fn Cardinal_To_Fixed_4(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_5(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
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
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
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
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
pub type anon_8 = u32;
pub const anon_8_MAX_SCROLL_SETTING: anon_8 = 7;
pub const anon_8_MAX_SPEED_SETTING: anon_8 = 7;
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
pub struct OptionsClass {
    pub GameSpeed: u32,
    pub ScrollRate: i32,
}
impl OptionsClass {
    pub unsafe fn Save_Settings(this: *mut Self) {
        (unsafe { CNC_Record_Save_Settings_9(((*this).GameSpeed as i32)) });
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Value: i32,
}
impl EventClass {
    pub unsafe fn construct(this: *mut Self, mut type_: EventClass_EventType, mut val: i32) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Value).write(0_i32);
        (*this).Type = type_;
        (*this).Value = val;
    }
}
impl EventClass {}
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
pub struct EventQueueClass {}
impl EventQueueClass {
    pub unsafe fn Add(this: *mut Self, event: *const EventClass) {
        (unsafe {
            let _type_: i32 = ((*event).Type as i32);
            let _value: i32 = (*event).Value;
            CNC_Record_Event_11(_type_, _value)
        });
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
pub struct VisualControlsClass {}
impl VisualControlsClass {
    pub unsafe fn Process(this: *mut Self) {
        (unsafe { CNC_Record_Visual_13() });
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
pub struct SoundControlsClass {}
impl SoundControlsClass {
    pub unsafe fn Process(this: *mut Self) {
        (unsafe { CNC_Record_Sound_14() });
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct CCMessageBox {
    pub Caption: i32,
}
impl CCMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(0_i32);
        (*this).Caption = caption;
    }
}
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CCMessageBox::construct(this, 0);
        }
    }
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = <CCMessageBox>::zero_init();
                CCMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
impl CCMessageBox {
    pub unsafe fn Process(this: *mut Self, mut msg: *const libc::c_char) {
        (unsafe { CNC_Record_MessageBox_15(msg) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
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
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*object).CNC_Kind as i32);
            let _list_id: i32 = ((*object).CNC_ID as i32);
            let _list_x: i32 = (*object).X;
            let _list_y: i32 = (*object).Y;
            let _list_w: i32 = (*object).Width;
            let _list_h: i32 = (*object).Height;
            CNC_Record_AddTail_19(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_20((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 =
                (unsafe { GadgetClass::Draw_Me(&raw mut (*gadget), (forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Record_DrawVisit_21(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_22() });
        (unsafe { CNC_Record_Input_23((key as i32)) });
        return (key);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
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
        (*this).CNC_Kind = 1_u32;
        (*this).CNC_ID = id;
    }
}
impl ControlClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
        (*this).CNC_Kind = 2_u32;
    }
}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_Toggle_24(1, (*this).CNC_ID) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_Toggle_24(0, (*this).CNC_ID) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {
    IsBlackBorder: u32,
    String: *const libc::c_char,
    PrintFlags: u16,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text_2(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe {
                Fancy_Text_Print_25(
                    0,
                    0_u32,
                    0_u32,
                    std::ptr::null_mut(),
                    0_u32,
                    (*this).PrintFlags,
                )
            });
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_26((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_17))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_18)))
                        + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        if (resize) && (!((*this).String).is_null()) {
            (unsafe {
                Fancy_Text_Print_25(
                    0,
                    0_u32,
                    0_u32,
                    std::ptr::null_mut(),
                    0_u32,
                    (*this).PrintFlags,
                )
            });
            (*this).Width = ((unsafe { String_Pixel_Width_26((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_17))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_18)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_27(text) }), resize)
            });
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
        value = (unsafe { Bound_3(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SliderClass {
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
    pub BelongToList: u32,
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
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (&raw mut (*this).BelongToList).write(0_u32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (*this).Thumb = 0;
        (*this).ThumbSize = 0;
        (*this).ThumbStart = 0;
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
        (*this).CNC_Kind = 5_u32;
    }
}
impl SliderClass {}
impl SliderClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(this, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            (unsafe {
                let _id: u32 = (*this).CNC_ID;
                let _cur: i32 = (*this).CurValue;
                let _max: i32 = (*this).MaxValue;
                let _thumb: i32 = (*this).Thumb;
                let _thumb_size: i32 = (*this).ThumbSize;
                let _thumb_start: i32 = (*this).ThumbStart;
                CNC_Record_Slider_28(1, _id, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
            });
            return ((true) as i32);
        }
        (unsafe {
            let _id: u32 = (*this).CNC_ID;
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_Slider_28(1, _id, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
        });
        return ((false) as i32);
    }
}
impl SliderClass {
    pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (if ((value) < ((*this).MaxValue)) {
            (value)
        } else {
            ((*this).MaxValue)
        });
        (*this).Thumb = (if (((*this).Thumb) > (1)) {
            ((*this).Thumb)
        } else {
            (1)
        });
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (unsafe {
            let _id: u32 = (*this).CNC_ID;
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_Slider_28(2, _id, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
        });
    }
}
impl SliderClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (if ((value) < (((*this).MaxValue) - ((*this).Thumb))) {
            (value)
        } else {
            (((*this).MaxValue) - ((*this).Thumb))
        });
        if ((unsafe { GaugeClass::Set_Value(this, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            (unsafe {
                let _id: u32 = (*this).CNC_ID;
                let _cur: i32 = (*this).CurValue;
                let _max: i32 = (*this).MaxValue;
                let _thumb: i32 = (*this).Thumb;
                let _thumb_size: i32 = (*this).ThumbSize;
                let _thumb_start: i32 = (*this).ThumbStart;
                CNC_Record_Slider_28(3, _id, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
            });
            return ((true) as i32);
        }
        (unsafe {
            let _id: u32 = (*this).CNC_ID;
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_Slider_28(3, _id, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
        });
        return ((false) as i32);
    }
}
impl SliderClass {
    pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = ((unsafe {
            Fixed_To_Cardinal_5(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).Thumb as u32);
                    Cardinal_To_Fixed_4(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbSize = (if ((size) > (4)) { (size) } else { (4) });
        let mut start: i32 = ((unsafe {
            Fixed_To_Cardinal_5(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).CurValue as u32);
                    Cardinal_To_Fixed_4(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbStart = (if ((start) < ((length) - ((*this).ThumbSize))) {
            (start)
        } else {
            ((length) - ((*this).ThumbSize))
        });
    }
}
impl SliderClass {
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameControlsClass {}
impl DefaultConstructibleUnsafe for GameControlsClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GameControlsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameControlsClass = <GameControlsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl GameControlsClass {
    pub unsafe fn Process(this: *mut Self) {
        let mut d_dialog_w: i32 = ((232) * (1));
        let mut d_dialog_h: i32 = ((141) * (1));
        let mut d_dialog_x: i32 = (((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6)),
            )
        }) - (d_dialog_w))
            / (2));
        let mut d_dialog_y: i32 = (((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6)),
            )
        }) - (d_dialog_h))
            / (2));
        let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
        let mut d_top_margin: i32 = ((25) * (1));
        let mut d_txt6_h: i32 = (((6) * (1)) + (1));
        let mut d_margin1: i32 = ((5) * (1));
        let mut d_margin2: i32 = ((2) * (1));
        let mut d_speed_w: i32 = ((d_dialog_w) - ((34) * (1)));
        let mut d_speed_h: i32 = ((6) * (1));
        let mut d_speed_x: i32 = ((d_dialog_x) + ((17) * (1)));
        let mut d_speed_y: i32 = ((((d_dialog_y) + (d_top_margin)) + (d_margin1)) + (d_txt6_h));
        let mut d_scroll_w: i32 = ((d_dialog_w) - ((34) * (1)));
        let mut d_scroll_h: i32 = ((6) * (1));
        let mut d_scroll_x: i32 = ((d_dialog_x) + ((17) * (1)));
        let mut d_scroll_y: i32 =
            (((((d_speed_y) + (d_speed_h)) + (d_txt6_h)) + ((d_margin1) * (2))) + (d_txt6_h));
        let mut d_visual_w: i32 = ((d_dialog_w) - ((40) * (1)));
        let mut d_visual_h: i32 = ((9) * (1));
        let mut d_visual_x: i32 = ((d_dialog_x) + ((20) * (1)));
        let mut d_visual_y: i32 =
            ((((d_scroll_y) + (d_scroll_h)) + (d_txt6_h)) + ((d_margin1) * (2)));
        let mut d_sound_w: i32 = ((d_dialog_w) - ((40) * (1)));
        let mut d_sound_h: i32 = ((9) * (1));
        let mut d_sound_x: i32 = ((d_dialog_x) + ((20) * (1)));
        let mut d_sound_y: i32 = (((d_visual_y) + (d_visual_h)) + (d_margin1));
        let mut d_ok_w: i32 = ((20) * (1));
        let mut d_ok_h: i32 = ((9) * (1));
        let mut d_ok_x: i32 = ((d_dialog_cx) - ((d_ok_w) / (2)));
        let mut d_ok_y: i32 =
            (((((d_dialog_y) + (d_dialog_h)) - (d_ok_h)) - (d_margin1)) - ((4) * (1)));
        let mut input: i32 = 0_i32;
        let mut gamespeed: i32 =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).GameSpeed as i32);
        let mut scrollrate: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).ScrollRate;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0;
        let mut buttons: [*mut TextButtonClass; 5] = [std::ptr::null_mut(); 5];
        let mut style: u16 = 0_u16;
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            gspeed_btn,
            SliderClass(
                (anon_29_BUTTON_SPEED as u32),
                d_speed_x,
                d_speed_y,
                d_speed_w,
                d_speed_h,
                (true as i32)
            )
        );
        object_unsafe!(
            scrate_btn,
            SliderClass(
                (anon_29_BUTTON_SCROLLRATE as u32),
                d_scroll_x,
                d_scroll_y,
                d_scroll_w,
                d_scroll_h,
                (true as i32)
            )
        );
        object_unsafe!(
            visual_btn,
            TextButtonClass(
                (anon_29_BUTTON_VISUAL as u32),
                62,
                ((((256) | (6)) | (16)) as u16),
                d_visual_x,
                d_visual_y,
                d_visual_w,
                d_visual_h,
                (false as i32)
            )
        );
        object_unsafe!(
            sound_btn,
            TextButtonClass(
                (anon_29_BUTTON_SOUND as u32),
                60,
                ((((256) | (6)) | (16)) as u16),
                d_sound_x,
                d_sound_y,
                d_sound_w,
                d_sound_h,
                (false as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass(
                (anon_29_BUTTON_OK as u32),
                182,
                ((((256) | (6)) | (16)) as u16),
                d_ok_x,
                d_ok_y,
                -1_i32,
                -1_i32,
                (false as i32)
            )
        );
        okbtn.X = (((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6)),
            )
        }) - (okbtn.Width))
            / (2));
        (unsafe {
            Set_Logic_Page_30(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6)))
        });
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut gspeed_btn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut scrate_btn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut visual_btn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut sound_btn, &mut (*commands)) });
        (unsafe {
            SliderClass::Set_Maximum(&raw mut gspeed_btn, (anon_8_MAX_SPEED_SETTING as i32))
        });
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut gspeed_btn, 1) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut gspeed_btn,
                (((anon_8_MAX_SPEED_SETTING as i32) - (1)) - (gamespeed)),
            )
        });
        (unsafe {
            SliderClass::Set_Maximum(&raw mut scrate_btn, (anon_8_MAX_SCROLL_SETTING as i32))
        });
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut scrate_btn, 1) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut scrate_btn,
                (((anon_8_MAX_SCROLL_SETTING as i32) - (1)) - (scrollrate)),
            )
        });
        buttons[(0) as usize] = std::ptr::null_mut();
        buttons[(1) as usize] = std::ptr::null_mut();
        buttons[(2) as usize] = (&mut visual_btn as *mut TextButtonClass);
        buttons[(3) as usize] = (&mut sound_btn as *mut TextButtonClass);
        buttons[(4) as usize] = (&mut okbtn as *mut TextButtonClass);
        let mut process: bool = true;
        let mut display: bool = true;
        let mut refresh: bool = true;
        'loop_: while process {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_1)).Type) == (0))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_1)).Type) == (5))
            {
                (unsafe { Call_Back_31() });
            } else {
                if ((unsafe { Main_Loop_32() }) != 0) {
                    process = false;
                }
            }
            if display {
                (unsafe { Hide_Mouse_33() });
                (unsafe {
                    MouseClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                        true,
                    )
                });
                (unsafe {
                    MouseClass::Render(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                    )
                });
                (unsafe { Dialog_Box_34(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_35(59, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe { Show_Mouse_36() });
                display = false;
                refresh = true;
            }
            if refresh {
                (unsafe { Hide_Mouse_33() });
                style = (((6) | (16)) as u16);
                if ((curbutton) == ((anon_29_BUTTON_SPEED as i32) - (anon_29_BUTTON_FIRST as i32)))
                {
                    style = (((style as i32) | (8192)) as u16);
                }
                (unsafe {
                    Fancy_Text_Print_25(
                        77,
                        (d_speed_x as u32),
                        (((d_speed_y) - (d_txt6_h)) as u32),
                        scheme,
                        0_u32,
                        style,
                    )
                });
                (unsafe {
                    Fancy_Text_Print_25(
                        230,
                        (d_speed_x as u32),
                        ((((d_speed_y) + (d_speed_h)) + ((1) * (1))) as u32),
                        scheme,
                        0_u32,
                        (((6) | (16)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_25(
                        229,
                        (((d_speed_x) + (d_speed_w)) as u32),
                        ((((d_speed_y) + (d_speed_h)) + ((1) * (1))) as u32),
                        scheme,
                        0_u32,
                        ((((6) | (16)) | (512)) as u16),
                    )
                });
                style = (((6) | (16)) as u16);
                if ((curbutton)
                    == ((anon_29_BUTTON_SCROLLRATE as i32) - (anon_29_BUTTON_FIRST as i32)))
                {
                    style = (((style as i32) | (8192)) as u16);
                }
                (unsafe {
                    Fancy_Text_Print_25(
                        78,
                        (d_scroll_x as u32),
                        (((d_scroll_y) - (d_txt6_h)) as u32),
                        scheme,
                        0_u32,
                        style,
                    )
                });
                (unsafe {
                    Fancy_Text_Print_25(
                        230,
                        (d_scroll_x as u32),
                        ((((d_scroll_y) + (d_scroll_h)) + ((1) * (1))) as u32),
                        scheme,
                        0_u32,
                        (((6) | (16)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_25(
                        229,
                        (((d_scroll_x) + (d_scroll_w)) as u32),
                        ((((d_scroll_y) + (d_scroll_h)) + ((1) * (1))) as u32),
                        scheme,
                        0_u32,
                        ((((6) | (16)) | (512)) as u16),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
                (unsafe { Show_Mouse_36() });
                refresh = false;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_29_BUTTON_SPEED as i32) | (32768)) => {
                        curbutton = ((anon_29_BUTTON_SPEED as i32) - (anon_29_BUTTON_FIRST as i32));
                        refresh = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_29_BUTTON_SCROLLRATE as i32) | (32768)) => {
                        curbutton =
                            ((anon_29_BUTTON_SCROLLRATE as i32) - (anon_29_BUTTON_FIRST as i32));
                        refresh = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_29_BUTTON_VISUAL as i32) | (32768)) => {
                        selection = (anon_29_BUTTON_VISUAL as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_29_BUTTON_SOUND as i32) | (32768)) => {
                        selection = (anon_29_BUTTON_SOUND as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_29_BUTTON_OK as i32) | (32768)) => {
                        selection = (anon_29_BUTTON_OK as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4123) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (4133) => {
                        if ((curbutton)
                            == ((anon_29_BUTTON_SPEED as i32) - (anon_29_BUTTON_FIRST as i32)))
                        {
                            (unsafe { SliderClass::Bump(&raw mut gspeed_btn, 1) });
                        } else if ((curbutton)
                            == ((anon_29_BUTTON_SCROLLRATE as i32) - (anon_29_BUTTON_FIRST as i32)))
                        {
                            (unsafe { SliderClass::Bump(&raw mut scrate_btn, 1) });
                        }
                        break 'switch;
                    }
                    __v if __v == (4135) => {
                        if ((curbutton)
                            == ((anon_29_BUTTON_SPEED as i32) - (anon_29_BUTTON_FIRST as i32)))
                        {
                            (unsafe { SliderClass::Bump(&raw mut gspeed_btn, 0) });
                        } else if ((curbutton)
                            == ((anon_29_BUTTON_SCROLLRATE as i32) - (anon_29_BUTTON_FIRST as i32)))
                        {
                            (unsafe { SliderClass::Bump(&raw mut scrate_btn, 0) });
                        }
                        break 'switch;
                    }
                    __v if __v == (4134) => {
                        if !(buttons[(curbutton) as usize]).is_null() {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        curbutton.postfix_dec();
                        if ((curbutton) < (0)) {
                            curbutton = (((anon_29_BUTTON_COUNT as i32)
                                - (anon_29_BUTTON_FIRST as i32))
                                - (1));
                        }
                        if !(buttons[(curbutton) as usize]).is_null() {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        refresh = true;
                        break 'switch;
                    }
                    __v if __v == (4136) => {
                        if !(buttons[(curbutton) as usize]).is_null() {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        curbutton.postfix_inc();
                        if ((curbutton)
                            > (((anon_29_BUTTON_COUNT as i32) - (anon_29_BUTTON_FIRST as i32))
                                - (1)))
                        {
                            curbutton = 0;
                        }
                        if !(buttons[(curbutton) as usize]).is_null() {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        refresh = true;
                        break 'switch;
                    }
                    __v if __v == (4109) => {
                        selection = ((curbutton) + (anon_29_BUTTON_FIRST as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                if ((gamespeed)
                    != (((anon_8_MAX_SPEED_SETTING as i32) - (1))
                        - (unsafe { GaugeClass::Get_Value(&raw const gspeed_btn) })))
                {
                    gamespeed = (((anon_8_MAX_SPEED_SETTING as i32) - (1))
                        - (unsafe { GaugeClass::Get_Value(&raw const gspeed_btn) }));
                    (unsafe {
                        let mut _event: EventClass = <EventClass>::zero_init();
                        EventClass::construct(
                            &raw mut _event,
                            EventClass_EventType_GAMESPEED,
                            gamespeed,
                        );
                        EventQueueClass::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_12)),
                            &mut _event,
                        )
                    });
                }
                if ((scrollrate)
                    != (((anon_8_MAX_SCROLL_SETTING as i32) - (1))
                        - (unsafe { GaugeClass::Get_Value(&raw const scrate_btn) })))
                {
                    scrollrate = (((anon_8_MAX_SCROLL_SETTING as i32) - (1))
                        - (unsafe { GaugeClass::Get_Value(&raw const scrate_btn) }));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).ScrollRate =
                        scrollrate;
                }
                process = false;
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_1)).Type) == (0)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).GameSpeed =
                        (gamespeed as u32);
                    (unsafe {
                        OptionsClass::Save_Settings(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)),
                        )
                    });
                } else {
                    let mut old: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10))
                        .GameSpeed as i32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).GameSpeed =
                        (gamespeed as u32);
                    (unsafe {
                        OptionsClass::Save_Settings(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_10)).GameSpeed =
                        (old as u32);
                }
                'switch: {
                    match { selection } {
                        __v if __v == ((anon_29_BUTTON_VISUAL) as i32) => {
                            (unsafe {
                                VisualControlsClass::Process(&mut <VisualControlsClass>::default())
                            });
                            process = true;
                            display = true;
                            refresh = true;
                            break 'switch;
                        }
                        __v if __v == ((anon_29_BUTTON_SOUND) as i32) => {
                            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundType_16))
                                != 0)
                            {
                                {
                                    let mut __tmp_0: WWMessageBox = <WWMessageBox>::zero_init();
                                    (unsafe {
                                        WWMessageBox::Process(
                                            &mut (*{
                                                WWMessageBox::construct(&raw mut __tmp_0, 0);
                                                &mut __tmp_0
                                            }),
                                            (unsafe { Text_String_27(690) }),
                                        )
                                    })
                                };
                                process = true;
                                display = true;
                                refresh = true;
                            } else {
                                (unsafe {
                                    SoundControlsClass::Process(&mut <SoundControlsClass>::default())
                                });
                                process = true;
                                display = true;
                                refresh = true;
                            }
                            break 'switch;
                        }
                        __v if __v == ((anon_29_BUTTON_OK) as i32) => {
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
    }
}
pub type anon_29 = u32;
pub const anon_29_BUTTON_SPEED: anon_29 = 100;
pub const anon_29_BUTTON_SCROLLRATE: anon_29 = 101;
pub const anon_29_BUTTON_VISUAL: anon_29 = 102;
pub const anon_29_BUTTON_SOUND: anon_29 = 103;
pub const anon_29_BUTTON_OK: anon_29 = 104;
pub const anon_29_BUTTON_COUNT: anon_29 = 105;
pub const anon_29_BUTTON_FIRST: anon_29 = 100;
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("MouseClass::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
