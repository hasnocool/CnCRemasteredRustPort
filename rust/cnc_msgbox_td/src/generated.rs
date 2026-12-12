use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CountDownTimerClass {
    DelayTime: i32,
    Accumulated: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
            (*this).Flags |= (((1) | (4)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Add(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _list_id: i32 = ((*list).CNC_ID as i32);
            CNC_Record_Add_9(_this_id, _list_id)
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
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_10((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me(if forced { 1 } else { 0 }) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                CNC_Record_DrawVisit_11(_kind, _id, _x, _y, _w, _h, redrew)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_12() });
        (unsafe { CNC_Record_Input_13((key as i32)) });
        return (key);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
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
        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,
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
            id, x, y, w, h, 5_u32, 1);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(this as *mut ToggleClass as *mut GadgetClass)) });
        (unsafe { CNC_Record_TurnOn_14(((*this).CNC_ID as i32)) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(this as *mut ToggleClass as *mut GadgetClass)) });
        (unsafe { CNC_Record_TurnOff_15(((*this).CNC_ID as i32)) });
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

    pub IsBlackBorder: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
}
impl TextButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: *const c_char,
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
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe { Fancy_Text_Print_7(0, 0, 0, 0, 0, (*this).PrintFlags) });
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_8((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*FontHeight_3_get_mut())
                    + (*FontYSpacing_4_get_mut()))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut TextButtonClass as *mut GadgetClass), forced) });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCMessageBox {
    pub Caption: i32,
}
impl CCMessageBox {
pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(0_i32);
        (*this).Caption = caption;
    }
