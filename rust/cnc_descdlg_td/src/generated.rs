use std::ffi::{c_char};
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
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
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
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
            crate::rec_add_tail(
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
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { crate::rec_draw_all((forced as i32)) });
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
                crate::rec_draw_visit(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
            });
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
        let mut key: i32 = (unsafe { crate::next_input() });
        (unsafe { crate::rec_input((key as i32)) });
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
    pub Peer: *mut GadgetClass,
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
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub IsBlackBorder: u32,
    pub String: *const c_char,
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
        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text_2(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((crate::FONT_HEIGHT)
                    + (crate::FONT_Y_SPACING))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            (*this).Height = (((crate::FONT_HEIGHT)
                + (crate::FONT_Y_SPACING))
                + (2));
        }
    }
pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { crate::text_string(text) }), resize)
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
    pub Peer: *mut GadgetClass,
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
        (&raw mut (*this).TextFlags).write(flags);
        (&raw mut (*this).EditFlags).write(style);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(0_i32);
        (&raw mut (*this).Length).write(0_i32);
        (&raw mut (*this).Color).write(3);
        (&raw mut (*this).IsReadOnly).write(0_i32);
        (unsafe { EditClass::Set_Text(this, text, max_len) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((crate::FONT_HEIGHT) + (2));
            }
            if ((w) == (-1_i32)) {
                if ((cnc_strlen(((*this).String).cast_const())) > (0_usize)) {
                    (*this).Width =
                        ((unsafe { crate::string_pixel_width(((*this).String).cast_const()) }) + (6));
                } else {
                    (*this).Width = ((((unsafe { crate::char_pixel_width(('X' as c_char)) })
                        + (crate::FONT_X_SPACING))
                        * (((*this).MaxLength) + (1)))
                        + (2));
                }
            }
        }
        (*this).IsReadOnly = 0;
        (*this).CNC_Kind = 4_u32;
    }
pub unsafe fn Set_Focus(this: *mut Self) {
        (unsafe { crate::rec_edit_focus(((*this).CNC_ID as i32)) });
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *mut c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = ((max_len) - (1));
        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut EditClass as *mut GadgetClass) });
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
#[derive(Copy, Clone)]
pub struct DescriptionClass {}
impl Default for DescriptionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DescriptionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl DescriptionClass {
    pub unsafe fn Process(this: *mut Self, mut string: *mut c_char) {
        (unsafe {
            crate::rec_set_window(
                5,
                (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT as i32),
            )
        });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        let mut optionsbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut optionsbtn, 
                (DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as u32),
                37,
                6_u16,
                0,
                (DescriptionClass_DescriptionClassEnum_BUTTON_Y as i32),
                -1_i32,
                -1_i32,
                (false as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn, 
                (DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL as u32),
                27,
                6_u16,
                0,
                (DescriptionClass_DescriptionClassEnum_BUTTON_Y as i32),
                -1_i32,
                -1_i32,
                (false as i32)
            );
        cancelbtn.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
            + ((((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32)
                - (optionsbtn.Width))
                / (3))
                * (2)));
        optionsbtn.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
            + (((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32) - (optionsbtn.Width))
                / (3)));
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, &mut cancelbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut edit: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut edit, 
                (DescriptionClass_DescriptionClassEnum_BUTTON_EDIT as i32),
                string,
                31,
                6_u16,
                0,
                (DescriptionClass_DescriptionClassEnum_EDIT_Y as i32),
                (DescriptionClass_DescriptionClassEnum_EDIT_W as i32),
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            );
        (unsafe { EditClass::Set_Focus(&raw mut edit) });
        {
            edit.X = ((DescriptionClass_DescriptionClassEnum_OPTION_X as i32)
                + (((DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32) - (edit.Width))
                    / (2)));
            (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, &mut edit as *mut EditClass as *mut GadgetClass) })
        };
        let mut dialog: GadgetClass = std::mem::zeroed();
    GadgetClass::construct_1(&raw mut dialog, 
                (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                (DescriptionClass_DescriptionClassEnum_OPTION_HEIGHT as i32),
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, &mut dialog) });
        let mut background: ControlClass = std::mem::zeroed();
    ControlClass::construct(&raw mut background, 
                (DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as u32),
                0,
                0,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*crate::seen_buff()),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw mut (*crate::seen_buff()),
                    )
                }),
                (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                    | (GadgetClass_FlagEnum_RIGHTPRESS as i32)) as u32),
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, &mut background as *mut ControlClass as *mut GadgetClass) });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if ((crate::ALL_SURFACES).SurfacesRestored
                != 0)
            {
                (crate::ALL_SURFACES).SurfacesRestored =
                    0;
                display = true;
            }
            (unsafe { crate::rec_call_back() });
            if display {
                (unsafe { crate::rec_hide_mouse(5) });
                (unsafe { crate::rec_box(5, BoxStyleEnum_BOXSTYLE_GREEN_BORDER) });
                (unsafe {
                    crate::rec_caption(
                        217,
                        (DescriptionClass_DescriptionClassEnum_OPTION_X as i32),
                        (DescriptionClass_DescriptionClassEnum_OPTION_Y as i32),
                        (DescriptionClass_DescriptionClassEnum_OPTION_WIDTH as i32),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, true) });
                (unsafe { crate::rec_show_mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
            'switch: {
                match { input } {
                    __v if __v == 4109
                        || __v
                            == ((DescriptionClass_DescriptionClassEnum_BUTTON_OPTIONS as i32)
                                | (32768)) =>
                    {
                        (unsafe { crate::strtrim(string) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 4123
                        || __v
                            == ((DescriptionClass_DescriptionClassEnum_BUTTON_CANCEL as i32)
                                | (32768)) =>
                    {
                        (*string.offset((0) as isize)) = (0 as c_char);
                        (unsafe { crate::strtrim(string) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v
                        == ((DescriptionClass_DescriptionClassEnum_BUTTON_EDIT as i32)
                            | (32768)) =>
                    {
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
