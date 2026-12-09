use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Bright: u8,
}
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
pub struct KeyboardClass {}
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
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*ColorScheme_8_get_mut());
    }
pub unsafe fn Add(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _list_id: i32 = ((*list).CNC_ID as i32);
            CNC_Record_Add_10(_this_id, _list_id)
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
        (unsafe { CNC_Record_DrawAll_11((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me(if forced { 1 } else { 0 }) });
            (unsafe {
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                CNC_Record_DrawVisit_12(_id, _x, _y, _w, _h, redrew, 0)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Extract_Gadget(this: *mut Self, mut id: u32) -> *mut ControlClass {
        let mut g: *mut GadgetClass = this;
        if ((id) != (0_u32)) {
            'loop_: while !((g).is_null()) {
                if (((*g).CNC_ID) == (id)) {
                    (unsafe { CNC_Record_Extract_13((id as i32), 1) });
                    return (g as *mut ControlClass);
                }
                g = (unsafe { GadgetClass::Get_Next(&raw const (*(g).cast_const())) });
            }
        }
        (unsafe { CNC_Record_Extract_13((id as i32), 0) });
        return std::ptr::null_mut();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_14() });
        (unsafe { CNC_Record_Input_15((key as i32)) });
        return (key);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Flag_To_Redraw(&mut self) {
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
            id, x, y, w, h, 5_u32, 1);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (*this).IsToRepaint = (true as u32);
        (unsafe { CNC_Record_TurnOn_16(((*this).CNC_ID as i32)) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (*this).IsToRepaint = (true as u32);
        (unsafe { CNC_Record_TurnOff_17(((*this).CNC_ID as i32)) });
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
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_9((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*FontHeight_4_get_mut())
                    + (*FontYSpacing_5_get_mut()))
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
pub struct WWMessageBox {
    pub Caption: i32,
}
impl WWMessageBox {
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
        if (!((b1txt).is_null())) && (((*b1txt) as i32) == (('\0' as c_char) as i32)) {
            b1txt = std::ptr::null();
        }
        if (!((b2txt).is_null())) && (((*b2txt) as i32) == (('\0' as c_char) as i32)) {
            b2txt = std::ptr::null();
        }
        if (!((b3txt).is_null())) && (((*b3txt) as i32) == (('\0' as c_char) as i32)) {
            b3txt = std::ptr::null();
        }
        let mut bwidth: i32 = 0_i32;
        let mut bheight: i32 = 0_i32;
        let mut numbuttons: i32 = 0;
        if !((b1txt).is_null()) {
            bheight = (((*FontHeight_4_get_mut())
                + (*FontYSpacing_5_get_mut()))
                + ((2) * (2)));
            bwidth = (if (((unsafe { String_Pixel_Width_9(b1txt) }) + ((8) * (2))) > ((30) * (2))) {
                ((unsafe { String_Pixel_Width_9(b1txt) }) + ((8) * (2)))
            } else {
                ((30) * (2))
            });
            if !((b2txt).is_null()) {
                numbuttons = 2;
                bwidth = (if (((unsafe { String_Pixel_Width_9(b2txt) }) + ((8) * (2))) > (bwidth)) {
                    ((unsafe { String_Pixel_Width_9(b2txt) }) + ((8) * (2)))
                } else {
                    (bwidth)
                });
                if !((b3txt).is_null()) {
                    numbuttons = 3;
                }
            } else {
                numbuttons = 1;
            }
        }
        buffer[((511) - (1)) as usize] = (0 as c_char);
        (unsafe { cnc_strncpy(buffer.as_mut_ptr(), msg, (((511) - (1)) as usize)) });
        let mut width: i32 = 0_i32;
        let mut height: i32 = 0_i32;
        let mut lines: i32 = (unsafe {
            Format_Window_String_19(buffer.as_mut_ptr(), ((255) * (2)), &mut width, &mut height)
        });
        let mut tpf: u16 = (((6) | (16)) as u16);
        width = (if ((width) > ((90) * (2))) {
            (width)
        } else {
            ((90) * (2))
        });
        width += ((40) * (2));
        height += if ((numbuttons) == (0)) {
            ((40) * (2))
        } else {
            ((60) * (2))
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
        let mut printx: i32 = ((x) + ((20) * (2)));
        if ((lines) == (1)) {
            printx = ((x) + ((width) / (2)));
            tpf = (((tpf as i32) | (256)) as u16);
        }
        (unsafe {
            Set_Logic_Page_20(&mut (*SeenBuff_1_get_mut()))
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
                ((((256) | (6)) | (16)) as u16),
                ((x) + (if ((numbuttons) == (1)) {
                    (((width) - (bwidth)) >> (1))
                } else {
                    ((20) * (2))
                })),
                (((y) + (height)) - ((bheight) + ((15) * (2)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        let mut button2: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button2, 
                2_u32,
                b2txt,
                ((((256) | (6)) | (16)) as u16),
                (((x) + (width)) - ((bwidth) + ((20) * (2)))),
                (((y) + (height)) - ((bheight) + ((15) * (2)))),
                bwidth,
                -1_i32,
                (false as i32)
            );
        let mut button3: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut button3, 
                3_u32,
                b3txt,
                ((((256) | (6)) | (16)) as u16),
                0,
                (((y) + (height)) - ((bheight) + ((15) * (2)))),
                -1_i32,
                -1_i32,
                (false as i32)
            );
        button3.X = ((x) + (((width) - (button3.Width)) >> (1)));
        let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
        curbutton = 0;
        {
            let mut __tmp_0 = { (buttons.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*mut TextButtonClass; 3]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_0
        };
        if ((numbuttons) > (0)) {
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
            } else {
                if ((numbuttons) == (2)) {
                    (unsafe { GadgetClass::Add((&raw mut button2) as *mut GadgetClass, (buttonlist) as *mut GadgetClass) });
                    buttons[(1) as usize] = (&mut button2 as *mut TextButtonClass);
                    realval[(1) as usize] = 2;
                    (unsafe { ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass) });
                }
            }
        }
        (unsafe { Hide_Mouse_21() });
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
        (unsafe { Dialog_Box_22(x, y, width, height) });
        (unsafe { Draw_Caption_23((*this).Caption, x, y, width) });
        (unsafe {
            Fancy_Text_Print_24(
                (buffer.as_mut_ptr()).cast_const(),
                printx,
                ((y) + ((20) * (2))),
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                0,
                tpf,
            )
        });
        if !(buttonlist).is_null() {
            (unsafe { GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true) });
        }
        (unsafe { Show_Mouse_25() });
        if !(buttonlist).is_null() {
            process = true;
            pressed = false;
            'loop_: while process {
                if ((*AllSurfaces_0_get_mut())
                    .SurfacesRestored
                    != 0)
                {
                    (*AllSurfaces_0_get_mut())
                        .SurfacesRestored = (false as i32);
                    (unsafe {
                        GraphicBufferClass::Blit(
                            &raw mut seen_buff_save,
                            &mut (*VisiblePage_2_get_mut()),
                        )
                    });
                    display = (true as i32);
                }
                if (display != 0) {
                    display = (false as i32);
                    (unsafe { Hide_Mouse_21() });
                    (unsafe { Dialog_Box_22(x, y, width, height) });
                    (unsafe { Draw_Caption_23((*this).Caption, x, y, width) });
                    (unsafe {
                        Fancy_Text_Print_24(
                            (buffer.as_mut_ptr()).cast_const(),
                            printx,
                            ((y) + ((20) * (2))),
                            (unsafe { GadgetClass::Get_Color_Scheme() }),
                            0,
                            tpf,
                        )
                    });
                    if !(buttonlist).is_null() {
                        (unsafe { GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true) });
                    }
                    (unsafe { Show_Mouse_25() });
                }
                (unsafe { Call_Back_26() });
                let mut input: i32 = (unsafe { GadgetClass::Input((buttonlist) as *mut GadgetClass) });
                'switch: {
                    match { input } {
                        __v if __v == (4123) => {
                            selection = realval[((numbuttons) - (1)) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == ((1) | (32768)) => {
                            selection = realval[(0) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == ((2) | (32768)) => {
                            if ((numbuttons) > (2)) {
                                selection = realval[(2) as usize];
                            } else {
                                selection = realval[(1) as usize];
                            }
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == ((3) | (32768)) => {
                            selection = realval[(1) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        __v if __v == (4100) => {
                            if ((numbuttons) > (1)) {
                                (unsafe {
                                    ToggleClass::Turn_Off((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { (*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32) });
                                curbutton.postfix_dec();
                                if ((curbutton) < (0)) {
                                    curbutton = ((numbuttons) - (1));
                                }
                                (unsafe {
                                    ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { (*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32) });
                            }
                            break 'switch;
                        }
                        __v if __v == (4102) => {
                            if ((numbuttons) > (1)) {
                                (unsafe {
                                    ToggleClass::Turn_Off((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { (*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32) });
                                curbutton.postfix_inc();
                                if ((curbutton) > ((numbuttons) - (1))) {
                                    curbutton = 0;
                                }
                                (unsafe {
                                    ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass)
                                });
                                (unsafe { (*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32) });
                            }
                            break 'switch;
                        }
                        __v if __v == (4109) => {
                            selection = realval[(curbutton) as usize];
                            pressed = true;
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
                if pressed {
                    let mut toggle: *mut TextButtonClass = std::ptr::null_mut();
                    toggle =
                        ((unsafe { GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, 1_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off((toggle) as *mut ToggleClass) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    toggle =
                        ((unsafe { GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, 2_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off((toggle) as *mut ToggleClass) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    toggle =
                        ((unsafe { GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, 3_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off((toggle) as *mut ToggleClass) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    if (((selection) == (1)) || ((selection) == (2))) || ((selection) == (3)) {
                        let mut toggle: *mut TextButtonClass = ((unsafe {
                            GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, (selection as u32))
                        })
                            as *mut TextButtonClass);
                        if !((toggle).is_null()) {
                            (unsafe { ToggleClass::Turn_On((toggle) as *mut ToggleClass) });
                            (*toggle).IsPressed = (true as u32);
                        }
                    }
                    (unsafe { Hide_Mouse_21() });
                    (unsafe { GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true) });
                    (unsafe { Show_Mouse_25() });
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
            (unsafe {
                KeyboardClass::Clear(
                    &raw mut (*(*Keyboard_3_get_mut())),
                )
            });
        }
        if preserve {
            (unsafe { Hide_Mouse_21() });
            if ((unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*SeenBuff_1_get_mut()),
                )
            }) != 0)
            {
                (unsafe {
                    Buffer_To_Page_27(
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
            (unsafe { Show_Mouse_25() });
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
            WWMessageBox::Process_4(
                this,
                (unsafe { Text_String_28(msg) }),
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
            let _b1txt: *const c_char = (unsafe { Text_String_28(b1txt) });
            let _b2txt: *const c_char = (unsafe { Text_String_28(b2txt) });
            let _b3txt: *const c_char = (unsafe { Text_String_28(b3txt) });
            WWMessageBox::Process_2(this, msg, _b1txt, _b2txt, _b3txt, preserve)
        });
    }
}
impl Default for WWMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMessageBox = std::mem::zeroed();
                WWMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}

impl GraphicBufferClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut buffer: *mut c_void,
    ) {
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (640);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (400);
    }
pub unsafe fn Blit(this: *mut Self, dest: *mut GraphicBufferClass) {
        let mut i: i32 = (*Record_32_get_mut()).BlitCalls;
        if ((i) < (4)) {
            (*Record_32_get_mut()).BlitFrom[(i) as usize] =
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
            (*Record_32_get_mut()).BlitTo[(i) as usize] =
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
        (*Record_32_get_mut())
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
        if (((*Record_32_get_mut()).BufferSaveCalls) == (0)) {
            (*Record_32_get_mut()).BufferSaveX = x;
            (*Record_32_get_mut()).BufferSaveY = y;
            (*Record_32_get_mut()).BufferSaveW = w;
            (*Record_32_get_mut()).BufferSaveH = h;
        };
        (*Record_32_get_mut())
            .BufferSaveCalls
            .postfix_inc();
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        return (1);
    }
pub unsafe fn Unlock(this: *mut Self) {}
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
struct TheKeyboard_29_SyncCell<T>(T);
impl<T> std::ops::Deref for TheKeyboard_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheKeyboard_29_SyncCell<T> {}
unsafe impl<T> Send for TheKeyboard_29_SyncCell<T> {}

unsafe fn __static_init_TheKeyboard_29() -> TheKeyboard_29_SyncCell<KeyboardClass> {
    TheKeyboard_29_SyncCell(unsafe {  <KeyboardClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static TheKeyboard_29: std::sync::OnceLock<TheKeyboard_29_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheKeyboard_29_get() -> &'static KeyboardClass {
    &TheKeyboard_29.get_or_init(|| unsafe { __static_init_TheKeyboard_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheKeyboard_29_get_mut() -> &'static mut KeyboardClass {
    let cell = TheKeyboard_29.get_or_init(|| unsafe { __static_init_TheKeyboard_29() });
    &mut (*(cell as *const TheKeyboard_29_SyncCell<KeyboardClass> as *mut TheKeyboard_29_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_3_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_3_SyncCell<T> {}

unsafe fn __static_init_Keyboard_3() -> Keyboard_3_SyncCell<*mut KeyboardClass> {
    Keyboard_3_SyncCell(unsafe { 
        (&raw mut (*TheKeyboard_29_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_3: std::sync::OnceLock<Keyboard_3_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_3_get() -> &'static *mut KeyboardClass {
    &Keyboard_3.get_or_init(|| unsafe { __static_init_Keyboard_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_3_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_3.get_or_init(|| unsafe { __static_init_Keyboard_3() });
    &mut (*(cell as *const Keyboard_3_SyncCell<*mut KeyboardClass> as *mut Keyboard_3_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_7_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_7_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_7_SyncCell<T> {}

unsafe fn __static_init_StuckOn_7() -> StuckOn_7_SyncCell<*mut GadgetClass> {
    StuckOn_7_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_7: std::sync::OnceLock<StuckOn_7_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_7_get() -> &'static *mut GadgetClass {
    &StuckOn_7.get_or_init(|| unsafe { __static_init_StuckOn_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_7_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_7.get_or_init(|| unsafe { __static_init_StuckOn_7() });
    &mut (*(cell as *const StuckOn_7_SyncCell<*mut GadgetClass> as *mut StuckOn_7_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scheme_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Scheme_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scheme_30_SyncCell<T> {}
unsafe impl<T> Send for Scheme_30_SyncCell<T> {}

unsafe fn __static_init_Scheme_30() -> Scheme_30_SyncCell<RemapControlType> {
    Scheme_30_SyncCell(unsafe {  <RemapControlType>::default() 
    })
}

/// The static, initialised exactly once.
pub static Scheme_30: std::sync::OnceLock<Scheme_30_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scheme_30_get() -> &'static RemapControlType {
    &Scheme_30.get_or_init(|| unsafe { __static_init_Scheme_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scheme_30_get_mut() -> &'static mut RemapControlType {
    let cell = Scheme_30.get_or_init(|| unsafe { __static_init_Scheme_30() });
    &mut (*(cell as *const Scheme_30_SyncCell<RemapControlType> as *mut Scheme_30_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorScheme_8_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorScheme_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorScheme_8_SyncCell<T> {}
unsafe impl<T> Send for ColorScheme_8_SyncCell<T> {}

unsafe fn __static_init_ColorScheme_8() -> ColorScheme_8_SyncCell<*mut RemapControlType> {
    ColorScheme_8_SyncCell(unsafe { 
        (&raw mut (*Scheme_30_get_mut())
            as *mut RemapControlType)
    
    })
}

/// The static, initialised exactly once.
pub static ColorScheme_8: std::sync::OnceLock<ColorScheme_8_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get() -> &'static *mut RemapControlType {
    &ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_8_get_mut() -> &'static mut *mut RemapControlType {
    let cell = ColorScheme_8.get_or_init(|| unsafe { __static_init_ColorScheme_8() });
    &mut (*(cell as *const ColorScheme_8_SyncCell<*mut RemapControlType> as *mut ColorScheme_8_SyncCell<*mut RemapControlType>)).0
}

pub unsafe fn CNC_Gauge_Color_Set_31(mut bright: i32) {
    (*Scheme_30_get_mut()).Bright = (bright as u8);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_4_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_4_SyncCell<T> {}

unsafe fn __static_init_FontHeight_4() -> FontHeight_4_SyncCell<i32> {
    FontHeight_4_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_4: std::sync::OnceLock<FontHeight_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get() -> &'static i32 {
    &FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_4_get_mut() -> &'static mut i32 {
    let cell = FontHeight_4.get_or_init(|| unsafe { __static_init_FontHeight_4() });
    &mut (*(cell as *const FontHeight_4_SyncCell<i32> as *mut FontHeight_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_5_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_5_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_5() -> FontYSpacing_5_SyncCell<i32> {
    FontYSpacing_5_SyncCell(unsafe {  2 
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_5: std::sync::OnceLock<FontYSpacing_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_5_get() -> &'static i32 {
    &FontYSpacing_5.get_or_init(|| unsafe { __static_init_FontYSpacing_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_5_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_5.get_or_init(|| unsafe { __static_init_FontYSpacing_5() });
    &mut (*(cell as *const FontYSpacing_5_SyncCell<i32> as *mut FontYSpacing_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_6_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_6_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_6_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_6() -> FontXSpacing_6_SyncCell<i32> {
    FontXSpacing_6_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_6: std::sync::OnceLock<FontXSpacing_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_6_get() -> &'static i32 {
    &FontXSpacing_6.get_or_init(|| unsafe { __static_init_FontXSpacing_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_6_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_6.get_or_init(|| unsafe { __static_init_FontXSpacing_6() });
    &mut (*(cell as *const FontXSpacing_6_SyncCell<i32> as *mut FontXSpacing_6_SyncCell<i32>)).0
}
pub unsafe fn String_Pixel_Width_9(mut text: *const c_char) -> i32 {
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
    pub FormatLines: i32,
    pub FormatW: i32,
    pub FormatH: i32,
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
    pub VisitPressed: [i32; 8],
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub ExtractCalls: i32,
    pub ExtractID: [i32; 8],
    pub ExtractFound: [i32; 8],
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
struct Record_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_32_SyncCell<T> {}
unsafe impl<T> Send for Record_32_SyncCell<T> {}

unsafe fn __static_init_Record_32() -> Record_32_SyncCell<CNC_MsgBox_Record> {
    Record_32_SyncCell(unsafe {  <CNC_MsgBox_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_32: std::sync::OnceLock<Record_32_SyncCell<CNC_MsgBox_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_32_get() -> &'static CNC_MsgBox_Record {
    &Record_32.get_or_init(|| unsafe { __static_init_Record_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_32_get_mut() -> &'static mut CNC_MsgBox_Record {
    let cell = Record_32.get_or_init(|| unsafe { __static_init_Record_32() });
    &mut (*(cell as *const Record_32_SyncCell<CNC_MsgBox_Record> as *mut Record_32_SyncCell<CNC_MsgBox_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputQueue_33_SyncCell<T>(T);
impl<T> std::ops::Deref for InputQueue_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputQueue_33_SyncCell<T> {}
unsafe impl<T> Send for InputQueue_33_SyncCell<T> {}

unsafe fn __static_init_InputQueue_33() -> InputQueue_33_SyncCell<[i32; 16]> {
    InputQueue_33_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static InputQueue_33: std::sync::OnceLock<InputQueue_33_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_33_get() -> &'static [i32; 16] {
    &InputQueue_33.get_or_init(|| unsafe { __static_init_InputQueue_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_33_get_mut() -> &'static mut [i32; 16] {
    let cell = InputQueue_33.get_or_init(|| unsafe { __static_init_InputQueue_33() });
    &mut (*(cell as *const InputQueue_33_SyncCell<[i32; 16]> as *mut InputQueue_33_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputHead_34_SyncCell<T>(T);
impl<T> std::ops::Deref for InputHead_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputHead_34_SyncCell<T> {}
unsafe impl<T> Send for InputHead_34_SyncCell<T> {}

unsafe fn __static_init_InputHead_34() -> InputHead_34_SyncCell<i32> {
    InputHead_34_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static InputHead_34: std::sync::OnceLock<InputHead_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputHead_34_get() -> &'static i32 {
    &InputHead_34.get_or_init(|| unsafe { __static_init_InputHead_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputHead_34_get_mut() -> &'static mut i32 {
    let cell = InputHead_34.get_or_init(|| unsafe { __static_init_InputHead_34() });
    &mut (*(cell as *const InputHead_34_SyncCell<i32> as *mut InputHead_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputTail_35_SyncCell<T>(T);
impl<T> std::ops::Deref for InputTail_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputTail_35_SyncCell<T> {}
unsafe impl<T> Send for InputTail_35_SyncCell<T> {}

unsafe fn __static_init_InputTail_35() -> InputTail_35_SyncCell<i32> {
    InputTail_35_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static InputTail_35: std::sync::OnceLock<InputTail_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputTail_35_get() -> &'static i32 {
    &InputTail_35.get_or_init(|| unsafe { __static_init_InputTail_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputTail_35_get_mut() -> &'static mut i32 {
    let cell = InputTail_35.get_or_init(|| unsafe { __static_init_InputTail_35() });
    &mut (*(cell as *const InputTail_35_SyncCell<i32> as *mut InputTail_35_SyncCell<i32>)).0
}

pub unsafe fn Buffer_To_Page_27(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut buffer: *mut c_void,
    mut _a5: *mut GraphicBufferClass,
) {
    if (((*Record_32_get_mut()).BufferRestoreCalls) == (0)) {
        (*Record_32_get_mut()).BufferRestoreX = x;
        (*Record_32_get_mut()).BufferRestoreY = y;
        (*Record_32_get_mut()).BufferRestoreW = w;
        (*Record_32_get_mut()).BufferRestoreH = h;
    };
    (*Record_32_get_mut())
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_20(_a0: *mut GraphicBufferClass) {
    (*Record_32_get_mut())
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Dialog_Box_22(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_32_get_mut()).BoxCalls) == (0)) {
        (*Record_32_get_mut()).BoxX = x;
        (*Record_32_get_mut()).BoxY = y;
        (*Record_32_get_mut()).BoxW = w;
        (*Record_32_get_mut()).BoxH = h;
    }
    (*Record_32_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_23(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*Record_32_get_mut()).CaptionCalls) == (0)) {
        (*Record_32_get_mut()).CaptionID = id;
        (*Record_32_get_mut()).CaptionX = x;
        (*Record_32_get_mut()).CaptionY = y;
        (*Record_32_get_mut()).CaptionW = w;
    }
    (*Record_32_get_mut())
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_24(
    mut _a0: *const c_char,
    mut x: i32,
    mut y: i32,
    mut _a3: *mut RemapControlType,
    mut _a4: i32,
    mut _a5: u16,
) {
    if (((*Record_32_get_mut()).TextPrintCalls) < (4)) {
        (*Record_32_get_mut()).TextPrintWhich
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = 0;
        (*Record_32_get_mut()).TextPrintX
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = x;
        (*Record_32_get_mut()).TextPrintY
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = y;
    }
    (*Record_32_get_mut())
        .TextPrintCalls
        .postfix_inc();
}
pub unsafe fn Format_Window_String_19(
    mut text: *mut c_char,
    mut maxw: i32,
    w: *mut i32,
    h: *mut i32,
) -> i32 {
    let mut len: i32 = 0;
    'loop_: while (!(text).is_null()) && ((*text.offset((len) as isize)) != 0) {
        len.postfix_inc();
    }
    (*w) = ((len) * (6));
    (*h) = 11;
    (unsafe { CNC_Record_FormatWindowString_36(maxw, 1, (*w), (*h)) });
    return (1);
}
pub unsafe fn Hide_Mouse_21() {
    (*Record_32_get_mut())
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_25() {
    (*Record_32_get_mut())
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Call_Back_26() {
    (*Record_32_get_mut())
        .CallBacks
        .postfix_inc();
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*Record_32_get_mut())
            .KeyboardClearCalls
            .postfix_inc();
    }
}
pub unsafe fn Text_String_28(mut text: i32) -> *const c_char {
    'switch: {
        match { text } {
            __v if __v == 23 => {
                return (c"OK").as_ptr();
            }
            _ => {
                return (c"#").as_ptr();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_Record_LogicPage_37() {
    (*Record_32_get_mut())
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn CNC_Record_CallBack_38() {
    (*Record_32_get_mut())
        .CallBacks
        .postfix_inc();
}
pub unsafe fn CNC_Record_HideMouse_39() {
    (*Record_32_get_mut())
        .HideMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_40() {
    (*Record_32_get_mut())
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_41(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_32_get_mut()).BoxCalls) == (0)) {
        (*Record_32_get_mut()).BoxX = x;
        (*Record_32_get_mut()).BoxY = y;
        (*Record_32_get_mut()).BoxW = w;
        (*Record_32_get_mut()).BoxH = h;
    }
    (*Record_32_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Caption_42(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*Record_32_get_mut()).CaptionCalls) == (0)) {
        (*Record_32_get_mut()).CaptionID = id;
        (*Record_32_get_mut()).CaptionX = x;
        (*Record_32_get_mut()).CaptionY = y;
        (*Record_32_get_mut()).CaptionW = w;
    }
    (*Record_32_get_mut())
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TextPrint_43(mut which: i32, mut x: i32, mut y: i32) {
    if (((*Record_32_get_mut()).TextPrintCalls) < (4)) {
        (*Record_32_get_mut()).TextPrintWhich
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = which;
        (*Record_32_get_mut()).TextPrintX
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = x;
        (*Record_32_get_mut()).TextPrintY
            [((*Record_32_get_mut()).TextPrintCalls)
                as usize] = y;
    }
    (*Record_32_get_mut())
        .TextPrintCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_FormatWindowString_36(
    mut maxw: i32,
    mut lines: i32,
    mut w: i32,
    mut h: i32,
) {
    if (((*Record_32_get_mut()).FormatCalls) == (0)) {
        (*Record_32_get_mut()).FormatMaxW = maxw;
        (*Record_32_get_mut()).FormatLines = lines;
        (*Record_32_get_mut()).FormatW = w;
        (*Record_32_get_mut()).FormatH = h;
    }
    (*Record_32_get_mut())
        .FormatCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_15(mut key: i32) {
    if (((*Record_32_get_mut()).InputCalls) < (8)) {
        (*Record_32_get_mut()).InputKeys
            [((*Record_32_get_mut()).InputCalls) as usize] =
            key;
    }
    (*Record_32_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Add_10(mut this_id: i32, mut list_id: i32) {
    let mut i: i32 = (*Record_32_get_mut()).AddCalls;
    if ((i) < (8)) {
        (*Record_32_get_mut()).AddThisID[(i) as usize] =
            this_id;
        (*Record_32_get_mut()).AddListID[(i) as usize] =
            list_id;
    }
    (*Record_32_get_mut())
        .AddCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_11(mut forced: i32) {
    (*Record_32_get_mut())
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawVisit_12(
    mut id: i32,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut redrew: i32,
    mut pressed: i32,
) {
    let mut i: i32 = (*Record_32_get_mut()).VisitCalls;
    if ((i) < (8)) {
        (*Record_32_get_mut()).VisitID[(i) as usize] = id;
        (*Record_32_get_mut()).VisitX[(i) as usize] = x;
        (*Record_32_get_mut()).VisitY[(i) as usize] = y;
        (*Record_32_get_mut()).VisitW[(i) as usize] = w;
        (*Record_32_get_mut()).VisitH[(i) as usize] = h;
        (*Record_32_get_mut()).VisitRedrew[(i) as usize] =
            redrew;
        (*Record_32_get_mut()).VisitPressed[(i) as usize] =
            pressed;
    }
    (*Record_32_get_mut())
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOn_16(mut _a0: i32) {
    (*Record_32_get_mut())
        .TurnOnCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOff_17(mut _a0: i32) {
    (*Record_32_get_mut())
        .TurnOffCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Extract_13(mut id: i32, mut found: i32) {
    let mut i: i32 = (*Record_32_get_mut()).ExtractCalls;
    if ((i) < (8)) {
        (*Record_32_get_mut()).ExtractID[(i) as usize] = id;
        (*Record_32_get_mut()).ExtractFound[(i) as usize] =
            found;
    }
    (*Record_32_get_mut())
        .ExtractCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyboardClear_44() {
    (*Record_32_get_mut())
        .KeyboardClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_45(mut _a0: i32, mut _a1: i32) {
    (*Record_32_get_mut())
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferSave_46(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*Record_32_get_mut())
        .BufferSaveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferRestore_47(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*Record_32_get_mut()).BufferRestoreCalls) == (0)) {
        (*Record_32_get_mut()).BufferRestoreX = x;
        (*Record_32_get_mut()).BufferRestoreY = y;
        (*Record_32_get_mut()).BufferRestoreW = w;
        (*Record_32_get_mut()).BufferRestoreH = h;
    }
    (*Record_32_get_mut())
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_14() -> i32 {
    if ((*InputHead_34_get_mut())
        == (*InputTail_35_get_mut()))
    {
        return (0);
    }
    return ((*InputQueue_33_get_mut())
        [(((*InputHead_34_get_mut()).postfix_inc()) % (16))
            as usize]);
}
pub unsafe fn CNC_MsgBox_Record_Get_48() -> *const CNC_MsgBox_Record {
    return (&raw mut (*Record_32_get_mut())
        as *mut CNC_MsgBox_Record)
        .cast_const();
}
pub unsafe fn CNC_MsgBox_Record_Reset_49() {
    (*Record_32_get_mut()) = <CNC_MsgBox_Record>::default();
    (*InputHead_34_get_mut()) = 0;
    (*InputTail_35_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*Record_32_get_mut()).TextPrintWhich
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).TextPrintX
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).TextPrintY
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).BlitFrom
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).BlitTo[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Record_32_get_mut()).InputKeys
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).AddThisID
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).AddListID
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).VisitID[(i) as usize] =
                    -1_i32;
                (*Record_32_get_mut()).VisitX[(i) as usize] =
                    -1_i32;
                (*Record_32_get_mut()).VisitY[(i) as usize] =
                    -1_i32;
                (*Record_32_get_mut()).VisitW[(i) as usize] =
                    -1_i32;
                (*Record_32_get_mut()).VisitH[(i) as usize] =
                    -1_i32;
                (*Record_32_get_mut()).VisitRedrew
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).VisitPressed
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).ExtractID
                    [(i) as usize] = -1_i32;
                (*Record_32_get_mut()).ExtractFound
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*Record_32_get_mut()).BoxX = {
        (*Record_32_get_mut()).BoxY = {
            (*Record_32_get_mut()).BoxW = {
                (*Record_32_get_mut()).BoxH = -1_i32;
                (*Record_32_get_mut()).BoxH
            };
            (*Record_32_get_mut()).BoxW
        };
        (*Record_32_get_mut()).BoxY
    };
    (*Record_32_get_mut()).CaptionID = {
        (*Record_32_get_mut()).CaptionX = {
            (*Record_32_get_mut()).CaptionY = {
                (*Record_32_get_mut()).CaptionW = -1_i32;
                (*Record_32_get_mut()).CaptionW
            };
            (*Record_32_get_mut()).CaptionY
        };
        (*Record_32_get_mut()).CaptionX
    };
    (*Record_32_get_mut()).FormatMaxW = -1_i32;
    (*Record_32_get_mut()).FormatLines = -1_i32;
    (*Record_32_get_mut()).FormatW = -1_i32;
    (*Record_32_get_mut()).FormatH = -1_i32;
    (*Record_32_get_mut()).BufferSaveX = {
        (*Record_32_get_mut()).BufferSaveY = -1_i32;
        (*Record_32_get_mut()).BufferSaveY
    };
    (*Record_32_get_mut()).BufferSaveW = {
        (*Record_32_get_mut()).BufferSaveH = -1_i32;
        (*Record_32_get_mut()).BufferSaveH
    };
    (*Record_32_get_mut()).BufferRestoreX = {
        (*Record_32_get_mut()).BufferRestoreY = -1_i32;
        (*Record_32_get_mut()).BufferRestoreY
    };
    (*Record_32_get_mut()).BufferRestoreW = {
        (*Record_32_get_mut()).BufferRestoreH = -1_i32;
        (*Record_32_get_mut()).BufferRestoreH
    };
}
pub unsafe fn CNC_MsgBox_Push_Input_50(mut key: i32) {
    (*InputQueue_33_get_mut())
        [(((*InputTail_35_get_mut()).postfix_inc()) % (16))
            as usize] = key;
}
pub unsafe fn CNC_MsgBox_Surfaces_Restored_51(mut on: i32) {
    (*AllSurfaces_0_get_mut()).SurfacesRestored = on;
}

pub unsafe fn __cpp2rust_init_globals() {
    *SeenBuff_1_get();
    *VisiblePage_2_get();
    *AllSurfaces_0_get();
    *TheKeyboard_29_get();
    *Keyboard_3_get();
    *StuckOn_7_get();
    *Scheme_30_get();
    *ColorScheme_8_get();
    *FontHeight_4_get();
    *FontYSpacing_5_get();
    *FontXSpacing_6_get();
    *Record_32_get();
    *InputQueue_33_get();
    *InputHead_34_get();
    *InputTail_35_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgboxstub.cpp` fills, the
// scripted key queue and the surface monitor.
// ---------------------------------------------------------------------------

pub unsafe fn msgbox_record_get() -> *const CNC_MsgBox_Record {
    CNC_MsgBox_Record_Get_48() as *const CNC_MsgBox_Record
}

pub unsafe fn msgbox_record_reset() {
    CNC_MsgBox_Record_Reset_49();
}

pub unsafe fn msgbox_push_input(key: i32) {
    CNC_MsgBox_Push_Input_50(key);
}

pub unsafe fn msgbox_surfaces_restored(on: bool) {
    CNC_MsgBox_Surfaces_Restored_51(on as i32);
}

pub unsafe fn msgbox_color_set(bright: i32) {
    CNC_Gauge_Color_Set_31(bright);
}
