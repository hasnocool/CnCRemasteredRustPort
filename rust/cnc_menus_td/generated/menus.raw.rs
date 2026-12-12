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
pub struct DDEServerClass {}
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
        (unsafe { CNC_Record_FlagRedraw_12(((*this).CNC_ID as i32)) });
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
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_Turn_13(((*this).CNC_ID as i32), 1) });
    }
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { CNC_Record_Turn_13(((*this).CNC_ID as i32), 0) });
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
                (*this).Width = ((unsafe { String_Pixel_Width_14((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_9))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_10)))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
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
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_16((forced as i32)) });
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
                CNC_Record_DrawVisit_17(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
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
        let mut key: i32 = (unsafe { CNC_Next_Input_18() });
        (unsafe { CNC_Record_Input_19((key as i32)) });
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
            (*this).Width = ((unsafe { String_Pixel_Width_14((*this).String) }) + (8));
            (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_9))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_10)))
                + (2));
        }
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_20(text) }), resize)
            });
        }
    }
}
pub unsafe fn Main_Menu_21(mut timeout: u32) -> i32 {
    let mut starty: i32 = ((25) * (2));
    let mut expansions: bool = ((unsafe { Expansion_Present_24() }) != 0);
    let mut input: i32 = 0_i32;
    let mut retval: i32 = 0_i32;
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 8] = [std::ptr::null_mut(); 8];
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut ystep: i32 = ((13) * (2));
    if expansions {
        ystep -= ((2) * (2));
    }
    object_unsafe!(
        expandbtn,
        TextButtonClass(
            (anon_23_BUTTON_EXPAND as u32),
            711,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_START_X as i32),
            starty,
            (anon_22_D_START_W as i32),
            (anon_22_D_START_H as i32),
            (false as i32)
        )
    );
    if expansions {
        starty += ystep;
    }
    object_unsafe!(
        startbtn,
        TextButtonClass(
            (anon_23_BUTTON_START as u32),
            25,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_START_X as i32),
            starty,
            (anon_22_D_START_W as i32),
            (anon_22_D_START_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        bonusbtn,
        TextButtonClass(
            (anon_23_BUTTON_BONUS as u32),
            749,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_BONUS_X as i32),
            starty,
            (anon_22_D_BONUS_W as i32),
            (anon_22_D_BONUS_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        internetbutton,
        TextButtonClass(
            (anon_23_BUTTON_INTERNET as u32),
            732,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_INTERNET_X as i32),
            starty,
            (anon_22_D_INTERNET_W as i32),
            (anon_22_D_INTERNET_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        loadbtn,
        TextButtonClass(
            (anon_23_BUTTON_LOAD as u32),
            53,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_LOAD_X as i32),
            starty,
            (anon_22_D_LOAD_W as i32),
            (anon_22_D_LOAD_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        multibtn,
        TextButtonClass(
            (anon_23_BUTTON_MULTI as u32),
            210,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_MULTI_X as i32),
            starty,
            (anon_22_D_MULTI_W as i32),
            (anon_22_D_MULTI_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        introbtn,
        TextButtonClass(
            (anon_23_BUTTON_INTRO as u32),
            26,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_INTRO_X as i32),
            starty,
            (anon_22_D_INTRO_W as i32),
            (anon_22_D_INTRO_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    object_unsafe!(
        exitbtn,
        TextButtonClass(
            (anon_23_BUTTON_EXIT as u32),
            64,
            (((((256) | (6)) | (16384)) | (16)) as u16),
            (anon_22_D_EXIT_X as i32),
            starty,
            (anon_22_D_EXIT_W as i32),
            (anon_22_D_EXIT_H as i32),
            (false as i32)
        )
    );
    starty += ystep;
    (unsafe {
        Set_Logic_Page_25(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
    });
    (unsafe { KeyboardClass::Clear() });
    commands = (&mut startbtn as *mut TextButtonClass);
    if expansions {
        (unsafe { GadgetClass::Add_Tail(&raw mut expandbtn, &mut (*commands)) });
    }
    (unsafe { GadgetClass::Add_Tail(&raw mut bonusbtn, &mut (*commands)) });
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
    let mut butt: i32 = 0;
    buttons[(butt.postfix_inc()) as usize] = (&mut expandbtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut startbtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut bonusbtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut internetbutton as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut loadbtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut multibtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut introbtn as *mut TextButtonClass);
    buttons[(butt.postfix_inc()) as usize] = (&mut exitbtn as *mut TextButtonClass);
    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
    (unsafe { KeyboardClass::Clear() });
    (unsafe { Fancy_Text_Print_26(0, 0, 0, 3_u32, 0_u32, ((((256) | (6)) | (16384)) | (16))) });
    'loop_: while ((unsafe { Get_Mouse_State_27() }) > (0)) {
        (unsafe { Show_Mouse_28() });
    }
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0)).SurfacesRestored = 0;
            display = true;
        }
        (unsafe { Call_Back_29() });
        if display {
            (unsafe {
                Load_Title_Screen_30(
                    c"HTITLE.PCX".as_ptr(),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2))
                        as *mut GraphicViewPortClass),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_3)),
                )
            });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_31() });
            (unsafe {
                Set_Logic_Page_25(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (unsafe {
                Dialog_Box_32(
                    (anon_22_D_DIALOG_X as i32),
                    (anon_22_D_DIALOG_Y as i32),
                    (anon_22_D_DIALOG_W as i32),
                    (anon_22_D_DIALOG_H as i32),
                )
            });
            (unsafe {
                Draw_Caption_33(
                    0,
                    (anon_22_D_DIALOG_X as i32),
                    (anon_22_D_DIALOG_Y as i32),
                    (anon_22_D_DIALOG_W as i32),
                )
            });
            (unsafe {
                Fancy_Text_Print_34(
                    c"V.%d%s".as_ptr(),
                    (((anon_22_D_DIALOG_X as i32) + (anon_22_D_DIALOG_W as i32)) - ((5) * (2))),
                    (((anon_22_D_DIALOG_Y as i32) + (anon_22_D_DIALOG_H as i32)) - ((10) * (2))),
                    13_u32,
                    0_u32,
                    (((1) | (64)) | (512)),
                    (unsafe { Version_Number_35() }),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut VersionText_6)),
                )
            });
            (unsafe { Hide_Mouse_36() });
            (unsafe { Blit_Hid_Page_To_Seen_Buff_31() });
            (unsafe { Show_Mouse_28() });
            (unsafe {
                Set_Logic_Page_25(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
            });
            (unsafe { GadgetClass::Draw_All(&raw mut startbtn, true) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_5)) == (320)) {}
            display = false;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_4)) != 0) {
                retval = -1_i32;
                process = false;
            }
        }
        if ((unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_7)),
            )
        }) != 0)
        {
            retval = ((anon_23_BUTTON_INTERNET as i32) - (anon_23_BUTTON_EXPAND as i32));
            process = false;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_23_BUTTON_EXPAND as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_INTERNET as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_START as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_BONUS as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_LOAD as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_MULTI as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_INTRO as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_23_BUTTON_EXIT as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_23_BUTTON_EXPAND as i32));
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
                            curbutton = 6;
                        }
                    } else {
                        if ((curbutton) < (1)) {
                            curbutton = 6;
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
                    if ((curbutton) > (6)) {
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
                    (unsafe { (*buttons[(curbutton) as usize]).Draw_Me((true as i32)) });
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
    return (retval);
}
pub type anon_22 = u32;
pub const anon_22_D_DIALOG_W: anon_22 = 304;
pub const anon_22_D_DIALOG_H: anon_22 = 272;
pub const anon_22_D_DIALOG_X: anon_22 = 170;
pub const anon_22_D_DIALOG_Y: anon_22 = 0;
pub const anon_22_D_DIALOG_CX: anon_22 = 322;
pub const anon_22_D_START_W: anon_22 = 250;
pub const anon_22_D_START_H: anon_22 = 18;
pub const anon_22_D_START_X: anon_22 = 196;
pub const anon_22_D_START_Y: anon_22 = 70;
pub const anon_22_D_BONUS_W: anon_22 = 250;
pub const anon_22_D_BONUS_H: anon_22 = 18;
pub const anon_22_D_BONUS_X: anon_22 = 196;
pub const anon_22_D_BONUS_Y: anon_22 = 0;
pub const anon_22_D_INTERNET_W: anon_22 = 250;
pub const anon_22_D_INTERNET_H: anon_22 = 18;
pub const anon_22_D_INTERNET_X: anon_22 = 196;
pub const anon_22_D_INTERNET_Y: anon_22 = 72;
pub const anon_22_D_LOAD_W: anon_22 = 250;
pub const anon_22_D_LOAD_H: anon_22 = 18;
pub const anon_22_D_LOAD_X: anon_22 = 196;
pub const anon_22_D_LOAD_Y: anon_22 = 106;
pub const anon_22_D_MULTI_W: anon_22 = 250;
pub const anon_22_D_MULTI_H: anon_22 = 18;
pub const anon_22_D_MULTI_X: anon_22 = 196;
pub const anon_22_D_MULTI_Y: anon_22 = 142;
pub const anon_22_D_INTRO_W: anon_22 = 250;
pub const anon_22_D_INTRO_H: anon_22 = 18;
pub const anon_22_D_INTRO_X: anon_22 = 196;
pub const anon_22_D_INTRO_Y: anon_22 = 178;
pub const anon_22_D_EXIT_W: anon_22 = 126;
pub const anon_22_D_EXIT_H: anon_22 = 18;
pub const anon_22_D_EXIT_X: anon_22 = 256;
pub const anon_22_D_EXIT_Y: anon_22 = 222;
pub type anon_23 = u32;
pub const anon_23_BUTTON_EXPAND: anon_23 = 200;
pub const anon_23_BUTTON_START: anon_23 = 201;
pub const anon_23_BUTTON_BONUS: anon_23 = 202;
pub const anon_23_BUTTON_INTERNET: anon_23 = 203;
pub const anon_23_BUTTON_LOAD: anon_23 = 204;
pub const anon_23_BUTTON_MULTI: anon_23 = 205;
pub const anon_23_BUTTON_INTRO: anon_23 = 206;
pub const anon_23_BUTTON_EXIT: anon_23 = 207;
pub unsafe fn __cpp2rust_init_globals() {}
