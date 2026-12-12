extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
pub type MenuIndexType = u32;
pub const MenuIndexType_MENUX: MenuIndexType = 0;
pub const MenuIndexType_MENUY: MenuIndexType = 1;
pub const MenuIndexType_ITEMWIDTH: MenuIndexType = 2;
pub const MenuIndexType_ITEMSHIGH: MenuIndexType = 3;
pub const MenuIndexType_MSELECTED: MenuIndexType = 4;
pub const MenuIndexType_NORMCOL: MenuIndexType = 5;
pub const MenuIndexType_HILITE: MenuIndexType = 6;
pub const MenuIndexType_MENUPADDING: MenuIndexType = 4096;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(i32, to_i32)]
pub struct fixed {
    pub Value: i32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Value).write(0_i32);
        (*this).Value = value;
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Value).write(0_i32);
        (*this).Value = if (denominator != 0) {
            (((numerator) << (8)) / (denominator))
        } else {
            0
        };
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).Value);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            fixed::construct_1(this, 0);
        }
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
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
pub struct SYSTEMTIME {
    pub wMilliseconds: u16,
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
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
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
pub struct MouseClass {}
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
pub struct ThemeClass {}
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
pub struct PaletteClass {}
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
pub struct RandomStraw {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct OptionsClass {
    pub ScoreVolume: fixed,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        fixed::construct_1(&raw mut (*this).ScoreVolume, 0);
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
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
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
pub struct DDEServerClass {}
pub unsafe fn cnc_toupper_23(mut c: i32) -> i32 {
    return (if (((c) >= (('a' as libc::c_char) as i32)) && ((c) <= (('z' as libc::c_char) as i32)))
    {
        ((c) - ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
    } else {
        c
    });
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
pub struct CNC_Menus_Plain {
    pub ch: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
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
pub struct CNC_Menus_Fancy {
    pub text: i32,
    pub x: i32,
    pub y: i32,
    pub color: i32,
    pub back: i32,
    pub flag: i32,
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
pub struct CNC_Menus_Toggle {
    pub on: i32,
    pub id: i32,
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
pub struct CNC_Menus_AddTail {
    pub this_kind: i32,
    pub this_id: i32,
    pub this_x: i32,
    pub this_y: i32,
    pub this_w: i32,
    pub this_h: i32,
    pub list_kind: i32,
    pub list_id: i32,
    pub list_x: i32,
    pub list_y: i32,
    pub list_w: i32,
    pub list_h: i32,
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
pub struct CNC_Menus_Visit {
    pub kind: i32,
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub redrew: i32,
    pub repaint: i32,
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
pub struct CNC_Menus_Record {
    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,
    pub Delays: i32,
    pub BlitCalls: i32,
    pub LoadTitle: i32,
    pub PaletteSets: i32,
    pub MapFlagCalls: i32,
    pub StringWidthCalls: i32,
    pub PlainCalls: i32,
    pub Plain: [CNC_Menus_Plain; 64],
    pub FancyCalls: i32,
    pub Fancy: [CNC_Menus_Fancy; 16],
    pub ChangeWindowCalls: i32,
    pub ChangeWindow: [i32; 8],
    pub BoxCalls: i32,
    pub BoxWindow: [i32; 8],
    pub BoxStyle: [i32; 8],
    pub ThemeCalls: i32,
    pub ThemeSong: [i32; 8],
    pub CryptCalls: i32,
    pub CryptSeed: [i32; 8],
    pub ScoreVolumeSets: i32,
    pub ScoreVolumeValue: i32,
    pub ForceCDCalls: i32,
    pub ForceCDArg: i32,
    pub InputCalls: i32,
    pub InputKeys: [i32; 32],
    pub KeyboardChecks: i32,
    pub KeyboardGets: i32,
    pub KeyboardClears: i32,
    pub KeyboardDownds: i32,
    pub KeyboardAscii: i32,
    pub AddTailCalls: i32,
    pub AddTail: [CNC_Menus_AddTail; 16],
    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],
    pub VisitCalls: i32,
    pub Visit: [CNC_Menus_Visit; 32],
    pub ToggleCalls: i32,
    pub Toggle: [CNC_Menus_Toggle; 32],
    pub TextCalls: i32,
    pub TextID: [i32; 32],
    pub DdeCalls: i32,
    pub Expansions: i32,
    pub MouseX: i32,
    pub MouseY: i32,
}
impl Default for CNC_Menus_Record {
    fn default() -> Self {
        unsafe {
            CNC_Menus_Record {
                LogicPageSets: 0_i32,
                CallBacks: 0_i32,
                HideMouse: 0_i32,
                ShowMouse: 0_i32,
                Delays: 0_i32,
                BlitCalls: 0_i32,
                LoadTitle: 0_i32,
                PaletteSets: 0_i32,
                MapFlagCalls: 0_i32,
                StringWidthCalls: 0_i32,
                PlainCalls: 0_i32,
                Plain: [<CNC_Menus_Plain>::default(); 64],
                FancyCalls: 0_i32,
                Fancy: [<CNC_Menus_Fancy>::default(); 16],
                ChangeWindowCalls: 0_i32,
                ChangeWindow: [0_i32; 8],
                BoxCalls: 0_i32,
                BoxWindow: [0_i32; 8],
                BoxStyle: [0_i32; 8],
                ThemeCalls: 0_i32,
                ThemeSong: [0_i32; 8],
                CryptCalls: 0_i32,
                CryptSeed: [0_i32; 8],
                ScoreVolumeSets: 0_i32,
                ScoreVolumeValue: 0_i32,
                ForceCDCalls: 0_i32,
                ForceCDArg: 0_i32,
                InputCalls: 0_i32,
                InputKeys: [0_i32; 32],
                KeyboardChecks: 0_i32,
                KeyboardGets: 0_i32,
                KeyboardClears: 0_i32,
                KeyboardDownds: 0_i32,
                KeyboardAscii: 0_i32,
                AddTailCalls: 0_i32,
                AddTail: [<CNC_Menus_AddTail>::default(); 16],
                DrawAllCalls: 0_i32,
                DrawAllForced: [0_i32; 8],
                DrawAllVisits: [0_i32; 8],
                VisitCalls: 0_i32,
                Visit: [<CNC_Menus_Visit>::default(); 32],
                ToggleCalls: 0_i32,
                Toggle: [<CNC_Menus_Toggle>::default(); 32],
                TextCalls: 0_i32,
                TextID: [0_i32; 32],
                DdeCalls: 0_i32,
                Expansions: 0_i32,
                MouseX: 0_i32,
                MouseY: 0_i32,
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
            CNC_Record_AddTail_24(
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
        return &mut (*this);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (unsafe { GadgetClass::Draw_Me(&raw mut (*gadget), (forced as i32)) });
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
        return (unsafe { CNC_Next_Input_25() });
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
        (unsafe { CNC_Record_Toggle_26(1, (*this).CNC_ID) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_Toggle_26(0, (*this).CNC_ID) });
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
    pub IsBlackBorder: u32,
    pub String: *const libc::c_char,
    pub PrintFlags: u16,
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
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_27((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21)))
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
            (*this).Width = ((unsafe { String_Pixel_Width_27((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_28(text) }), resize)
            });
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut UnknownKey_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MenuUpdate_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut MenuSkip_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Select_To_Entry_31(mut select: i32, mut bitfield: u32, mut index: i32) -> i32 {
    let mut placement: i32 = 0_i32;
    if ((bitfield as i64) == (4294967295_i64)) {
        return (select);
    }
    placement = 0;
    'loop_: while (select != 0) {
        if (((bitfield as i64) & ((1_i64) << ((placement) + (index)))) != 0) {
            select.postfix_dec();
        }
        placement.postfix_inc();
    }
    'loop_: while !(((bitfield as i64) & ((1_i64) << ((placement) + (index)))) != 0) {
        placement.postfix_inc();
    }
    return (placement);
}
pub unsafe fn Flash_Line_32(
    mut text: *const libc::c_char,
    mut xpix: i32,
    mut ypix: i32,
    mut nfgc: u32,
    mut hfgc: u32,
    mut bgc: u32,
) {
    let mut loop_: i32 = 0_i32;
    loop_ = 0;
    'loop_: while ((loop_) < (3)) {
        'for_body: {
            (unsafe { Hide_Mouse_33() });
            (unsafe { Plain_Text_Print_34(text, xpix, ypix, hfgc, bgc, (((2) | (32)) as u16)) });
            (unsafe { Delay_35(2) });
            (unsafe { Plain_Text_Print_34(text, xpix, ypix, nfgc, bgc, (((2) | (32)) as u16)) });
            (unsafe { Show_Mouse_36() });
            (unsafe { Delay_35(2) });
        }
        loop_.postfix_inc();
    }
}
pub unsafe fn Coordinates_In_Region_37(
    mut x: i32,
    mut y: i32,
    mut inx1: i32,
    mut iny1: i32,
    mut inx2: i32,
    mut iny2: i32,
) -> i32 {
    return ((((((x) >= (inx1)) && ((x) <= (inx2))) && ((y) >= (iny1))) && ((y) <= (iny2))) as i32);
}
pub unsafe fn Setup_Menu_38(
    mut menu: i32,
    mut text: *mut *const libc::c_char,
    mut field: u32,
    mut index: i32,
    mut skip: i32,
) {
    let mut menuptr: *mut i32 = std::ptr::null_mut();
    let mut lp: i32 = 0_i32;
    let mut menuy: i32 = 0_i32;
    let mut menux: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut item: i32 = 0_i32;
    let mut num: i32 = 0_i32;
    let mut drawy: i32 = 0_i32;
    menuptr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(menu) as usize]
        [(0) as usize] as *mut i32);
    menuy = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_18))
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
        as i32);
    menux = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_17))
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUX) as isize)) as u32)))
        as i32);
    item = (unsafe {
        Select_To_Entry_31(
            (*menuptr.offset((MenuIndexType_MSELECTED) as isize)),
            field,
            index,
        )
    });
    num = (*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize));
    (unsafe { Plain_Text_Print_34(std::ptr::null(), 0, 0, 0_u32, 0_u32, (((2) | (32)) as u16)) });
    (unsafe { Hide_Mouse_33() });
    lp = 0;
    'loop_: while ((lp) < (num)) {
        'for_body: {
            idx = (unsafe { Select_To_Entry_31(lp, field, index) });
            drawy = (((menuy)
                + ((lp) * (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20))))
                + ((lp) * (skip)));
            (unsafe {
                let _text: *const libc::c_char = (*text.offset((idx) as isize));
                let _fore: u32 = ((*menuptr.offset(
                    (if (((idx) == (item))
                        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuUpdate_29)) != 0))
                    {
                        MenuIndexType_HILITE
                    } else {
                        MenuIndexType_NORMCOL
                    }) as isize,
                )) as u32);
                Plain_Text_Print_34(_text, menux, drawy, _fore, 0_u32, (((2) | (32)) as u16))
            });
        }
        lp.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuSkip_30)) = skip;
    (unsafe { Show_Mouse_36() });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
}
pub unsafe fn Check_Menu_39(
    mut menu: i32,
    mut text: *mut *const libc::c_char,
    mut _a2: *mut libc::c_char,
    mut field: i32,
    mut index: i32,
) -> i32 {
    let mut maxitem: i32 = 0_i32;
    let mut select: i32 = 0_i32;
    let mut key: i32 = 0_i32;
    let mut menuy: i32 = 0_i32;
    let mut menux: i32 = 0_i32;
    let mut mx1: i32 = 0_i32;
    let mut mx2: i32 = 0_i32;
    let mut my1: i32 = 0_i32;
    let mut my2: i32 = 0_i32;
    let mut tempy: i32 = 0_i32;
    let mut drawy: i32 = 0_i32;
    let mut menuskip: i32 = 0_i32;
    let mut halfskip: i32 = 0_i32;
    let mut normcol: i32 = 0_i32;
    let mut litcol: i32 = 0_i32;
    let mut item: i32 = 0_i32;
    let mut newitem: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut menuptr: *mut i32 = std::ptr::null_mut();
    menuptr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(menu) as usize]
        [(0) as usize] as *mut i32);
    maxitem = ((*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize)) - (1));
    newitem = {
        item = ((*menuptr.offset((MenuIndexType_MSELECTED) as isize)) % ((maxitem) + (1)));
        item
    };
    select = -1_i32;
    menuskip = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuSkip_30)));
    halfskip = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuSkip_30)) >> (1));
    menuy = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_18))
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
        as i32);
    menux = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_17))
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUX) as isize)) as u32)))
        as i32);
    normcol = (*menuptr.offset((MenuIndexType_NORMCOL) as isize));
    litcol = (*menuptr.offset((MenuIndexType_HILITE) as isize));
    key = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) = 0;
    if ((unsafe {
        KeyboardClass::Check(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    }) != 0)
    {
        key = ((unsafe {
            KeyboardClass::Get(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
            )
        }) & (!(((256) | (1024)) | (512))));
    }
    mx1 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_17)).wrapping_add(
        (((*menuptr.offset((MenuIndexType_MENUX) as isize))
            * (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_19))) as u32),
    )) as i32);
    my1 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_18))
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
    .wrapping_sub((halfskip as u32))) as i32);
    mx2 = (((mx1)
        + ((*menuptr.offset((MenuIndexType_ITEMWIDTH) as isize))
            * (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_19))))
        - (1));
    my2 = (((my1) + ((*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize)) * (menuskip))) - (1));
    tempy = (unsafe { Get_Mouse_Y_40() });
    if ((unsafe {
        Coordinates_In_Region_37((unsafe { Get_Mouse_X_41() }), tempy, mx1, my1, mx2, my2)
    }) != 0)
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuUpdate_29)) != 0)
    {
        newitem = (((tempy) - (my1)) / (menuskip));
    }
    switch!(match key {
        __v if __v == 4134 => {
            newitem.postfix_dec();
            if ((newitem) < (0)) {
                newitem = maxitem;
            }
            break;
        }
        __v if __v == 4136 => {
            newitem.postfix_inc();
            if ((newitem) > (maxitem)) {
                newitem = 0;
            }
            break;
        }
        __v if __v == 4132 || __v == 4129 => {
            newitem = 0;
            break;
        }
        __v if __v == 4131 || __v == 4130 => {
            newitem = maxitem;
            break;
        }
        __v if __v == 4098 || __v == 4097 => {
            if ((unsafe {
                let _x: i32 =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))).MouseQX;
                let _y: i32 =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))).MouseQY;
                Coordinates_In_Region_37(_x, _y, mx1, my1, mx2, my2)
            }) != 0)
            {
                newitem = ((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0)))
                    .MouseQY)
                    - (my1))
                    / (menuskip));
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) = key;
                break;
            }
        }
        __v if __v == 4109 || __v == 4128 || __v == 4108 => {
            select = newitem;
            break;
        }
        __v if __v == 0 => {
            break;
        }
        _ => {
            idx = 0;
            'loop_: while ((idx) < (*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize))) {
                'for_body: {
                    if ((unsafe {
                        cnc_toupper_23(
                            ((*(*text.offset(
                                (unsafe { Select_To_Entry_31(idx, (field as u32), index) })
                                    as isize,
                            ))) as i32),
                        )
                    }) == (unsafe {
                        cnc_toupper_23(
                            (unsafe {
                                KeyboardClass::To_ASCII(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_0,
                                    ))),
                                    (((key) & (255)) as i32),
                                )
                            }),
                        )
                    })) {
                        newitem = {
                            select = idx;
                            select
                        };
                        break 'loop_;
                    }
                }
                idx.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) = key;
            break;
        }
    });
    if ((newitem) != (item)) {
        (unsafe { Hide_Mouse_33() });
        idx = (unsafe { Select_To_Entry_31(item, (field as u32), index) });
        drawy = ((menuy) + ((item) * (menuskip)));
        (unsafe {
            Plain_Text_Print_34(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (normcol as u32),
                0_u32,
                (((2) | (32)) as u16),
            )
        });
        idx = (unsafe { Select_To_Entry_31(newitem, (field as u32), index) });
        drawy = ((menuy) + ((newitem) * (menuskip)));
        (unsafe {
            Plain_Text_Print_34(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (litcol as u32),
                0_u32,
                (((2) | (32)) as u16),
            )
        });
        (unsafe { Show_Mouse_36() });
    }
    if ((select) != (-1_i32)) {
        idx = (unsafe { Select_To_Entry_31(select, (field as u32), index) });
        (unsafe { Hide_Mouse_33() });
        drawy = ((menuy) + ((newitem) * (menuskip)));
        (unsafe {
            Flash_Line_32(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (normcol as u32),
                (litcol as u32),
                0_u32,
            )
        });
        (unsafe { Show_Mouse_36() });
        select = idx;
    }
    (*menuptr.offset((MenuIndexType_MSELECTED) as isize)) = newitem;
    return (select);
}
pub unsafe fn Do_Menu_42(mut strings: *mut *const libc::c_char, mut _a1: bool) -> i32 {
    let mut count: i32 = 0_i32;
    let mut length: i32 = 0_i32;
    let mut ptr: *mut *const libc::c_char = std::ptr::null_mut();
    let mut selection: i32 = 0_i32;
    if !(!(strings).is_null()) {
        return (-1_i32);
    }
    (unsafe {
        Set_Logic_Page_43(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
    ptr = strings;
    count = 0;
    'loop_: while !(*ptr.postfix_inc()).is_null() {
        count.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(0) as usize]
        [(MenuIndexType_ITEMSHIGH) as usize] = count;
    (unsafe { Plain_Text_Print_34(std::ptr::null(), 0, 0, 0_u32, 0_u32, (((2) | (32)) as u16)) });
    length = 0;
    ptr = strings;
    'loop_: while !(*ptr).is_null() {
        length = (if ((length) > (unsafe { String_Pixel_Width_27((*ptr)) })) {
            (length)
        } else {
            (unsafe { String_Pixel_Width_27((*ptr)) })
        });
        ptr.postfix_inc();
    }
    length += 7;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(0) as usize]
        [(MenuIndexType_ITEMWIDTH) as usize] = ((length) >> (3));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] =
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(0) as usize]
            [(MenuIndexType_ITEMWIDTH) as usize])
            + (2))
            * (8));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
        [(WindowIndexType_WINDOWX) as usize] = (((19) - ((length) >> (4))) * (8));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
        [(WindowIndexType_WINDOWY) as usize] = (((174_u32).wrapping_sub(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(0) as usize]
            [(MenuIndexType_ITEMSHIGH) as usize])
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21))))
            as u32),
    )) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] =
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15))[(0) as usize]
            [(MenuIndexType_ITEMSHIGH) as usize])
            * (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20)))
            + (5));
    (unsafe { Change_Window_44(2) });
    (unsafe { Show_Mouse_36() });
    (unsafe { Window_Box_45(2, BoxStyleEnum_BOXSTYLE_RAISED) });
    (unsafe { Setup_Menu_38(0, strings, 65535_u32, 0, 0) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
    selection = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) = 0;
    'loop_: while ((selection) == (-1_i32)) {
        (unsafe { Call_Back_46() });
        selection = (unsafe { Check_Menu_39(0, strings, std::ptr::null_mut(), 255_i32, 0) });
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) != (0))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) == (4123)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) == (4097)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_14)) == (4098))
        {
            break;
        }
    }
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
    (unsafe { Hide_Mouse_33() });
    (unsafe {
        GraphicViewPortClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_3)),
        )
    });
    (unsafe { Change_Window_44(0) });
    (unsafe {
        MouseClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            true,
        )
    });
    return (selection);
}
pub unsafe fn Main_Menu_47(mut _a0: u32) -> i32 {
    let mut d_dialog_w: i32 = ((152) * (2));
    let mut d_dialog_h: i32 = ((100) * (2));
    let mut d_dialog_x: i32 = ((85) * (2));
    let mut d_dialog_y: i32 = ((75) * (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_start_w: i32 = ((118) * (2));
    let mut d_start_h: i32 = ((9) * (2));
    let mut d_start_x: i32 = ((102) * (2));
    let mut d_internet_w: i32 = ((118) * (2));
    let mut d_internet_h: i32 = ((9) * (2));
    let mut d_internet_x: i32 = ((102) * (2));
    let mut d_load_w: i32 = ((118) * (2));
    let mut d_load_h: i32 = ((9) * (2));
    let mut d_load_x: i32 = ((102) * (2));
    let mut d_multi_w: i32 = ((118) * (2));
    let mut d_multi_h: i32 = ((9) * (2));
    let mut d_multi_x: i32 = ((102) * (2));
    let mut d_intro_w: i32 = ((118) * (2));
    let mut d_intro_h: i32 = ((9) * (2));
    let mut d_intro_x: i32 = ((102) * (2));
    let mut d_exit_w: i32 = ((118) * (2));
    let mut d_exit_h: i32 = ((9) * (2));
    let mut d_exit_x: i32 = ((102) * (2));
    let mut starty: i32 = ((d_dialog_y) + ((12) * (2)));
    let mut expansions: bool = (unsafe { Expansion_CS_Present_50() });
    let mut input: i32 = 0_i32;
    let mut retval: i32 = 0_i32;
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 7] = [std::ptr::null_mut(); 7];
    let mut starttime: u32 = 0_u32;
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut ystep: i32 = ((12) * (2));
    if expansions {
        ystep = ((10) * (2));
    }
    object_unsafe!(
        expandbtn,
        TextButtonClass(
            (anon_49_BUTTON_EXPAND as u32),
            362,
            ((((256) | (6)) | (16)) as u16),
            d_start_x,
            starty,
            d_start_w,
            d_start_h,
            (false as i32)
        )
    );
    if expansions {
        starty += ystep;
    }
    object_unsafe!(
        startbtn,
        TextButtonClass(
            (anon_49_BUTTON_START as u32),
            17,
            ((((256) | (6)) | (16)) as u16),
            d_start_x,
            starty,
            d_start_w,
            d_start_h,
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        internetbutton,
        TextButtonClass(
            (anon_49_BUTTON_INTERNET as u32),
            479,
            ((((256) | (6)) | (16)) as u16),
            d_internet_x,
            starty,
            d_internet_w,
            d_internet_h,
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        loadbtn,
        TextButtonClass(
            (anon_49_BUTTON_LOAD as u32),
            35,
            ((((256) | (6)) | (16)) as u16),
            d_load_x,
            starty,
            d_load_w,
            d_load_h,
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        multibtn,
        TextButtonClass(
            (anon_49_BUTTON_MULTI as u32),
            154,
            ((((256) | (6)) | (16)) as u16),
            d_multi_x,
            starty,
            d_multi_w,
            d_multi_h,
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        introbtn,
        TextButtonClass(
            (anon_49_BUTTON_INTRO as u32),
            18,
            ((((256) | (6)) | (16)) as u16),
            d_intro_x,
            starty,
            d_intro_w,
            d_intro_h,
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        exitbtn,
        TextButtonClass(
            (anon_49_BUTTON_EXIT as u32),
            46,
            ((((256) | (6)) | (16)) as u16),
            d_exit_x,
            starty,
            d_exit_w,
            d_exit_h,
            (false as i32)
        )
    );
    starty += ystep;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_11)) != (-2_i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_11)) = -1_i32;
        (unsafe {
            Force_CD_Available_51((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_11)))
        });
    }
    (unsafe {
        Set_Logic_Page_43(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
    starttime = (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_10));
    commands = (&mut startbtn as *mut TextButtonClass);
    if expansions {
        (unsafe { GadgetClass::Add_Tail(&raw mut expandbtn, &mut (*commands)) });
    }
    (unsafe { GadgetClass::Add_Tail(&raw mut internetbutton, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut loadbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut multibtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut introbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut exitbtn, &mut (*commands)) });
    if expansions {
        curbutton = 0;
    } else {
        curbutton = 1;
    }
    buttons[(0) as usize] = (&mut expandbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut startbtn as *mut TextButtonClass);
    buttons[(2) as usize] = (&mut internetbutton as *mut TextButtonClass);
    buttons[(3) as usize] = (&mut loadbtn as *mut TextButtonClass);
    buttons[(4) as usize] = (&mut multibtn as *mut TextButtonClass);
    buttons[(5) as usize] = (&mut introbtn as *mut TextButtonClass);
    buttons[(6) as usize] = (&mut exitbtn as *mut TextButtonClass);
    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
        )
    });
    (unsafe {
        Fancy_Text_Print_52(
            std::ptr::null(),
            0,
            0,
            (unsafe { GadgetClass::Get_Color_Scheme() }),
            0_u32,
            (((((256) | (6)) | (16384)) | (16)) as u16),
        )
    });
    let mut oldvolume: fixed =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_9)).ScoreVolume;
    if ((unsafe { fixed::to_i32(&raw const oldvolume) }) == (0)) {
        (unsafe {
            OptionsClass::Set_Score_Volume(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_9)),
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_2(&raw mut __v, 4, 10);
                    __v
                },
                false,
            )
        });
    }
    (unsafe {
        ThemeClass::Play_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_6)),
            21,
        )
    });
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_4)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_4)).SurfacesRestored = 0;
            display = true;
        }
        (unsafe { Call_Back_46() });
        if display {
            (unsafe { Load_Title_Page_53(false) });
            (unsafe {
                PaletteClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_7)),
                )
            });
            (unsafe {
                Set_Logic_Page_43(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            (unsafe {
                Fancy_Text_Print_54(
                    c"V%s".as_ptr(),
                    (((d_dialog_x) + (d_dialog_w)) - ((18) * (2))),
                    (((d_dialog_y) + (d_dialog_h)) - ((11) * (2))),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((9) | (16)) | (512)) as u16),
                    (unsafe { Version_Name_55() }),
                )
            });
            (unsafe { Hide_Mouse_33() });
            (unsafe {
                GraphicViewPortClass::Blit(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_3)),
                )
            });
            (unsafe { Show_Mouse_36() });
            (unsafe {
                Set_Logic_Page_43(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
            });
            display = false;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_12)) != 0) {
                retval = -1_i32;
                process = false;
            }
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        if !(unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_22)),
            )
        })
        .is_null()
        {
            retval = ((anon_49_BUTTON_INTERNET as i32) - (anon_49_BUTTON_EXPAND as i32));
            process = false;
            input = 0;
        }
        if ((input) != (0)) {
            let mut t: SYSTEMTIME = <SYSTEMTIME>::default();
            (unsafe { GetSystemTime_56((&mut t as *mut SYSTEMTIME)) });
            (unsafe {
                RandomStraw::Seed_Byte(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_8)),
                    (t.wMilliseconds as libc::c_char),
                )
            });
        }
        'switch: {
            match { input } {
                __v if __v == ((anon_49_BUTTON_EXPAND as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_START as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_INTERNET as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_LOAD as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_MULTI as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_INTRO as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_EXIT as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == 4134 => {
                    (unsafe { ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    curbutton.postfix_dec();
                    if expansions {
                        if ((curbutton) < (0)) {
                            curbutton =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut max_buttons_48))
                                    - (1));
                        }
                    } else {
                        if ((curbutton) < (1)) {
                            curbutton =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut max_buttons_48))
                                    - (1));
                        }
                    }
                    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    break 'switch;
                }
                __v if __v == 4136 => {
                    (unsafe { ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    curbutton.postfix_inc();
                    if ((curbutton)
                        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut max_buttons_48)) - (1)))
                    {
                        if expansions {
                            curbutton = 0;
                        } else {
                            curbutton = 1;
                        }
                    }
                    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    break 'switch;
                }
                __v if __v == 4109 => {
                    (*buttons[(curbutton) as usize]).IsPressed = (true as u32);
                    (unsafe {
                        GadgetClass::Draw_Me(
                            &raw mut (*buttons[(curbutton) as usize]),
                            (true as i32),
                        )
                    });
                    retval = curbutton;
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        OptionsClass::Set_Score_Volume(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_9)),
            oldvolume,
            false,
        )
    });
    return (retval);
}
static mut max_buttons_48: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
pub type anon_49 = u32;
pub const anon_49_BUTTON_EXPAND: anon_49 = 100;
pub const anon_49_BUTTON_START: anon_49 = 101;
pub const anon_49_BUTTON_INTERNET: anon_49 = 102;
pub const anon_49_BUTTON_LOAD: anon_49 = 103;
pub const anon_49_BUTTON_MULTI: anon_49 = 104;
pub const anon_49_BUTTON_INTRO: anon_49 = 105;
pub const anon_49_BUTTON_EXIT: anon_49 = 106;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut Record_57: std::cell::LazyCell<CNC_Menus_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Menus_Record>::default() });
pub static mut InputQueue_58: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub static mut InputHead_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut InputTail_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut KeyboardInstance_61: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut SeenBuff_1: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }
    });
