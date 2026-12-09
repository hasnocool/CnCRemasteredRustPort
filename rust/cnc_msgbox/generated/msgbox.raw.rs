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
pub struct RemapControlType {
    pub Bright: u8,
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {}
impl GraphicBufferClass {}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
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
pub struct KeyboardClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_8));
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
    pub IsBlackBorder: u32,
    pub String: *const libc::c_char,
    pub PrintFlags: u16,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: *const libc::c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_9((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_5)))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
}
impl GadgetClass {}
impl GadgetClass {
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
}
impl GadgetClass {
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
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_14() });
        (unsafe { CNC_Record_Input_15((key as i32)) });
        return (key);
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
impl ControlClass {}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { (*this).Flag_To_Redraw() });
        (unsafe { CNC_Record_TurnOn_16(((*this).CNC_ID as i32)) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { (*this).Flag_To_Redraw() });
        (unsafe { CNC_Record_TurnOff_17(((*this).CNC_ID as i32)) });
    }
}
impl TextButtonClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct WWMessageBox {
    Caption: i32,
}
impl WWMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(0_i32);
        (*this).Caption = caption;
    }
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
impl WWMessageBox {
    pub unsafe fn Process_2(
        this: *mut Self,
        mut msg: *const libc::c_char,
        mut b1txt: *const libc::c_char,
        mut b2txt: *const libc::c_char,
        mut b3txt: *const libc::c_char,
        mut preserve: bool,
    ) -> i32 {
        let mut buffer: [libc::c_char; 511] = [(0 as libc::c_char); 511];
        let mut retval: i32 = 0_i32;
        let mut process: bool = false;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 3] = [std::ptr::null_mut(); 3];
        let mut back: *mut ::libc::c_void = std::ptr::null_mut();
        let mut display: i32 = 0_i32;
        let mut realval: [i32; 5] = [0_i32; 5];
        object_unsafe!(
            seen_buff_save,
            GraphicBufferClass::construct_1(
                (unsafe {
                    GraphicBufferClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
                    )
                }),
                (unsafe {
                    GraphicBufferClass::Get_Height(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
                    )
                }),
                std::ptr::null_mut()
            )
        );
        if (!((b1txt).is_null())) && (((*b1txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b1txt = std::ptr::null();
        }
        if (!((b2txt).is_null())) && (((*b2txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b2txt = std::ptr::null();
        }
        if (!((b3txt).is_null())) && (((*b3txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b3txt = std::ptr::null();
        }
        let mut bwidth: i32 = 0_i32;
        let mut bheight: i32 = 0_i32;
        let mut numbuttons: i32 = 0;
        if !((b1txt).is_null()) {
            bheight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_5)))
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
        buffer[((511) - (1)) as usize] = (0 as libc::c_char);
        (unsafe { strncpy_18(buffer.as_mut_ptr(), msg, (((511) - (1)) as usize)) });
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
            )
        }) - (width))
            / (2));
        let mut y: i32 = (((unsafe {
            GraphicBufferClass::Get_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
            )
        }) - (height))
            / (2));
        let mut printx: i32 = ((x) + ((20) * (2)));
        if ((lines) == (1)) {
            printx = ((x) + ((width) / (2)));
            tpf = (((tpf as i32) | (256)) as u16);
        }
        (unsafe {
            Set_Logic_Page_20(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
        });
        (unsafe {
            GraphicBufferClass::Blit(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
                &mut seen_buff_save,
            )
        });
        object_unsafe!(
            button1,
            TextButtonClass(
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
            )
        );
        object_unsafe!(
            button2,
            TextButtonClass(
                2_u32,
                b2txt,
                ((((256) | (6)) | (16)) as u16),
                (((x) + (width)) - ((bwidth) + ((20) * (2)))),
                (((y) + (height)) - ((bheight) + ((15) * (2)))),
                bwidth,
                -1_i32,
                (false as i32)
            )
        );
        object_unsafe!(
            button3,
            TextButtonClass(
                3_u32,
                b3txt,
                ((((256) | (6)) | (16)) as u16),
                0,
                (((y) + (height)) - ((bheight) + ((15) * (2)))),
                -1_i32,
                -1_i32,
                (false as i32)
            )
        );
        button3.X = ((x) + (((width) - (button3.Width)) >> (1)));
        let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
        curbutton = 0;
        {
            let mut __tmp_0 = { (buttons.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*mut TextButtonClass; 3]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
        if ((numbuttons) > (0)) {
            buttonlist = (&mut button1 as *mut TextButtonClass);
            buttons[(0) as usize] = (&mut button1 as *mut TextButtonClass);
            realval[(0) as usize] = 1;
            if ((numbuttons) > (2)) {
                (unsafe { GadgetClass::Add(&raw mut button3, &mut (*buttonlist)) });
                buttons[(1) as usize] = (&mut button3 as *mut TextButtonClass);
                realval[(1) as usize] = 3;
                (unsafe { GadgetClass::Add(&raw mut button2, &mut (*buttonlist)) });
                buttons[(2) as usize] = (&mut button2 as *mut TextButtonClass);
                realval[(2) as usize] = 2;
                (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
            } else {
                if ((numbuttons) == (2)) {
                    (unsafe { GadgetClass::Add(&raw mut button2, &mut (*buttonlist)) });
                    buttons[(1) as usize] = (&mut button2 as *mut TextButtonClass);
                    realval[(1) as usize] = 2;
                    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                }
            }
        }
        (unsafe { Hide_Mouse_21() });
        if preserve {
            back = (Box::leak(
                (0..(((width) * (height)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
            (unsafe {
                let _w: i32 = width;
                let _h: i32 = height;
                let _size: i32 = ((width) * (height));
                GraphicBufferClass::To_Buffer(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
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
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
        }
        (unsafe { Show_Mouse_25() });
        if !(buttonlist).is_null() {
            process = true;
            pressed = false;
            'loop_: while process {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0))
                    .SurfacesRestored
                    != 0)
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0))
                        .SurfacesRestored = (false as i32);
                    (unsafe {
                        GraphicBufferClass::Blit(
                            &raw mut seen_buff_save,
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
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
                        (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
                    }
                    (unsafe { Show_Mouse_25() });
                }
                (unsafe { Call_Back_26() });
                let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*buttonlist)) });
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
                                    ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                                });
                                (unsafe { (*buttons[(curbutton) as usize]).Flag_To_Redraw() });
                                curbutton.postfix_dec();
                                if ((curbutton) < (0)) {
                                    curbutton = ((numbuttons) - (1));
                                }
                                (unsafe {
                                    ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                                });
                                (unsafe { (*buttons[(curbutton) as usize]).Flag_To_Redraw() });
                            }
                            break 'switch;
                        }
                        __v if __v == (4102) => {
                            if ((numbuttons) > (1)) {
                                (unsafe {
                                    ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                                });
                                (unsafe { (*buttons[(curbutton) as usize]).Flag_To_Redraw() });
                                curbutton.postfix_inc();
                                if ((curbutton) > ((numbuttons) - (1))) {
                                    curbutton = 0;
                                }
                                (unsafe {
                                    ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                                });
                                (unsafe { (*buttons[(curbutton) as usize]).Flag_To_Redraw() });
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
                        ((unsafe { GadgetClass::Extract_Gadget(&raw mut (*buttonlist), 1_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off(&raw mut (*toggle)) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    toggle =
                        ((unsafe { GadgetClass::Extract_Gadget(&raw mut (*buttonlist), 2_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off(&raw mut (*toggle)) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    toggle =
                        ((unsafe { GadgetClass::Extract_Gadget(&raw mut (*buttonlist), 3_u32) })
                            as *mut TextButtonClass);
                    if !((toggle).is_null()) {
                        (unsafe { ToggleClass::Turn_Off(&raw mut (*toggle)) });
                        (*toggle).IsPressed = (false as u32);
                    }
                    if (((selection) == (1)) || ((selection) == (2))) || ((selection) == (3)) {
                        let mut toggle: *mut TextButtonClass = ((unsafe {
                            GadgetClass::Extract_Gadget(&raw mut (*buttonlist), (selection as u32))
                        })
                            as *mut TextButtonClass);
                        if !((toggle).is_null()) {
                            (unsafe { ToggleClass::Turn_On(&raw mut (*toggle)) });
                            (*toggle).IsPressed = (true as u32);
                        }
                    }
                    (unsafe { Hide_Mouse_21() });
                    (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_3))),
                )
            });
        }
        if preserve {
            (unsafe { Hide_Mouse_21() });
            if ((unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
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
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                            as *mut GraphicBufferClass),
                    )
                });
            }
            (unsafe {
                GraphicBufferClass::Unlock(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
                )
            });
            {
                let __p = back;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
            back = std::ptr::null_mut();
            (unsafe { Show_Mouse_25() });
        }
        return (retval);
    }
}
impl WWMessageBox {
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
}
impl WWMessageBox {
    pub unsafe fn Process_4(
        this: *mut Self,
        mut msg: *const libc::c_char,
        mut b1txt: i32,
        mut b2txt: i32,
        mut b3txt: i32,
        mut preserve: bool,
    ) -> i32 {
        return (unsafe {
            let _b1txt: *const libc::c_char = (unsafe { Text_String_28(b1txt) });
            let _b2txt: *const libc::c_char = (unsafe { Text_String_28(b2txt) });
            let _b3txt: *const libc::c_char = (unsafe { Text_String_28(b3txt) });
            WWMessageBox::Process_2(this, msg, _b1txt, _b2txt, _b3txt, preserve)
        });
    }
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut buffer: *mut ::libc::c_void,
    ) {
    }
}
pub static mut SeenBuff_1: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut VisiblePage_2: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AllSurfaces_0: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe { <SurfaceMonitorClass>::default() });
pub static mut TheKeyboard_29: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_3: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TheKeyboard_29))
            as *mut KeyboardClass)
    });
