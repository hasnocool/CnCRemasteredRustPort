use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
pub unsafe fn Clear(this: *mut Self) {
        if (((*this).CNC_ID) == (2)) {
            (unsafe { CNC_Record_HiddenClear_69() });
        } else {
            (unsafe { CNC_Record_VisibleClear_70() });
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_const_char_ptr_ {
    Items: [*const c_char; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_const_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *const c_char) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Delete_3(this: *mut Self, object: *const *const c_char) -> i32 {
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
    pub unsafe fn ID(this: *mut Self, object: *const *const c_char) -> i32 {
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
    ) -> *const *const c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_char_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for DynamicVectorClass_FileEntryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_FileEntryClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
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
pub unsafe fn Set_Focus(this: *mut Self) {
        if !(*Focused_13_get_mut()).is_null() {
            (unsafe {
                GadgetClass::Flag_To_Redraw(
                    &raw mut (*(*Focused_13_get_mut())),
                )
            });
            (unsafe {
                GadgetClass::Clear_Focus(
                    &raw mut (*(*Focused_13_get_mut())),
                )
            });
        }
        (*this).Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*Focused_13_get_mut()) = this;
        (unsafe { CNC_Record_Focus_20(((*this).CNC_ID as i32)) });
    }
pub unsafe fn Clear_Focus(this: *mut Self) {
        if ((*Focused_13_get_mut()) == (this)) {
            (*this).Flags &= (!(GadgetClass_FlagEnum_KEYBOARD as i32) as u32);
            (*Focused_13_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (unsafe { CNC_Record_FlagList_21() });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (*gadget).IsToRepaint = (true as u32);
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (unsafe { (*gadget).Draw_Me((forced as i32)) });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_22() });
        (unsafe { CNC_Record_Input_23((key as i32)) });
        return (key);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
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
        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,
            x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).CNC_Kind = 1_u32;
        (*this).CNC_ID = id;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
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

    pub ID: u32,
    Peer: *mut GadgetClass,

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
        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,
            id, x, y, w, h, 5_u32, 1_i32);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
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

    pub ID: u32,
    Peer: *mut GadgetClass,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    IsBlackBorder: u32,
    String: *const c_char,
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
        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h);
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
                (*this).Height = (((*FontHeight_8_get_mut())
                    + (*FontYSpacing_9_get_mut()))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass) });
        if (resize) && (!((*this).String).is_null()) {
            (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).PrintFlags) });
            (*this).Width = ((unsafe { String_Pixel_Width_15((*this).String) }) + (8));
            (*this).Height = (((*FontHeight_8_get_mut())
                + (*FontYSpacing_9_get_mut()))
                + (2));
        }
    }
pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_24(text) }), resize)
            });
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
#[derive(Copy, Clone, Default)]
pub struct EditClass {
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

    pub ID: u32,
    Peer: *mut GadgetClass,

    pub TextFlags: u16,
    pub EditFlags: EditClass_EditStyle,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: i32,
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
        ControlClass::construct(this as *mut EditClass as *mut ControlClass,
            id as u32, x, y, w, h, 1_u32, 0_i32);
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
                    ((*FontHeight_8_get_mut()) + (2));
            }
            if ((w) == (-1_i32)) {
                if ((cnc_strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { String_Pixel_Width_15(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_16(('X' as c_char)) })
                        + (*FontXSpacing_10_get_mut()))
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
pub unsafe fn Set_Text(this: *mut Self, mut text: *mut c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = ((max_len) - (1));
        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut EditClass as *mut GadgetClass) });
        (unsafe { CNC_Record_EditText_25(((*this).String).cast_const(), max_len) });
    }
pub unsafe fn Set_Focus(this: *mut Self) {
        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Set_Focus(this as *mut EditClass as *mut GadgetClass) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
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

    pub ID: u32,
    Peer: *mut GadgetClass,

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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        ControlClass::construct(this as *mut ListClass as *mut ControlClass,
            id as u32, x, y, w, h, 0x105_u32, 0_i32);
        (&raw mut (*this).TextFlags).write(0_u16);

        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).TextFlags = flags;
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (unsafe { Fancy_Text_Print_14(0, 0, 0, 0, 0, (*this).TextFlags) });
        (*this).LineHeight = (((*FontHeight_8_get_mut())
            + (*FontYSpacing_9_get_mut()))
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
pub unsafe fn Add_Item(this: *mut Self, mut text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut (*this).List, &text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ListClass as *mut GadgetClass) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
            - (1));
    }
