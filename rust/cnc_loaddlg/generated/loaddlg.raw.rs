extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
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
    pub CNC_Color: i32,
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
    pub CNC_ID: i32,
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
pub struct MFCD {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct WWMessageBox {}
impl WWMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {}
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
pub struct SessionClass {
    pub Type: GameEnum,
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
pub struct KeyboardClass {}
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
    pub unsafe fn Delete_3(this: *mut Self, object: *const *const libc::c_char) -> i32 {
        let mut index: i32 = (unsafe { DynamicVectorClass_const_char_ptr_::ID(this, object) });
        if ((index) != (-1_i32)) {
            return (unsafe { DynamicVectorClass_const_char_ptr_::Delete_4(this, index) });
        }
        return ((false) as i32);
    }
    pub unsafe fn Delete_4(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < ((*this).ActiveCount)) {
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
    pub unsafe fn operator_index_9(
        this: *const Self,
        mut index: u32,
    ) -> *const *const libc::c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_const_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_FileEntryClass_ptr_ {
    Items: [*mut FileEntryClass; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_FileEntryClass_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_8(this: *mut Self, mut index: u32) -> *mut *mut FileEntryClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_FileEntryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_FileEntryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_FileEntryClass_ptr_ =
                    <DynamicVectorClass_FileEntryClass_ptr_>::zero_init();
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
pub struct CNC_LoadDlg_Record {
    pub MessageCalls: i32,
    pub MessageText: [i32; 8],
    pub AddTailCalls: i32,
    pub AddTailThisID: [i32; 8],
    pub AddTailListID: [i32; 8],
    pub AddTailThisX: [i32; 8],
    pub AddTailThisY: [i32; 8],
    pub AddTailThisW: [i32; 8],
    pub AddTailThisH: [i32; 8],
    pub AddTailListX: [i32; 8],
    pub AddTailListY: [i32; 8],
    pub AddTailListW: [i32; 8],
    pub AddTailListH: [i32; 8],
    pub FlagListCalls: i32,
    pub InputCalls: i32,
    pub InputKeys: [i32; 8],
    pub SetLogicCalls: i32,
    pub SetLogicPages: [i32; 8],
    pub ListCtorCalls: i32,
    pub ListLineHeight: i32,
    pub ListLineCount: i32,
    pub ListWidth: i32,
    pub ListHeight: i32,
    pub EditCtorCalls: i32,
    pub EditWidth: i32,
    pub EditHeight: i32,
    pub EditTextCalls: i32,
    pub EditTextLen: [i32; 8],
    pub FocusCalls: i32,
    pub FocusID: [i32; 8],
    pub DialogBoxCalls: i32,
    pub DialogX: i32,
    pub DialogY: i32,
    pub DialogW: i32,
    pub DialogH: i32,
    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,
    pub FancyCalls: i32,
    pub FancyText: i32,
    pub FancyX: i32,
    pub FancyY: i32,
    pub FancyFore: i32,
    pub FancyBack: i32,
    pub FancyFlags: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub HiddenClearCalls: i32,
    pub VisibleClearCalls: i32,
    pub PaletteCalls: i32,
    pub LoadGameCalls: i32,
    pub SaveGameCalls: i32,
    pub DiskSpaceCalls: i32,
    pub UnlinkCalls: i32,
    pub SprintfCalls: i32,
    pub ClearListRemoves: i32,
    pub GetItemCalls: i32,
    pub KeyboardCalls: i32,
    pub ThemeCalls: i32,
    pub SpeakCalls: i32,
    pub SpeakingCalls: i32,
    pub RetrieveCalls: i32,
    pub DrawAllCalls: i32,
    pub ExtractCalls: i32,
    pub ToggleOnCalls: i32,
    pub ToggleOffCalls: i32,
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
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
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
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
    pub unsafe fn Has_Focus(this: *const Self) -> i32 {
        return (((((*this).Flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != (0_u32)) as i32);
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
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_11((*this).String) }) + (8));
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct EditClass {
    pub TextFlags: u16,
    pub EditFlags: EditClass_EditStyle,
    pub String: *mut libc::c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: *mut RemapControlType,
    pub IsReadOnly: i32,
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
        (*this).TextFlags = (((flags as i32) & (!(256))) as u16);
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
                        ((unsafe { String_Pixel_Width_11(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_12(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_9)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).IsReadOnly = 0;
        (unsafe {
            let _width: i32 = (*this).Width;
            let _height: i32 = (*this).Height;
            CNC_Record_EditCtor_13(_width, _height)
        });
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ListClass {
    pub TextFlags: u16,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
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
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).List);
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).TextFlags = flags;
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
        (unsafe {
            let _line_height: i32 = (*this).LineHeight;
            let _line_count: i32 = (*this).LineCount;
            CNC_Record_ListCtor_14(w, h, _line_height, _line_count)
        });
        (*this).CNC_Kind = 7_u32;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) });
    }
    pub unsafe fn Current_Index(this: *const Self) -> i32 {
        return (*this).SelectedIndex;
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
            CNC_Record_AddTail_15(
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
        (*this).Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = this;
        (unsafe { CNC_Record_Focus_16(((*this).CNC_ID as i32)) });
    }
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) == (this)) {
            (*this).Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_10)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (unsafe { CNC_Record_FlagList_17() });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (*gadget).IsToRepaint = (true as u32);
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_18((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (unsafe { (*gadget).Draw_Me((forced as i32)) });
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
        let mut key: i32 = (unsafe { CNC_Next_Input_19() });
        (unsafe { CNC_Record_Input_20((key as i32)) });
        return (key);
    }
}
impl ControlClass {}
impl ControlClass {
    pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        (unsafe { CNC_Record_Extract_21() });
        let mut gadget: *mut ControlClass = this;
        'loop_: while !((gadget).is_null()) {
            if (((*gadget).ID) == (id as u32)) {
                return (gadget);
            }
            gadget =
                ((unsafe { GadgetClass::Get_Next(&raw const (*gadget)) }) as *mut ControlClass);
        }
        return std::ptr::null_mut();
    }
}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_ToggleOn_22() });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_ToggleOff_23() });
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { String_Pixel_Width_11((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_24(text) }), resize)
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
        (unsafe { CNC_Record_EditText_25(((*this).String).cast_const(), max_len) });
    }
}
impl EditClass {
    pub unsafe fn Set_Focus(this: *mut Self) {
        (*this).Length = 0;
        if !((*this).String).is_null() {
            (*this).Length = ((libc::strlen(((*this).String).cast_const())) as i32);
        }
        (unsafe { GadgetClass::Set_Focus(this) });
    }
}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut (*this).List, &text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
            - (1));
    }
}
impl ListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut text: *const libc::c_char) {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Delete_3(&raw mut (*this).List, &text) });
            if (((*this).SelectedIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }))
            {
                (*this).SelectedIndex.postfix_dec();
                if (((*this).SelectedIndex) < (0)) {
                    (*this).SelectedIndex = 0;
                }
            }
            if (((*this).CurrentTopIndex)
                >= (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }))
            {
                (*this).CurrentTopIndex.postfix_dec();
                if (((*this).CurrentTopIndex) < (0)) {
                    (*this).CurrentTopIndex = 0;
                }
            }
        }
        (unsafe { CNC_Record_ClearListRemove_26() });
    }
}
impl ListClass {
    pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const libc::c_char {
        (unsafe { CNC_Record_GetItem_27(index) });
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) == (0))
        {
            return std::ptr::null();
        }
        index = if ((index)
            < ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
                - (1)))
        {
            index
        } else {
            ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) - (1))
        };
        return (*(unsafe {
            DynamicVectorClass_const_char_ptr_::operator_index_9(
                &raw const (*this).List,
                (index as u32),
            )
        }));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32)]
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (0);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct, value)]
#[cpp_into(u32, to_u32, mut_ptr)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: u32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
    }
    pub unsafe fn operator_assign_2(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).DelayTime = set;
        return &mut (*this);
    }
    pub unsafe fn to_u32(this: *mut Self) -> u32 {
        if (((*this).DelayTime) > (0_u32)) {
            (*this).DelayTime.postfix_dec();
        }
        return ((*this).DelayTime);
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass_SystemTimerClass_::construct(this, 0_u32);
        }
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct(&raw mut __v, 0_u32);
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
)]
pub struct FileEntryClass {
    pub Descr: [libc::c_char; 80],
    pub Scenario: u32,
    pub House: i32,
    pub Num: i32,
    pub DateTime: u32,
    pub Valid: bool,
}
impl Default for FileEntryClass {
    fn default() -> Self {
        unsafe {
            FileEntryClass {
                Descr: [(0 as libc::c_char); 80],
                Scenario: 0_u32,
                House: 0_i32,
                Num: 0_i32,
                DateTime: 0_u32,
                Valid: false,
            }
        }
    }
}
pub type LoadOptionsClass_OperationModeEnum = u32;
pub const LoadOptionsClass_OperationModeEnum_NONE: LoadOptionsClass_OperationModeEnum = 0;
pub const LoadOptionsClass_OperationModeEnum_LOAD: LoadOptionsClass_OperationModeEnum = 1;
pub const LoadOptionsClass_OperationModeEnum_SAVE: LoadOptionsClass_OperationModeEnum = 2;
pub const LoadOptionsClass_OperationModeEnum_WWDELETE: LoadOptionsClass_OperationModeEnum = 3;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(LoadOptionsClass_OperationModeEnum, construct, value)]
pub struct LoadOptionsClass {
    Style: LoadOptionsClass_OperationModeEnum,
    Files: DynamicVectorClass_FileEntryClass_ptr_,
}
impl LoadOptionsClass {
    pub unsafe fn construct(this: *mut Self, mut style: LoadOptionsClass_OperationModeEnum) {
        (&raw mut (*this).Style).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Files);
        (*this).Style = style;
        (unsafe { DynamicVectorClass_FileEntryClass_ptr_::Clear(&raw mut (*this).Files) });
    }
}
impl DefaultConstructibleUnsafe for LoadOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            LoadOptionsClass::construct(this, LoadOptionsClass_OperationModeEnum_NONE);
        }
    }
}
impl LoadOptionsClass {}
impl DestructibleUnsafe for LoadOptionsClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_FileEntryClass_ptr_::Count(&raw const (*this).Files)
                }))
            {
                'for_body: {
                    {
                        let __p = (*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (i as u32),
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_FileEntryClass_ptr_::Clear(&raw mut (*this).Files) });
    }
}
impl LoadOptionsClass {
    pub unsafe fn Process(this: *mut Self) -> i32 {
        let mut d_dialog_w: i32 = ((250) * (2));
        let mut d_dialog_h: i32 = ((156) * (2));
        let mut d_dialog_x: i32 = ((((320) * (2)) - (d_dialog_w)) / (2));
        let mut d_dialog_y: i32 = ((((200) * (2)) - (d_dialog_h)) / (2));
        let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
        let mut d_txt8_h: i32 = ((11) * (2));
        let mut d_margin: i32 = ((7) * (2));
        let mut x_margin: i32 = ((16) * (2));
        let mut d_list_w: i32 = ((d_dialog_w) - ((x_margin) * (2)));
        let mut d_list_h: i32 = ((104) * (2));
        let mut d_list_x: i32 = ((d_dialog_x) + (x_margin));
        let mut d_list_y: i32 = ((((d_dialog_y) + (d_margin)) + (d_txt8_h)) + (d_margin));
        let mut d_edit_w: i32 = ((d_dialog_w) - ((x_margin) * (2)));
        let mut d_edit_h: i32 = ((13) * (2));
        let mut d_edit_x: i32 = ((d_dialog_x) + (x_margin));
        let mut d_edit_y: i32 =
            (((((d_list_y) + (d_list_h)) - ((30) * (2))) + (d_margin)) + (d_txt8_h));
        let mut d_button_w: i32 = ((40) * (2));
        let mut d_button_h: i32 = ((13) * (2));
        let mut d_button_x: i32 = (((d_dialog_cx) - (d_button_w)) - (d_margin));
        let mut d_button_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_button_h)) - (d_margin));
        let mut d_cancel_w: i32 = ((40) * (2));
        let mut d_cancel_h: i32 = ((13) * (2));
        let mut d_cancel_x: i32 = ((d_dialog_cx) + (d_margin));
        let mut d_cancel_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_cancel_h)) - (d_margin));
        let mut cancel: bool = false;
        let mut list_ht: i32 = d_list_h;
        let mut btn_txt: i32 = 0_i32;
        let mut btn_id: i32 = 0_i32;
        let mut caption: i32 = 0_i32;
        let mut game_idx: i32 = 0;
        let mut game_num: i32 = 0;
        let mut game_descr: [libc::c_char; 44] = [(0 as libc::c_char); 44];
        let mut fname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut rc: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        'switch: {
            match { ((*this).Style as i32) } {
                __v if __v == (LoadOptionsClass_OperationModeEnum_LOAD as i32) => {
                    btn_txt = 38;
                    btn_id = (anon_28_BUTTON_LOAD as i32);
                    caption = 35;
                    break 'switch;
                }
                __v if __v == (LoadOptionsClass_OperationModeEnum_SAVE as i32) => {
                    btn_txt = 39;
                    btn_id = (anon_28_BUTTON_SAVE as i32);
                    caption = 36;
                    list_ht -= 30;
                    break 'switch;
                }
                _ => {
                    btn_txt = 40;
                    btn_id = (anon_28_BUTTON_DELETE as i32);
                    caption = 37;
                    break 'switch;
                }
            }
        };
        object_unsafe!(
            button,
            TextButtonClass(
                (btn_id as u32),
                btn_txt,
                ((((256) | (6)) | (16)) as u16),
                d_button_x,
                d_button_y,
                d_button_w,
                -1_i32,
                (false as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass(
                (anon_28_BUTTON_CANCEL as u32),
                19,
                ((((256) | (6)) | (16)) as u16),
                d_cancel_x,
                d_cancel_y,
                d_cancel_w,
                -1_i32,
                (false as i32)
            )
        );
        object_unsafe!(
            listbtn,
            ListClass(
                (anon_28_BUTTON_LIST as i32),
                d_list_x,
                d_list_y,
                d_list_w,
                list_ht,
                (((6) | (16)) as u16),
                (unsafe { MFCD::Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            editbtn,
            EditClass(
                (anon_28_BUTTON_EDIT as i32),
                game_descr.as_mut_ptr(),
                (((::std::mem::size_of::<[libc::c_char; 44]>() as usize).wrapping_sub(4_usize))
                    as i32),
                (((6) | (16)) as u16),
                d_edit_x,
                d_edit_y,
                d_edit_w,
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            )
        );
        (unsafe {
            Set_Logic_Page_29(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
        });
        (unsafe { LoadOptionsClass::Fill_List(this, (&mut listbtn as *mut ListClass)) });
        if ((((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_LOAD as i32))
            || (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_WWDELETE as i32)))
            && ((unsafe { ListClass::Count(&raw mut listbtn) }) == (0))
        {
            (unsafe { LoadOptionsClass::Clear_List(this, (&mut listbtn as *mut ListClass)) });
            {
                let mut __tmp_0: WWMessageBox = <WWMessageBox>::zero_init();
                (unsafe {
                    WWMessageBox::Process(
                        &mut (*{
                            WWMessageBox::construct(&raw mut __tmp_0, 0);
                            &mut __tmp_0
                        }),
                        304,
                        0,
                        0,
                        0,
                    )
                })
            };
            return ((false) as i32);
        }
        commands = (&mut button as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut listbtn, &mut (*commands)) });
        if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32)) {
            (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
            (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
        }
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_5))),
            )
        });
        let mut firsttime: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4)).Type as i32)
                    == (GameEnum_GAME_SKIRMISH as i32))
            {
                (unsafe { Call_Back_30() });
            } else {
                if ((unsafe { Main_Loop_31() }) != 0) {
                    process = false;
                    cancel = true;
                }
            }
            if display {
                (unsafe { Hide_Mouse_32() });
                if display {
                    (unsafe { Dialog_Box_33(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                    (unsafe { Draw_Caption_34(caption, d_dialog_x, d_dialog_y, d_dialog_w) });
                    if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32))
                    {
                        (unsafe {
                            Fancy_Text_Print_35(
                                160,
                                (d_dialog_cx as u32),
                                (((d_edit_y) - (d_txt8_h)) as u32),
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0_u32,
                                ((((6) | (16)) | (256)) as u16),
                            )
                        });
                    }
                }
                if display {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_36() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            if (firsttime)
                && (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32))
            {
                firsttime = false;
                (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut editbtn) });
            }
            if ((input) == (4109)) || ((input) == ((anon_28_BUTTON_EDIT as i32) | (32768))) {
                let mut toggle: *mut ToggleClass = std::ptr::null_mut();
                'switch: {
                    match { ((*this).Style as i32) } {
                        __v if __v == (LoadOptionsClass_OperationModeEnum_SAVE as i32) => {
                            input = (((anon_28_BUTTON_SAVE as i32) | (32768)) as i32);
                            (unsafe { ToggleClass::Turn_Off(&raw mut cancelbtn) });
                            toggle = ((unsafe {
                                ControlClass::Extract_Gadget(
                                    &raw mut (*commands),
                                    (anon_28_BUTTON_SAVE as i32),
                                )
                            }) as *mut ToggleClass);
                            if !((toggle).is_null()) {
                                (unsafe { ToggleClass::Turn_On(&raw mut (*toggle)) });
                                (*toggle).IsPressed = (true as u32);
                            }
                            break 'switch;
                        }
                        __v if __v == (LoadOptionsClass_OperationModeEnum_LOAD as i32) => {
                            input = (((anon_28_BUTTON_LOAD as i32) | (32768)) as i32);
                            (unsafe { ToggleClass::Turn_Off(&raw mut cancelbtn) });
                            toggle = ((unsafe {
                                ControlClass::Extract_Gadget(
                                    &raw mut (*commands),
                                    (anon_28_BUTTON_LOAD as i32),
                                )
                            }) as *mut ToggleClass);
                            if !((toggle).is_null()) {
                                (*toggle).IsOn = (true as u32);
                                (*toggle).IsPressed = (true as u32);
                            }
                            break 'switch;
                        }
                        __v if __v == (LoadOptionsClass_OperationModeEnum_WWDELETE as i32) => {
                            input = (((anon_28_BUTTON_DELETE as i32) | (32768)) as i32);
                            (unsafe { ToggleClass::Turn_Off(&raw mut cancelbtn) });
                            toggle = ((unsafe {
                                ControlClass::Extract_Gadget(
                                    &raw mut (*commands),
                                    (anon_28_BUTTON_DELETE as i32),
                                )
                            }) as *mut ToggleClass);
                            if !((toggle).is_null()) {
                                (*toggle).IsOn = (true as u32);
                                (*toggle).IsPressed = (true as u32);
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                (unsafe { Hide_Mouse_32() });
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
                (unsafe { Show_Mouse_36() });
            }
            'switch: {
                match { input } {
                    __v if __v == ((anon_28_BUTTON_LOAD as i32) | (32768)) => {
                        game_idx = (unsafe { ListClass::Current_Index(&raw const listbtn) });
                        game_num = (*(*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (game_idx as u32),
                            )
                        })))
                        .Num;
                        if (*(*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (game_idx as u32),
                            )
                        })))
                        .Valid
                        {
                            object_unsafe!(timer, CDTimerClass_SystemTimerClass_(0_u32));
                            (unsafe {
                                CDTimerClass_SystemTimerClass_::operator_assign_2(
                                    &raw mut timer,
                                    (((15) * (4)) as u32),
                                )
                            });
                            {
                                let mut __tmp_1: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_1, 0);
                                            &mut __tmp_1
                                        }),
                                        357,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_3,
                                    )),
                                )
                            });
                            rc = (unsafe { Load_Game_37(game_num) });
                            'loop_: while ((unsafe {
                                CDTimerClass_SystemTimerClass_::to_u32(&raw mut timer)
                            }) > (0_u32))
                            {
                                (unsafe { Call_Back_30() });
                            }
                            (unsafe {
                                KeyboardClass::Clear(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_5,
                                    ))),
                                )
                            });
                            if !(rc != 0) {
                                {
                                    let mut __tmp_2: WWMessageBox = <WWMessageBox>::zero_init();
                                    (unsafe {
                                        WWMessageBox::Process(
                                            &mut (*{
                                                WWMessageBox::construct(&raw mut __tmp_2, 0);
                                                &mut __tmp_2
                                            }),
                                            180,
                                            0,
                                            0,
                                            0,
                                        )
                                    })
                                };
                            } else {
                                (unsafe { Speak_38(1) });
                                'loop_: while (unsafe { Is_Speaking_39() }) {
                                    (unsafe { Call_Back_30() });
                                }
                                (unsafe { Hide_Mouse_32() });
                                (unsafe {
                                    GraphicViewPortClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SeenPage_2,
                                        )),
                                    )
                                });
                                (unsafe {
                                    PaletteClass::Set(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GamePalette_6,
                                        )),
                                    )
                                });
                                (unsafe { Show_Mouse_36() });
                                process = false;
                            }
                        } else {
                            {
                                let mut __tmp_3: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_3, 0);
                                            &mut __tmp_3
                                        }),
                                        181,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_28_BUTTON_EDIT as i32) | (32768))
                        || __v == ((anon_28_BUTTON_SAVE as i32) | (32768)) =>
                    {
                        if !(libc::strlen((game_descr.as_mut_ptr()).cast_const()) != 0) {
                            {
                                let mut __tmp_4: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_4, 0);
                                            &mut __tmp_4
                                        }),
                                        182,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                            firsttime = true;
                            display = true;
                            break 'switch;
                        }
                        game_idx = (unsafe { ListClass::Current_Index(&raw const listbtn) });
                        if ((unsafe { Disk_Space_Available_40() }) < ((1024) * (4096)))
                            && ((game_idx) == (0))
                        {
                            {
                                let mut __tmp_5: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_5, 0);
                                            &mut __tmp_5
                                        }),
                                        350,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                            firsttime = true;
                            display = true;
                            break 'switch;
                        }
                        game_num = (*(*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (game_idx as u32),
                            )
                        })))
                        .Num;
                        if !((unsafe { Save_Game_41(game_num, game_descr.as_mut_ptr()) }) != 0) {
                            {
                                let mut __tmp_6: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_6, 0);
                                            &mut __tmp_6
                                        }),
                                        183,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                        } else {
                            (unsafe { Speak_38(0) });
                            'loop_: while (unsafe { Is_Speaking_39() }) {
                                (unsafe { Call_Back_30() });
                            }
                            object_unsafe!(timer, CDTimerClass_SystemTimerClass_(0_u32));
                            (unsafe {
                                CDTimerClass_SystemTimerClass_::operator_assign_2(
                                    &raw mut timer,
                                    (((15) * (4)) as u32),
                                )
                            });
                            {
                                let mut __tmp_7: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_7, 0);
                                            &mut __tmp_7
                                        }),
                                        349,
                                        0,
                                        0,
                                        0,
                                    )
                                })
                            };
                            'loop_: while ((unsafe {
                                CDTimerClass_SystemTimerClass_::to_u32(&raw mut timer)
                            }) > (0_u32))
                            {
                                (unsafe { Call_Back_30() });
                            }
                            (unsafe {
                                KeyboardClass::Clear(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_5,
                                    ))),
                                )
                            });
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_28_BUTTON_DELETE as i32) | (32768)) => {
                        game_idx = (unsafe { ListClass::Current_Index(&raw const listbtn) });
                        game_num = (*(*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (game_idx as u32),
                            )
                        })))
                        .Num;
                        if {
                            let mut __tmp_8: WWMessageBox = <WWMessageBox>::zero_init();
                            ((unsafe {
                                WWMessageBox::Process(
                                    &mut (*{
                                        WWMessageBox::construct(&raw mut __tmp_8, 0);
                                        &mut __tmp_8
                                    }),
                                    184,
                                    13,
                                    14,
                                    0,
                                )
                            }) == (0))
                        } {
                            (unsafe {
                                sprintf_42(
                                    fname.as_mut_ptr(),
                                    c"SAVEGAME.%03d".as_ptr(),
                                    Box::new([(game_num).into()]),
                                )
                            });
                            libc::unlink((fname.as_mut_ptr()).cast_const());
                            (unsafe {
                                LoadOptionsClass::Clear_List(this, (&mut listbtn as *mut ListClass))
                            });
                            (unsafe {
                                LoadOptionsClass::Fill_List(this, (&mut listbtn as *mut ListClass))
                            });
                            if ((unsafe { ListClass::Count(&raw mut listbtn) }) == (0)) {
                                process = false;
                            } else {
                                let mut toggle: *mut ToggleClass = ((unsafe {
                                    ControlClass::Extract_Gadget(
                                        &raw mut (*commands),
                                        (anon_28_BUTTON_DELETE as i32),
                                    )
                                })
                                    as *mut ToggleClass);
                                if !((toggle).is_null()) {
                                    (unsafe { ToggleClass::Turn_Off(&raw mut (*toggle)) });
                                    (*toggle).IsPressed = (false as u32);
                                    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*toggle)) });
                                }
                            }
                        }
                        display = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_28_BUTTON_LIST as i32) | (32768)) => {
                        if (((*this).Style as i32)
                            != (LoadOptionsClass_OperationModeEnum_SAVE as i32))
                        {
                            break 'switch;
                        }
                        if ((unsafe { ListClass::Count(&raw mut listbtn) }) != 0)
                            && ((unsafe { ListClass::Current_Index(&raw const listbtn) })
                                != (game_idx))
                        {
                            game_idx = (unsafe { ListClass::Current_Index(&raw const listbtn) });
                            if ((game_idx) != (0)) {
                                (unsafe {
                                    strcpy_43(
                                        game_descr.as_mut_ptr(),
                                        (unsafe {
                                            ListClass::Get_Item(&raw const listbtn, game_idx)
                                        }),
                                    )
                                });
                                if ((game_descr[(0) as usize] as i32)
                                    == (('(' as libc::c_char) as i32))
                                {
                                    let mut ptr: *mut libc::c_char = (unsafe {
                                        strchr_44(
                                            game_descr.as_mut_ptr(),
                                            ((')' as libc::c_char) as i32),
                                        )
                                    });
                                    if !((ptr).is_null()) {
                                        (unsafe {
                                            strcpy_43(
                                                game_descr.as_mut_ptr(),
                                                (ptr.offset((1) as isize)).cast_const(),
                                            )
                                        });
                                        (unsafe { strtrim_45(game_descr.as_mut_ptr()) });
                                    }
                                }
                            } else {
                                game_descr[(0) as usize] = (0 as libc::c_char);
                            }
                            (unsafe {
                                EditClass::Set_Text(&raw mut editbtn, game_descr.as_mut_ptr(), 40)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (4123) || __v == ((anon_28_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe { LoadOptionsClass::Clear_List(this, (&mut listbtn as *mut ListClass)) });
        if cancel {
            return ((false) as i32);
        }
        return ((true) as i32);
    }
}
pub type anon_28 = u32;
pub const anon_28_BUTTON_LOAD: anon_28 = 100;
pub const anon_28_BUTTON_SAVE: anon_28 = 101;
pub const anon_28_BUTTON_DELETE: anon_28 = 102;
pub const anon_28_BUTTON_CANCEL: anon_28 = 103;
pub const anon_28_BUTTON_LIST: anon_28 = 104;
pub const anon_28_BUTTON_EDIT: anon_28 = 105;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl LoadOptionsClass {
    unsafe fn Clear_List(this: *mut Self, mut list: *mut ListClass) {
        let mut j: i32 = (unsafe { ListClass::Count(&raw mut (*list)) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (j)) {
                'for_body: {
                    (unsafe {
                        let _text: *const libc::c_char =
                            (unsafe { ListClass::Get_Item(&raw const (*(list).cast_const()), 0) });
                        ListClass::Remove_Item(&raw mut (*list), _text)
                    });
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_FileEntryClass_ptr_::Count(&raw const (*this).Files)
                }))
            {
                'for_body: {
                    {
                        let __p = (*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (i as u32),
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_FileEntryClass_ptr_::Clear(&raw mut (*this).Files) });
    }
}
impl LoadOptionsClass {
    unsafe fn Fill_List(this: *mut Self, mut list: *mut ListClass) {}
}
impl LoadOptionsClass {
    unsafe fn Num_From_Ext(this: *mut Self, mut fname: *mut libc::c_char) -> i32 {
        let mut ext: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        (unsafe {
            _splitpath_46(
                (fname).cast_const(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                ext.as_mut_ptr(),
            )
        });
        let mut num: i32 =
            (unsafe { atoi_47((ext.as_mut_ptr().offset((1) as isize)).cast_const()) });
        return (num);
    }
}
impl LoadOptionsClass {
    unsafe fn Compare(mut p1: *const ::libc::c_void, mut p2: *const ::libc::c_void) -> i32 {
        let mut fe1: *mut FileEntryClass = std::ptr::null_mut();
        let mut fe2: *mut FileEntryClass = std::ptr::null_mut();
        fe1 = (*(p1 as *mut *mut FileEntryClass));
        fe2 = (*(p2 as *mut *mut FileEntryClass));
        if (((*fe1).DateTime) > ((*fe2).DateTime)) {
            return (-1_i32);
        }
        if (((*fe1).DateTime) < ((*fe2).DateTime)) {
            return (1);
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut RECORD_48: std::cell::LazyCell<CNC_LoadDlg_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_LoadDlg_Record>::default() });
pub static mut INPUT_QUEUE_49: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut INPUT_HEAD_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut INPUT_TAIL_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MESSAGE_QUEUE_52: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut MESSAGE_HEAD_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MESSAGE_TAIL_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SeenBuff_1: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut SeenPage_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut AllSurfaces_0: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe { <SurfaceMonitorClass>::default() });
pub static mut Theme_3: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Session_4: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { <SessionClass>::default() });
pub static mut GamePalette_6: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut KeyboardInstance_55: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_5: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_55))
            as *mut KeyboardClass)
    });