pub unsafe fn Process_2(
        this: *mut Self,
        mut msg: *const c_char,
        mut b1txt: *const c_char,
        mut b2txt: *const c_char,
        mut b3txt: *const c_char,
        mut preserve: bool,
    ) -> i32 {
        let mut buffer: [c_char; 511] = [(0 as c_char); 511];
        let mut retval: i32 = 0_i32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 3] = [std::ptr::null_mut(); 3];
        let mut back: *mut c_void = std::ptr::null_mut();
        let mut display: i32 = 0_i32;
        let mut realval: [i32; 5] = [0_i32; 5];
        let mut seen_buff_save: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut seen_buff_save,
                (unsafe {
                    GraphicBufferClass::Get_Width(
                        &raw mut (*VisiblePage_2_get_mut()),
                    )
                }),
                (unsafe {
                    GraphicBufferClass::Get_Height(
                        &raw mut (*VisiblePage_2_get_mut()),
                    )
                }),
                std::ptr::null_mut()
            );
        let mut factor: i32 = if ((unsafe {
            GraphicBufferClass::Get_Width(
                &raw mut (*SeenBuff_1_get_mut()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        if (!(b1txt).is_null()) && (((*b1txt) as i32) == (('\0' as c_char) as i32)) {
            b1txt = std::ptr::null();
        }
        if (!(b2txt).is_null()) && (((*b2txt) as i32) == (('\0' as c_char) as i32)) {
            b2txt = std::ptr::null();
        }
        if (!(b3txt).is_null()) && (((*b3txt) as i32) == (('\0' as c_char) as i32)) {
            b3txt = std::ptr::null();
        }
        (unsafe { Fancy_Text_Print_7(0, 0, 0, 0, 0, (((6) | (16)) as u16)) });
        let mut b1char: c_char = (0 as c_char);
        let mut b2char: c_char = (0 as c_char);
        let mut b3char: c_char = (0 as c_char);
        let mut bwidth: i32 = 0_i32;
        let mut bheight: i32 = 0_i32;
        let mut numbuttons: i32 = 0;
        if !(b1txt).is_null() {
            b1char = (({
                let mut __tmp_0 = { ((*b1txt.offset((0) as isize)) as i32) };
                if (0..=255).contains(&__tmp_0) {
                    (__tmp_0 as u8).to_ascii_uppercase() as i32
                } else {
                    __tmp_0
                }
            }) as c_char);
            bheight = (((*FontHeight_3_get_mut())
                + (*FontYSpacing_4_get_mut()))
                + ((2) * (factor)));
            bwidth = ((if ((((unsafe { String_Pixel_Width_8(b1txt) }) + ((8) * (factor))) as u32)
                > ((30_u32 as u32).wrapping_mul((factor as u32))))
            {
                (((unsafe { String_Pixel_Width_8(b1txt) }) + ((8) * (factor))) as u32)
            } else {
                ((30_u32 as u32).wrapping_mul((factor as u32)))
            }) as i32);
            if !(b2txt).is_null() {
                numbuttons = 2;
                b2char = (({
                    let mut __tmp_1 = { ((*b2txt.offset((0) as isize)) as i32) };
                    if (0..=255).contains(&__tmp_1) {
                        (__tmp_1 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_1
                    }
                }) as c_char);
                bwidth = ((if ((((unsafe { String_Pixel_Width_8(b2txt) }) + ((8) * (factor)))
                    as u32)
                    > (bwidth as u32))
                {
                    (((unsafe { String_Pixel_Width_8(b2txt) }) + ((8) * (factor))) as u32)
                } else {
                    (bwidth as u32)
                }) as i32);
                if !(b3txt).is_null() {
                    numbuttons = 3;
                    b3char = (({
                        let mut __tmp_2 = { ((*b3txt.offset((0) as isize)) as i32) };
                        if (0..=255).contains(&__tmp_2) {
                            (__tmp_2 as u8).to_ascii_uppercase() as i32
                        } else {
                            __tmp_2
                        }
                    }) as c_char);
                }
            } else {
                numbuttons = 1;
            }
        }
        buffer[((511) - (1)) as usize] = (0 as c_char);
        (unsafe { cnc_strncpy(buffer.as_mut_ptr(), msg, (((511) - (2)) as usize)) });
        let mut width: i32 = 0_i32;
        let mut height: i32 = 0_i32;
        (unsafe {
            Format_Window_String_17(
                buffer.as_mut_ptr(),
                ((255) * (factor)),
                &mut width,
                &mut height,
            )
        });
        width = (if ((width) > ((50) * (factor))) {
            (width)
        } else {
            ((50) * (factor))
        });
        width += ((40) * (factor));
        height += if ((numbuttons) == (0)) {
            ((30) * (factor))
        } else {
            ((60) * (factor))
        };
        let mut x: i32 = (((unsafe {
            GraphicBufferClass::Get_Width(
                &raw mut (*SeenBuff_1_get_mut()),
            )
        }) - (width))
            / (2));
        let mut y: i32 = (((unsafe {
            GraphicBufferClass::Get_Height(
                &raw mut (*SeenBuff_1_get_mut()),
            )
        }) - (height))
            / (2));
        (unsafe {
            Set_Logic_Page_18(&mut (*SeenBuff_1_get_mut()))
        });
        (unsafe {
            GraphicBufferClass::Blit(
                &raw mut (*VisiblePage_2_get_mut()),
                &mut seen_buff_save,
            )
        });
        let mut button1: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button1,
                1_u32,
                b1txt,
                ((((6) | (16384)) | (16)) as u16),
                ((x) + (if ((numbuttons) == (1)) {
                    (((width) - (bwidth)) >> (1))
                } else {
                    ((10) * (factor))
                })),
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        let mut button2: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button2,
                2_u32,
                b2txt,
                ((((6) | (16384)) | (16)) as u16),
                (((x) + (width)) - ((bwidth) + ((10) * (factor)))),
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        let mut button3: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button3,
                3_u32,
                b3txt,
                ((((6) | (16384)) | (16)) as u16),
                0,
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                -1_i32,
                -1_i32,
                (false as i32)
            );
        button3.X = ((x) + (((width) - (button3.Width)) >> (1)));
        let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
        curbutton = 0;
        if (numbuttons != 0) {
            buttonlist = (&mut button1 as *mut TextButtonClass);
            buttons[(0) as usize] = (&mut button1 as *mut TextButtonClass);
            realval[(0) as usize] = 1;
            if ((numbuttons) > (2)) {
                (unsafe { GadgetClass::Add((&raw mut button3) as *mut GadgetClass, (buttonlist) as *mut GadgetClass) });
                buttons[(1) as usize] = (&mut button3 as *mut TextButtonClass);
                realval[(1) as usize] = 3;
                (unsafe { GadgetClass::Add((&raw mut button2) as *mut GadgetClass, (buttonlist) as *mut GadgetClass) });
                buttons[(2) as usize] = (&mut button2 as *mut TextButtonClass);
                realval[(2) as usize] = 2;
                (unsafe { ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass) });
            } else if ((numbuttons) == (2)) {
                (unsafe { GadgetClass::Add((&raw mut button2) as *mut GadgetClass, (buttonlist) as *mut GadgetClass) });
                buttons[(1) as usize] = (&mut button2 as *mut TextButtonClass);
                realval[(1) as usize] = 2;
                (unsafe { ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass) });
            }
        }
        (unsafe { Hide_Mouse_19() });
        if preserve {
            back = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((width) * (height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (unsafe {
                let _w: i32 = width;
                let _h: i32 = height;
                let _size: i32 = ((width) * (height));
                GraphicBufferClass::To_Buffer(
                    &raw mut (*SeenBuff_1_get_mut()),
                    x,
                    y,
                    _w,
                    _h,
                    back,
                    _size,
                )
            });
        }
        (unsafe { Dialog_Box_20(x, y, width, height) });
        (unsafe { Draw_Caption_21((*this).Caption, x, y, width) });
        (unsafe {
            let _x: i32 = ((x) + ((20) * (factor)));
            let _y: i32 = ((y) + ((25) * (factor)));
            Fancy_Text_Print_22(
                (buffer.as_mut_ptr()).cast_const(),
                _x,
                _y,
                3,
                0,
                ((((6) | (16384)) | (16)) as u16),
            )
        });
        if !(buttonlist).is_null() {
            (unsafe { GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true) });
        }
        (unsafe { Show_Mouse_23() });
        if !(buttonlist).is_null() {
            process = true;
            pressed = false;
            'loop_: while process {
                if ((*AllSurfaces_0_get_mut())
                    .SurfacesRestored
                    != 0)
                {
                    (*AllSurfaces_0_get_mut())
                        .SurfacesRestored = 0;
                    (unsafe {
                        GraphicBufferClass::Blit(
                            &raw mut seen_buff_save,
                            &mut (*VisiblePage_2_get_mut()),
                        )
                    });
                    display = 1;
                }
                if (display != 0) {
                    display = 0;
                    (unsafe { Hide_Mouse_19() });
                    (unsafe { Dialog_Box_20(x, y, width, height) });
                    (unsafe { Draw_Caption_21((*this).Caption, x, y, width) });
                    (unsafe {
                        let _x: i32 = ((x) + ((20) * (factor)));
                        let _y: i32 = ((y) + ((25) * (factor)));
                        Fancy_Text_Print_22(
                            (buffer.as_mut_ptr()).cast_const(),
                            _x,
                            _y,
                            3,
                            0,
                            ((((6) | (16384)) | (16)) as u16),
                        )
                    });
                    if !(buttonlist).is_null() {
                        (unsafe { GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true) });
                    }
                    (unsafe { Show_Mouse_23() });
                }
                (unsafe { Call_Back_24() });
                input = (unsafe { GadgetClass::Input((buttonlist) as *mut GadgetClass) });
                'switch: {
                    match { input } {
                        __v if __v == ((1) | (32768)) => {
                            selection = realval[(0) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == (4123) => {
                            if ((numbuttons) > (2)) {
                                selection = realval[(1) as usize];
                                pressed = true;
                            } else {
                                selection = realval[(2) as usize];
                                pressed = true;
                            }
                            break 'switch;
                        }
                        __v if __v == ((2) | (32768)) => {
                            selection = realval[(1) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == ((3) | (32768)) => {
                            selection = realval[(2) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == (4100) => {
                            if ((numbuttons) > (1)) {
                                (unsafe {
                                    ToggleClass::Turn_Off((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((buttons[(curbutton) as usize]) as *mut GadgetClass)) });
                                curbutton.postfix_dec();
                                if ((curbutton) < (0)) {
                                    curbutton = ((numbuttons) - (1));
                                }
                                (unsafe {
                                    ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((buttons[(curbutton) as usize]) as *mut GadgetClass)) });
                            }
                            break 'switch;
                        }
                        __v if __v == (4102) => {
                            if ((numbuttons) > (1)) {
                                (unsafe {
                                    ToggleClass::Turn_Off((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((buttons[(curbutton) as usize]) as *mut GadgetClass)) });
                                curbutton.postfix_inc();
                                if ((curbutton) > ((numbuttons) - (1))) {
                                    curbutton = 0;
                                }
                                (unsafe {
                                    ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((buttons[(curbutton) as usize]) as *mut GadgetClass)) });
                            }
                            break 'switch;
                        }
                        __v if __v == (4109) => {
                            selection = ((curbutton) + (1));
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
                            __v if __v == (1) => {
                                retval = 0;
                                process = false;
                                break 'switch;
                            }
                            __v if __v == (2) => {
                                retval = 1;
                                process = false;
                                break 'switch;
                            }
                            __v if __v == 3 => {
                                retval = 2;
                                process = false;
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    pressed = false;
                }
            }
        } else {
            let mut timer: CountDownTimerClass = std::mem::zeroed();
    CountDownTimerClass::construct_1(&raw mut timer, BaseTimerEnum_BT_SYSTEM, 0);
            (unsafe { CountDownTimerClass::Start(&raw mut timer) });
            (unsafe { CountDownTimerClass::Set(&raw mut timer, ((15) * (4)), 1) });
            'loop_: while ((unsafe { CountDownTimerClass::Time(&raw mut timer) }) > (0)) {
                (unsafe { Call_Back_24() });
            }
            (unsafe { Keyboard::Clear() });
        }
        if preserve {
            (unsafe { Hide_Mouse_19() });
            if ((unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*SeenBuff_1_get_mut()),
                )
            }) != 0)
            {
                (unsafe {
                    Buffer_To_Page_25(
                        x,
                        y,
                        width,
                        height,
                        back,
                        (&raw mut (*SeenBuff_1_get_mut())
                            as *mut GraphicBufferClass),
                    )
                });
            }
            (unsafe {
                GraphicBufferClass::Unlock(
                    &raw mut (*SeenBuff_1_get_mut()),
                )
            });
            {
                let mut __p = back;
                if !__p.is_null() {
                    let __len = ((width) * (height)) as usize;
                    ::std::mem::drop(Box::from_raw(
                        ::std::slice::from_raw_parts_mut(
                            __p as *mut u8,
                            __len,
                        ),
                    ))
                }
            };
            back = std::ptr::null_mut();
            (unsafe { Show_Mouse_23() });
        }
        return (retval);
    }
pub unsafe fn Process_3(
        this: *mut Self,
        mut msg: i32,
        mut b1txt: i32,
        mut b2txt: i32,
        mut b3txt: i32,
        mut preserve: bool,
    ) -> i32 {
        return (unsafe {
            CCMessageBox::Process_4(
                this,
                (unsafe { Text_String_26(msg) }),
                b1txt,
                b2txt,
                b3txt,
                preserve,
            )
        });
    }
pub unsafe fn Process_4(
        this: *mut Self,
        mut msg: *const c_char,
        mut b1txt: i32,
        mut b2txt: i32,
        mut b3txt: i32,
        mut preserve: bool,
    ) -> i32 {
        return (unsafe {
            let _b1txt: *const c_char = (unsafe { Text_String_26(b1txt) });
            let _b2txt: *const c_char = (unsafe { Text_String_26(b2txt) });
            let _b3txt: *const c_char = (unsafe { Text_String_26(b3txt) });
            CCMessageBox::Process_2(this, msg, _b1txt, _b2txt, _b3txt, preserve)
        });
    }
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = std::mem::zeroed();
                CCMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl GraphicBufferClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut buffer: *mut c_void,
    ) {
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (320);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (200);
    }
pub unsafe fn Blit(this: *mut Self, dest: *mut GraphicBufferClass) {
        let mut i: i32 = (*Record_27_get_mut()).BlitCalls;
        if ((i) < (4)) {
            (*Record_27_get_mut()).BlitFrom[(i) as usize] =
                if ((this)
                    == (&raw mut (*SeenBuff_1_get_mut())
                        as *mut GraphicBufferClass))
                {
                    1
                } else {
                    if ((this)
                        == (&raw mut (*VisiblePage_2_get_mut())
                            as *mut GraphicBufferClass))
                    {
                        2
                    } else {
                        0
                    }
                };
            (*Record_27_get_mut()).BlitTo[(i) as usize] =
                if ((dest)
                    == (&raw mut (*SeenBuff_1_get_mut())
                        as *mut GraphicBufferClass))
                {
                    1
                } else {
                    if ((dest)
                        == (&raw mut (*VisiblePage_2_get_mut())
                            as *mut GraphicBufferClass))
                    {
                        2
                    } else {
                        0
                    }
                };
        }
        (*Record_27_get_mut())
            .BlitCalls
            .postfix_inc();
    }
pub unsafe fn To_Buffer(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut _a5: i32,
    ) {
        if (((*Record_27_get_mut()).BufferSaveCalls) == (0)) {
            (*Record_27_get_mut()).BufferSaveX = x;
            (*Record_27_get_mut()).BufferSaveY = y;
            (*Record_27_get_mut()).BufferSaveW = w;
            (*Record_27_get_mut()).BufferSaveH = h;
        };
        (*Record_27_get_mut())
            .BufferSaveCalls
            .postfix_inc();
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        return (1);
    }
pub unsafe fn Unlock(this: *mut Self) {}
}
impl CountDownTimerClass {
pub unsafe fn construct_2(this: *mut Self, mut _a0: BaseTimerEnum, mut set: i64, mut _a2: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (*this).DelayTime = (set as i32);
        (*this).Accumulated = 0;
    }
pub unsafe fn construct_1(this: *mut Self, mut _a0: BaseTimerEnum, mut _a1: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (*this).DelayTime = 0;
        (*this).Accumulated = 0;
    }
pub unsafe fn Set(this: *mut Self, mut set: i32, mut _a1: i32) -> i32 {
        (*this).DelayTime = set;
        (*this).Accumulated = 0;
        return ((*this).DelayTime);
    }
pub unsafe fn Start(this: *mut Self) -> i32 {
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        let mut remaining: i32 = (((*this).DelayTime) - ((*this).Accumulated));
        (*this).Accumulated.postfix_inc();
        return (remaining);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_1_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_1_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_1_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_1() -> SeenBuff_1_SyncCell<GraphicBufferClass> {
    SeenBuff_1_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_1: std::sync::OnceLock<SeenBuff_1_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get() -> &'static GraphicBufferClass {
    &SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() });
    &mut (*(cell as *const SeenBuff_1_SyncCell<GraphicBufferClass> as *mut SeenBuff_1_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_2_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_2_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_2() -> VisiblePage_2_SyncCell<GraphicBufferClass> {
    VisiblePage_2_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static VisiblePage_2: std::sync::OnceLock<VisiblePage_2_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_2_get() -> &'static GraphicBufferClass {
    &VisiblePage_2.get_or_init(|| unsafe { __static_init_VisiblePage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_2_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_2.get_or_init(|| unsafe { __static_init_VisiblePage_2() });
    &mut (*(cell as *const VisiblePage_2_SyncCell<GraphicBufferClass> as *mut VisiblePage_2_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_0_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_0_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_0_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_0() -> AllSurfaces_0_SyncCell<SurfaceMonitorClass> {
    AllSurfaces_0_SyncCell(unsafe {  <SurfaceMonitorClass>::default()
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_0: std::sync::OnceLock<AllSurfaces_0_SyncCell<SurfaceMonitorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_0_get() -> &'static SurfaceMonitorClass {
    &AllSurfaces_0.get_or_init(|| unsafe { __static_init_AllSurfaces_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_0_get_mut() -> &'static mut SurfaceMonitorClass {
    let cell = AllSurfaces_0.get_or_init(|| unsafe { __static_init_AllSurfaces_0() });
    &mut (*(cell as *const AllSurfaces_0_SyncCell<SurfaceMonitorClass> as *mut AllSurfaces_0_SyncCell<SurfaceMonitorClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_6_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_6_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_6_SyncCell<T> {}

unsafe fn __static_init_StuckOn_6() -> StuckOn_6_SyncCell<*mut GadgetClass> {
    StuckOn_6_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static StuckOn_6: std::sync::OnceLock<StuckOn_6_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_6_get() -> &'static *mut GadgetClass {
    &StuckOn_6.get_or_init(|| unsafe { __static_init_StuckOn_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_6_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_6.get_or_init(|| unsafe { __static_init_StuckOn_6() });
    &mut (*(cell as *const StuckOn_6_SyncCell<*mut GadgetClass> as *mut StuckOn_6_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_3_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_3_SyncCell<T> {}

unsafe fn __static_init_FontHeight_3() -> FontHeight_3_SyncCell<i32> {
    FontHeight_3_SyncCell(unsafe {  8
    })
}

/// The static, initialised exactly once.
pub static FontHeight_3: std::sync::OnceLock<FontHeight_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_3_get() -> &'static i32 {
    &FontHeight_3.get_or_init(|| unsafe { __static_init_FontHeight_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_3_get_mut() -> &'static mut i32 {
    let cell = FontHeight_3.get_or_init(|| unsafe { __static_init_FontHeight_3() });
    &mut (*(cell as *const FontHeight_3_SyncCell<i32> as *mut FontHeight_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_4_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_4_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_4() -> FontYSpacing_4_SyncCell<i32> {
    FontYSpacing_4_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_4: std::sync::OnceLock<FontYSpacing_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_4_get() -> &'static i32 {
    &FontYSpacing_4.get_or_init(|| unsafe { __static_init_FontYSpacing_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_4_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_4.get_or_init(|| unsafe { __static_init_FontYSpacing_4() });
    &mut (*(cell as *const FontYSpacing_4_SyncCell<i32> as *mut FontYSpacing_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_5_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_5_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_5() -> FontXSpacing_5_SyncCell<i32> {
    FontXSpacing_5_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_5: std::sync::OnceLock<FontXSpacing_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_5_get() -> &'static i32 {
    &FontXSpacing_5.get_or_init(|| unsafe { __static_init_FontXSpacing_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_5_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_5.get_or_init(|| unsafe { __static_init_FontXSpacing_5() });
    &mut (*(cell as *const FontXSpacing_5_SyncCell<i32> as *mut FontXSpacing_5_SyncCell<i32>)).0
}
pub unsafe fn String_Pixel_Width_8(mut text: *const c_char) -> i32 {
    return (if !(text).is_null() {
        (((6_usize).wrapping_mul(cnc_strlen(text))) as i32)
    } else {
        0
    });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_MsgBox_Record {
    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,
    pub BoxCalls: i32,
    pub BoxX: i32,
    pub BoxY: i32,
    pub BoxW: i32,
    pub BoxH: i32,
    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,
    pub TextPrintCalls: i32,
    pub TextPrintWhich: [i32; 4],
    pub TextPrintX: [i32; 4],
    pub TextPrintY: [i32; 4],
    pub FormatCalls: i32,
    pub FormatMaxW: i32,
    pub InputCalls: i32,
    pub InputKeys: [i32; 8],
    pub AddCalls: i32,
    pub AddThisID: [i32; 8],
    pub AddListID: [i32; 8],
    pub DrawAllCalls: i32,
    pub VisitCalls: i32,
    pub VisitID: [i32; 8],
    pub VisitX: [i32; 8],
    pub VisitY: [i32; 8],
    pub VisitW: [i32; 8],
    pub VisitH: [i32; 8],
    pub VisitRedrew: [i32; 8],
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub KeyboardClearCalls: i32,
    pub BlitCalls: i32,
    pub BlitFrom: [i32; 4],
    pub BlitTo: [i32; 4],
    pub BufferSaveCalls: i32,
    pub BufferSaveX: i32,
    pub BufferSaveY: i32,
    pub BufferSaveW: i32,
    pub BufferSaveH: i32,
    pub BufferRestoreCalls: i32,
    pub BufferRestoreX: i32,
    pub BufferRestoreY: i32,
    pub BufferRestoreW: i32,
    pub BufferRestoreH: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_27_SyncCell<T> {}
unsafe impl<T> Send for Record_27_SyncCell<T> {}

unsafe fn __static_init_Record_27() -> Record_27_SyncCell<CNC_MsgBox_Record> {
    Record_27_SyncCell(unsafe {  <CNC_MsgBox_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static Record_27: std::sync::OnceLock<Record_27_SyncCell<CNC_MsgBox_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_27_get() -> &'static CNC_MsgBox_Record {
    &Record_27.get_or_init(|| unsafe { __static_init_Record_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_27_get_mut() -> &'static mut CNC_MsgBox_Record {
    let cell = Record_27.get_or_init(|| unsafe { __static_init_Record_27() });
    &mut (*(cell as *const Record_27_SyncCell<CNC_MsgBox_Record> as *mut Record_27_SyncCell<CNC_MsgBox_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputQueue_28_SyncCell<T>(T);
impl<T> std::ops::Deref for InputQueue_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputQueue_28_SyncCell<T> {}
unsafe impl<T> Send for InputQueue_28_SyncCell<T> {}

unsafe fn __static_init_InputQueue_28() -> InputQueue_28_SyncCell<[i32; 16]> {
    InputQueue_28_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static InputQueue_28: std::sync::OnceLock<InputQueue_28_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_28_get() -> &'static [i32; 16] {
    &InputQueue_28.get_or_init(|| unsafe { __static_init_InputQueue_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_28_get_mut() -> &'static mut [i32; 16] {
    let cell = InputQueue_28.get_or_init(|| unsafe { __static_init_InputQueue_28() });
    &mut (*(cell as *const InputQueue_28_SyncCell<[i32; 16]> as *mut InputQueue_28_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputHead_29_SyncCell<T>(T);
impl<T> std::ops::Deref for InputHead_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputHead_29_SyncCell<T> {}
unsafe impl<T> Send for InputHead_29_SyncCell<T> {}

unsafe fn __static_init_InputHead_29() -> InputHead_29_SyncCell<i32> {
    InputHead_29_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InputHead_29: std::sync::OnceLock<InputHead_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputHead_29_get() -> &'static i32 {
    &InputHead_29.get_or_init(|| unsafe { __static_init_InputHead_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputHead_29_get_mut() -> &'static mut i32 {
    let cell = InputHead_29.get_or_init(|| unsafe { __static_init_InputHead_29() });
    &mut (*(cell as *const InputHead_29_SyncCell<i32> as *mut InputHead_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputTail_30_SyncCell<T>(T);
impl<T> std::ops::Deref for InputTail_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputTail_30_SyncCell<T> {}
unsafe impl<T> Send for InputTail_30_SyncCell<T> {}

unsafe fn __static_init_InputTail_30() -> InputTail_30_SyncCell<i32> {
    InputTail_30_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InputTail_30: std::sync::OnceLock<InputTail_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputTail_30_get() -> &'static i32 {
    &InputTail_30.get_or_init(|| unsafe { __static_init_InputTail_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputTail_30_get_mut() -> &'static mut i32 {
    let cell = InputTail_30.get_or_init(|| unsafe { __static_init_InputTail_30() });
    &mut (*(cell as *const InputTail_30_SyncCell<i32> as *mut InputTail_30_SyncCell<i32>)).0
}

pub unsafe fn Buffer_To_Page_25(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut buffer: *mut c_void,
    mut _a5: *mut GraphicBufferClass,
) {
    if (((*Record_27_get_mut()).BufferRestoreCalls) == (0)) {
        (*Record_27_get_mut()).BufferRestoreX = x;
        (*Record_27_get_mut()).BufferRestoreY = y;
        (*Record_27_get_mut()).BufferRestoreW = w;
        (*Record_27_get_mut()).BufferRestoreH = h;
    };
    (*Record_27_get_mut())
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_18(_a0: *mut GraphicBufferClass) {
    (*Record_27_get_mut())
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Dialog_Box_20(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_27_get_mut()).BoxCalls) == (0)) {
        (*Record_27_get_mut()).BoxX = x;
        (*Record_27_get_mut()).BoxY = y;
        (*Record_27_get_mut()).BoxW = w;
        (*Record_27_get_mut()).BoxH = h;
    }
    (*Record_27_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_21(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*Record_27_get_mut()).CaptionCalls) == (0)) {
        (*Record_27_get_mut()).CaptionID = id;
        (*Record_27_get_mut()).CaptionX = x;
        (*Record_27_get_mut()).CaptionY = y;
        (*Record_27_get_mut()).CaptionW = w;
    }
    (*Record_27_get_mut())
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Record_TextPrint_31(mut which: i32, mut x: i32, mut y: i32) {
    if (((*Record_27_get_mut()).TextPrintCalls) < (4)) {
        (*Record_27_get_mut()).TextPrintWhich
            [((*Record_27_get_mut()).TextPrintCalls)
                as usize] = which;
        (*Record_27_get_mut()).TextPrintX
            [((*Record_27_get_mut()).TextPrintCalls)
                as usize] = x;
        (*Record_27_get_mut()).TextPrintY
            [((*Record_27_get_mut()).TextPrintCalls)
                as usize] = y;
    }
    (*Record_27_get_mut())
        .TextPrintCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_7(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut _a3: i32,
    mut _a4: i32,
    mut _a5: u16,
) {
    (unsafe { Record_TextPrint_31(if (text != 0) { 1 } else { 0 }, x, y) });
}
pub unsafe fn Fancy_Text_Print_22(
    mut _a0: *const c_char,
    mut x: i32,
    mut y: i32,
    mut _a3: i32,
    mut _a4: i32,
    mut _a5: u16,
) {
    (unsafe { Record_TextPrint_31(0, x, y) });
}
pub unsafe fn Format_Window_String_17(
    mut text: *mut c_char,
    mut maxw: i32,
    w: *mut i32,
    h: *mut i32,
) {
    (unsafe { CNC_Record_FormatWindowString_32((text).cast_const(), maxw) });
    let mut len: i32 = 0;
    'loop_: while (!(text).is_null()) && ((*text.offset((len) as isize)) != 0) {
        len.postfix_inc();
    }
    (*w) = ((len) * (6));
    (*h) = 11;
}
pub unsafe fn Hide_Mouse_19() {
    (*Record_27_get_mut())
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_23() {
    (*Record_27_get_mut())
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Call_Back_24() {
    (*Record_27_get_mut())
        .CallBacks
        .postfix_inc();
}
impl Keyboard {
    pub unsafe fn Clear() {
        (*Record_27_get_mut())
            .KeyboardClearCalls
            .postfix_inc();
    }
}

pub unsafe fn CNC_Text_33(mut text: i32) -> *const c_char {
    'switch: {
        match { text } {
            __v if __v == 37 => {
                return (c"OK").as_ptr();
            }
            _ => {
                return (c"#").as_ptr();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Text_String_26(mut text: i32) -> *const c_char {
    return (unsafe { CNC_Text_33(text) });
}
pub unsafe fn CNC_Record_LogicPage_34() {
    (*Record_27_get_mut())
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn CNC_Record_CallBack_35() {
    (*Record_27_get_mut())
        .CallBacks
        .postfix_inc();
}
pub unsafe fn CNC_Record_HideMouse_36() {
    (*Record_27_get_mut())
        .HideMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_37() {
    (*Record_27_get_mut())
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_38(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_27_get_mut()).BoxCalls) == (0)) {
        (*Record_27_get_mut()).BoxX = x;
        (*Record_27_get_mut()).BoxY = y;
        (*Record_27_get_mut()).BoxW = w;
        (*Record_27_get_mut()).BoxH = h;
    }
    (*Record_27_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Caption_39(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*Record_27_get_mut()).CaptionCalls) == (0)) {
        (*Record_27_get_mut()).CaptionID = id;
        (*Record_27_get_mut()).CaptionX = x;
        (*Record_27_get_mut()).CaptionY = y;
        (*Record_27_get_mut()).CaptionW = w;
    }
    (*Record_27_get_mut())
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TextPrint_40(
    mut which: i32,
    mut x: i32,
    mut y: i32,
    mut _a3: i32,
    mut _a4: i32,
) {
    (unsafe { Record_TextPrint_31(which, x, y) });
}
pub unsafe fn CNC_Record_FormatWindowString_32(mut _a0: *const c_char, mut maxw: i32) {
    if (((*Record_27_get_mut()).FormatCalls) == (0)) {
        (*Record_27_get_mut()).FormatMaxW = maxw;
    }
    (*Record_27_get_mut())
        .FormatCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_13(mut key: i32) {
    if (((*Record_27_get_mut()).InputCalls) < (8)) {
        (*Record_27_get_mut()).InputKeys
            [((*Record_27_get_mut()).InputCalls) as usize] =
            key;
    }
    (*Record_27_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Add_9(mut this_id: i32, mut list_id: i32) {
    let mut i: i32 = (*Record_27_get_mut()).AddCalls;
    if ((i) < (8)) {
        (*Record_27_get_mut()).AddThisID[(i) as usize] =
            this_id;
        (*Record_27_get_mut()).AddListID[(i) as usize] =
            list_id;
    }
    (*Record_27_get_mut())
        .AddCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_10(mut forced: i32) {
    (*Record_27_get_mut())
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawVisit_11(
    mut kind: i32,
    mut id: i32,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut redrew: i32,
) {
    let mut i: i32 = (*Record_27_get_mut()).VisitCalls;
    if ((i) < (8)) {
        (*Record_27_get_mut()).VisitID[(i) as usize] = id;
        (*Record_27_get_mut()).VisitX[(i) as usize] = x;
        (*Record_27_get_mut()).VisitY[(i) as usize] = y;
        (*Record_27_get_mut()).VisitW[(i) as usize] = w;
        (*Record_27_get_mut()).VisitH[(i) as usize] = h;
        (*Record_27_get_mut()).VisitRedrew[(i) as usize] =
            redrew;
    }
    (*Record_27_get_mut())
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOn_14(mut _a0: i32) {
    (*Record_27_get_mut())
        .TurnOnCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOff_15(mut _a0: i32) {
    (*Record_27_get_mut())
        .TurnOffCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyboardClear_41() {
    (*Record_27_get_mut())
        .KeyboardClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_42(mut _a0: i32, mut _a1: i32) {
    (*Record_27_get_mut())
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferSave_43(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*Record_27_get_mut())
        .BufferSaveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferRestore_44(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_27_get_mut()).BufferRestoreCalls) == (0)) {
        (*Record_27_get_mut()).BufferRestoreX = x;
        (*Record_27_get_mut()).BufferRestoreY = y;
        (*Record_27_get_mut()).BufferRestoreW = w;
        (*Record_27_get_mut()).BufferRestoreH = h;
    }
    (*Record_27_get_mut())
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_12() -> i32 {
    if ((*InputHead_29_get_mut())
        == (*InputTail_30_get_mut()))
    {
        return (0);
    }
    return ((*InputQueue_28_get_mut())
        [(((*InputHead_29_get_mut()).postfix_inc()) % (16))
            as usize]);
}
pub unsafe fn CNC_MsgBox_Record_Get_45() -> *const CNC_MsgBox_Record {
    return (&raw mut (*Record_27_get_mut())
        as *mut CNC_MsgBox_Record)
        .cast_const();
}
pub unsafe fn CNC_MsgBox_Record_Reset_46() {
    (*Record_27_get_mut()) = <CNC_MsgBox_Record>::default();
    (*InputHead_29_get_mut()) = 0;
    (*InputTail_30_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*Record_27_get_mut()).TextPrintWhich
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).TextPrintX
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).TextPrintY
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).BlitFrom
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).BlitTo[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Record_27_get_mut()).InputKeys
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).AddThisID
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).AddListID
                    [(i) as usize] = -1_i32;
                (*Record_27_get_mut()).VisitID[(i) as usize] =
                    -1_i32;
                (*Record_27_get_mut()).VisitX[(i) as usize] =
                    -1_i32;
                (*Record_27_get_mut()).VisitY[(i) as usize] =
                    -1_i32;
                (*Record_27_get_mut()).VisitW[(i) as usize] =
                    -1_i32;
                (*Record_27_get_mut()).VisitH[(i) as usize] =
                    -1_i32;
                (*Record_27_get_mut()).VisitRedrew
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*Record_27_get_mut()).BoxX = {
        (*Record_27_get_mut()).BoxY = {
            (*Record_27_get_mut()).BoxW = {
                (*Record_27_get_mut()).BoxH = -1_i32;
                (*Record_27_get_mut()).BoxH
            };
            (*Record_27_get_mut()).BoxW
        };
        (*Record_27_get_mut()).BoxY
    };
    (*Record_27_get_mut()).CaptionID = {
        (*Record_27_get_mut()).CaptionX = {
            (*Record_27_get_mut()).CaptionY = {
                (*Record_27_get_mut()).CaptionW = -1_i32;
                (*Record_27_get_mut()).CaptionW
            };
            (*Record_27_get_mut()).CaptionY
        };
        (*Record_27_get_mut()).CaptionX
    };
    (*Record_27_get_mut()).FormatMaxW = -1_i32;
    (*Record_27_get_mut()).BufferSaveX = {
        (*Record_27_get_mut()).BufferSaveY = -1_i32;
        (*Record_27_get_mut()).BufferSaveY
    };
    (*Record_27_get_mut()).BufferSaveW = {
        (*Record_27_get_mut()).BufferSaveH = -1_i32;
        (*Record_27_get_mut()).BufferSaveH
    };
    (*Record_27_get_mut()).BufferRestoreX = {
        (*Record_27_get_mut()).BufferRestoreY = -1_i32;
        (*Record_27_get_mut()).BufferRestoreY
    };
    (*Record_27_get_mut()).BufferRestoreW = {
        (*Record_27_get_mut()).BufferRestoreH = -1_i32;
        (*Record_27_get_mut()).BufferRestoreH
    };
}
pub unsafe fn CNC_MsgBox_Push_Input_47(mut key: i32) {
    (*InputQueue_28_get_mut())
        [(((*InputTail_30_get_mut()).postfix_inc()) % (16))
            as usize] = key;
}
pub unsafe fn CNC_MsgBox_Surfaces_Restored_48(mut on: i32) {
    (*AllSurfaces_0_get_mut()).SurfacesRestored = on;
}

pub unsafe fn __cpp2rust_init_globals() {
    *SeenBuff_1_get();
    *VisiblePage_2_get();
    *AllSurfaces_0_get();
    *StuckOn_6_get();
    *FontHeight_3_get();
    *FontYSpacing_4_get();
    *FontXSpacing_5_get();
    *Record_27_get();
    *InputQueue_28_get();
    *InputHead_29_get();
    *InputTail_30_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgboxstub.cpp` fills, the
// scripted key queue and the surface monitor.
// ---------------------------------------------------------------------------

pub unsafe fn msgbox_record_get() -> *const CNC_MsgBox_Record {
    CNC_MsgBox_Record_Get_45() as *const CNC_MsgBox_Record
}

pub unsafe fn msgbox_record_reset() {
    CNC_MsgBox_Record_Reset_46();
}

pub unsafe fn msgbox_push_input(key: i32) {
    CNC_MsgBox_Push_Input_47(key);
}

pub unsafe fn msgbox_surfaces_restored(on: bool) {
    CNC_MsgBox_Surfaces_Restored_48(on as i32);
}
