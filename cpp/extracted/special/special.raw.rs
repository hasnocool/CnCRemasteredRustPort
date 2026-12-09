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
pub const anon_0_TPF_NOSHADOW: anon_0 = 16;
pub const anon_0_TPF_DROPSHADOW: anon_0 = 32;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_RIGHT: anon_0 = 512;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type BoxStyleEnum = u32;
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
pub type PlayerColorType = i32;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type EditStyle = u32;
pub const EditStyle_ALPHA: EditStyle = 1;
pub const EditStyle_NUMERIC: EditStyle = 2;
pub const EditStyle_MISC: EditStyle = 4;
pub const EditStyle_UPPERCASE: EditStyle = 8;
pub const EditStyle_ALPHANUMERIC: EditStyle = 7;
pub unsafe fn operator_bitor_2(mut a: EditStyle, mut b: EditStyle) -> EditStyle {
    return (((a as i32) | (b as i32)) as EditStyle);
}
pub type CNC_Special_EventKind = u32;
pub const CNC_Special_EventKind_CNC_EV_FILE_QUERY: CNC_Special_EventKind = 1;
pub const CNC_Special_EventKind_CNC_EV_GADGET: CNC_Special_EventKind = 3;
pub const CNC_Special_EventKind_CNC_EV_LINK: CNC_Special_EventKind = 4;
pub const CNC_Special_EventKind_CNC_EV_DRAW_ALL: CNC_Special_EventKind = 6;
pub const CNC_Special_EventKind_CNC_EV_VISIT: CNC_Special_EventKind = 7;
pub const CNC_Special_EventKind_CNC_EV_PRINT: CNC_Special_EventKind = 8;
pub const CNC_Special_EventKind_CNC_EV_WINDOW: CNC_Special_EventKind = 10;
pub const CNC_Special_EventKind_CNC_EV_INPUT: CNC_Special_EventKind = 11;
pub const CNC_Special_EventKind_CNC_EV_TEXT_STRING: CNC_Special_EventKind = 12;
pub const CNC_Special_EventKind_CNC_EV_INIT: CNC_Special_EventKind = 13;
pub const CNC_Special_EventKind_CNC_EV_FORMAT: CNC_Special_EventKind = 14;
pub const CNC_Special_EventKind_CNC_EV_SLIDER: CNC_Special_EventKind = 15;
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
pub struct CNC_Special_Event {
    pub Kind: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
    pub F: i32,
    pub G: i32,
    pub H: i32,
    pub TextLength: i32,
    pub Text: [libc::c_char; 192],
}
impl Default for CNC_Special_Event {
    fn default() -> Self {
        unsafe {
            CNC_Special_Event {
                Kind: 0_i32,
                A: 0_i32,
                B: 0_i32,
                C: 0_i32,
                D: 0_i32,
                E: 0_i32,
                F: 0_i32,
                G: 0_i32,
                H: 0_i32,
                TextLength: 0_i32,
                Text: [(0 as libc::c_char); 192],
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
)]
pub struct CNC_Special_Record {
    pub Count: i32,
    pub Event: [CNC_Special_Event; 1024],
}
impl Default for CNC_Special_Record {
    fn default() -> Self {
        unsafe {
            CNC_Special_Record {
                Count: 0_i32,
                Event: [<CNC_Special_Event>::default(); 1024],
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RuleClass {
    pub IsFineDifficulty: bool,
}
impl DefaultConstructibleUnsafe for RuleClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFineDifficulty).write(false);
    }
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = <RuleClass>::zero_init();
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
    pub IsFocused: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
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
        (&raw mut (*this).IsFocused).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).IsFocused = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
    }
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_5))
            as *mut RemapControlType);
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
        (&raw mut (*this).IsFocused).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (false as u32);
        (*this).IsDisabled = (false as u32);
        (*this).IsFocused = (false as u32);
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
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
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Add(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        let mut ptr: *mut GadgetClass = std::ptr::null_mut();
        ptr = (*object).Next;
        (*object).Next = this;
        (*this).Prev = (object);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        (unsafe {
            let _a: i32 = ((*this).CNC_Kind as i32);
            let _b: i32 = ((*object).CNC_Kind as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_LINK as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                _f,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return &mut (*(unsafe { GadgetClass::Head_Of_List(this) }));
    }
}
impl GadgetClass {
    pub unsafe fn Head_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return (link);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe {
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_DRAW_ALL as i32),
                if forced { 1 } else { 0 },
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
            (unsafe {
                let _a: i32 = ((*gadget).CNC_Kind as i32);
                let _c: i32 = (*gadget).X;
                let _d: i32 = (*gadget).Y;
                let _e: i32 = (*gadget).Width;
                let _f: i32 = (*gadget).Height;
                let _h: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Special_Push_14(
                    (CNC_Special_EventKind_CNC_EV_VISIT as i32),
                    _a,
                    0,
                    _c,
                    _d,
                    _e,
                    _f,
                    redrew,
                    _h,
                    std::ptr::null(),
                    0,
                )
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
    unsafe fn Input(&mut self) -> i32 {
        let key: i32 = (unsafe { CNC_Next_Input_15() });
        (unsafe {
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_INPUT as i32),
                (key as i32),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return (key);
    }
}
impl GadgetClass {
    unsafe fn Set_Focus(&mut self) {
        self.Flags |= (anon_1_KEYBOARD as u32);
        self.IsFocused = (true as u32);
    }
}
impl GadgetClass {
    unsafe fn Clear_Focus(&mut self) {
        self.Flags &= (!(anon_1_KEYBOARD as i32) as u32);
        self.IsFocused = (false as u32);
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
        (&raw mut (*this).ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).IsFocused = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 1_u32;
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
    }
}
impl ToggleClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TextButtonClass {
    pub String: *const libc::c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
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
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).TextID).write(0_i32);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_16((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((unsafe { CNC_Special_Font_Height_17() })
                    + (unsafe { CNC_Special_Font_YSpacing_18() }))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_GADGET as i32),
                3,
                _b,
                _c,
                _d,
                _e,
                _f,
                text,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
}
impl DefaultConstructibleUnsafe for TextButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).TextID).write(0_i32);
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = <TextButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (*this).TextID = text;
            (*this).String = (unsafe { Text_String_19(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { String_Pixel_Width_16((*this).String) }) + (8));
                (*this).Height = (((unsafe { CNC_Special_Font_Height_17() })
                    + (unsafe { CNC_Special_Font_YSpacing_18() }))
                    + (2));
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
pub struct EditClass {
    TextFlags: u16,
    EditFlags: EditStyle,
    String: *mut libc::c_char,
    MaxLength: i32,
    Length: i32,
    Color: *mut RemapControlType,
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
        mut style: EditStyle,
    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).EditFlags).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).Color).write(std::ptr::null_mut());
        (*this).String = text;
        (*this).TextFlags = (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16);
        (*this).EditFlags = style;
        (unsafe { (*this).Set_Text(text, max_len) });
        (*this).Color = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height = ((unsafe { CNC_Special_Font_Height_17() }) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { String_Pixel_Width_16(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_20(('X' as libc::c_char)) })
                        + (unsafe { CNC_Special_Font_XSpacing_21() }))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).CNC_Kind = 6_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            let _g: i32 = ((*this).TextFlags as i32);
            let _h: i32 = (*this).MaxLength;
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_GADGET as i32),
                6,
                _b,
                _c,
                _d,
                _e,
                _f,
                _g,
                _h,
                std::ptr::null(),
                0,
            )
        });
    }
    pub unsafe fn Get_Text(this: *mut Self) -> *mut libc::c_char {
        return (*this).String;
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: *mut RemapControlType) {
        (*this).Color = color;
    }
}
impl EditClass {}
impl EditClass {
    unsafe fn Set_Text(&mut self, text: *mut libc::c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut EditClass)) });
    }
}
impl EditClass {
    unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_24(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
}
impl EditClass {
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let flags: u16 = 0_u16;
        if (unsafe { self.Has_Focus() }) {
            flags = (anon_0_TPF_BRIGHT_COLOR as u16);
        } else {
            flags = 0_u16;
        }
        (unsafe {
            let _x: u32 = (((self.X) + (1)) as u32);
            let _y: u32 = (((self.Y) + (1)) as u32);
            let _fore: *mut RemapControlType = self.Color;
            let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
            let _width: i32 = ((self.Width) - (2));
            Conquer_Clip_Text_Print_25(text, _x, _y, _fore, 0_u32, _flag, _width, std::ptr::null())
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct GaugeClass {
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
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
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (unsafe { (*this).Set_Maximum(255) });
        (unsafe { (*this).Set_Value(0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).CNC_Kind = 7_u32;
    }
}
impl GaugeClass {}
impl GaugeClass {
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        if ((value) < (0)) {
            value = 0;
        }
        if ((value) > (self.MaxValue)) {
            value = self.MaxValue;
        }
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut GaugeClass)) });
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct SliderClass {}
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
        (*this).IsColorized = 0_u32;
        (unsafe {
            let _a: i32 = ((*this).ID as i32);
            let _b: i32 = (*this).X;
            let _c: i32 = (*this).Y;
            let _d: i32 = (*this).Width;
            let _e: i32 = (*this).Height;
            CNC_Special_Push_14(
                (CNC_Special_EventKind_CNC_EV_SLIDER as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
}
impl SliderClass {}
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
    pub IsShadowGrow: u32,
    pub IsSpeedBuild: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsInert: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsFromWChat: u32,
    pub UseMCVDeploy: u32,
    pub IsMCVDeploy: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 128],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsShadowGrow: 0_u32,
                IsSpeedBuild: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsInert: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsFromWChat: 0_u32,
                UseMCVDeploy: 0_u32,
                IsMCVDeploy: 0_u32,
                IsEarlyWin: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 128],
            }
        }
    }
}
impl SpecialClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).IsShadowGrow = (false as u32);
        (*this).IsSpeedBuild = (false as u32);
        (*this).IsFromInstall = (false as u32);
        (*this).IsCaptureTheFlag = (false as u32);
        (*this).IsInert = (false as u32);
        (*this).IsThreePoint = (false as u32);
        (*this).IsTGrowth = (true as u32);
        (*this).IsTSpread = (true as u32);
        (*this).UseMCVDeploy = (false as u32);
        (*this).IsMCVDeploy = (false as u32);
        (*this).IsEarlyWin = (false as u32);
        (*this).ModernBalance = (false as u32);
    }
}
pub unsafe fn Special_Dialog_26(mut simple: bool) {
    simple;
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
pub struct PWEditClass {}
impl PWEditClass {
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
    ) {
    }
}
pub unsafe fn Fetch_Password_27(
    mut caption: i32,
    mut message: i32,
    mut btext: i32,
) -> *const libc::c_char {
    let mut buffer: [libc::c_char; 511] = [(0 as libc::c_char); 511];
    let mut process: bool = false;
    let mut input: i32 = 0_i32;
    let mut pressed: bool = false;
    let mut curbutton: i32 = 0_i32;
    object_unsafe!(ok, TextButtonClass);
    if ((btext) == (0)) {
        btext = 37;
    }
    let mut bwidth: i32 = 0_i32;
    let mut bheight: i32 = 0_i32;
    bheight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_9))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_10)))
        + ((2) * (2)));
    bwidth = (if (((unsafe { String_Pixel_Width_16((unsafe { Text_String_19(btext) })) })
        + ((8) * (2)))
        > ((30) * (2)))
    {
        ((unsafe { String_Pixel_Width_16((unsafe { Text_String_19(btext) })) }) + ((8) * (2)))
    } else {
        ((30) * (2))
    });
    buffer[((511) - (1)) as usize] = (0 as libc::c_char);
    (unsafe {
        strncpy_28(
            buffer.as_mut_ptr(),
            (unsafe { Text_String_19(message) }),
            (((511) - (1)) as usize),
        )
    });
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe { Format_Window_String_29(buffer.as_mut_ptr(), 255, &mut width, &mut height) });
    width = (if ((width) > ((50) * (2))) {
        (width)
    } else {
        ((50) * (2))
    });
    width += ((40) * (2));
    height += (((60) + (25)) * (2));
    let mut x: i32 = (((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
        )
    }) - (width))
        / (2));
    let mut y: i32 = (((unsafe {
        GraphicViewPortClass::Get_Height(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
        )
    }) - (height))
        / (2));
    object_unsafe!(
        button1,
        TextButtonClass::construct_2(
            1_u32,
            btext,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            ((x) + (((width) - (bwidth)) >> (1))),
            (((y) + (height)) - ((bheight) + ((5) * (2)))),
            bwidth,
            -1_i32,
            (false as i32)
        )
    );
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_30)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 45]>() {
            *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_30)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    let mut editx: i32 = ((x) + ((26) * (2)));
    let mut editwidth: i32 = ((((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
        )
    }) / (2))
        - (editx))
        * (2));
    object_unsafe!(
        button2,
        PWEditClass(
            2,
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_30))[(0) as usize]
                as *mut libc::c_char),
            (::std::mem::size_of::<[libc::c_char; 45]>() as i32),
            (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_NOSHADOW as i32)) as u16),
            editx,
            (((y) + (height)) - ((35) * (2))),
            editwidth,
            ((10) * (2))
        )
    );
    let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
    curbutton = 0;
    buttonlist = (&mut button1 as *mut TextButtonClass);
    (unsafe { GadgetClass::Add(&raw mut button2, &mut (*buttonlist)) });
    (unsafe { Hide_Mouse_31() });
    (unsafe {
        Set_Logic_Page_32(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
    });
    (unsafe { Dialog_Box_33(x, y, width, height) });
    (unsafe { Draw_Caption_34(caption, x, y, width) });
    (unsafe {
        Fancy_Text_Print_35(
            (buffer.as_mut_ptr()).cast_const(),
            (((x) + ((20) * (2))) as u32),
            (((y) + ((25) * (2))) as u32),
            (unsafe { GadgetClass::Get_Color_Scheme() }),
            0_u32,
            ((((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_USE_GRAD_PAL as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            Box::new([]),
        )
    });
    if !(buttonlist).is_null() {
        (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
    }
    (unsafe { Show_Mouse_36() });
    process = true;
    pressed = false;
    let mut first: bool = true;
    'loop_: while process {
        (unsafe { Call_Back_37() });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_12)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_12)).SurfacesRestored = 0;
            process = false;
            break;
        }
        input = (unsafe { (*buttonlist).Input() });
        if first {
            (unsafe { button2.Set_Focus() });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut button2) });
            first = false;
        }
        'switch: {
            match { input } {
                __v if __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (27) || __v == ((2) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_30)).as_mut_ptr())
        .cast_const();
}
static mut pbuffer_30: std::cell::LazyCell<[libc::c_char; 45]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 45] });
pub unsafe fn Fetch_Difficulty_38() -> i32 {
    let w: i32 = ((250) * (2));
    let h: i32 = ((80) * (2));
    let x: i32 = ((((320) * (2)) / (2)) - ((w) / (2)));
    let y: i32 = ((((200) * (2)) / (2)) - ((h) / (2)));
    let bwidth: i32 = ((30) * (2));
    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        let ___dest: *mut libc::c_char = buffer.as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
        strncpy_28(___dest, (unsafe { Text_String_19(472) }), ___n)
    });
    buffer[((::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe {
        Format_Window_String_29(
            buffer.as_mut_ptr(),
            ((w) - ((60) * (2))),
            &mut width,
            &mut height,
        )
    });
    object_unsafe!(
        okbutton,
        TextButtonClass::construct_2(
            1_u32,
            37,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (((x) + (w)) - ((bwidth) + ((20) * (2)))),
            (((y) + (h)) - ((18) * (2))),
            bwidth,
            -1_i32,
            (false as i32)
        )
    );
    let mut buttonlist: *mut GadgetClass = (&mut okbutton as *mut TextButtonClass);
    object_unsafe!(
        slider,
        SliderClass(
            2_u32,
            ((x) + ((20) * (2))),
            (((y) + (h)) - ((29) * (2))),
            ((w) - ((40) * (2))),
            ((8) * (2)),
            (true as i32)
        )
    );
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_13)).IsFineDifficulty {
        (unsafe { slider.Set_Maximum(5) });
        (unsafe { slider.Set_Value(2) });
    } else {
        (unsafe { slider.Set_Maximum(3) });
        (unsafe { slider.Set_Value(1) });
    }
    (unsafe { GadgetClass::Add(&raw mut slider, &mut (*buttonlist)) });
    (unsafe {
        Set_Logic_Page_32(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
    });
    let mut redraw: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if redraw {
            redraw = false;
            (unsafe { Hide_Mouse_31() });
            (unsafe { Dialog_Box_33(x, y, w, h) });
            (unsafe {
                Fancy_Text_Print_35(
                    (buffer.as_mut_ptr()).cast_const(),
                    (((x) + ((20) * (2))) as u32),
                    (((y) + ((15) * (2))) as u32),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_NOSHADOW as i32)) as u16),
                    Box::new([]),
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + (slider.Width)) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                Fancy_Text_Print_39(
                    470,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((anon_0_TPF_RIGHT as i32) | (anon_0_TPF_6PT_GRAD as i32))
                        | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    Box::new([]),
                )
            });
            (unsafe {
                let _x: u32 = (slider.X as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                Fancy_Text_Print_39(
                    469,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    (((anon_0_TPF_6PT_GRAD as i32) | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    Box::new([]),
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + ((slider.Width) / (2))) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (2))) as u32);
                Fancy_Text_Print_39(
                    471,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                        | (anon_0_TPF_DROPSHADOW as i32)) as u16),
                    Box::new([]),
                )
            });
            if !(buttonlist).is_null() {
                (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
            }
            (unsafe { Show_Mouse_36() });
        }
        (unsafe { Call_Back_37() });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_12)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_12)).SurfacesRestored = 0;
            redraw = true;
            continue 'loop_;
        }
        let mut input: i32 = (unsafe { (*buttonlist).Input() });
        'switch: {
            match { input } {
                __v if __v == 13 || __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((unsafe { slider.Get_Value() })
        * (if (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_13)).IsFineDifficulty {
            1
        } else {
            2
        }));
}
unsafe impl ControlClass for EditClass {
    unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        }
        (unsafe { self.Set_Focus() });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_22(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_23() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Text(&mut self, text: *mut libc::c_char, max_len: i32) {
        self.String = text;
        self.MaxLength = ((max_len) - (1));
        self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw((self as *mut EditClass)) });
    }
    unsafe fn Draw_Background(&mut self) {
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_24(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
        });
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let flags: u16 = 0_u16;
        if (unsafe { self.Has_Focus() }) {
            flags = (anon_0_TPF_BRIGHT_COLOR as u16);
        } else {
            flags = 0_u16;
        }
        (unsafe {
            let _x: u32 = (((self.X) + (1)) as u32);
            let _y: u32 = (((self.Y) + (1)) as u32);
            let _fore: *mut RemapControlType = self.Color;
            let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
            let _width: i32 = ((self.Width) - (2));
            Conquer_Clip_Text_Print_25(text, _x, _y, _fore, 0_u32, _flag, _width, std::ptr::null())
        });
    }
    unsafe fn Set_Focus(&mut self) {
        self.Length = 0;
        if !(self.String).is_null() {
            self.Length = ((libc::strlen((self.String).cast_const())) as i32);
        }
        (unsafe { self.Set_Focus() });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_22(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_23() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
unsafe impl ControlClass for GaugeClass {
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        if ((value) < (0)) {
            value = 0;
        }
        if ((value) > (self.MaxValue)) {
            value = self.MaxValue;
        }
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Get_Value(&self) -> i32 {
        return self.CurValue;
    }
}
unsafe impl EditClass for PWEditClass {
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let buffer: [libc::c_char; 80] = [(0 as libc::c_char); 80];
        {
            let mut __tmp_0 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 80]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
        {
            let mut __tmp_1 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..libc::strlen(text) {
                *byte_0.offset(offset as isize) = (('*' as libc::c_char) as i32) as u8;
            }
            __tmp_1
        };
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_7))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_8)))
        {
            let flags: u16 = 0_u16;
            if (unsafe { self.Has_Focus() }) {
                flags = (anon_0_TPF_BRIGHT_COLOR as u16);
            } else {
                flags = 0_u16;
            }
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { self.Has_Focus() })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { String_Pixel_Width_16((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        0_u32,
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        } else {
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = if (unsafe { self.Has_Focus() }) {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                        [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                        as *mut RemapControlType)
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType)
                };
                let _flag: u16 = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { self.Has_Focus() })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { String_Pixel_Width_16((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = self.TextFlags;
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType),
                        0_u32,
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        }
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        let buffer: [libc::c_char; 80] = [(0 as libc::c_char); 80];
        {
            let mut __tmp_2 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 80]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_2
        };
        {
            let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..libc::strlen(text) {
                *byte_0.offset(offset as isize) = (('*' as libc::c_char) as i32) as u8;
            }
            __tmp_3
        };
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_7))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_8)))
        {
            let flags: u16 = 0_u16;
            if (unsafe { self.Has_Focus() }) {
                flags = (anon_0_TPF_BRIGHT_COLOR as u16);
            } else {
                flags = 0_u16;
            }
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = self.Color;
                let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { self.Has_Focus() })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { String_Pixel_Width_16((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: u16 = (((self.TextFlags as i32) | (flags as i32)) as u16);
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        0_u32,
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        } else {
            (unsafe {
                let _x: u32 = (((self.X) + (1)) as u32);
                let _y: u32 = (((self.Y) + (1)) as u32);
                let _fore: *mut RemapControlType = if (unsafe { self.Has_Focus() }) {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                        [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                        as *mut RemapControlType)
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                        [(PlayerColorType_PCOLOR_GREY) as usize]
                        as *mut RemapControlType)
                };
                let _flag: u16 = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    0_u32,
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { self.Has_Focus() })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: u32 = ((((self.X) + (1))
                        + (unsafe { String_Pixel_Width_16((buffer.as_mut_ptr()).cast_const()) }))
                        as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = self.TextFlags;
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_6))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType),
                        0_u32,
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        }
    }
}
unsafe impl GaugeClass for SliderClass {
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        return (unsafe { self.Set_Maximum(value) });
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        return (unsafe { self.Set_Value(value) });
    }
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        return (unsafe { self.Set_Maximum(value) });
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        return (unsafe { self.Set_Value(value) });
    }
}
unsafe impl ToggleClass for TextButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
