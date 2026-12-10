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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
    pub PrintText: [libc::c_char; 128],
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
                PrintText: [(0 as libc::c_char); 128],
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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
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
impl Default for LinkClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LinkClass = <LinkClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl LinkClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
}
impl LinkClass {
    pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
    }
}
impl LinkClass {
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
}
impl LinkClass {
    pub unsafe fn Head_Of_List_6(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Head_Of_List_5(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
}
impl LinkClass {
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
}
impl LinkClass {
    pub unsafe fn Tail_Of_List_8(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Tail_Of_List_7(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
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
        return &mut (*(unsafe { LinkClass::Head_Of_List_6(this) }));
    }
}
impl LinkClass {
    pub unsafe fn Add_Head(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Head_Of_List_6(&raw mut (*list)) });
        (*ptr).Prev = this;
        (*this).Next = ptr;
        (*this).Prev = std::ptr::null_mut();
        return &mut (*this);
    }
}
impl LinkClass {
    pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List_8(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List_6(this) }));
    }
}
impl LinkClass {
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
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MoveConstructibleUnsafe, Default,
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
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8));
    }
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8)) = scheme;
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
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Action(this: *mut Self, mut flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            (*this).IsToRepaint = (true as u32);
            (unsafe { GadgetClass::Sticky_Process(this, flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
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
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
}
impl GadgetClass {
    pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_1_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_11)) = this;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_11)) == (this))
            && (((flags) & (anon_1_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_11)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = x;
        (*this).Y = y;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Next((this).cast_const()) }) as *mut GadgetClass);
    }
}
impl GadgetClass {
    pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Prev((this).cast_const()) }) as *mut GadgetClass);
    }
}
impl GadgetClass {
    pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        (unsafe { GadgetClass::Clear_Focus(this) });
        return ((unsafe { LinkClass::Remove(this) }) as *mut GadgetClass);
    }
}
impl GadgetClass {
    pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10))),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10))),
                )
            });
        }
        (*this).Flags |= (anon_1_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = this;
    }
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) == (this)) {
            (*this).Flags &= (!(anon_1_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return ((this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)));
    }
}
impl GadgetClass {
    pub unsafe fn Peer_To_Peer(
        this: *mut Self,
        mut _a0: u32,
        _a1: *mut KeyNumType,
        _a2: *mut ControlClass,
    ) {
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MoveConstructibleUnsafe, Default,
)]
pub struct ControlClass {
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
        return (unsafe { GadgetClass::Action(this, flags, key) });
    }
}
impl ControlClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if !((*this).Peer).is_null() {
            (unsafe { GadgetClass::Draw_Me(&raw mut (*(*this).Peer), (false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(this, forced) });
    }
}
impl ControlClass {
    pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).Peer = (gadget);
    }
}
impl ControlClass {
    pub unsafe fn Get_ID(this: *const Self) -> u32 {
        return ((*this).ID);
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
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct ShapeButtonClass {
    pub ShapeData: *const ::libc::c_void,
    pub ReflectButtonState: u32,
}
impl ShapeButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const ::libc::c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (unsafe { ShapeButtonClass::Set_Shape(this, shape) });
    }
}
impl ShapeButtonClass {}
impl ShapeButtonClass {
    pub unsafe fn Set_Shape(this: *mut Self, mut data: *const ::libc::c_void) {
        (*this).ShapeData = data;
        if !((*this).ShapeData).is_null() {
            (*this).Width = ((unsafe { Get_Build_Frame_Width_12((*this).ShapeData) }) as i32);
            (*this).Height = ((unsafe { Get_Build_Frame_Height_13((*this).ShapeData) }) as i32);
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct GaugeClass {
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
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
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
        value = (unsafe { Bound_14(value, 0, (*this).MaxValue) });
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
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
    pub unsafe fn Thumb_Pixels(this: *mut Self) -> i32 {
        return ((*this).ThumbSize);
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
        (*this).Thumb = (unsafe { min_6(value, (*this).MaxValue) });
        (*this).Thumb = (unsafe { max_7((*this).Thumb, 1) });
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
}
impl SliderClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { min_6(value, (((*this).MaxValue) - ((*this).Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(this, value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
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
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, MoveConstructibleUnsafe,
)]
pub struct ListClass {
    TextFlags: u16,
    Tabs: *const i32,
    List: DynamicVectorClass_const_char_ptr_,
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
        (*this).LineHeight = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
            as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_5)))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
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
impl ListClass {
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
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
}
impl DestructibleUnsafe for ListClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove_Scroll_Bar() });
    }
}
impl ListClass {
    unsafe fn Add_Item_4(&mut self, text: *const libc::c_char) -> i32 {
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
}
impl ListClass {
    unsafe fn Add_Item_5(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_4((unsafe { Text_String_16(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Remove_Item_17(&mut self, index: i32) {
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
}
impl ListClass {
    unsafe fn Remove_Item_16(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_17(_index)
            });
        }
    }
}
impl ListClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { ControlClass::Action((self as *mut ListClass), flags, key) });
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
                let index: i32 = ((unsafe { Get_Mouse_Y_21() }) - ((self.Y) + (1)));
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
        return (unsafe { ControlClass::Action((self as *mut ListClass), flags, key) });
    }
}
impl ListClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me((self as *mut ListClass), forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                    let index: i32 = 0;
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_19() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl ListClass {
    unsafe fn Bump(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
}
impl ListClass {
    unsafe fn Step(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
}
impl ListClass {
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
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
    unsafe fn Current_Index(&self) -> i32 {
        return (self.SelectedIndex);
    }
}
impl ListClass {
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (&mut self.UpGadget as *mut ShapeButtonClass)) {
                (unsafe { self.Step((true as i32)) });
            }
            if ((whom) == (&mut self.DownGadget as *mut ShapeButtonClass)) {
                (unsafe { self.Step((false as i32)) });
            }
        }
        if ((whom) == (&mut self.ScrollGadget as *mut SliderClass)) {
            (unsafe {
                let _index: i32 = (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                self.Set_View_Index(_index)
            });
        }
    }
}
impl ListClass {
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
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
}
impl ListClass {
    unsafe fn Add_Scroll_Bar(&mut self) -> i32 {
        if !(self.IsScrollActive != 0) {
            self.IsScrollActive = (true as u32);
            (unsafe { self.Flag_To_Redraw() });
            self.Width -= self.ScrollGadget.Width;
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.UpGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.DownGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.ScrollGadget, _gadget)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.UpGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.DownGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.ScrollGadget, _list)
            });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget) });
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
}
impl ListClass {
    unsafe fn Remove_Scroll_Bar(&mut self) -> i32 {
        if (self.IsScrollActive != 0) {
            self.IsScrollActive = (false as u32);
            self.Width += self.ScrollGadget.Width;
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget) });
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl ListClass {
    unsafe fn Set_Tabs(&mut self, tabs: *const i32) {
        self.Tabs = tabs;
    }
}
impl ListClass {
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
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
            let _text: *const libc::c_char = (*(unsafe {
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
}
impl ListClass {
    unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add(&raw mut self.ScrollGadget, list) });
            (unsafe { LinkClass::Add(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add(&raw mut self.UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add((self as *mut ListClass), list) }));
    }
}
impl ListClass {
    unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Head(&raw mut self.ScrollGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add_Head((self as *mut ListClass), list) }));
    }
}
impl ListClass {
    unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Add_Tail((self as *mut ListClass), list) });
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Tail(&raw mut self.UpGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.ScrollGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List_6((self as *mut ListClass)) }));
    }
}
impl ListClass {
    unsafe fn Remove(&mut self) -> *mut GadgetClass {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget) });
        }
        return (unsafe { GadgetClass::Remove((self as *mut ListClass)) });
    }
}
impl ListClass {
    unsafe fn Set_Selected_Index_19(&mut self, index: i32) {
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
        (unsafe { self.Set_Selected_Index_19(((old) + (step))) });
        return (old);
    }
}
impl ListClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget) });
        }
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut ListClass)) });
    }
}
impl ListClass {
    unsafe fn Set_Selected_Index_20(&mut self, text: *const libc::c_char) {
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
}
pub static mut Record_23: std::cell::LazyCell<CNC_List_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_List_Record>::default() });
pub static mut ThePage_24: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut TheScheme_25: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub static mut TheMouseY_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut TheFrameWidth_27: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 12_u16 });
pub static mut TheFrameHeight_28: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 9_u16 });
pub static mut TheTextStringBuf_29: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 128] });
pub static mut FontHeight_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (10 as libc::c_char) });
pub static mut FontYSpacing_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut SeenBuff_3: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_2: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ThePage_24))
            as *mut GraphicViewPortClass)
    });