pub static mut HidPage_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }
    });
pub static mut SeenPage_3: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }
    });
pub static mut AllSurfaces_4: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe {
        SurfaceMonitorClass {
            SurfacesRestored: 0,
        }
    });
pub static mut Map_5: std::cell::LazyCell<MouseClass> =
    std::cell::LazyCell::new(|| unsafe { <MouseClass>::default() });
pub static mut Theme_6: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut CCPalette_7: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut CryptRandom_8: std::cell::LazyCell<RandomStraw> =
    std::cell::LazyCell::new(|| unsafe { <RandomStraw>::default() });
pub static mut Options_9: std::cell::LazyCell<OptionsClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: OptionsClass = <OptionsClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Keyboard_0: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61))
            as *mut KeyboardClass)
    });
pub static mut DDEServer_22: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe { <DDEServerClass>::default() });
pub static mut TickCount_10: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut RequiredCD_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut RunningAsDLL_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut AntsEnabled_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MenuList_15: std::cell::LazyCell<[[i32; 8]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 8]; 8] });
pub static mut WindowList_16: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 9] });
pub static mut WinX_17: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinY_18: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut FontWidth_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut FontHeight_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut FontYSpacing_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub unsafe fn Record_Plain_62(
    mut ch: i32,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flag: u32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).PlainCalls) < (64)) {
        let mut p: *mut CNC_Menus_Plain =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Plain
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).PlainCalls) as usize]
                as *mut CNC_Menus_Plain);
        (*p).ch = ch;
        (*p).x = x;
        (*p).y = y;
        (*p).fore = (fore as i32);
        (*p).back = (back as i32);
        (*p).flag = (flag as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .PlainCalls
        .postfix_inc();
}
pub unsafe fn Record_Fancy_63(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut back: u32,
    mut flag: u32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).FancyCalls) < (16)) {
        let mut f: *mut CNC_Menus_Fancy =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Fancy
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).FancyCalls) as usize]
                as *mut CNC_Menus_Fancy);
        (*f).text = text;
        (*f).x = x;
        (*f).y = y;
        (*f).color = color;
        (*f).back = (back as i32);
        (*f).flag = (flag as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .FancyCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Toggle_26(mut on: i32, mut id: u32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ToggleCalls) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Toggle
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ToggleCalls) as usize]
            .on = on;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Toggle
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ToggleCalls) as usize]
            .id = (id as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .ToggleCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_24(
    mut this_kind: i32,
    mut this_id: i32,
    mut this_x: i32,
    mut this_y: i32,
    mut this_w: i32,
    mut this_h: i32,
    mut list_kind: i32,
    mut list_id: i32,
    mut list_x: i32,
    mut list_y: i32,
    mut list_w: i32,
    mut list_h: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).AddTailCalls) < (16)) {
        let mut a: *mut CNC_Menus_AddTail =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).AddTail
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).AddTailCalls)
                    as usize] as *mut CNC_Menus_AddTail);
        (*a).this_kind = this_kind;
        (*a).this_id = this_id;
        (*a).this_x = this_x;
        (*a).this_y = this_y;
        (*a).this_w = this_w;
        (*a).this_h = this_h;
        (*a).list_kind = list_kind;
        (*a).list_id = list_id;
        (*a).list_x = list_x;
        (*a).list_y = list_y;
        (*a).list_w = list_w;
        (*a).list_h = list_h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Text_64(mut id: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).TextCalls) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).TextID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).TextCalls) as usize] = id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .TextCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_65(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).InputCalls) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_25() -> i32 {
    let mut key: i32 = 0;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)))
    {
        key = (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_58))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59)) % (64)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59)).postfix_inc();
    }
    (unsafe { CNC_Record_Input_65(key) });
    return (key);
}
impl KeyboardClass {
    pub unsafe fn Get(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .KeyboardGets
            .postfix_inc();
        let mut key: i32 = 0;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59))
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)))
        {
            key = (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_58))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59)) % (64)) as usize];
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59)).postfix_inc();
        }
        return (key);
    }
}
impl KeyboardClass {
    pub unsafe fn Check(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .KeyboardChecks
            .postfix_inc();
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59))
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)))
            as i32);
    }
}
impl KeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).KeyboardAscii = ((key) & (255));
        return ((key) & (255));
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .KeyboardClears
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut _a0: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .KeyboardDownds
            .postfix_inc();
        return (0);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit(this: *mut Self, _a0: *mut GraphicViewPortClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .BlitCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .MapFlagCalls
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Play_Song(this: *mut Self, mut index: i32) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ThemeCalls) < (8)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ThemeSong
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ThemeCalls)
                    as usize] = index;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .ThemeCalls
            .postfix_inc();
        return (0);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .PaletteSets
            .postfix_inc();
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Byte(this: *mut Self, mut seed: libc::c_char) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).CryptCalls) < (8)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).CryptSeed
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).CryptCalls)
                    as usize] = ((seed as u8) as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .CryptCalls
            .postfix_inc();
    }
}
impl OptionsClass {
    pub unsafe fn Set_Score_Volume(this: *mut Self, mut volume: fixed, mut _a1: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ScoreVolumeValue =
            (unsafe { fixed::to_i32(&raw const volume) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .ScoreVolumeSets
            .postfix_inc();
    }
}
pub unsafe fn Set_Logic_Page_43(_a0: *mut GraphicViewPortClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_33() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_36() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Delay_35(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .Delays
        .postfix_inc();
}
pub unsafe fn Call_Back_46() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .CallBacks
        .postfix_inc();
}
pub unsafe fn Change_Window_44(mut windnum: i32) -> i32 {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ChangeWindowCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ChangeWindow
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ChangeWindowCalls)
                as usize] = windnum;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .ChangeWindowCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn Window_Box_45(mut windnum: i32, mut style: BoxStyleEnum) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).BoxCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).BoxWindow
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).BoxCalls) as usize] =
            windnum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).BoxStyle
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).BoxCalls) as usize] =
            (style as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Load_Title_Page_53(mut _a0: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .LoadTitle
        .postfix_inc();
}
pub unsafe fn GetSystemTime_56(mut time: *mut SYSTEMTIME) {
    if !(time).is_null() {
        (*time).wMilliseconds = 0_u16;
    }
}
pub unsafe fn Version_Name_55() -> *const libc::c_char {
    return (c"V1.000").as_ptr();
}
pub unsafe fn Force_CD_Available_51(mut cd: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).ForceCDArg = cd;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .ForceCDCalls
        .postfix_inc();
    return (true);
}
pub unsafe fn Expansion_CS_Present_50() -> bool {
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Expansions) != (0));
}
pub unsafe fn Plain_Text_Print_34(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    (unsafe { Record_Plain_62(ch, x, y, fore, back, (flag as u32)) });
}
pub unsafe fn Fancy_Text_Print_54(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut _a6: *const libc::c_char,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    let mut color: i32 = if !(fore).is_null() {
        ((*fore).Color as i32)
    } else {
        0
    };
    (unsafe { Record_Fancy_63(ch, x, y, color, back, (flag as u32)) });
}
pub unsafe fn Fancy_Text_Print_52(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    let mut color: i32 = if !(fore).is_null() {
        ((*fore).Color as i32)
    } else {
        0
    };
    (unsafe { Record_Fancy_63(ch, x, y, color, back, (flag as u32)) });
}
pub unsafe fn String_Pixel_Width_27(mut text: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        .StringWidthCalls
        .postfix_inc();
    return (if !(text).is_null() {
        (((6_usize).wrapping_mul(libc::strlen(text))) as i32)
    } else {
        0
    });
}
pub unsafe fn Text_String_28(mut text: i32) -> *const libc::c_char {
    (unsafe { CNC_Record_Text_64(text) });
    return (c"T").as_ptr();
}
pub unsafe fn Get_Mouse_X_41() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).MouseX);
}
pub unsafe fn Get_Mouse_Y_40() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).MouseY);
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            .DdeCalls
            .postfix_inc();
        return std::ptr::null_mut();
    }
}
pub static mut Scheme_66: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        RemapControlType {
            BrightColor: 15_u8,
            Color: 0_u8,
        }
    });
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scheme_66))
            as *mut RemapControlType);
    }
}
pub unsafe fn CNC_Menus_Record_Reset_67() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            as *mut CNC_Menus_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Menus_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
            as *mut CNC_Menus_Record) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_59)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)) = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 8]; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MenuList_15)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 9]; 9]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_17)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_18)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_19)) = 8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_20)) = 8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21)) = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_10)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_11)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AntsEnabled_13)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_9)).ScoreVolume = {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_1(&raw mut __v, 0);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_4)).SurfacesRestored = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQX = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQY = 0;
}
pub unsafe fn CNC_Menus_Record_Get_68() -> *const CNC_Menus_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57))
        as *mut CNC_Menus_Record)
        .cast_const();
}
pub unsafe fn CNC_Menus_Push_Input_69(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_58))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)) % (64)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_60)).postfix_inc();
}
pub unsafe fn CNC_Menus_Set_Mouse_70(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).MouseX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).MouseY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQY = y;
}
pub unsafe fn CNC_Menus_Set_Expansions_71(mut on: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_57)).Expansions =
        if (on != 0) { 1 } else { 0 };
}
pub unsafe fn CNC_Menus_Set_Running_As_DLL_72(mut on: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_12)) =
        if (on != 0) { 1 } else { 0 };
}
pub unsafe fn CNC_Menus_Set_Required_CD_73(mut cd: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_11)) = cd;
}
pub unsafe fn CNC_Menus_Set_Options_Volume_74(mut volume: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_9)).ScoreVolume = {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_1(&raw mut __v, volume);
        __v
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const UnknownKey_14);
    std::cell::LazyCell::force(&*&raw const MenuUpdate_29);
    std::cell::LazyCell::force(&*&raw const MenuSkip_30);
    std::cell::LazyCell::force(&*&raw const Record_57);
    std::cell::LazyCell::force(&*&raw const InputQueue_58);
    std::cell::LazyCell::force(&*&raw const InputHead_59);
    std::cell::LazyCell::force(&*&raw const InputTail_60);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_61);
    std::cell::LazyCell::force(&*&raw const SeenBuff_1);
    std::cell::LazyCell::force(&*&raw const HidPage_2);
    std::cell::LazyCell::force(&*&raw const SeenPage_3);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_4);
    std::cell::LazyCell::force(&*&raw const Map_5);
    std::cell::LazyCell::force(&*&raw const Theme_6);
    std::cell::LazyCell::force(&*&raw const CCPalette_7);
    std::cell::LazyCell::force(&*&raw const CryptRandom_8);
    std::cell::LazyCell::force(&*&raw const Options_9);
    std::cell::LazyCell::force(&*&raw const Keyboard_0);
    std::cell::LazyCell::force(&*&raw const DDEServer_22);
    std::cell::LazyCell::force(&*&raw const TickCount_10);
    std::cell::LazyCell::force(&*&raw const RequiredCD_11);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_12);
    std::cell::LazyCell::force(&*&raw const AntsEnabled_13);
    std::cell::LazyCell::force(&*&raw const MenuList_15);
    std::cell::LazyCell::force(&*&raw const WindowList_16);
    std::cell::LazyCell::force(&*&raw const WinX_17);
    std::cell::LazyCell::force(&*&raw const WinY_18);
    std::cell::LazyCell::force(&*&raw const FontWidth_19);
    std::cell::LazyCell::force(&*&raw const FontHeight_20);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_21);
    std::cell::LazyCell::force(&*&raw const Scheme_66);
}
