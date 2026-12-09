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
pub struct GraphicViewPortClass {}
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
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
    pub String: *const libc::c_char,
    pub PrintFlags: u32,
    pub IsBlackBorder: u32,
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
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (*this).PrintFlags = (style as u32);
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_5((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_0))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_1)))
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
pub struct EditClass {
    pub String: *mut libc::c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub TextFlags: u32,
    pub EditFlags: i32,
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
    ) {
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).TextFlags).write(0_u32);
        (&raw mut (*this).EditFlags).write(0_i32);
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags = (((flags as i32) & (!(256))) as u32);
        (*this).EditFlags = (((1) | (2)) | (4));
        (unsafe { EditClass::Set_Text(this, text, max_len) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_0)) + (1));
            }
            if ((w) == (-1_i32)) {
                if ((libc::strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { String_Pixel_Width_5(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { Char_Pixel_Width_6(('X' as libc::c_char)) })
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_2)))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).IsReadOnly = 0;
        (*this).CNC_Kind = 4_u32;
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
            CNC_Record_AddTail_7(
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
        (unsafe { CNC_Record_DrawAll_8((forced as i32)) });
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
                CNC_Record_DrawVisit_9(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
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
        let mut key: i32 = (unsafe { CNC_Next_Input_10() });
        (unsafe { CNC_Record_Input_11((key as i32)) });
        return (key);
    }
}
impl ControlClass {}
impl ToggleClass {}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (*this).String = (unsafe { Text_String_12(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { String_Pixel_Width_5((*this).String) }) + (8));
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_0))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_1)))
                    + (2));
            }
        }
    }
}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Focus(this: *mut Self) {
        (unsafe { CNC_Record_EditFocus_13(((*this).CNC_ID as i32)) });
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
pub type DescriptionClass_DescriptionClassEnum = u32;
pub const DescriptionClass_DescriptionClassEnum_OPTION_WIDTH:
    DescriptionClass_DescriptionClassEnum = 216;
pub const DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT:
    DescriptionClass_DescriptionClassEnum = 122;
pub const DescriptionClass_DescriptionClassEnum_OPTION_X: DescriptionClass_DescriptionClassEnum =
    48;
pub const DescriptionClass_DescriptionClassEnum_OPTION_Y: DescriptionClass_DescriptionClassEnum =
    39;
pub const DescriptionClass_DescriptionClassEnum_TEXT_X: DescriptionClass_DescriptionClassEnum = 80;
pub const DescriptionClass_DescriptionClassEnum_TEXT_Y: DescriptionClass_DescriptionClassEnum = 71;
pub const DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS:
    DescriptionClass_DescriptionClassEnum = 1;
pub const DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL:
    DescriptionClass_DescriptionClassEnum = 2;
pub const DescriptionClass_DescriptionClassEnum_BUTTON_EDIT: DescriptionClass_DescriptionClassEnum =
    3;
pub const DescriptionClass_DescriptionClassEnum_BUTTON_X: DescriptionClass_DescriptionClassEnum =
    111;
pub const DescriptionClass_DescriptionClassEnum_BUTTON_Y: DescriptionClass_DescriptionClassEnum =
    141;
pub const DescriptionClass_DescriptionClassEnum_EDIT_Y: DescriptionClass_DescriptionClassEnum = 89;
pub const DescriptionClass_DescriptionClassEnum_EDIT_W: DescriptionClass_DescriptionClassEnum = 180;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DescriptionClass {}
impl DefaultConstructibleUnsafe for DescriptionClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for DescriptionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DescriptionClass = <DescriptionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl DescriptionClass {
    pub unsafe fn Process(this: *mut Self, mut string: *mut libc::c_char) {
        (unsafe {
            Set_Window_14(
                5,
                (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT as i32),
            )
        });
        (unsafe {
            Set_Logic_Page_15(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
        });
        object_unsafe!(
            optionsbtn,
            TextButtonClass(
                (DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as u32),
                23,
                ((((256) | (6)) | (16)) as u16),
                0,
                (DescriptionClass_DescriptionClassEnum_BUTTON_Y as i32),
                -1_i32,
                -1_i32,
                (false as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass(
                (DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL as u32),
                19,
                ((((256) | (6)) | (16)) as u16),
                0,
                (DescriptionClass_DescriptionClassEnum_BUTTON_Y as i32),
                -1_i32,
                -1_i32,
                (false as i32)
            )
        );
        cancelbtn.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
            + ((((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32)
                - (optionsbtn.Width))
                / (3))
                * (2)));
        optionsbtn.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
            + (((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32) - (optionsbtn.Width))
                / (3)));
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn, &mut cancelbtn) });
        object_unsafe!(
            edit,
            EditClass(
                (DescriptionClass_DescriptionClassEnum_BUTTON_EDIT as i32),
                string,
                31,
                6_u16,
                0,
                (DescriptionClass_DescriptionClassEnum_EDIT_Y as i32),
                (DescriptionClass_DescriptionClassEnum_EDIT_W as i32),
                -1_i32
            )
        );
        (unsafe { EditClass::Set_Focus(&raw mut edit) });
        {
            edit.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
                + (((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32) - (edit.Width))
                    / (2)));
            (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn, &mut edit) })
        };
        object_unsafe!(
            dialog,
            GadgetClass::construct_2(
                (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT as i32),
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            )
        );
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn, &mut dialog) });
        object_unsafe!(
            background,
            ControlClass(
                (DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as u32),
                0,
                0,
                320,
                200,
                (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                    | (GadgetClass_FlagEnum_RIGHTPRESS as i32)) as u32),
                (false as i32)
            )
        );
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn, &mut background) });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back_16() });
            if display {
                (unsafe { Window_Hide_Mouse_17(5) });
                (unsafe { Window_Box_18(5, BoxStyleEnum_BOXSTYLE_BORDER) });
                (unsafe {
                    Draw_Caption_19(
                        160,
                        (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                        (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                        (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut optionsbtn, true) });
                (unsafe { Window_Show_Mouse_20() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut optionsbtn) });
            'switch: {
                match { input } {
                    __v if __v == 13
                        || __v
                            == ((DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as i32)
                                | (32768)) =>
                    {
                        (unsafe { strtrim_21(string) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 27
                        || __v
                            == ((DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL as i32)
                                | (32768)) =>
                    {
                        (*string.offset((0) as isize)) = (Default::default() as libc::c_char);
                        (unsafe { strtrim_21(string) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v
                        == ((DescriptionClass_DescriptionClassEnum_BUTTON_EDIT as i32)
                            | (32768)) =>
                    {
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
