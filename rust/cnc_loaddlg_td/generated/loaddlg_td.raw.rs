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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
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
pub struct MapClass {}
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
    pub EditFlagCalls: i32,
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
    pub MapFlagCalls: i32,
    pub MapRenderCalls: i32,
    pub TitleCalls: i32,
    pub BlitHidCalls: i32,
    pub PaletteCalls: i32,
    pub LoadGameCalls: i32,
    pub SaveGameCalls: i32,
    pub DiskSpaceCalls: i32,
    pub UnlinkCalls: i32,
    pub SprintfCalls: i32,
    pub ClearListRemoves: i32,
    pub GetItemCalls: i32,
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
            (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).PrintFlags) });
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_15((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_8))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_9)))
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
    pub Color: i32,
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
        (&raw mut (*this).Color).write(0_i32);
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags = flags;
        (*this).EditFlags = style;
        (*this).Color = 3;
        (unsafe { EditClass::Set_Text(this, text, max_len) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).TextFlags) });
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_8)) + (2));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { String_Pixel_Width_15(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_16(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_10)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (unsafe {
            let _width: i32 = (*this).Width;
            let _height: i32 = (*this).Height;
            CNC_Record_EditCtor_17(_width, _height)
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
        (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).TextFlags) });
        (*this).LineHeight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_8))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_9)))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
        (unsafe {
            let _line_height: i32 = (*this).LineHeight;
            let _line_count: i32 = (*this).LineCount;
            CNC_Record_ListCtor_18(w, h, _line_height, _line_count)
        });
        (*this).CNC_Kind = 7_u32;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) });
    }
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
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
    pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13)).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13))),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13))),
                )
            });
        }
        (*this).Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13)) = this;
        (unsafe { CNC_Record_Focus_20(((*this).CNC_ID as i32)) });
    }
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13)) == (this)) {
            (*this).Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_13)) = std::ptr::null_mut();
        }
    }
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (unsafe { CNC_Record_FlagList_21() });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (*gadget).IsToRepaint = (true as u32);
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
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
        let mut key: i32 = (unsafe { CNC_Next_Input_22() });
        (unsafe { CNC_Record_Input_23((key as i32)) });
        return (key);
    }
}
impl ControlClass {}
impl ToggleClass {}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        if (resize) && (!((*this).String).is_null()) {
            (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).PrintFlags) });
            (*this).Width = ((unsafe { String_Pixel_Width_15((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_8))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_9)))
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
        (*this).Length = ((libc::strlen(((*this).String).cast_const())) as i32);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCMessageBoxClass {}