pub unsafe fn Remove_Item(this: *mut Self, mut text: *const c_char) {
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
pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const c_char {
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
#[derive(Copy, Clone)]
pub struct CCMessageBoxClass {}
impl Default for CCMessageBoxClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBoxClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileEntryClass {
    pub Descr: [c_char; 40],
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
                Descr: [(0 as c_char); 40],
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
#[derive(Clone)]
pub struct LoadOptionsClass {
    Style: LoadOptionsClass_OperationModeEnum,
    Files: DynamicVectorClass_FileEntryClass_ptr_,
}
impl LoadOptionsClass {
pub unsafe fn construct(this: *mut Self, mut style: LoadOptionsClass_OperationModeEnum) {
        (&raw mut (*this).Style).write(0_u32);

        (*this).Style = style;
        (unsafe { DynamicVectorClass_FileEntryClass_ptr_::Clear(&raw mut (*this).Files) });
    }
pub unsafe fn Process(this: *mut Self) -> i32 {
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*SeenBuff_2_get_mut()),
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
                &raw mut (*SeenBuff_2_get_mut()),
            )
        }) - (d_dialog_w))
            >> (1));
        let mut d_dialog_y: i32 = (((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut (*SeenBuff_2_get_mut()),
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
        let mut game_descr: [c_char; 40] = [(0 as c_char); 40];
        let mut fname: [c_char; 13] = [(0 as c_char); 13];
        let mut up_button: *const c_void = std::ptr::null();
        let mut down_button: *const c_void = std::ptr::null();
        if ((*InMainLoop_11_get_mut()) != 0) {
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
        let mut button: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button,
                (btn_id as u32),
                btn_txt,
                ((((6) | (256)) | (16)) as u16),
                d_button_x,
                d_button_y,
                d_button_w,
                -1_i32,
                (false as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn,
                (anon_28_BUTTON_CANCEL as u32),
                27,
                ((((6) | (256)) | (16)) as u16),
                d_cancel_x,
                d_cancel_y,
                d_cancel_w,
                -1_i32,
                (false as i32)
            );
        let mut listbtn: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut listbtn,
                (anon_28_BUTTON_LIST as i32),
                d_list_x,
                d_list_y,
                d_list_w,
                list_ht,
                (((6) | (16)) as u16),
                up_button,
                down_button
            );
        let mut editbtn: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut editbtn,
                (anon_28_BUTTON_EDIT as i32),
                game_descr.as_mut_ptr(),
                40,
                ((((6) | (16384)) | (16)) as u16),
                d_edit_x,
                d_edit_y,
                d_edit_w,
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            );
        (unsafe {
            Set_Logic_Page_30(&mut (*SeenBuff_2_get_mut()))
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
        commands = (&mut button as *mut TextButtonClass as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut TextButtonClass as *mut GadgetClass, commands as *mut GadgetClass) });
        (unsafe { GadgetClass::Add_Tail(&raw mut listbtn as *mut ListClass as *mut GadgetClass, commands as *mut GadgetClass) });
        if (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32)) {
            (unsafe { GadgetClass::Add_Tail(&raw mut editbtn as *mut EditClass as *mut GadgetClass, commands as *mut GadgetClass) });
            (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
        }
        let mut firsttime: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if ((*GameToPlay_0_get_mut()) == (0)) {
                (unsafe { Call_Back_32() });
            } else {
                if ((unsafe { Main_Loop_33() }) != 0) {
                    process = false;
                    cancel = true;
                }
            }
            if ((*AllSurfaces_1_get_mut()).SurfacesRestored
                != 0)
            {
                (*AllSurfaces_1_get_mut()).SurfacesRestored =
                    0;
                display = true;
            }
            if display {
                (unsafe { Hide_Mouse_34() });
                if ((*InMainLoop_11_get_mut()) != 0) {
                    (unsafe {
                        GraphicViewPortClass::Clear(
                            &raw mut (*HiddenPage_4_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass,
                        )
                    });
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*Map_12_get_mut()),
                            true,
                        )
                    });
                    (unsafe {
                        MapClass::Render(
                            &raw mut (*Map_12_get_mut()),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Clear(
                            &raw mut (*HiddenPage_4_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass,
                        )
                    });
                    (unsafe {
                        Load_Title_Screen_35(
                            c"HTITLE.PCX".as_ptr(),
                            (&raw mut (*HidPage_5_get_mut())
                                as *mut GraphicBufferClass),
                            (*Palette_6_get_mut()),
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
                    (unsafe { GadgetClass::Flag_List_To_Redraw(commands as *mut GadgetClass) });
                }
                (unsafe { Show_Mouse_39() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(commands as *mut GadgetClass) });
            if (firsttime)
                && (((*this).Style as i32) == (LoadOptionsClass_OperationModeEnum_SAVE as i32))
            {
                firsttime = false;
                (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut editbtn as *mut EditClass as *mut GadgetClass) });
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
                                        &raw mut (*VisiblePage_3_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass,
                                    )
                                });
                                (unsafe {
                                    Set_Palette_41(
                                        (*GamePalette_7_get_mut()),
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
                        if !(cnc_strlen((game_descr.as_mut_ptr()).cast_const()) != 0) {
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
                                crate::savegame_name(fname.as_mut_ptr(), game_num)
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
                                    cnc_strcpy(
                                        game_descr.as_mut_ptr(),
                                        (unsafe {
                                            ListClass::Get_Item(&raw const listbtn, game_idx)
                                        }),
                                    )
                                });
                            } else {
                                game_descr[(0) as usize] = (0 as c_char);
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
unsafe fn Clear_List(this: *mut Self, mut list: *mut ListClass) {
        let mut j: i32 = (unsafe { ListClass::Count(&raw mut (*list)) });
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (j)) {
            'for_body: {
                (unsafe {
                    let _text: *const c_char =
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
                    let mut __p = (*(unsafe {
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
unsafe fn Fill_List(this: *mut Self, mut list: *mut ListClass) {}
unsafe fn Num_From_Ext(this: *mut Self, mut fname: *mut c_char) -> i32 {
        let mut ext: [c_char; 256] = [(0 as c_char); 256];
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
            (unsafe { cnc_atoi((ext.as_mut_ptr().offset((1) as isize)).cast_const()) });
        return (num);
    }
unsafe fn Compare(mut p1: *const c_void, mut p2: *const c_void) -> i32 {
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

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RECORD_49_SyncCell<T>(T);
impl<T> std::ops::Deref for RECORD_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RECORD_49_SyncCell<T> {}
unsafe impl<T> Send for RECORD_49_SyncCell<T> {}

unsafe fn __static_init_RECORD_49() -> RECORD_49_SyncCell<CNC_LoadDlg_Record> {
    RECORD_49_SyncCell(unsafe {  <CNC_LoadDlg_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static RECORD_49: std::sync::OnceLock<RECORD_49_SyncCell<CNC_LoadDlg_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RECORD_49_get() -> &'static CNC_LoadDlg_Record {
    &RECORD_49.get_or_init(|| unsafe { __static_init_RECORD_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RECORD_49_get_mut() -> &'static mut CNC_LoadDlg_Record {
    let cell = RECORD_49.get_or_init(|| unsafe { __static_init_RECORD_49() });
    &mut (*(cell as *const RECORD_49_SyncCell<CNC_LoadDlg_Record> as *mut RECORD_49_SyncCell<CNC_LoadDlg_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_QUEUE_50_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_QUEUE_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_QUEUE_50_SyncCell<T> {}
unsafe impl<T> Send for INPUT_QUEUE_50_SyncCell<T> {}

unsafe fn __static_init_INPUT_QUEUE_50() -> INPUT_QUEUE_50_SyncCell<[i32; 16]> {
    INPUT_QUEUE_50_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static INPUT_QUEUE_50: std::sync::OnceLock<INPUT_QUEUE_50_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_50_get() -> &'static [i32; 16] {
    &INPUT_QUEUE_50.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_50_get_mut() -> &'static mut [i32; 16] {
    let cell = INPUT_QUEUE_50.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_50() });
    &mut (*(cell as *const INPUT_QUEUE_50_SyncCell<[i32; 16]> as *mut INPUT_QUEUE_50_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_HEAD_51_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_HEAD_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_HEAD_51_SyncCell<T> {}
unsafe impl<T> Send for INPUT_HEAD_51_SyncCell<T> {}

unsafe fn __static_init_INPUT_HEAD_51() -> INPUT_HEAD_51_SyncCell<i32> {
    INPUT_HEAD_51_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static INPUT_HEAD_51: std::sync::OnceLock<INPUT_HEAD_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_51_get() -> &'static i32 {
    &INPUT_HEAD_51.get_or_init(|| unsafe { __static_init_INPUT_HEAD_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_51_get_mut() -> &'static mut i32 {
    let cell = INPUT_HEAD_51.get_or_init(|| unsafe { __static_init_INPUT_HEAD_51() });
    &mut (*(cell as *const INPUT_HEAD_51_SyncCell<i32> as *mut INPUT_HEAD_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_TAIL_52_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_TAIL_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_TAIL_52_SyncCell<T> {}
unsafe impl<T> Send for INPUT_TAIL_52_SyncCell<T> {}

unsafe fn __static_init_INPUT_TAIL_52() -> INPUT_TAIL_52_SyncCell<i32> {
    INPUT_TAIL_52_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static INPUT_TAIL_52: std::sync::OnceLock<INPUT_TAIL_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_52_get() -> &'static i32 {
    &INPUT_TAIL_52.get_or_init(|| unsafe { __static_init_INPUT_TAIL_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_52_get_mut() -> &'static mut i32 {
    let cell = INPUT_TAIL_52.get_or_init(|| unsafe { __static_init_INPUT_TAIL_52() });
    &mut (*(cell as *const INPUT_TAIL_52_SyncCell<i32> as *mut INPUT_TAIL_52_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MESSAGE_QUEUE_53_SyncCell<T>(T);
impl<T> std::ops::Deref for MESSAGE_QUEUE_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MESSAGE_QUEUE_53_SyncCell<T> {}
unsafe impl<T> Send for MESSAGE_QUEUE_53_SyncCell<T> {}

unsafe fn __static_init_MESSAGE_QUEUE_53() -> MESSAGE_QUEUE_53_SyncCell<[i32; 16]> {
    MESSAGE_QUEUE_53_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static MESSAGE_QUEUE_53: std::sync::OnceLock<MESSAGE_QUEUE_53_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_QUEUE_53_get() -> &'static [i32; 16] {
    &MESSAGE_QUEUE_53.get_or_init(|| unsafe { __static_init_MESSAGE_QUEUE_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_QUEUE_53_get_mut() -> &'static mut [i32; 16] {
    let cell = MESSAGE_QUEUE_53.get_or_init(|| unsafe { __static_init_MESSAGE_QUEUE_53() });
    &mut (*(cell as *const MESSAGE_QUEUE_53_SyncCell<[i32; 16]> as *mut MESSAGE_QUEUE_53_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MESSAGE_HEAD_54_SyncCell<T>(T);
impl<T> std::ops::Deref for MESSAGE_HEAD_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MESSAGE_HEAD_54_SyncCell<T> {}
unsafe impl<T> Send for MESSAGE_HEAD_54_SyncCell<T> {}

unsafe fn __static_init_MESSAGE_HEAD_54() -> MESSAGE_HEAD_54_SyncCell<i32> {
    MESSAGE_HEAD_54_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MESSAGE_HEAD_54: std::sync::OnceLock<MESSAGE_HEAD_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_HEAD_54_get() -> &'static i32 {
    &MESSAGE_HEAD_54.get_or_init(|| unsafe { __static_init_MESSAGE_HEAD_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_HEAD_54_get_mut() -> &'static mut i32 {
    let cell = MESSAGE_HEAD_54.get_or_init(|| unsafe { __static_init_MESSAGE_HEAD_54() });
    &mut (*(cell as *const MESSAGE_HEAD_54_SyncCell<i32> as *mut MESSAGE_HEAD_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MESSAGE_TAIL_55_SyncCell<T>(T);
impl<T> std::ops::Deref for MESSAGE_TAIL_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MESSAGE_TAIL_55_SyncCell<T> {}
unsafe impl<T> Send for MESSAGE_TAIL_55_SyncCell<T> {}

unsafe fn __static_init_MESSAGE_TAIL_55() -> MESSAGE_TAIL_55_SyncCell<i32> {
    MESSAGE_TAIL_55_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MESSAGE_TAIL_55: std::sync::OnceLock<MESSAGE_TAIL_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_TAIL_55_get() -> &'static i32 {
    &MESSAGE_TAIL_55.get_or_init(|| unsafe { __static_init_MESSAGE_TAIL_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MESSAGE_TAIL_55_get_mut() -> &'static mut i32 {
    let cell = MESSAGE_TAIL_55.get_or_init(|| unsafe { __static_init_MESSAGE_TAIL_55() });
    &mut (*(cell as *const MESSAGE_TAIL_55_SyncCell<i32> as *mut MESSAGE_TAIL_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_2_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_2_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_2_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_2() -> SeenBuff_2_SyncCell<GraphicViewPortClass> {
    SeenBuff_2_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_2: std::sync::OnceLock<SeenBuff_2_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_2_get() -> &'static GraphicViewPortClass {
    &SeenBuff_2.get_or_init(|| unsafe { __static_init_SeenBuff_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_2_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_2.get_or_init(|| unsafe { __static_init_SeenBuff_2() });
    &mut (*(cell as *const SeenBuff_2_SyncCell<GraphicViewPortClass> as *mut SeenBuff_2_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_3_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_3_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_3_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_3() -> VisiblePage_3_SyncCell<GraphicBufferClass> {
    VisiblePage_3_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static VisiblePage_3: std::sync::OnceLock<VisiblePage_3_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_3_get() -> &'static GraphicBufferClass {
    &VisiblePage_3.get_or_init(|| unsafe { __static_init_VisiblePage_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_3_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_3.get_or_init(|| unsafe { __static_init_VisiblePage_3() });
    &mut (*(cell as *const VisiblePage_3_SyncCell<GraphicBufferClass> as *mut VisiblePage_3_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_4_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_4_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_4_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_4() -> HiddenPage_4_SyncCell<GraphicBufferClass> {
    HiddenPage_4_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HiddenPage_4: std::sync::OnceLock<HiddenPage_4_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_4_get() -> &'static GraphicBufferClass {
    &HiddenPage_4.get_or_init(|| unsafe { __static_init_HiddenPage_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_4_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_4.get_or_init(|| unsafe { __static_init_HiddenPage_4() });
    &mut (*(cell as *const HiddenPage_4_SyncCell<GraphicBufferClass> as *mut HiddenPage_4_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_5_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_5_SyncCell<T> {}
unsafe impl<T> Send for HidPage_5_SyncCell<T> {}

unsafe fn __static_init_HidPage_5() -> HidPage_5_SyncCell<GraphicBufferClass> {
    HidPage_5_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_5: std::sync::OnceLock<HidPage_5_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_5_get() -> &'static GraphicBufferClass {
    &HidPage_5.get_or_init(|| unsafe { __static_init_HidPage_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_5_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_5.get_or_init(|| unsafe { __static_init_HidPage_5() });
    &mut (*(cell as *const HidPage_5_SyncCell<GraphicBufferClass> as *mut HidPage_5_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_1_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_1_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_1_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_1() -> AllSurfaces_1_SyncCell<SurfaceMonitorClass> {
    AllSurfaces_1_SyncCell(unsafe {  <SurfaceMonitorClass>::default()
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_1: std::sync::OnceLock<AllSurfaces_1_SyncCell<SurfaceMonitorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_1_get() -> &'static SurfaceMonitorClass {
    &AllSurfaces_1.get_or_init(|| unsafe { __static_init_AllSurfaces_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_1_get_mut() -> &'static mut SurfaceMonitorClass {
    let cell = AllSurfaces_1.get_or_init(|| unsafe { __static_init_AllSurfaces_1() });
    &mut (*(cell as *const AllSurfaces_1_SyncCell<SurfaceMonitorClass> as *mut AllSurfaces_1_SyncCell<SurfaceMonitorClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_12_SyncCell<T> {}
unsafe impl<T> Send for Map_12_SyncCell<T> {}

unsafe fn __static_init_Map_12() -> Map_12_SyncCell<MapClass> {
    Map_12_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_12: std::sync::OnceLock<Map_12_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_12_get() -> &'static MapClass {
    &Map_12.get_or_init(|| unsafe { __static_init_Map_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_12_get_mut() -> &'static mut MapClass {
    let cell = Map_12.get_or_init(|| unsafe { __static_init_Map_12() });
    &mut (*(cell as *const Map_12_SyncCell<MapClass> as *mut Map_12_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_6_SyncCell<T> {}
unsafe impl<T> Send for Palette_6_SyncCell<T> {}

unsafe fn __static_init_Palette_6() -> Palette_6_SyncCell<*mut c_void> {
    Palette_6_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Palette_6: std::sync::OnceLock<Palette_6_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_6_get() -> &'static *mut c_void {
    &Palette_6.get_or_init(|| unsafe { __static_init_Palette_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_6_get_mut() -> &'static mut *mut c_void {
    let cell = Palette_6.get_or_init(|| unsafe { __static_init_Palette_6() });
    &mut (*(cell as *const Palette_6_SyncCell<*mut c_void> as *mut Palette_6_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_7_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_7_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_7_SyncCell<T> {}

unsafe fn __static_init_GamePalette_7() -> GamePalette_7_SyncCell<*mut c_void> {
    GamePalette_7_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static GamePalette_7: std::sync::OnceLock<GamePalette_7_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_7_get() -> &'static *mut c_void {
    &GamePalette_7.get_or_init(|| unsafe { __static_init_GamePalette_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_7_get_mut() -> &'static mut *mut c_void {
    let cell = GamePalette_7.get_or_init(|| unsafe { __static_init_GamePalette_7() });
    &mut (*(cell as *const GamePalette_7_SyncCell<*mut c_void> as *mut GamePalette_7_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMainLoop_11_SyncCell<T>(T);
impl<T> std::ops::Deref for InMainLoop_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMainLoop_11_SyncCell<T> {}
unsafe impl<T> Send for InMainLoop_11_SyncCell<T> {}

unsafe fn __static_init_InMainLoop_11() -> InMainLoop_11_SyncCell<i32> {
    InMainLoop_11_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InMainLoop_11: std::sync::OnceLock<InMainLoop_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_11_get() -> &'static i32 {
    &InMainLoop_11.get_or_init(|| unsafe { __static_init_InMainLoop_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_11_get_mut() -> &'static mut i32 {
    let cell = InMainLoop_11.get_or_init(|| unsafe { __static_init_InMainLoop_11() });
    &mut (*(cell as *const InMainLoop_11_SyncCell<i32> as *mut InMainLoop_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_0_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_0_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_0_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_0() -> GameToPlay_0_SyncCell<i32> {
    GameToPlay_0_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_0: std::sync::OnceLock<GameToPlay_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_0_get() -> &'static i32 {
    &GameToPlay_0.get_or_init(|| unsafe { __static_init_GameToPlay_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_0_get_mut() -> &'static mut i32 {
    let cell = GameToPlay_0.get_or_init(|| unsafe { __static_init_GameToPlay_0() });
    &mut (*(cell as *const GameToPlay_0_SyncCell<i32> as *mut GameToPlay_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_8_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_8_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_8_SyncCell<T> {}

unsafe fn __static_init_FontHeight_8() -> FontHeight_8_SyncCell<i32> {
    FontHeight_8_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static FontHeight_8: std::sync::OnceLock<FontHeight_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_8_get() -> &'static i32 {
    &FontHeight_8.get_or_init(|| unsafe { __static_init_FontHeight_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_8_get_mut() -> &'static mut i32 {
    let cell = FontHeight_8.get_or_init(|| unsafe { __static_init_FontHeight_8() });
    &mut (*(cell as *const FontHeight_8_SyncCell<i32> as *mut FontHeight_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_9_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_9_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_9_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_9() -> FontYSpacing_9_SyncCell<i32> {
    FontYSpacing_9_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_9: std::sync::OnceLock<FontYSpacing_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_9_get() -> &'static i32 {
    &FontYSpacing_9.get_or_init(|| unsafe { __static_init_FontYSpacing_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_9_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_9.get_or_init(|| unsafe { __static_init_FontYSpacing_9() });
    &mut (*(cell as *const FontYSpacing_9_SyncCell<i32> as *mut FontYSpacing_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_10_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_10_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_10_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_10() -> FontXSpacing_10_SyncCell<i32> {
    FontXSpacing_10_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_10: std::sync::OnceLock<FontXSpacing_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_10_get() -> &'static i32 {
    &FontXSpacing_10.get_or_init(|| unsafe { __static_init_FontXSpacing_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_10_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_10.get_or_init(|| unsafe { __static_init_FontXSpacing_10() });
    &mut (*(cell as *const FontXSpacing_10_SyncCell<i32> as *mut FontXSpacing_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_13_SyncCell<T> {}
unsafe impl<T> Send for Focused_13_SyncCell<T> {}

unsafe fn __static_init_Focused_13() -> Focused_13_SyncCell<*mut GadgetClass> {
    Focused_13_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Focused_13: std::sync::OnceLock<Focused_13_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_13_get() -> &'static *mut GadgetClass {
    &Focused_13.get_or_init(|| unsafe { __static_init_Focused_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_13_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_13.get_or_init(|| unsafe { __static_init_Focused_13() });
    &mut (*(cell as *const Focused_13_SyncCell<*mut GadgetClass> as *mut Focused_13_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LOGIC_PAGE_56_SyncCell<T>(T);
impl<T> std::ops::Deref for LOGIC_PAGE_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LOGIC_PAGE_56_SyncCell<T> {}
unsafe impl<T> Send for LOGIC_PAGE_56_SyncCell<T> {}

unsafe fn __static_init_LOGIC_PAGE_56() -> LOGIC_PAGE_56_SyncCell<*mut GraphicViewPortClass> {
    LOGIC_PAGE_56_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LOGIC_PAGE_56: std::sync::OnceLock<LOGIC_PAGE_56_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_56_get() -> &'static *mut GraphicViewPortClass {
    &LOGIC_PAGE_56.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_56_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LOGIC_PAGE_56.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_56() });
    &mut (*(cell as *const LOGIC_PAGE_56_SyncCell<*mut GraphicViewPortClass> as *mut LOGIC_PAGE_56_SyncCell<*mut GraphicViewPortClass>)).0
}
pub unsafe fn CNC_LoadDlg_Record_Get_57() -> *const CNC_LoadDlg_Record {
    return (&raw mut (*RECORD_49_get_mut())
        as *mut CNC_LoadDlg_Record)
        .cast_const();
}
pub unsafe fn CNC_LoadDlg_Record_Reset_58() {
    (*SeenBuff_2_get_mut()).Width = 320;
    (*SeenBuff_2_get_mut()).Height = 200;
    (*SeenBuff_2_get_mut()).CNC_ID = 0;
    (*VisiblePage_3_get_mut()).Width = 320;
    (*VisiblePage_3_get_mut()).Height = 200;
    (*VisiblePage_3_get_mut()).CNC_ID = 1;
    (*HiddenPage_4_get_mut()).Width = 320;
    (*HiddenPage_4_get_mut()).Height = 200;
    (*HiddenPage_4_get_mut()).CNC_ID = 2;
    (*HidPage_5_get_mut()).Width = 320;
    (*HidPage_5_get_mut()).Height = 200;
    (*HidPage_5_get_mut()).CNC_ID = 3;
    (*LOGIC_PAGE_56_get_mut()) =
        (&raw mut (*SeenBuff_2_get_mut())
            as *mut GraphicViewPortClass);
    (*InMainLoop_11_get_mut()) = 0;
    (*GameToPlay_0_get_mut()) = 0;
    (*FontHeight_8_get_mut()) = 8;
    (*FontYSpacing_9_get_mut()) = 2;
    (*FontXSpacing_10_get_mut()) = 1;
    (*Palette_6_get_mut()) = std::ptr::null_mut();
    (*GamePalette_7_get_mut()) = std::ptr::null_mut();
    (*RECORD_49_get_mut()) = <CNC_LoadDlg_Record>::default();
    (*INPUT_HEAD_51_get_mut()) = 0;
    (*INPUT_TAIL_52_get_mut()) = 0;
    (*MESSAGE_HEAD_54_get_mut()) = 0;
    (*MESSAGE_TAIL_55_get_mut()) = 0;
}
pub unsafe fn CNC_LoadDlg_Push_Input_59(mut key: i32) {
    (*INPUT_QUEUE_50_get_mut())
        [((*INPUT_TAIL_52_get_mut()) % (16)) as usize] = key;
    (*INPUT_TAIL_52_get_mut()).postfix_inc();
}
pub unsafe fn CNC_LoadDlg_Push_Message_60(mut result: i32) {
    (*MESSAGE_QUEUE_53_get_mut())
        [((*MESSAGE_TAIL_55_get_mut()) % (16)) as usize] =
        result;
    (*MESSAGE_TAIL_55_get_mut()).postfix_inc();
}
pub unsafe fn CNC_Next_Input_22() -> i32 {
    if ((*INPUT_HEAD_51_get_mut())
        == (*INPUT_TAIL_52_get_mut()))
    {
        return (0);
    }
    let mut key: i32 = (*INPUT_QUEUE_50_get_mut())
        [((*INPUT_HEAD_51_get_mut()) % (16)) as usize];
    (*INPUT_HEAD_51_get_mut()).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_Message_61(mut text: i32) {
    if (((*RECORD_49_get_mut()).MessageCalls) < (8)) {
        (*RECORD_49_get_mut()).MessageText
            [((*RECORD_49_get_mut()).MessageCalls) as usize] =
            text;
    }
    (*RECORD_49_get_mut())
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
    if (((*RECORD_49_get_mut()).AddTailCalls) < (8)) {
        let mut i: i32 = (*RECORD_49_get_mut()).AddTailCalls;
        (*RECORD_49_get_mut()).AddTailThisID[(i) as usize] =
            this_id;
        (*RECORD_49_get_mut()).AddTailListID[(i) as usize] =
            list_id;
        (*RECORD_49_get_mut()).AddTailThisX[(i) as usize] =
            this_x;
        (*RECORD_49_get_mut()).AddTailThisY[(i) as usize] =
            this_y;
        (*RECORD_49_get_mut()).AddTailThisW[(i) as usize] =
            this_w;
        (*RECORD_49_get_mut()).AddTailThisH[(i) as usize] =
            this_h;
        (*RECORD_49_get_mut()).AddTailListX[(i) as usize] =
            list_x;
        (*RECORD_49_get_mut()).AddTailListY[(i) as usize] =
            list_y;
        (*RECORD_49_get_mut()).AddTailListW[(i) as usize] =
            list_w;
        (*RECORD_49_get_mut()).AddTailListH[(i) as usize] =
            list_h;
    }
    (*RECORD_49_get_mut())
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_FlagList_21() {
    (*RECORD_49_get_mut())
        .FlagListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_23(mut key: i32) {
    if (((*RECORD_49_get_mut()).InputCalls) < (8)) {
        (*RECORD_49_get_mut()).InputKeys
            [((*RECORD_49_get_mut()).InputCalls) as usize] =
            key;
    }
    (*RECORD_49_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SetLogicPage_62(mut page: i32) {
    if (((*RECORD_49_get_mut()).SetLogicCalls) < (8)) {
        (*RECORD_49_get_mut()).SetLogicPages
            [((*RECORD_49_get_mut()).SetLogicCalls)
                as usize] = page;
    }
    (*RECORD_49_get_mut())
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ListCtor_18(
    mut width: i32,
    mut height: i32,
    mut line_height: i32,
    mut line_count: i32,
) {
    (*RECORD_49_get_mut())
        .ListCtorCalls
        .postfix_inc();
    (*RECORD_49_get_mut()).ListWidth = width;
    (*RECORD_49_get_mut()).ListHeight = height;
    (*RECORD_49_get_mut()).ListLineHeight = line_height;
    (*RECORD_49_get_mut()).ListLineCount = line_count;
}
pub unsafe fn CNC_Record_EditCtor_17(mut width: i32, mut height: i32) {
    (*RECORD_49_get_mut())
        .EditCtorCalls
        .postfix_inc();
    (*RECORD_49_get_mut()).EditWidth = width;
    (*RECORD_49_get_mut()).EditHeight = height;
}
pub unsafe fn CNC_Record_EditText_25(mut text: *const c_char, mut max_len: i32) {
    if (((*RECORD_49_get_mut()).EditTextCalls) < (8)) {
        (*RECORD_49_get_mut()).EditTextLen
            [((*RECORD_49_get_mut()).EditTextCalls)
                as usize] = ((cnc_strlen(text)) as i32);
    }
    (*RECORD_49_get_mut())
        .EditTextCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Focus_20(mut id: i32) {
    if (((*RECORD_49_get_mut()).FocusCalls) < (8)) {
        (*RECORD_49_get_mut()).FocusID
            [((*RECORD_49_get_mut()).FocusCalls) as usize] =
            id;
    }
    (*RECORD_49_get_mut())
        .FocusCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_EditFlagToRedraw_63() {
    (*RECORD_49_get_mut())
        .EditFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_64(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*RECORD_49_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*RECORD_49_get_mut()).DialogX = x;
    (*RECORD_49_get_mut()).DialogY = y;
    (*RECORD_49_get_mut()).DialogW = w;
    (*RECORD_49_get_mut()).DialogH = h;
}
pub unsafe fn CNC_Record_Caption_65(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*RECORD_49_get_mut())
        .CaptionCalls
        .postfix_inc();
    (*RECORD_49_get_mut()).CaptionID = id;
    (*RECORD_49_get_mut()).CaptionX = x;
    (*RECORD_49_get_mut()).CaptionY = y;
    (*RECORD_49_get_mut()).CaptionW = w;
}
pub unsafe fn CNC_Record_Fancy_66(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*RECORD_49_get_mut())
        .FancyCalls
        .postfix_inc();
    (*RECORD_49_get_mut()).FancyText = text;
    (*RECORD_49_get_mut()).FancyX = x;
    (*RECORD_49_get_mut()).FancyY = y;
    (*RECORD_49_get_mut()).FancyFore = fore;
    (*RECORD_49_get_mut()).FancyBack = back;
    (*RECORD_49_get_mut()).FancyFlags = flags;
}
pub unsafe fn CNC_Record_HideMouse_67() {
    (*RECORD_49_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_68() {
    (*RECORD_49_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_HiddenClear_69() {
    (*RECORD_49_get_mut())
        .HiddenClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_VisibleClear_70() {
    (*RECORD_49_get_mut())
        .VisibleClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapFlag_71(mut _a0: bool) {
    (*RECORD_49_get_mut())
        .MapFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapRender_72() {
    (*RECORD_49_get_mut())
        .MapRenderCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Title_73() {
    (*RECORD_49_get_mut())
        .TitleCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BlitHid_74() {
    (*RECORD_49_get_mut())
        .BlitHidCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Palette_75() {
    (*RECORD_49_get_mut())
        .PaletteCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_LoadGame_76(mut _a0: i32) {
    (*RECORD_49_get_mut())
        .LoadGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_SaveGame_77(mut number: i32, mut description: *const c_char) {
    (*RECORD_49_get_mut())
        .SaveGameCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DiskSpace_78(mut _a0: i32) {
    (*RECORD_49_get_mut())
        .DiskSpaceCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Unlink_79(mut _a0: *const c_char) {
    (*RECORD_49_get_mut())
        .UnlinkCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Sprintf_80(mut _a0: *const c_char) {
    (*RECORD_49_get_mut())
        .SprintfCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ClearListRemove_26() {
    (*RECORD_49_get_mut())
        .ClearListRemoves
        .postfix_inc();
}
pub unsafe fn CNC_Record_GetItem_27(mut index: i32) {
    (*RECORD_49_get_mut())
        .GetItemCalls
        .postfix_inc();
}

pub unsafe fn Set_Logic_Page_30(page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    (unsafe { CNC_Record_SetLogicPage_62((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_56_get_mut());
    (*LOGIC_PAGE_56_get_mut()) = (page);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_81(mut page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    if (page).is_null() {
        return std::ptr::null_mut();
    }
    (unsafe { CNC_Record_SetLogicPage_62((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_56_get_mut());
    (*LOGIC_PAGE_56_get_mut()) = page;
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Hires_Retrieve_29(mut name: *const c_char) -> *const c_void {
    return ((name) as *const c_void);
}
pub unsafe fn Load_Title_Screen_35(
    mut _a0: *const c_char,
    mut _a1: *mut GraphicBufferClass,
    mut _a2: *mut c_void,
) {
    (unsafe { CNC_Record_Title_73() });
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_36() {
    (unsafe { CNC_Record_BlitHid_74() });
}
pub unsafe fn Set_Palette_41(mut _a0: *mut c_void) {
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
pub unsafe fn Text_String_24(mut text: i32) -> *const c_char {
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
pub unsafe fn String_Pixel_Width_15(mut text: *const c_char) -> i32 {
    return ((6) * ((cnc_strlen(text)) as i32));
}
pub unsafe fn Char_Pixel_Width_16(mut _a0: c_char) -> i32 {
    return (6);
}
impl MapClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (unsafe { CNC_Record_MapFlag_71(complete) });
    }
pub unsafe fn Render(this: *mut Self) {
        (unsafe { CNC_Record_MapRender_72() });
    }
}

pub unsafe fn Load_Game_40(mut number: i32) -> i32 {
    (unsafe { CNC_Record_LoadGame_76(number) });
    return (0);
}
pub unsafe fn Save_Game_43(mut number: i32, mut description: *mut c_char) -> i32 {
    (unsafe { CNC_Record_SaveGame_77(number, (description).cast_const()) });
    return (0);
}
pub unsafe fn Disk_Space_Available_42() -> i32 {
    (unsafe { CNC_Record_DiskSpace_78(0) });
    return (100000000);
}
pub unsafe fn unlink_45(mut path: *const c_char) -> i32 {
    (unsafe { CNC_Record_Unlink_79(path) });
    return (0);
}
pub unsafe fn CCMessageBox_31() -> CCMessageBoxClass {
    return ({
        let mut __v: CCMessageBoxClass = std::mem::zeroed();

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
        if ((*MESSAGE_HEAD_54_get_mut())
            == (*MESSAGE_TAIL_55_get_mut()))
        {
            return (0);
        }
        let mut result: i32 = (*MESSAGE_QUEUE_53_get_mut())
            [((*MESSAGE_HEAD_54_get_mut()) % (16)) as usize];
        (*MESSAGE_HEAD_54_get_mut()).postfix_inc();
        return (result);
    }
}
pub unsafe fn _splitpath_47(
    mut path: *const c_char,
    mut _a1: *mut c_char,
    mut _a2: *mut c_char,
    mut _a3: *mut c_char,
    mut ext: *mut c_char,
) {
    let mut dot: *const c_char = std::ptr::null();
    let mut scan: *const c_char = path;
    'loop_: while ((*scan) != 0) {
        if (((*scan) as i32) == (('.' as c_char) as i32)) {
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
        (*ext.offset((i) as isize)) = (0 as c_char);
    } else {
        (*ext.offset((0) as isize)) = (0 as c_char);
    }
}
pub unsafe fn cnc_atoi(mut text: *const c_char) -> i32 {
    let mut value: i32 = 0;
    let mut sign: i32 = 1;
    if (((*text) as i32) == (('-' as c_char) as i32)) {
        sign = -1_i32;
        text.postfix_inc();
    }
    'loop_: while (((*text) as i32) >= (('0' as c_char) as i32))
        && (((*text) as i32) <= (('9' as c_char) as i32))
    {
        value = (((value) * (10)) + (((*text) as i32) - (('0' as c_char) as i32)));
        text.postfix_inc();
    }
    return ((value) * (sign));
}
pub unsafe fn __cpp2rust_init_globals() {
    *RECORD_49_get();
    *INPUT_QUEUE_50_get();
    *INPUT_HEAD_51_get();
    *INPUT_TAIL_52_get();
    *MESSAGE_QUEUE_53_get();
    *MESSAGE_HEAD_54_get();
    *MESSAGE_TAIL_55_get();
    *SeenBuff_2_get();
    *VisiblePage_3_get();
    *HiddenPage_4_get();
    *HidPage_5_get();
    *AllSurfaces_1_get();
    *Map_12_get();
    *Palette_6_get();
    *GamePalette_7_get();
    *InMainLoop_11_get();
    *GameToPlay_0_get();
    *FontHeight_8_get();
    *FontYSpacing_9_get();
    *FontXSpacing_10_get();
    *Focused_13_get();
    *LOGIC_PAGE_56_get();
}