pub static mut CNC_ColorScheme_56: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { RemapControlType { CNC_Color: 3 } });
pub static mut FontHeight_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontYSpacing_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontXSpacing_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Focused_10: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LOGIC_PAGE_57: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_LoadDlg_Record_Get_58() -> *const CNC_LoadDlg_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        as *mut CNC_LoadDlg_Record)
        .cast_const();
}
pub unsafe fn CNC_LoadDlg_Record_Reset_59() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).Width = 640;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).Height = 400;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_2)).Width = 640;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_2)).Height = 400;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_2)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_57)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
            as *mut GraphicViewPortClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_4)).Type = GameEnum_GAME_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_7)) = 8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_8)) = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_9)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)) = <CNC_LoadDlg_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_50)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_51)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_53)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_54)) = 0;
}
pub unsafe fn CNC_LoadDlg_Push_Input_60(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_49))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_51)) % (16)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_51)).postfix_inc();
}
pub unsafe fn CNC_LoadDlg_Push_Message_61(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_QUEUE_52))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_54)) % (16)) as usize] =
        result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_54)).postfix_inc();
}
pub unsafe fn CNC_Next_Input_19() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_50))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_51)))
    {
        return (0);
    }
    let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_49))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_50)) % (16)) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_50)).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_Message_62(mut text: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).MessageCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).MessageText
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).MessageCalls) as usize] =
            text;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .MessageCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_15(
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
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailCalls) < (8)) {
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailCalls;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailThisID[(i) as usize] =
            this_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailListID[(i) as usize] =
            list_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailThisX[(i) as usize] =
            this_x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailThisY[(i) as usize] =
            this_y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailThisW[(i) as usize] =
            this_w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailThisH[(i) as usize] =
            this_h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailListX[(i) as usize] =
            list_x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailListY[(i) as usize] =
            list_y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailListW[(i) as usize] =
            list_w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).AddTailListH[(i) as usize] =
            list_h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_FlagList_17() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .FlagListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_20(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).InputCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SetLogicPage_63(mut page: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).SetLogicCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).SetLogicPages
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).SetLogicCalls)
                as usize] = page;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ListCtor_14(
    mut width: i32,
    mut height: i32,
    mut line_height: i32,
    mut line_count: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ListCtorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).ListWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).ListHeight = height;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).ListLineHeight = line_height;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).ListLineCount = line_count;
}
pub unsafe fn CNC_Record_EditCtor_13(mut width: i32, mut height: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .EditCtorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).EditWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).EditHeight = height;
}
pub unsafe fn CNC_Record_EditText_25(mut text: *const libc::c_char, mut max_len: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).EditTextCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).EditTextLen
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).EditTextCalls)
                as usize] = ((libc::strlen(text)) as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .EditTextCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Focus_16(mut id: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FocusCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FocusID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FocusCalls) as usize] =
            id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .FocusCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_64(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).DialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).DialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).DialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).DialogH = h;
}
pub unsafe fn CNC_Record_Caption_65(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .CaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).CaptionID = id;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).CaptionX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).CaptionY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).CaptionW = w;
}
pub unsafe fn CNC_Record_Fancy_66(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyText = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48)).FancyFlags = flags;
}
pub unsafe fn CNC_Record_HideMouse_67() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_68() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_HiddenClear_69() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .HiddenClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_VisibleClear_70() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .VisibleClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Palette_71() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .PaletteCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_LoadGame_72(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .LoadGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SaveGame_73(mut number: i32, mut description: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .SaveGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DiskSpace_74(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .DiskSpaceCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Unlink_75(mut _a0: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .UnlinkCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Sprintf_76(mut _a0: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .SprintfCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ClearListRemove_26() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ClearListRemoves
        .postfix_inc();
}
pub unsafe fn CNC_Record_GetItem_27(mut index: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .GetItemCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Keyboard_77() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .KeyboardCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Theme_78() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ThemeCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Speak_79() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .SpeakCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Speaking_80() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .SpeakingCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Retrieve_81() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .RetrieveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_18(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Extract_21() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ExtractCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ToggleOn_22() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ToggleOnCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ToggleOff_23() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_48))
        .ToggleOffCalls
        .postfix_inc();
}
impl GraphicViewPortClass {
    pub unsafe fn Clear(this: *mut Self) {
        if (((*this).CNC_ID) == (2)) {
            (unsafe { CNC_Record_HiddenClear_69() });
        } else {
            (unsafe { CNC_Record_VisibleClear_70() });
        }
    }
}
pub unsafe fn Set_Logic_Page_29(page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (unsafe { CNC_Record_SetLogicPage_63((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_57));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_57)) = (page);
    return (old);
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_56))
            as *mut RemapControlType);
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (unsafe { CNC_Record_Retrieve_81() });
        return ((filename) as *const ::libc::c_void);
    }
}
impl ThemeClass {
    pub unsafe fn Fade_Out(this: *mut Self) {
        (unsafe { CNC_Record_Theme_78() });
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe { CNC_Record_Keyboard_77() });
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (unsafe { CNC_Record_Palette_71() });
    }
}
pub unsafe fn Speak_38(mut _a0: i32) {
    (unsafe { CNC_Record_Speak_79() });
}
pub unsafe fn Is_Speaking_39() -> bool {
    (unsafe { CNC_Record_Speaking_80() });
    return (false);
}
pub unsafe fn Dialog_Box_33(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (unsafe { CNC_Record_DialogBox_64(x, y, w, h) });
}
pub unsafe fn Draw_Caption_34(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (unsafe { CNC_Record_Caption_65(id, x, y, w) });
}
pub unsafe fn Fancy_Text_Print_35(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flags: u16,
) {
    (unsafe {
        CNC_Record_Fancy_66(
            text,
            (x as i32),
            (y as i32),
            if !(fore).is_null() {
                (*fore).CNC_Color
            } else {
                -1_i32
            },
            (back as i32),
            (flags as i32),
        )
    });
}
pub unsafe fn Hide_Mouse_32() {
    (unsafe { CNC_Record_HideMouse_67() });
}
pub unsafe fn Show_Mouse_36() {
    (unsafe { CNC_Record_ShowMouse_68() });
}
pub unsafe fn Call_Back_30() {}
pub unsafe fn Main_Loop_31() -> i32 {
    return (0);
}
pub unsafe fn Text_String_24(mut text: i32) -> *const libc::c_char {
    'switch: {
        match { text } {
            __v if __v == 38 => {
                return (c"Load").as_ptr();
            }
            __v if __v == 39 => {
                return (c"Save").as_ptr();
            }
            __v if __v == 40 => {
                return (c"Delete").as_ptr();
            }
            __v if __v == 19 => {
                return (c"Cancel").as_ptr();
            }
            _ => {
                return (c"#").as_ptr();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn String_Pixel_Width_11(mut text: *const libc::c_char) -> i32 {
    return ((6) * ((libc::strlen(text)) as i32));
}
pub unsafe fn Char_Pixel_Width_12(mut _a0: libc::c_char) -> i32 {
    return (6);
}
pub unsafe fn Load_Game_37(mut number: i32) -> i32 {
    (unsafe { CNC_Record_LoadGame_72(number) });
    return (0);
}
pub unsafe fn Save_Game_41(mut number: i32, mut description: *mut libc::c_char) -> i32 {
    (unsafe { CNC_Record_SaveGame_73(number, (description).cast_const()) });
    return (0);
}
pub unsafe fn Disk_Space_Available_40() -> i32 {
    (unsafe { CNC_Record_DiskSpace_74(0) });
    return (100000000);
}
pub unsafe fn unlink_82(mut path: *const libc::c_char) -> i32 {
    (unsafe { CNC_Record_Unlink_75(path) });
    return (0);
}
impl WWMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut msg: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
    ) -> i32 {
        (unsafe { CNC_Record_Message_62(msg) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_53))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_54)))
        {
            return (0);
        }
        let mut result: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_QUEUE_52))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_53)) % (16)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_53)).postfix_inc();
        return (result);
    }
}
pub unsafe fn strtrim_45(mut string: *mut libc::c_char) {
    let mut source: *mut libc::c_char = string;
    'loop_: while (((((*source) as i32) == ((' ' as libc::c_char) as i32))
        || (((*source) as i32) == (('\t' as libc::c_char) as i32)))
        || (((*source) as i32) == (('\r' as libc::c_char) as i32)))
        || (((*source) as i32) == (('\n' as libc::c_char) as i32))
    {
        source.postfix_inc();
    }
    if ((source) != (string)) {
        let mut destination: *mut libc::c_char = string;
        'loop_: while (((match (
            { (*source.postfix_inc()) },
            &mut (*destination.postfix_inc()),
        ) {
            (__tmp_0, __tmp_1) => {
                (*__tmp_1) = __tmp_0;
                (*__tmp_1)
            }
        }) as i32)
            != (0))
        {}
    }
    let mut length: i32 = ((libc::strlen((string).cast_const())) as i32);
    'loop_: while ((length) > (0))
        && ((((((*string.offset(((length) - (1)) as isize)) as i32)
            == ((' ' as libc::c_char) as i32))
            || (((*string.offset(((length) - (1)) as isize)) as i32)
                == (('\t' as libc::c_char) as i32)))
            || (((*string.offset(((length) - (1)) as isize)) as i32)
                == (('\r' as libc::c_char) as i32)))
            || (((*string.offset(((length) - (1)) as isize)) as i32)
                == (('\n' as libc::c_char) as i32)))
    {
        (*string.offset((*length.prefix_dec()) as isize)) = (0 as libc::c_char);
    }
}
pub unsafe fn _splitpath_46(
    mut path: *const libc::c_char,
    mut _a1: *mut libc::c_char,
    mut _a2: *mut libc::c_char,
    mut _a3: *mut libc::c_char,
    mut ext: *mut libc::c_char,
) {
    let mut dot: *const libc::c_char = std::ptr::null();
    let mut scan: *const libc::c_char = path;
    'loop_: while ((*scan) != 0) {
        if (((*scan) as i32) == (('.' as libc::c_char) as i32)) {
            dot = scan;
        }
        scan.postfix_inc();
    }
    if !(dot).is_null() {
        let mut i: i32 = 0;
        'loop_: while ((*dot.offset((i) as isize)) != 0) {
            (*ext.offset((i) as isize)) = (*dot.offset((i) as isize));
            i.postfix_inc();
        }
        (*ext.offset((i) as isize)) = (0 as libc::c_char);
    } else {
        (*ext.offset((0) as isize)) = (0 as libc::c_char);
    }
}
pub unsafe fn atoi_47(mut text: *const libc::c_char) -> i32 {
    let mut value: i32 = 0;
    let mut sign: i32 = 1;
    if (((*text) as i32) == (('-' as libc::c_char) as i32)) {
        sign = -1_i32;
        text.postfix_inc();
    }
    'loop_: while (((*text) as i32) >= (('0' as libc::c_char) as i32))
        && (((*text) as i32) <= (('9' as libc::c_char) as i32))
    {
        value = (((value) * (10)) + (((*text) as i32) - (('0' as libc::c_char) as i32)));
        text.postfix_inc();
    }
    return ((value) * (sign));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RECORD_48);
    std::cell::LazyCell::force(&*&raw const INPUT_QUEUE_49);
    std::cell::LazyCell::force(&*&raw const INPUT_HEAD_50);
    std::cell::LazyCell::force(&*&raw const INPUT_TAIL_51);
    std::cell::LazyCell::force(&*&raw const MESSAGE_QUEUE_52);
    std::cell::LazyCell::force(&*&raw const MESSAGE_HEAD_53);
    std::cell::LazyCell::force(&*&raw const MESSAGE_TAIL_54);
    std::cell::LazyCell::force(&*&raw const SeenBuff_1);
    std::cell::LazyCell::force(&*&raw const SeenPage_2);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_0);
    std::cell::LazyCell::force(&*&raw const Theme_3);
    std::cell::LazyCell::force(&*&raw const Session_4);
    std::cell::LazyCell::force(&*&raw const GamePalette_6);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_55);
    std::cell::LazyCell::force(&*&raw const Keyboard_5);
    std::cell::LazyCell::force(&*&raw const CNC_ColorScheme_56);
    std::cell::LazyCell::force(&*&raw const FontHeight_7);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_8);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_9);
    std::cell::LazyCell::force(&*&raw const Focused_10);
    std::cell::LazyCell::force(&*&raw const LOGIC_PAGE_57);
}