impl DefaultConstructibleUnsafe for CCMessageBoxClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCMessageBoxClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBoxClass = <CCMessageBoxClass>::zero_init();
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
)]
pub struct FileEntryClass {
    pub Descr: [libc::c_char; 40],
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
                Descr: [(0 as libc::c_char); 40],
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
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        let mut d_dialog_w: i32 = ((250) * (factor));
        let mut d_dialog_h: i32 = ((156) * (factor));
        let mut d_dialog_x: i32 = (((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
            )
        }) - (d_dialog_w))
            >> (1));
        let mut d_dialog_y: i32 = (((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
            )
        }) - (d_dialog_h))
            >> (1));
        let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) >> (1)));
        let mut d_txt8_h: i32 = ((11) * (factor));
        let mut d_margin: i32 = ((7) * (factor));
        let mut d_list_w: i32 = ((d_dialog_w) - ((d_margin) * (2)));
        let mut d_list_h: i32 = ((104) * (factor));
        let mut d_list_x: i32 = ((d_dialog_x) + (d_margin));
        let mut d_list_y: i32 = ((((d_dialog_y) + (d_margin)) + (d_txt8_h)) + (d_margin));
        let mut d_edit_w: i32 = ((d_dialog_w) - ((d_margin) * (2)));
        let mut d_edit_h: i32 = ((13) * (factor));
        let mut d_edit_x: i32 = ((d_dialog_x) + (d_margin));
        let mut d_edit_y: i32 =
            (((((d_list_y) + (d_list_h)) - ((30) * (factor))) + (d_margin)) + (d_txt8_h));
        let mut d_button_w: i32 = ((40) * (factor));
        let mut d_button_h: i32 = ((13) * (factor));
        let mut d_button_x: i32 = (((d_dialog_cx) - (d_button_w)) - (d_margin));
        let mut d_button_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_button_h)) - (d_margin));
        let mut d_cancel_w: i32 = ((40) * (factor));
        let mut d_cancel_h: i32 = ((13) * (factor));
        let mut d_cancel_x: i32 = ((d_dialog_cx) + (d_margin));
        let mut d_cancel_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_cancel_h)) - (d_margin));
        let mut cancel: bool = false;
        let mut list_ht: i32 = d_list_h;
        let mut btn_txt: i32 = 0_i32;
        let mut btn_id: i32 = 0_i32;
        let mut caption: i32 = 0_i32;
        let mut game_idx: i32 = 0;
        let mut game_num: i32 = 0;
        let mut game_descr: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let mut fname: [libc::c_char; 13] = [(0 as libc::c_char); 13];
        let mut up_button: *const ::libc::c_void = std::ptr::null();
        let mut down_button: *const ::libc::c_void = std::ptr::null();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_11)) != 0) {
            up_button = (unsafe { Hires_Retrieve_29(c"BTN-UP.SHP".as_ptr()) });
            down_button = (unsafe { Hires_Retrieve_29(c"BTN-DN.SHP".as_ptr()) });
        } else {
            up_button = (unsafe { Hires_Retrieve_29(c"BTN-UP2.SHP".as_ptr()) });
            down_button = (unsafe { Hires_Retrieve_29(c"BTN-DN2.SHP".as_ptr()) });
        }
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_LOAD as i32)) {
            btn_txt = 56;
            btn_id = (anon_28_BUTTON_LOAD as i32);
            caption = 53;
        } else {
            if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32)) {
                btn_txt = 57;
                btn_id = (anon_28_BUTTON_SAVE as i32);
                caption = 54;
                list_ht -= 30;
            } else {
                btn_txt = 58;
                btn_id = (anon_28_BUTTON_DELETE as i32);
                caption = 55;
            }
        }
        object_unsafe!(
            button,
            TextButtonClass(
                (btn_id as u32),
                btn_txt,
                ((((6) | (256)) | (16)) as u16),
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
                27,
                ((((6) | (256)) | (16)) as u16),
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
                up_button,
                down_button
            )
        );
        object_unsafe!(
            editbtn,
            EditClass(
                (anon_28_BUTTON_EDIT as i32),
                game_descr.as_mut_ptr(),
                40,
                ((((6) | (16384)) | (16)) as u16),
                d_edit_x,
                d_edit_y,
                d_edit_w,
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            )
        );
        (unsafe {
            Set_Logic_Page_30(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)))
        });
        (unsafe { LoadOptionsClass::Fill_List(this, (&mut listbtn as *mut ListClass)) });
        if ((((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_LOAD as i32))
            || (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_WWDELETE as i32)))
            && ((unsafe { ListClass::Count(&raw mut listbtn) }) == (0))
        {
            (unsafe { LoadOptionsClass::Clear_List(this, (&mut listbtn as *mut ListClass)) });
            (unsafe {
                CCMessageBoxClass::Process(&mut (unsafe { CCMessageBox_31() }), 648, 0, 0, 0)
            });
            return ((false) as i32);
        }
        commands = (&mut button as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut listbtn, &mut (*commands)) });
        if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32)) {
            (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
            (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
        }
        let mut firsttime: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0)) == (0)) {
                (unsafe { Call_Back_32() });
            } else {
                if ((unsafe { Main_Loop_33() }) != 0) {
                    process = false;
                    cancel = true;
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_1)).SurfacesRestored
                != 0)
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_1)).SurfacesRestored =
                    0;
                display = true;
            }
            if display {
                (unsafe { Hide_Mouse_34() });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_11)) != 0) {
                    (unsafe {
                        GraphicViewPortClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)),
                        )
                    });
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                            true,
                        )
                    });
                    (unsafe {
                        MapClass::Render(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)),
                        )
                    });
                    (unsafe {
                        Load_Title_Screen_35(
                            c"HTITLE.PCX".as_ptr(),
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_5))
                                as *mut GraphicBufferClass),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_6)),
                        )
                    });
                    (unsafe { Blit_Hid_Page_To_Seen_Buff_36() });
                }
                if display {
                    (unsafe { Dialog_Box_37(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                    (unsafe { Draw_Caption_38(caption, d_dialog_x, d_dialog_y, d_dialog_w) });
                    if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32))
                    {
                        (unsafe {
                            Fancy_Text_Print_14(
                                217,
                                d_dialog_cx,
                                ((d_edit_y) - (d_txt8_h)),
                                3,
                                0,
                                (((((6) | (16384)) | (256)) | (16)) as u16),
                            )
                        });
                    }
                }
                if display {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_39() });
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
            if ((input) == (4109)) {
                'switch: {
                    match { ((*this).Style as i32) } {
                        __v if __v == (LoadOptionsClass_OperationModeEnum_SAVE as i32) => {
                            input = (((anon_28_BUTTON_SAVE as i32) | (32768)) as i32);
                            break 'switch;
                        }
                        __v if __v == (LoadOptionsClass_OperationModeEnum_LOAD as i32) => {
                            input = (((anon_28_BUTTON_LOAD as i32) | (32768)) as i32);
                            break 'switch;
                        }
                        __v if __v == (LoadOptionsClass_OperationModeEnum_WWDELETE as i32) => {
                            input = (((anon_28_BUTTON_DELETE as i32) | (32768)) as i32);
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            'switch: {
                match { input } {
                    __v if __v == ((anon_28_BUTTON_LOAD as i32) | (32768)) => {
                        game_idx = (unsafe { ListClass::Current_Index(&raw mut listbtn) });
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
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    707,
                                    0,
                                    0,
                                    0,
                                )
                            });
                            if !((unsafe { Load_Game_40(game_num) }) != 0) {
                                (unsafe {
                                    CCMessageBoxClass::Process(
                                        &mut (unsafe { CCMessageBox_31() }),
                                        244,
                                        0,
                                        0,
                                        0,
                                    )
                                });
                            } else {
                                (unsafe { Hide_Mouse_34() });
                                (unsafe {
                                    GraphicViewPortClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut VisiblePage_3,
                                        )),
                                    )
                                });
                                (unsafe {
                                    Set_Palette_41(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GamePalette_7,
                                        )),
                                    )
                                });
                                (unsafe { Show_Mouse_39() });
                                process = false;
                            }
                        } else {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    245,
                                    0,
                                    0,
                                    0,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_28_BUTTON_SAVE as i32) | (32768)) => {
                        if !(libc::strlen((game_descr.as_mut_ptr()).cast_const()) != 0) {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    246,
                                    0,
                                    0,
                                    0,
                                )
                            });
                            firsttime = true;
                            display = true;
                            break 'switch;
                        }
                        game_idx = (unsafe { ListClass::Current_Index(&raw mut listbtn) });
                        if ((unsafe { Disk_Space_Available_42() }) < ((1024) * (4096)))
                            && ((game_idx) == (0))
                        {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    700,
                                    0,
                                    0,
                                    0,
                                )
                            });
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
                        if !((unsafe { Save_Game_43(game_num, game_descr.as_mut_ptr()) }) != 0) {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    247,
                                    0,
                                    0,
                                    0,
                                )
                            });
                        } else {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &mut (unsafe { CCMessageBox_31() }),
                                    699,
                                    0,
                                    0,
                                    0,
                                )
                            });
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_28_BUTTON_DELETE as i32) | (32768)) => {
                        game_idx = (unsafe { ListClass::Current_Index(&raw mut listbtn) });
                        game_num = (*(*(unsafe {
                            DynamicVectorClass_FileEntryClass_ptr_::operator_index_8(
                                &raw mut (*this).Files,
                                (game_idx as u32),
                            )
                        })))
                        .Num;
                        if ((unsafe {
                            CCMessageBoxClass::Process(
                                &mut (unsafe { CCMessageBox_31() }),
                                248,
                                18,
                                19,
                                0,
                            )
                        }) == (0))
                        {
                            (unsafe {
                                sprintf_44(
                                    fname.as_mut_ptr(),
                                    c"SAVEGAME.%03d".as_ptr(),
                                    Box::new([(game_num).into()]),
                                )
                            });
                            (unsafe { unlink_45((fname.as_mut_ptr()).cast_const()) });
                            (unsafe {
                                LoadOptionsClass::Clear_List(this, (&mut listbtn as *mut ListClass))
                            });
                            (unsafe {
                                LoadOptionsClass::Fill_List(this, (&mut listbtn as *mut ListClass))
                            });
                            if ((unsafe { ListClass::Count(&raw mut listbtn) }) == (0)) {
                                process = false;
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
                            && ((unsafe { ListClass::Current_Index(&raw mut listbtn) })
                                != (game_idx))
                        {
                            game_idx = (unsafe { ListClass::Current_Index(&raw mut listbtn) });
                            if ((game_idx) != (0)) {
                                (unsafe {
                                    strcpy_46(
                                        game_descr.as_mut_ptr(),
                                        (unsafe {
                                            ListClass::Get_Item(&raw const listbtn, game_idx)
                                        }),
                                    )
                                });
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
        let mut i: i32 = 0_i32;
        i = 0;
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
        i = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_FileEntryClass_ptr_::Count(&raw const (*this).Files) }))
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
            _splitpath_47(
                (fname).cast_const(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                ext.as_mut_ptr(),
            )
        });
        let mut num: i32 =
            (unsafe { atoi_48((ext.as_mut_ptr().offset((1) as isize)).cast_const()) });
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
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).CNC_ID = 3;
    }
}
pub static mut RECORD_49: std::cell::LazyCell<CNC_LoadDlg_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_LoadDlg_Record>::default() });
pub static mut INPUT_QUEUE_50: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut INPUT_HEAD_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut INPUT_TAIL_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MESSAGE_QUEUE_53: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut MESSAGE_HEAD_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MESSAGE_TAIL_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SeenBuff_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut VisiblePage_3: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_4: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_5: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AllSurfaces_1: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe { <SurfaceMonitorClass>::default() });
pub static mut Map_12: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut Palette_6: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GamePalette_7: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut InMainLoop_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GameToPlay_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontHeight_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontYSpacing_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontXSpacing_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Focused_13: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LOGIC_PAGE_56: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_LoadDlg_Record_Get_57() -> *const CNC_LoadDlg_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        as *mut CNC_LoadDlg_Record)
        .cast_const();
}
pub unsafe fn CNC_LoadDlg_Record_Reset_58() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_3)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_3)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_3)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_4)).CNC_ID = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_5)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_5)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_5)).CNC_ID = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_56)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
            as *mut GraphicViewPortClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_11)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_8)) = 8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_9)) = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_10)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_6)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_7)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)) = <CNC_LoadDlg_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_51)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_52)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_54)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_55)) = 0;
}
pub unsafe fn CNC_LoadDlg_Push_Input_59(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_50))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_52)) % (16)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_52)).postfix_inc();
}
pub unsafe fn CNC_LoadDlg_Push_Message_60(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_QUEUE_53))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_55)) % (16)) as usize] =
        result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_55)).postfix_inc();
}
pub unsafe fn CNC_Next_Input_22() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_51))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_52)))
    {
        return (0);
    }
    let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_50))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_51)) % (16)) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_51)).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_Message_61(mut text: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).MessageCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).MessageText
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).MessageCalls) as usize] =
            text;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .MessageCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_19(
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
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailCalls) < (8)) {
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailCalls;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailThisID[(i) as usize] =
            this_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailListID[(i) as usize] =
            list_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailThisX[(i) as usize] =
            this_x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailThisY[(i) as usize] =
            this_y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailThisW[(i) as usize] =
            this_w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailThisH[(i) as usize] =
            this_h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailListX[(i) as usize] =
            list_x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailListY[(i) as usize] =
            list_y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailListW[(i) as usize] =
            list_w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).AddTailListH[(i) as usize] =
            list_h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_FlagList_21() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .FlagListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_23(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).InputCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SetLogicPage_62(mut page: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).SetLogicCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).SetLogicPages
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).SetLogicCalls)
                as usize] = page;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ListCtor_18(
    mut width: i32,
    mut height: i32,
    mut line_height: i32,
    mut line_count: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .ListCtorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).ListWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).ListHeight = height;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).ListLineHeight = line_height;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).ListLineCount = line_count;
}
pub unsafe fn CNC_Record_EditCtor_17(mut width: i32, mut height: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .EditCtorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).EditWidth = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).EditHeight = height;
}
pub unsafe fn CNC_Record_EditText_25(mut text: *const libc::c_char, mut max_len: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).EditTextCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).EditTextLen
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).EditTextCalls)
                as usize] = ((libc::strlen(text)) as i32);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .EditTextCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Focus_20(mut id: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FocusCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FocusID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FocusCalls) as usize] =
            id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .FocusCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_EditFlagToRedraw_63() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .EditFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_64(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).DialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).DialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).DialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).DialogH = h;
}
pub unsafe fn CNC_Record_Caption_65(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .CaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).CaptionID = id;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).CaptionX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).CaptionY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).CaptionW = w;
}
pub unsafe fn CNC_Record_Fancy_66(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyText = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49)).FancyFlags = flags;
}
pub unsafe fn CNC_Record_HideMouse_67() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_68() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_HiddenClear_69() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .HiddenClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_VisibleClear_70() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .VisibleClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapFlag_71(mut _a0: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .MapFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapRender_72() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .MapRenderCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Title_73() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .TitleCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BlitHid_74() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .BlitHidCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Palette_75() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .PaletteCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_LoadGame_76(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .LoadGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SaveGame_77(mut number: i32, mut description: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .SaveGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DiskSpace_78(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .DiskSpaceCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Unlink_79(mut _a0: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .UnlinkCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Sprintf_80(mut _a0: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .SprintfCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ClearListRemove_26() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .ClearListRemoves
        .postfix_inc();
}
pub unsafe fn CNC_Record_GetItem_27(mut index: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_49))
        .GetItemCalls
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
pub unsafe fn Set_Logic_Page_30(page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    (unsafe { CNC_Record_SetLogicPage_62((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_56));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_56)) = (page);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_81(mut page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    if (page).is_null() {
        return std::ptr::null_mut();
    }
    (unsafe { CNC_Record_SetLogicPage_62((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_56));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_56)) = page;
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Hires_Retrieve_29(mut name: *const libc::c_char) -> *const ::libc::c_void {
    return ((name) as *const ::libc::c_void);
}
pub unsafe fn Load_Title_Screen_35(
    mut _a0: *const libc::c_char,
    mut _a1: *mut GraphicBufferClass,
    mut _a2: *mut ::libc::c_void,
) {
    (unsafe { CNC_Record_Title_73() });
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_36() {
    (unsafe { CNC_Record_BlitHid_74() });
}
pub unsafe fn Set_Palette_41(mut _a0: *mut ::libc::c_void) {
    (unsafe { CNC_Record_Palette_75() });
}
pub unsafe fn Dialog_Box_37(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (unsafe { CNC_Record_DialogBox_64(x, y, w, h) });
}
pub unsafe fn Draw_Caption_38(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (unsafe { CNC_Record_Caption_65(id, x, y, w) });
}
pub unsafe fn Fancy_Text_Print_14(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: u16,
) {
    (unsafe { CNC_Record_Fancy_66(text, x, y, fore, back, (flags as i32)) });
}
pub unsafe fn Hide_Mouse_34() {
    (unsafe { CNC_Record_HideMouse_67() });
}
pub unsafe fn Show_Mouse_39() {
    (unsafe { CNC_Record_ShowMouse_68() });
}
pub unsafe fn Call_Back_32() {}
pub unsafe fn Main_Loop_33() -> i32 {
    return (0);
}
pub unsafe fn Text_String_24(mut text: i32) -> *const libc::c_char {
    'switch: {
        match { text } {
            __v if __v == 56 => {
                return (c"Load").as_ptr();
            }
            __v if __v == 57 => {
                return (c"Save").as_ptr();
            }
            __v if __v == 58 => {
                return (c"Delete").as_ptr();
            }
            __v if __v == 27 => {
                return (c"Cancel").as_ptr();
            }
            _ => {
                return (c"#").as_ptr();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn String_Pixel_Width_15(mut text: *const libc::c_char) -> i32 {
    return ((6) * ((libc::strlen(text)) as i32));
}
pub unsafe fn Char_Pixel_Width_16(mut _a0: libc::c_char) -> i32 {
    return (6);
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (unsafe { CNC_Record_MapFlag_71(complete) });
    }
}
impl MapClass {
    pub unsafe fn Render(this: *mut Self) {
        (unsafe { CNC_Record_MapRender_72() });
    }
}
pub unsafe fn Load_Game_40(mut number: i32) -> i32 {
    (unsafe { CNC_Record_LoadGame_76(number) });
    return (0);
}
pub unsafe fn Save_Game_43(mut number: i32, mut description: *mut libc::c_char) -> i32 {
    (unsafe { CNC_Record_SaveGame_77(number, (description).cast_const()) });
    return (0);
}
pub unsafe fn Disk_Space_Available_42() -> i32 {
    (unsafe { CNC_Record_DiskSpace_78(0) });
    return (100000000);
}
pub unsafe fn unlink_45(mut path: *const libc::c_char) -> i32 {
    (unsafe { CNC_Record_Unlink_79(path) });
    return (0);
}
pub unsafe fn CCMessageBox_31() -> CCMessageBoxClass {
    return ({
        let mut __v: CCMessageBoxClass = <CCMessageBoxClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    });
}
impl CCMessageBoxClass {
    pub unsafe fn Process(
        this: *mut Self,
        mut text: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
    ) -> i32 {
        (unsafe { CNC_Record_Message_61(text) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_54))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_TAIL_55)))
        {
            return (0);
        }
        let mut result: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_QUEUE_53))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_54)) % (16)) as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MESSAGE_HEAD_54)).postfix_inc();
        return (result);
    }
}
pub unsafe fn _splitpath_47(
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
pub unsafe fn atoi_48(mut text: *const libc::c_char) -> i32 {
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
    std::cell::LazyCell::force(&*&raw const RECORD_49);
    std::cell::LazyCell::force(&*&raw const INPUT_QUEUE_50);
    std::cell::LazyCell::force(&*&raw const INPUT_HEAD_51);
    std::cell::LazyCell::force(&*&raw const INPUT_TAIL_52);
    std::cell::LazyCell::force(&*&raw const MESSAGE_QUEUE_53);
    std::cell::LazyCell::force(&*&raw const MESSAGE_HEAD_54);
    std::cell::LazyCell::force(&*&raw const MESSAGE_TAIL_55);
    std::cell::LazyCell::force(&*&raw const SeenBuff_2);
    std::cell::LazyCell::force(&*&raw const VisiblePage_3);
    std::cell::LazyCell::force(&*&raw const HiddenPage_4);
    std::cell::LazyCell::force(&*&raw const HidPage_5);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_1);
    std::cell::LazyCell::force(&*&raw const Map_12);
    std::cell::LazyCell::force(&*&raw const Palette_6);
    std::cell::LazyCell::force(&*&raw const GamePalette_7);
    std::cell::LazyCell::force(&*&raw const InMainLoop_11);
    std::cell::LazyCell::force(&*&raw const GameToPlay_0);
    std::cell::LazyCell::force(&*&raw const FontHeight_8);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_9);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_10);
    std::cell::LazyCell::force(&*&raw const Focused_13);
    std::cell::LazyCell::force(&*&raw const LOGIC_PAGE_56);
}
