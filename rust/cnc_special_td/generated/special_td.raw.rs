extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type SpecialClass_eHealthBarDisplayMode = u32;
pub const SpecialClass_eHealthBarDisplayMode_HB_DAMAGED: SpecialClass_eHealthBarDisplayMode = 0;
pub const SpecialClass_eHealthBarDisplayMode_HB_ALWAYS: SpecialClass_eHealthBarDisplayMode = 1;
pub const SpecialClass_eHealthBarDisplayMode_HB_SELECTED: SpecialClass_eHealthBarDisplayMode = 2;
pub type SpecialClass_eResourceBarDisplayMode = u32;
pub const SpecialClass_eResourceBarDisplayMode_RB_SELECTED: SpecialClass_eResourceBarDisplayMode =
    0;
pub const SpecialClass_eResourceBarDisplayMode_RB_ALWAYS: SpecialClass_eResourceBarDisplayMode = 1;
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
pub struct SpecialClass {
    pub IsEasy: u32,
    pub IsDifficult: u32,
    pub IsSpeedBuild: u32,
    pub IsSeparate: u32,
    pub IsDefenderAdvantage: u32,
    pub IsNamed: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisibleTarget: u32,
    pub IsJuvenile: u32,
    pub IsSmartDefense: u32,
    pub IsTreeTarget: u32,
    pub IsMCVDeploy: u32,
    pub IsVisceroids: u32,
    pub IsMonoEnabled: u32,
    pub IsInert: u32,
    pub IsShowPath: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsTFast: u32,
    pub IsRoad: u32,
    pub IsScatter: u32,
    pub IsJurassic: u32,
    pub IsVariation: u32,
    pub IsGross: u32,
    pub IsScrollMod: u32,
    pub IsFromWChat: u32,
    pub IsEarlyWin: u32,
    pub HealthBarDisplayMode: SpecialClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: SpecialClass_eResourceBarDisplayMode,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 124],
}
impl SpecialClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).IsScrollMod = (false as u32);
        (*this).IsGross = (false as u32);
        (*this).IsEasy = (false as u32);
        (*this).IsDifficult = (false as u32);
        (*this).IsSpeedBuild = (false as u32);
        (*this).IsDefenderAdvantage = (true as u32);
        (*this).IsVisibleTarget = (false as u32);
        (*this).IsVariation = (false as u32);
        (*this).IsJurassic = (false as u32);
        (*this).IsJuvenile = (false as u32);
        (*this).IsSmartDefense = (false as u32);
        (*this).IsTreeTarget = (false as u32);
        (*this).IsMCVDeploy = (false as u32);
        (*this).IsVisceroids = (false as u32);
        (*this).IsMonoEnabled = (false as u32);
        (*this).IsInert = (false as u32);
        (*this).IsShowPath = (false as u32);
        (*this).IsThreePoint = (false as u32);
        (*this).IsTGrowth = (true as u32);
        (*this).IsTSpread = (true as u32);
        (*this).IsTFast = (true as u32);
        (*this).IsRoad = (false as u32);
        (*this).IsScatter = (false as u32);
        (*this).IsCaptureTheFlag = (false as u32);
        (*this).IsNamed = (false as u32);
        (*this).IsFromInstall = (false as u32);
        (*this).IsSeparate = (false as u32);
        (*this).IsFromWChat = (false as u32);
        (*this).IsEarlyWin = (false as u32);
        (*this).HealthBarDisplayMode = SpecialClass_eHealthBarDisplayMode_HB_SELECTED;
        (*this).ResourceBarDisplayMode = SpecialClass_eResourceBarDisplayMode_RB_SELECTED;
        (*this).ModernBalance = (false as u32);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsEasy: 0_u32,
                IsDifficult: 0_u32,
                IsSpeedBuild: 0_u32,
                IsSeparate: 0_u32,
                IsDefenderAdvantage: 0_u32,
                IsNamed: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsVisibleTarget: 0_u32,
                IsJuvenile: 0_u32,
                IsSmartDefense: 0_u32,
                IsTreeTarget: 0_u32,
                IsMCVDeploy: 0_u32,
                IsVisceroids: 0_u32,
                IsMonoEnabled: 0_u32,
                IsInert: 0_u32,
                IsShowPath: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsTFast: 0_u32,
                IsRoad: 0_u32,
                IsScatter: 0_u32,
                IsJurassic: 0_u32,
                IsVariation: 0_u32,
                IsGross: 0_u32,
                IsScrollMod: 0_u32,
                IsFromWChat: 0_u32,
                IsEarlyWin: 0_u32,
                HealthBarDisplayMode: 0_u32,
                ResourceBarDisplayMode: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 124],
            }
        }
    }
}
pub type TextPrintType = u16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type MouseType = libc::c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_BLUE_UP: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_RAISED_ARROW: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_DOWN: BoxStyleEnum = 8;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED: BoxStyleEnum = 9;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 12;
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
pub struct GraphicBufferClass {}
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
pub struct DisplayClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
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
    pub unsafe fn construct_1(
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
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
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
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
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
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (false as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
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
    CopyableUnsafe,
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
pub struct TextButtonClass {
    IsBlackBorder: u32,
    String: *const libc::c_char,
    PrintFlags: TextPrintType,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: TextPrintType,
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
                (*this).Width = ((unsafe { String_Pixel_Width_9((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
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
pub struct CheckBoxClass {}
impl CheckBoxClass {
    pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        (*this).CNC_Kind = 5_u32;
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            CNC_Record_CheckBox_10(_id, _x, _y, _w, _h)
        });
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(SpecialClass, construct_1, value)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub MPlayerID: u8,
    pub OptionsData: SpecialClass,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).OptionsData).write(<SpecialClass>::default());
        (*this).Type = EventClass_EventType_SPECIAL;
        (*this).Frame = 0_u32;
        (*this).ID = 0_u32;
        (*this).MPlayerID = 0_u8;
        (*this).OptionsData = data;
    }
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).OptionsData).write(<SpecialClass>::default());
        (*this).Type = EventClass_EventType_EMPTY;
        (*this).Frame = 0_u32;
        (*this).ID = 0_u32;
        (*this).MPlayerID = 0_u8;
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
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
pub struct OutListClass {}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Add(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*list).CNC_Kind as i32);
            let _list_id: i32 = ((*list).CNC_ID as i32);
            let _list_x: i32 = (*list).X;
            let _list_y: i32 = (*list).Y;
            let _list_w: i32 = (*list).Width;
            let _list_h: i32 = (*list).Height;
            CNC_Record_Add_13(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (*list).Next;
        (*list).Next = this;
        (*this).Prev = (list);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_14((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Record_DrawVisit_15(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_16() });
        (unsafe { CNC_Record_Input_17((key as i32)) });
        return (key);
    }
}
impl ControlClass {}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { CNC_Record_Toggle_18(((*this).CNC_ID as i32), 1) });
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { CNC_Record_Toggle_18(((*this).CNC_ID as i32), 0) });
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { String_Pixel_Width_9((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_19(text) }), resize)
            });
        }
    }
}
impl CheckBoxClass {}
impl EventClass {}
impl OutListClass {
    pub unsafe fn Add(this: *mut Self, event: *const EventClass) {
        (unsafe {
            CNC_Record_Event_20(
                ((&(*event).OptionsData as *const SpecialClass) as *const ::libc::c_void),
            )
        });
    }
}
pub unsafe fn Special_Dialog_21() {
    let mut oldspecial: SpecialClass = (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12));
    let mut buttons: *mut GadgetClass = std::ptr::null_mut();
    object_unsafe!(
        ok,
        TextButtonClass(
            200_u32,
            37,
            (unsafe { operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW,) }),
            ((((320) - (236)) / (2)) + (5)),
            (((((200) - (162)) / (2)) + (162)) - (15)),
            -1_i32,
            -1_i32,
            (false as i32)
        )
    );
    object_unsafe!(
        cancel,
        TextButtonClass(
            201_u32,
            27,
            (unsafe { operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW,) }),
            (((((320) - (236)) / (2)) + (236)) - (50)),
            (((((200) - (162)) / (2)) + (162)) - (15)),
            -1_i32,
            -1_i32,
            (false as i32)
        )
    );
    buttons = (&mut ok as *mut TextButtonClass);
    (unsafe { GadgetClass::Add(&raw mut cancel, &mut (*buttons)) });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index as usize)
        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
    {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))[(index) as usize]
                .Button = {
                let __p: *mut CheckBoxClass = Box::leak(Box::new(<CheckBoxClass>::zero_init()));
                CheckBoxClass::construct(
                    __p,
                    (((100) + (index)) as u32),
                    ((((320) - (236)) / (2)) + (7)),
                    (((((200) - (162)) / (2)) + (20)) + ((index) * (10))),
                );
                __p
            };
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))[(index) as usize]
                .Button)
                .is_null()
            {
                (unsafe {
                    GadgetClass::Add(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                            [(index) as usize]
                            .Button),
                        &mut (*buttons),
                    )
                });
                let mut value: bool = false;
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                            [(index) as usize]
                            .Description
                    } {
                        __v if __v == 676 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsSeparate
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 654 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsNamed
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 653 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsDefenderAdvantage
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 601 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsVisibleTarget
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 602 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsTreeTarget
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 603 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsMCVDeploy
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 604 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsSmartDefense
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 606 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsThreePoint
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 607 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsTGrowth
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 608 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsTSpread
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 678 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsTFast
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 609 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsRoad
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 610 => {
                            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12))
                                .IsScatter
                                != 0);
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))[(index) as usize]
                    .Setting = (value as i32);
                if value {
                    (unsafe {
                        ToggleClass::Turn_On(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _options_23,
                            ))[(index) as usize]
                                .Button),
                        )
                    });
                } else {
                    (unsafe {
                        ToggleClass::Turn_Off(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _options_23,
                            ))[(index) as usize]
                                .Button),
                        )
                    });
                }
            }
        }
        index.postfix_inc();
    }
    (unsafe {
        DisplayClass::Override_Mouse_Shape(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    (unsafe {
        Set_Logic_Page_24(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    let mut recalc: bool = true;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_3)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_3)).SurfacesRestored = 0;
            display = true;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_6)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe { Call_Back_25() });
        } else {
            if (unsafe { Main_Loop_26() }) {
                process = false;
            }
        }
        if display {
            display = false;
            (unsafe { Hide_Mouse_27() });
            (unsafe { Dialog_Box_28((((320) - (236)) / (2)), (((200) - (162)) / (2)), 236, 162) });
            (unsafe {
                Draw_Caption_29(600, (((320) - (236)) / (2)), (((200) - (162)) / (2)), 236)
            });
            index = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
            {
                'for_body: {
                    (unsafe {
                        let _text: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                                [(index) as usize]
                                .Description;
                        let _x: u32 =
                            ((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                                [(index) as usize]
                                .Button)
                                .X)
                                + (10)) as u32);
                        let _y: u32 =
                            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                                [(index) as usize]
                                .Button)
                                .Y as u32);
                        Fancy_Text_Print_30(
                            _text,
                            _x,
                            _y,
                            3_u32,
                            (ColorType_TBLACK as u32),
                            (unsafe {
                                let _a: TextPrintType = (unsafe {
                                    operator_bitor_0(
                                        TextPrintType_TPF_6PT_GRAD,
                                        TextPrintType_TPF_USE_GRAD_PAL,
                                    )
                                });
                                operator_bitor_0(_a, TextPrintType_TPF_NOSHADOW)
                            }),
                        )
                    });
                }
                index.postfix_inc();
            }
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttons), true) });
            (unsafe { Show_Mouse_31() });
        }
        let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*buttons)) });
        'switch: {
            match { input } {
                __v if __v == 4123 || __v == ((200) | (32768)) => {
                    process = false;
                    index = 0;
                    'loop_: while ((index as usize)
                        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
                    {
                        'for_body: {
                            'switch: {
                                match {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                                        [(index) as usize]
                                        .Description
                                } {
                                    __v if __v == 676 => {
                                        oldspecial.IsSeparate = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 654 => {
                                        oldspecial.IsNamed = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 653 => {
                                        oldspecial.IsDefenderAdvantage =
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut _options_23,
                                            ))[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 601 => {
                                        oldspecial.IsVisibleTarget =
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut _options_23,
                                            ))[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 602 => {
                                        oldspecial.IsTreeTarget = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 603 => {
                                        oldspecial.IsMCVDeploy = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 604 => {
                                        oldspecial.IsSmartDefense =
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut _options_23,
                                            ))[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 606 => {
                                        oldspecial.IsThreePoint = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 607 => {
                                        oldspecial.IsTGrowth = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 608 => {
                                        oldspecial.IsTSpread = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 678 => {
                                        oldspecial.IsTFast = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 609 => {
                                        oldspecial.IsRoad = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    __v if __v == 610 => {
                                        oldspecial.IsScatter = ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _options_23,
                                        ))[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                        }
                        index.postfix_inc();
                    }
                    (unsafe {
                        let mut _event: EventClass = <EventClass>::zero_init();
                        EventClass::construct_2(&raw mut _event, oldspecial);
                        OutListClass::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_11)),
                            &mut _event,
                        )
                    });
                    break 'switch;
                }
                __v if __v == ((201) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == 0 => {
                    break 'switch;
                }
                _ => {
                    index = (((input) & (!32768)) - (100));
                    if (((index as u32) as usize)
                        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                            [(index) as usize]
                            .Setting =
                            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                                [(index) as usize]
                                .Setting)
                                == (false as i32)) as i32);
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _options_23))
                            [(index) as usize]
                            .Setting
                            != 0)
                        {
                            (unsafe {
                                ToggleClass::Turn_On(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _options_23,
                                    ))[(index) as usize]
                                        .Button),
                                )
                            });
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut _options_23,
                                    ))[(index) as usize]
                                        .Button),
                                )
                            });
                        }
                    }
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        DisplayClass::Revert_Mouse_Shape(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)),
        )
    });
    (unsafe {
        DisplayClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            true,
        )
    });
    (unsafe {
        DisplayClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)))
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
pub struct anon_22 {
    pub Description: i32,
    pub Setting: i32,
    pub Button: *mut CheckBoxClass,
}
static mut _options_23: std::cell::LazyCell<[anon_22; 10]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_22 {
            Description: 676,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 601,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 602,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 603,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 604,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 606,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 678,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 609,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 610,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 654,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
    ]
});
unsafe impl ToggleClass for CheckBoxClass {}
pub unsafe fn __cpp2rust_init_globals() {}
