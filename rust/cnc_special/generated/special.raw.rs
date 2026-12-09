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
pub type TextPrintType = u16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_DROPSHADOW: TextPrintType = 32;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_RIGHT: TextPrintType = 512;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_DKGREY: ColorType = 13;
pub type PlayerColorType = libc::c_char;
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
pub struct RuleClass {
    pub IsFineDifficulty: u32,
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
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
    pub unsafe fn Has_Focus(this: *const Self) -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)).cast_const())
            == (this));
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_11));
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TextButtonClass {
    IsBlackBorder: u32,
    String: *const libc::c_char,
    PrintFlags: TextPrintType,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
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
        (unsafe { TextButtonClass::Set_Text_3(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_12((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            CNC_Record_TextButton_13(_id, text, _x, _y, _w, _h)
        });
    }
}
impl DefaultConstructibleUnsafe for TextButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(((0) as TextPrintType));
        (*this).CNC_Kind = 3_u32;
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
pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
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
pub struct EditClass {
    TextFlags: TextPrintType,
    EditFlags: EditClass_EditStyle,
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
        mut flags: TextPrintType,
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
        (*this).TextFlags =
            (((flags as i32) & (!((TextPrintType_TPF_CENTER) as i32))) as TextPrintType);
        (*this).EditFlags = style;
        (unsafe { EditClass::Set_Text(this, text, max_len) });
        (*this).Color = (unsafe { GadgetClass::Get_Color_Scheme() });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7)) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { String_Pixel_Width_12(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_14(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_9)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).CNC_Kind = 4_u32;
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
    pub MaxValue: i32,
    pub CurValue: i32,
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub IsColorized: u32,
    pub ClickDiff: i32,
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
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (*this).CNC_Kind = 5_u32;
        (*this).CNC_ID = id;
        (*this).MaxValue = 0;
        (*this).CurValue = 0;
        (unsafe { SliderClass::Set_Maximum(this, 255) });
        (unsafe { SliderClass::Set_Value(this, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
        (*this).Thumb = 0;
        (*this).ThumbSize = 0;
        (*this).ThumbStart = 0;
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            CNC_Record_Slider_15(_id, _x, _y, _w, _h)
        });
    }
    pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return ((*this).CurValue);
    }
}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Add(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _list_id: i32 = ((*list).CNC_ID as i32);
            CNC_Record_Add_16(_this_id, _list_id)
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
        (unsafe { CNC_Record_DrawAll_17((forced as i32)) });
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
                CNC_Record_DrawVisit_18(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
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
        let mut key: i32 = (unsafe { CNC_Next_Input_19() });
        (unsafe { CNC_Record_Input_20((key as i32)) });
        return (key);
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
        (*this).Flags |= 256_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = this;
        (unsafe { CNC_Record_Focus_21(((*this).CNC_ID as i32)) });
    }
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) == (this)) {
            (*this).Flags &= (!256 as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = std::ptr::null_mut();
        }
    }
}
impl ControlClass {}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_4(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { String_Pixel_Width_12((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_3(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_4(this, (unsafe { Text_String_22(text) }), resize)
            });
        }
    }
}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *mut libc::c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = ((max_len) - (1));
        (*this).Length = ((libc::strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl SliderClass {}
impl SliderClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            (unsafe { SliderClass::Recalc_Thumb(this) });
            (unsafe {
                let _cur: i32 = (*this).CurValue;
                let _max: i32 = (*this).MaxValue;
                let _thumb: i32 = (*this).Thumb;
                let _thumb_size: i32 = (*this).ThumbSize;
                let _thumb_start: i32 = (*this).ThumbStart;
                CNC_Record_SliderOp_23(1, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
            });
            return ((true) as i32);
        }
        (unsafe {
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_SliderOp_23(1, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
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
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_SliderOp_23(2, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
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
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            (unsafe { SliderClass::Recalc_Thumb(this) });
            (unsafe {
                let _cur: i32 = (*this).CurValue;
                let _max: i32 = (*this).MaxValue;
                let _thumb: i32 = (*this).Thumb;
                let _thumb_size: i32 = (*this).ThumbSize;
                let _thumb_start: i32 = (*this).ThumbStart;
                CNC_Record_SliderOp_23(3, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
            });
            return ((true) as i32);
        }
        (unsafe {
            let _cur: i32 = (*this).CurValue;
            let _max: i32 = (*this).MaxValue;
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            let _thumb_start: i32 = (*this).ThumbStart;
            CNC_Record_SliderOp_23(3, value, _cur, _max, _thumb, _thumb_size, _thumb_start)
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
        let mut size: i32 = ((((length as u32).wrapping_mul(
            (((((*this).Thumb) << (8))
                / (if ((*this).MaxValue != 0) {
                    (*this).MaxValue
                } else {
                    1
                })) as u32),
        )) >> (8)) as i32);
        (*this).ThumbSize = (if ((size) > (4)) { (size) } else { (4) });
        let mut start: i32 = ((((length as u32).wrapping_mul(
            (((((*this).CurValue) << (8))
                / (if ((*this).MaxValue != 0) {
                    (*this).MaxValue
                } else {
                    1
                })) as u32),
        )) >> (8)) as i32);
        (*this).ThumbStart = (if ((start) < ((length) - ((*this).ThumbSize))) {
            (start)
        } else {
            ((length) - ((*this).ThumbSize))
        });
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
pub unsafe fn Special_Dialog_24(mut simple: bool) {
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
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
    }
}
impl PWEditClass {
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_5))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_6)))
        {
            let flags: TextPrintType = 0_u16;
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) }) {
                flags = TextPrintType_TPF_BRIGHT_COLOR;
            } else {
                flags = ((0) as TextPrintType);
            }
            (unsafe {
                let _x: i32 = ((self.X) + (1));
                let _y: i32 = ((self.Y) + (1));
                let _fore: *mut RemapControlType = self.Color;
                let _flag: TextPrintType = (unsafe {
                    let _a: TextPrintType = self.TextFlags;
                    operator_bitor_0(_a, flags)
                });
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: i32 = (((self.X) + (1))
                        + (unsafe { String_Pixel_Width_12((buffer.as_mut_ptr()).cast_const()) }));
                    let _y: i32 = ((self.Y) + (1));
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: TextPrintType = (unsafe {
                        let _a: TextPrintType = self.TextFlags;
                        operator_bitor_0(_a, flags)
                    });
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        } else {
            (unsafe {
                let _x: i32 = ((self.X) + (1));
                let _y: i32 = ((self.Y) + (1));
                let _fore: *mut RemapControlType =
                    if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) }) {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    };
                let _flag: TextPrintType = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: i32 = (((self.X) + (1))
                        + (unsafe { String_Pixel_Width_12((buffer.as_mut_ptr()).cast_const()) }));
                    let _y: i32 = ((self.Y) + (1));
                    let _flag: TextPrintType = self.TextFlags;
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType),
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        }
    }
}
pub unsafe fn Fetch_Password_26(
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
        btext = 23;
    }
    let mut bwidth: i32 = 0_i32;
    let mut bheight: i32 = 0_i32;
    bheight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
        + ((2) * (1)));
    bwidth = (if (((unsafe { String_Pixel_Width_12((unsafe { Text_String_22(btext) })) })
        + ((8) * (1)))
        > ((30) * (1)))
    {
        ((unsafe { String_Pixel_Width_12((unsafe { Text_String_22(btext) })) }) + ((8) * (1)))
    } else {
        ((30) * (1))
    });
    buffer[((511) - (1)) as usize] = (0 as libc::c_char);
    (unsafe {
        strncpy_27(
            buffer.as_mut_ptr(),
            (unsafe { Text_String_22(message) }),
            (((511) - (1)) as usize),
        )
    });
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe { Format_Window_String_28(buffer.as_mut_ptr(), 255, &mut width, &mut height) });
    width = (if ((width) > ((50) * (1))) {
        (width)
    } else {
        ((50) * (1))
    });
    width += ((40) * (1));
    height += (((60) + (25)) * (1));
    let mut x: i32 = (((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
        )
    }) - (width))
        / (2));
    let mut y: i32 = (((unsafe {
        GraphicViewPortClass::Get_Height(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
        )
    }) - (height))
        / (2));
    object_unsafe!(
        button1,
        TextButtonClass::construct_2(
            1_u32,
            btext,
            (unsafe {
                let _a: TextPrintType = (unsafe {
                    operator_bitor_0(TextPrintType_TPF_CENTER, TextPrintType_TPF_6PT_GRAD)
                });
                operator_bitor_0(_a, TextPrintType_TPF_NOSHADOW)
            }),
            ((x) + (((width) - (bwidth)) >> (1))),
            (((y) + (height)) - ((bheight) + ((5) * (1)))),
            bwidth,
            -1_i32,
            (false as i32)
        )
    );
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_29)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 45]>() {
            *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_29)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    let mut editx: i32 = ((x) + ((26) * (1)));
    let mut editwidth: i32 = ((((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
        )
    }) / (2))
        - (editx))
        * (2));
    object_unsafe!(
        button2,
        PWEditClass(
            2,
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_29))[(0) as usize]
                as *mut libc::c_char),
            (::std::mem::size_of::<[libc::c_char; 45]>() as i32),
            (unsafe { operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW,) }),
            editx,
            (((y) + (height)) - ((35) * (1))),
            editwidth,
            ((10) * (1))
        )
    );
    let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
    curbutton = 0;
    buttonlist = (&mut button1 as *mut TextButtonClass);
    (unsafe { GadgetClass::Add(&raw mut button2, &mut (*buttonlist)) });
    (unsafe { Hide_Mouse_30() });
    (unsafe {
        Set_Logic_Page_31(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    (unsafe { Dialog_Box_32(x, y, width, height) });
    (unsafe { Draw_Caption_33(caption, x, y, width) });
    (unsafe {
        Fancy_Text_Print_34(
            (buffer.as_mut_ptr()).cast_const(),
            (((x) + ((20) * (1))) as u32),
            (((y) + ((25) * (1))) as u32),
            (unsafe { GadgetClass::Get_Color_Scheme() }),
            (ColorType_TBLACK as u32),
            (unsafe {
                let _a: TextPrintType = (unsafe {
                    operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_USE_GRAD_PAL)
                });
                operator_bitor_0(_a, TextPrintType_TPF_NOSHADOW)
            }),
        )
    });
    if !(buttonlist).is_null() {
        (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
    }
    (unsafe { Show_Mouse_35() });
    process = true;
    pressed = false;
    let mut first: bool = true;
    'loop_: while process {
        (unsafe { Call_Back_36() });
        input = (unsafe { GadgetClass::Input(&raw mut (*buttonlist)) });
        if first {
            (unsafe { GadgetClass::Set_Focus(&raw mut button2) });
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut button2) });
            first = false;
        }
        'switch: {
            match { input } {
                __v if __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (4123) || __v == ((2) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == (4109) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut pbuffer_29)).as_mut_ptr())
        .cast_const();
}
static mut pbuffer_29: std::cell::LazyCell<[libc::c_char; 45]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 45] });
pub unsafe fn Fetch_Difficulty_37() -> i32 {
    let w: i32 = ((250) * (1));
    let h: i32 = ((80) * (1));
    let x: i32 = ((((320) * (1)) / (2)) - ((w) / (2)));
    let y: i32 = ((((200) * (1)) / (2)) - ((h) / (2)));
    let bwidth: i32 = ((30) * (1));
    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        let ___dest: *mut libc::c_char = buffer.as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
        strncpy_27(___dest, (unsafe { Text_String_22(472) }), ___n)
    });
    buffer[((::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe {
        Format_Window_String_28(
            buffer.as_mut_ptr(),
            ((w) - ((60) * (1))),
            &mut width,
            &mut height,
        )
    });
    object_unsafe!(
        okbutton,
        TextButtonClass::construct_2(
            1_u32,
            23,
            (unsafe {
                let _a: TextPrintType = (unsafe {
                    operator_bitor_0(TextPrintType_TPF_CENTER, TextPrintType_TPF_6PT_GRAD)
                });
                operator_bitor_0(_a, TextPrintType_TPF_NOSHADOW)
            }),
            (((x) + (w)) - ((bwidth) + ((20) * (1)))),
            (((y) + (h)) - ((18) * (1))),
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
            ((x) + ((20) * (1))),
            (((y) + (h)) - ((29) * (1))),
            ((w) - ((40) * (1))),
            ((8) * (1)),
            (true as i32)
        )
    );
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3)).IsFineDifficulty != 0) {
        (unsafe { SliderClass::Set_Maximum(&raw mut slider, 5) });
        (unsafe { SliderClass::Set_Value(&raw mut slider, 2) });
    } else {
        (unsafe { SliderClass::Set_Maximum(&raw mut slider, 3) });
        (unsafe { SliderClass::Set_Value(&raw mut slider, 1) });
    }
    (unsafe { GadgetClass::Add(&raw mut slider, &mut (*buttonlist)) });
    (unsafe {
        Set_Logic_Page_31(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    let mut redraw: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if redraw {
            redraw = false;
            (unsafe { Hide_Mouse_30() });
            (unsafe { Dialog_Box_32(x, y, w, h) });
            (unsafe {
                Fancy_Text_Print_34(
                    (buffer.as_mut_ptr()).cast_const(),
                    (((x) + ((20) * (1))) as u32),
                    (((y) + ((15) * (1))) as u32),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW)
                    }),
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + (slider.Width)) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (1))) as u32);
                Fancy_Text_Print_38(
                    470,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_0(TextPrintType_TPF_RIGHT, TextPrintType_TPF_6PT_GRAD)
                        });
                        operator_bitor_0(_a, TextPrintType_TPF_DROPSHADOW)
                    }),
                )
            });
            (unsafe {
                let _x: u32 = (slider.X as u32);
                let _y: u32 = (((slider.Y) - ((9) * (1))) as u32);
                Fancy_Text_Print_38(
                    469,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_DROPSHADOW)
                    }),
                )
            });
            (unsafe {
                let _x: u32 = (((slider.X) + ((slider.Width) / (2))) as u32);
                let _y: u32 = (((slider.Y) - ((9) * (1))) as u32);
                Fancy_Text_Print_38(
                    471,
                    _x,
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_0(TextPrintType_TPF_CENTER, TextPrintType_TPF_6PT_GRAD)
                        });
                        operator_bitor_0(_a, TextPrintType_TPF_DROPSHADOW)
                    }),
                )
            });
            if !(buttonlist).is_null() {
                (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
            }
            (unsafe { Show_Mouse_35() });
        }
        (unsafe { Call_Back_36() });
        let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*buttonlist)) });
        'switch: {
            match { input } {
                __v if __v == 4109 || __v == ((1) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    return ((unsafe { SliderClass::Get_Value(&raw const slider) })
        * (if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3)).IsFineDifficulty != 0) {
            1
        } else {
            2
        }));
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_5))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_6)))
        {
            let flags: TextPrintType = 0_u16;
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) }) {
                flags = TextPrintType_TPF_BRIGHT_COLOR;
            } else {
                flags = ((0) as TextPrintType);
            }
            (unsafe {
                let _x: i32 = ((self.X) + (1));
                let _y: i32 = ((self.Y) + (1));
                let _fore: *mut RemapControlType = self.Color;
                let _flag: TextPrintType = (unsafe {
                    let _a: TextPrintType = self.TextFlags;
                    operator_bitor_0(_a, flags)
                });
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: i32 = (((self.X) + (1))
                        + (unsafe { String_Pixel_Width_12((buffer.as_mut_ptr()).cast_const()) }));
                    let _y: i32 = ((self.Y) + (1));
                    let _fore: *mut RemapControlType = self.Color;
                    let _flag: TextPrintType = (unsafe {
                        let _a: TextPrintType = self.TextFlags;
                        operator_bitor_0(_a, flags)
                    });
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        _fore,
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        } else {
            (unsafe {
                let _x: i32 = ((self.X) + (1));
                let _y: i32 = ((self.Y) + (1));
                let _fore: *mut RemapControlType =
                    if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) }) {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    };
                let _flag: TextPrintType = self.TextFlags;
                let _width: i32 = ((self.Width) - (2));
                Conquer_Clip_Text_Print_25(
                    (buffer.as_mut_ptr()).cast_const(),
                    _x,
                    _y,
                    _fore,
                    (ColorType_TBLACK as u32),
                    _flag,
                    _width,
                    std::ptr::null(),
                )
            });
            if (unsafe { GadgetClass::Has_Focus((self as *mut PWEditClass)) })
                && (((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32) < (self.MaxLength))
            {
                (unsafe {
                    let _x: i32 = (((self.X) + (1))
                        + (unsafe { String_Pixel_Width_12((buffer.as_mut_ptr()).cast_const()) }));
                    let _y: i32 = ((self.Y) + (1));
                    let _flag: TextPrintType = self.TextFlags;
                    Conquer_Clip_Text_Print_25(
                        c"_".as_ptr(),
                        _x,
                        _y,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_4))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType),
                        (ColorType_TBLACK as u32),
                        _flag,
                        -1_i32,
                        std::ptr::null(),
                    )
                });
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