pub static mut StuckOn_7: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Scheme_30: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub static mut ColorScheme_8: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scheme_30))
            as *mut RemapControlType)
    });
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
pub unsafe fn CNC_Gauge_Color_Set_31(mut bright: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scheme_30)).Bright = (bright as u8);
}
pub static mut FontHeight_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut FontYSpacing_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut FontXSpacing_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn String_Pixel_Width_9(mut text: *const libc::c_char) -> i32 {
    return (if !(text).is_null() {
        (((6_usize).wrapping_mul(libc::strlen(text))) as i32)
    } else {
        0
    });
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
pub static mut Record_32: std::cell::LazyCell<CNC_MsgBox_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_MsgBox_Record>::default() });
pub static mut InputQueue_33: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut InputHead_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut InputTail_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
impl GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (640);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (400);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(this: *mut Self, dest: *mut GraphicBufferClass) {
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BlitCalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BlitFrom[(i) as usize] =
                if ((this)
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                        as *mut GraphicBufferClass))
                {
                    1
                } else {
                    if ((this)
                        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2))
                            as *mut GraphicBufferClass))
                    {
                        2
                    } else {
                        0
                    }
                };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BlitTo[(i) as usize] =
                if ((dest)
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                        as *mut GraphicBufferClass))
                {
                    1
                } else {
                    if ((dest)
                        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2))
                            as *mut GraphicBufferClass))
                    {
                        2
                    } else {
                        0
                    }
                };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
            .BlitCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn To_Buffer(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut _a5: i32,
    ) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveCalls) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveX = x;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveY = y;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveW = w;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveH = h;
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
            .BufferSaveCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        return (1);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Unlock(this: *mut Self) {}
}
pub unsafe fn Buffer_To_Page_27(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut buffer: *mut ::libc::c_void,
    mut _a5: *mut GraphicBufferClass,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreH = h;
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_20(_a0: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Dialog_Box_22(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_23(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionID = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionW = w;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_24(
    mut _a0: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut _a3: *mut RemapControlType,
    mut _a4: i32,
    mut _a5: u16,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintWhich
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintX
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintY
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = y;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .TextPrintCalls
        .postfix_inc();
}
pub unsafe fn Format_Window_String_19(
    mut text: *mut libc::c_char,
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_25() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Call_Back_26() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .CallBacks
        .postfix_inc();
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
            .KeyboardClearCalls
            .postfix_inc();
    }
}
pub unsafe fn Text_String_28(mut text: i32) -> *const libc::c_char {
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn CNC_Record_CallBack_38() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .CallBacks
        .postfix_inc();
}
pub unsafe fn CNC_Record_HideMouse_39() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .HideMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_40() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_41(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Caption_42(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionID = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionW = w;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TextPrint_43(mut which: i32, mut x: i32, mut y: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintWhich
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = which;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintX
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintY
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintCalls)
                as usize] = y;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .TextPrintCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_FormatWindowString_36(
    mut maxw: i32,
    mut lines: i32,
    mut w: i32,
    mut h: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatMaxW = maxw;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatLines = lines;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .FormatCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_15(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).InputCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Add_10(mut this_id: i32, mut list_id: i32) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).AddCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).AddThisID[(i) as usize] =
            this_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).AddListID[(i) as usize] =
            list_id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .AddCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_11(mut forced: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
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
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitID[(i) as usize] = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitX[(i) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitY[(i) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitW[(i) as usize] = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitH[(i) as usize] = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitRedrew[(i) as usize] =
            redrew;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitPressed[(i) as usize] =
            pressed;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOn_16(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .TurnOnCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOff_17(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .TurnOffCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Extract_13(mut id: i32, mut found: i32) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).ExtractCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).ExtractID[(i) as usize] = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).ExtractFound[(i) as usize] =
            found;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .ExtractCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyboardClear_44() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .KeyboardClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_45(mut _a0: i32, mut _a1: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferSave_46(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BufferSaveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferRestore_47(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_14() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_34))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_35)))
    {
        return (0);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_33))
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_34)).postfix_inc()) % (16))
            as usize]);
}
pub unsafe fn CNC_MsgBox_Record_Get_48() -> *const CNC_MsgBox_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32))
        as *mut CNC_MsgBox_Record)
        .cast_const();
}
pub unsafe fn CNC_MsgBox_Record_Reset_49() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)) = <CNC_MsgBox_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_35)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintWhich
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintX
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).TextPrintY
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BlitFrom
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BlitTo[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).InputKeys
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).AddThisID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).AddListID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitID[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitW[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitH[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitRedrew
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).VisitPressed
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).ExtractID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).ExtractFound
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxY = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxW = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxH = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxH
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxW
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BoxY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionID = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionX = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionY = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionW = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionW
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionY
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).CaptionX
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatMaxW = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatLines = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatW = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).FormatH = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveY = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveW = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveH = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferSaveH
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreY = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreW = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreH = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_32)).BufferRestoreH
    };
}
pub unsafe fn CNC_MsgBox_Push_Input_50(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_33))
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_35)).postfix_inc()) % (16))
            as usize] = key;
}
pub unsafe fn CNC_MsgBox_Surfaces_Restored_51(mut on: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0)).SurfacesRestored = on;
}
unsafe impl ToggleClass for TextButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SeenBuff_1);
    std::cell::LazyCell::force(&*&raw const VisiblePage_2);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_0);
    std::cell::LazyCell::force(&*&raw const TheKeyboard_29);
    std::cell::LazyCell::force(&*&raw const Keyboard_3);
    std::cell::LazyCell::force(&*&raw const StuckOn_7);
    std::cell::LazyCell::force(&*&raw const Scheme_30);
    std::cell::LazyCell::force(&*&raw const ColorScheme_8);
    std::cell::LazyCell::force(&*&raw const FontHeight_4);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_5);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_6);
    std::cell::LazyCell::force(&*&raw const Record_32);
    std::cell::LazyCell::force(&*&raw const InputQueue_33);
    std::cell::LazyCell::force(&*&raw const InputHead_34);
    std::cell::LazyCell::force(&*&raw const InputTail_35);
}
