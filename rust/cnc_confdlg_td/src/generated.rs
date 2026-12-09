use std::ffi::{c_char};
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
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = 1_u32;
        (*this).IsPressed = 0_u32;
        (unsafe { crate::rec_turn_on(((*this).CNC_ID as i32)) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = 0_u32;
        (*this).IsPressed = 0_u32;
        (unsafe { crate::rec_turn_off(((*this).CNC_ID as i32)) });
    }
}

pub type ConfirmationClass_ConfirmationClassEnum = u32;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:
    ConfirmationClass_ConfirmationClassEnum = 1;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:
    ConfirmationClass_ConfirmationClassEnum = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConfirmationClass {}
impl Default for ConfirmationClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConfirmationClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl ConfirmationClass {
pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {
        return (unsafe { ConfirmationClass::Process_2(this, (unsafe { crate::text_string(text) })) });
    }
pub unsafe fn Process_2(this: *mut Self, mut string: *const c_char) -> bool {
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*crate::seen_buff()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        let mut buffer: [c_char; 240] = [(0 as c_char); 240];
        let mut result: i32 = (true as i32);
        let mut width: i32 = 0_i32;
        let mut bwidth: i32 = 0_i32;
        let mut bheight: i32 = 0_i32;
        let mut height: i32 = 0_i32;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 2] = [std::ptr::null_mut(); 2];
        (unsafe { cnc_strcpy(buffer.as_mut_ptr(), string) });
        (unsafe { crate::rec_text_print_int(0, 0, 0, 0, 0, (((6) | (16)) as u16)) });
        (unsafe {
            crate::rec_format_window_string(
                buffer.as_mut_ptr(),
                ((200) * (factor)),
                &mut width,
                &mut height,
            )
        });
        width += ((60) * (factor));
        height += ((60) * (factor));
        let mut x: i32 = ((((320) * (factor)) - (width)) / (2));
        let mut y: i32 = ((((200) * (factor)) - (height)) / (2));
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        bheight = (((crate::FONT_HEIGHT)
            + (crate::FONT_Y_SPACING))
            + (2));
        bwidth = ((if ((((unsafe { crate::string_pixel_width((unsafe { crate::text_string(1) })) }) + (8))
            as u32)
            > (30_u32))
        {
            (((unsafe { crate::string_pixel_width((unsafe { crate::text_string(1) })) }) + (8)) as u32)
        } else {
            (30_u32)
        }) as i32);
        let mut yesbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut yesbtn, 
                (ConfirmationClass_ConfirmationClassEnum_BUTTON_YES as u32),
                1,
                ((((6) | (512)) | (16)) as u16),
                ((x) + ((10) * (factor))),
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        let mut nobtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut nobtn, 
                (ConfirmationClass_ConfirmationClassEnum_BUTTON_NO as u32),
                2,
                ((((6) | (512)) | (16)) as u16),
                (((x) + (width)) - ((bwidth) + ((10) * (factor)))),
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut nobtn as *mut TextButtonClass as *mut GadgetClass, &mut yesbtn as *mut TextButtonClass as *mut GadgetClass) });
        curbutton = 1;
        buttons[(0) as usize] = (&mut yesbtn as *mut TextButtonClass);
        buttons[(1) as usize] = (&mut nobtn as *mut TextButtonClass);
        (unsafe { TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
        let mut dialog: GadgetClass = std::mem::zeroed();
    GadgetClass::construct_1(&raw mut dialog, 
                x,
                y,
                width,
                height,
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut dialog, &mut yesbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut background: ControlClass = std::mem::zeroed();
    ControlClass::construct(&raw mut background, 
                (ConfirmationClass_ConfirmationClassEnum_BUTTON_NO as u32),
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
        (unsafe { GadgetClass::Add_Tail(&raw mut background as *mut ControlClass as *mut GadgetClass, &mut yesbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut display: bool = true;
        let mut process: bool = true;
        pressed = false;
        'loop_: while process {
            if ((crate::GAME_TO_PLAY) == (0)) {
                (unsafe { crate::rec_call_back() });
            } else {
                if ((unsafe { crate::rec_main_loop() }) != 0) {
                    process = false;
                    result = (false as i32);
                }
            }
            if ((crate::ALL_SURFACES).SurfacesRestored
                != 0)
            {
                (crate::ALL_SURFACES).SurfacesRestored =
                    0;
                display = true;
            }
            if display {
                (unsafe { crate::rec_hide_mouse() });
                (unsafe { crate::rec_dialog_box(x, y, width, height) });
                (unsafe { crate::rec_caption(217, x, y, width) });
                (unsafe {
                    let _x: i32 = ((x) + ((20) * (factor)));
                    let _y: i32 = ((y) + ((30) * (factor)));
                    crate::rec_text_print_str(
                        (buffer.as_mut_ptr()).cast_const(),
                        _x,
                        _y,
                        3,
                        0,
                        ((((6) | (512)) | (16)) as u16),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut yesbtn as *mut TextButtonClass as *mut GadgetClass, true) });
                (unsafe { crate::rec_show_mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut yesbtn as *mut TextButtonClass as *mut GadgetClass) });
            'switch: {
                match { input } {
                    __v if __v
                        == ((ConfirmationClass_ConfirmationClassEnum_BUTTON_YES as i32)
                            | (32768)) =>
                    {
                        selection = (ConfirmationClass_ConfirmationClassEnum_BUTTON_YES as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4123)
                        || __v
                            == ((ConfirmationClass_ConfirmationClassEnum_BUTTON_NO as i32)
                                | (32768)) =>
                    {
                        selection = (ConfirmationClass_ConfirmationClassEnum_BUTTON_NO as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4100) => {
                        (unsafe {
                            TextButtonClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                        });
                        curbutton.postfix_dec();
                        if ((curbutton) < (0)) {
                            curbutton = ((anon_16_NUM_OF_BUTTONS as i32) - (1));
                        }
                        (unsafe {
                            TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                        });
                        break 'switch;
                    }
                    __v if __v == (4102) => {
                        (unsafe {
                            TextButtonClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                        });
                        curbutton.postfix_inc();
                        if ((curbutton) > ((anon_16_NUM_OF_BUTTONS as i32) - (1))) {
                            curbutton = 0;
                        }
                        (unsafe {
                            TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                        });
                        break 'switch;
                    }
                    __v if __v == (4109) => {
                        selection = ((curbutton)
                            + (ConfirmationClass_ConfirmationClassEnum_BUTTON_YES as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                'switch: {
                    match { selection } {
                        __v if __v
                            == ((ConfirmationClass_ConfirmationClassEnum_BUTTON_YES) as i32) =>
                        {
                            result = (true as i32);
                            process = false;
                            break 'switch;
                        }
                        __v if __v
                            == ((ConfirmationClass_ConfirmationClassEnum_BUTTON_NO) as i32) =>
                        {
                            result = (false as i32);
                            process = false;
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
                pressed = false;
            }
        }
        return ((result) != 0);
    }
}

pub type anon_16 = u32;
pub const anon_16_NUM_OF_BUTTONS: anon_16 = 2;
pub unsafe fn __cpp2rust_init_globals() {}