pub static mut ColorScheme_8: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LastList_9: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Focused_10: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut StuckOn_11: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_List_Mouse_Y_Set_30(mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheMouseY_26)) = y;
}
pub unsafe fn CNC_List_Font_Set_31(mut height: i32, mut spacing: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) = (height as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_5)) = spacing;
}
pub unsafe fn CNC_List_Frame_Set_32(mut width: u16, mut height: u16) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheFrameWidth_27)) = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheFrameHeight_28)) = height;
}
pub unsafe fn CNC_List_Scheme_Set_33(mut shadow: u8) {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TheScheme_25))
            as *mut RemapControlType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RemapControlType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TheScheme_25))
            as *mut RemapControlType) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheScheme_25)).Shadow = shadow;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TheScheme_25))
            as *mut RemapControlType);
}
pub unsafe fn CNC_List_LogicSeen_Set_34(mut seen: i32) {
    if (seen != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) =
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                as *mut GraphicViewPortClass);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) =
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ThePage_24))
                as *mut GraphicViewPortClass);
    }
}
pub unsafe fn Get_Mouse_Y_21() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TheMouseY_26));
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
pub unsafe fn Text_String_16(mut string: i32) -> *const libc::c_char {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .TextStringCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).LastTextStringArg = string;
    {
        let mut digits: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        let mut nd: i32 = 0;
        let mut v: i32 = if ((string) < (0)) { -string } else { string };
        let mut prefix: *const libc::c_char = c"item".as_ptr();
        let mut pos: i32 = 0;
        'loop_: while ((*prefix) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheTextStringBuf_29))
                [(pos.postfix_inc()) as usize] = (*prefix.postfix_inc());
        }
        if ((string) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheTextStringBuf_29))
                [(pos.postfix_inc()) as usize] = ('-' as libc::c_char);
        }
        let mut __do_while = true;
        'loop_: while __do_while || (v != 0) {
            __do_while = false;
            digits[(nd.postfix_inc()) as usize] =
                (((('0' as libc::c_char) as i32) + ((v) % (10))) as libc::c_char);
            v /= 10;
        }
        'loop_: while ((nd) > (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheTextStringBuf_29))
                [(pos.postfix_inc()) as usize] = digits[(*nd.prefix_dec()) as usize];
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheTextStringBuf_29))[(pos) as usize] =
            (0 as libc::c_char);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheTextStringBuf_29)).as_mut_ptr())
        .cast_const();
}
pub unsafe fn Get_Build_Frame_Width_12(mut _a0: *const ::libc::c_void) -> u16 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .FrameWidthCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TheFrameWidth_27));
}
pub unsafe fn Get_Build_Frame_Height_13(mut _a0: *const ::libc::c_void) -> u16 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .FrameHeightCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TheFrameHeight_28));
}
pub unsafe fn stricmp_20(mut first: *const libc::c_char, mut second: *const libc::c_char) -> i32 {
    if (!(!(first).is_null())) || (!(!(second).is_null())) {
        return if ((first) == (second)) { 0 } else { 1 };
    }
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (((*first) as u8) as i32);
        let mut b: i32 = (((*second) as u8) as i32);
        if ((a) >= (('A' as libc::c_char) as i32)) && ((a) <= (('Z' as libc::c_char) as i32)) {
            a += 32;
        }
        if ((b) >= (('A' as libc::c_char) as i32)) && ((b) <= (('Z' as libc::c_char) as i32)) {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
            .FillCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).FillX0 = sx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).FillY0 = sy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).FillX1 = dx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).FillY1 = dy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).FillColor = (color as i32);
    }
}
pub unsafe fn Conquer_Clip_Text_Print_22(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .PrintCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintX = (x as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintY = (y as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintForeIsScheme =
        if ((fore) == (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8))) {
            1
        } else {
            0
        };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintForeShadow =
        (if !(fore).is_null() {
            ((*fore).Shadow as i32)
        } else {
            0
        } as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintFlag = flag;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).PrintTabsIsNull =
        if !(tabs).is_null() { 0 } else { 1 };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
            .PrintText
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 128]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
            .PrintText
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    if !(text).is_null() {
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
                    .PrintText
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
            strncpy_35(___dest, text, ___n)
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxH = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxStyle = (style as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).DrawBoxFilled = filled;
}
pub unsafe fn Conditional_Hide_Mouse_17(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .HideCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).HideX0 = x1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).HideY0 = y1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).HideX1 = x2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23)).HideY1 = y2;
}
pub unsafe fn Conditional_Show_Mouse_19() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn CNC_List_Record_Get_36() -> *const CNC_List_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
        as *mut CNC_List_Record)
        .cast_const();
}
pub unsafe fn CNC_List_Record_Reset_37() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
            as *mut CNC_List_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_List_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_23))
            as *mut CNC_List_Record) as *mut ::libc::c_void)
    };
}
unsafe impl ControlClass for ListClass {
    unsafe fn Add_Item_4(&mut self, text: *const libc::c_char) -> i32 {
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
    unsafe fn Add_Item_5(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_4((unsafe { Text_String_16(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Add_Scroll_Bar(&mut self) -> i32 {
        if !(self.IsScrollActive != 0) {
            self.IsScrollActive = (true as u32);
            (unsafe { self.Flag_To_Redraw() });
            self.Width -= self.ScrollGadget.Width;
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.UpGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.DownGadget, _gadget)
            });
            (unsafe {
                let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));
                ControlClass::Make_Peer(&raw mut self.ScrollGadget, _gadget)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.UpGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.DownGadget, _list)
            });
            (unsafe {
                let _list: *mut LinkClass = &mut (*(self as *mut ListClass));
                LinkClass::Add(&raw mut self.ScrollGadget, _list)
            });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget) });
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
    unsafe fn Bump(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
    unsafe fn Count(&self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) });
    }
    unsafe fn Current_Index(&self) -> i32 {
        return (self.SelectedIndex);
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
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { GadgetClass::Draw_Me((self as *mut ListClass), forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                    let index: i32 = 0;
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_19() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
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
    unsafe fn Step_Selected_Index(&mut self, step: i32) -> i32 {
        let old: i32 = self.SelectedIndex;
        (unsafe { self.Set_Selected_Index_19(((old) + (step))) });
        return (old);
    }
    unsafe fn Flag_To_Redraw(&mut self) {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget) });
        }
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut ListClass)) });
    }
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (&mut self.UpGadget as *mut ShapeButtonClass)) {
                (unsafe { self.Step((true as i32)) });
            }
            if ((whom) == (&mut self.DownGadget as *mut ShapeButtonClass)) {
                (unsafe { self.Step((false as i32)) });
            }
        }
        if ((whom) == (&mut self.ScrollGadget as *mut SliderClass)) {
            (unsafe {
                let _index: i32 = (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                self.Set_View_Index(_index)
            });
        }
    }
    unsafe fn Remove_Item_16(&mut self, text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe {
                let _index: i32 =
                    (unsafe { DynamicVectorClass_const_char_ptr_::ID(&raw mut self.List, &text) });
                self.Remove_Item_17(_index)
            });
        }
    }
    unsafe fn Remove_Item_17(&mut self, index: i32) {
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
    unsafe fn Remove_Scroll_Bar(&mut self) -> i32 {
        if (self.IsScrollActive != 0) {
            self.IsScrollActive = (false as u32);
            self.Width += self.ScrollGadget.Width;
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget) });
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Selected_Index_19(&mut self, index: i32) {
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
    unsafe fn Set_Selected_Index_20(&mut self, text: *const libc::c_char) {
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
    unsafe fn Set_Tabs(&mut self, tabs: *const i32) {
        self.Tabs = tabs;
    }
    unsafe fn Set_View_Index(&mut self, index: i32) -> i32 {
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
    unsafe fn Step(&mut self, up: i32) {
        if (self.IsScrollActive != 0) {
            if ((unsafe { SliderClass::Step(&raw mut self.ScrollGadget, up) }) != 0) {
                self.CurrentTopIndex =
                    (unsafe { GaugeClass::Get_Value(&raw const self.ScrollGadget) });
                (unsafe { self.Flag_To_Redraw() });
            }
        }
    }
    unsafe fn Set_Position(&mut self, x: i32, y: i32) {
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
    unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add(&raw mut self.ScrollGadget, list) });
            (unsafe { LinkClass::Add(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add(&raw mut self.UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add((self as *mut ListClass), list) }));
    }
    unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        (unsafe { LinkClass::Add_Tail((self as *mut ListClass), list) });
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Tail(&raw mut self.UpGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add_Tail(&raw mut self.ScrollGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Head_Of_List_6((self as *mut ListClass)) }));
    }
    unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        if (self.IsScrollActive != 0) {
            (unsafe { LinkClass::Add_Head(&raw mut self.ScrollGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.DownGadget, list) });
            (unsafe { LinkClass::Add_Head(&raw mut self.UpGadget, list) });
        }
        return &mut (*(unsafe { LinkClass::Add_Head((self as *mut ListClass), list) }));
    }
    unsafe fn Remove(&mut self) -> *mut GadgetClass {
        if (self.IsScrollActive != 0) {
            (unsafe { GadgetClass::Remove(&raw mut self.ScrollGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.DownGadget) });
            (unsafe { GadgetClass::Remove(&raw mut self.UpGadget) });
        }
        return (unsafe { GadgetClass::Remove((self as *mut ListClass)) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_1_LEFTRELEASE as u32)) != 0) {
            (*key) = KeyNumType_KN_NONE;
            flags &= ((!(anon_1_LEFTRELEASE as i32)) as u32);
            (unsafe { ControlClass::Action((self as *mut ListClass), flags, key) });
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
                let index: i32 = ((unsafe { Get_Mouse_Y_21() }) - ((self.Y) + (1)));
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
        return (unsafe { ControlClass::Action((self as *mut ListClass), flags, key) });
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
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
            let _text: *const libc::c_char = (*(unsafe {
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
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_23);
    std::cell::LazyCell::force(&*&raw const ThePage_24);
    std::cell::LazyCell::force(&*&raw const TheScheme_25);
    std::cell::LazyCell::force(&*&raw const TheMouseY_26);
    std::cell::LazyCell::force(&*&raw const TheFrameWidth_27);
    std::cell::LazyCell::force(&*&raw const TheFrameHeight_28);
    std::cell::LazyCell::force(&*&raw const TheTextStringBuf_29);
    std::cell::LazyCell::force(&*&raw const FontHeight_4);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_5);
    std::cell::LazyCell::force(&*&raw const SeenBuff_3);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const ColorScheme_8);
    std::cell::LazyCell::force(&*&raw const LastList_9);
    std::cell::LazyCell::force(&*&raw const Focused_10);
    std::cell::LazyCell::force(&*&raw const StuckOn_11);
}
