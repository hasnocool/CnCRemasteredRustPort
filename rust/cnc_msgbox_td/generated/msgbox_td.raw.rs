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
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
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
pub struct Keyboard {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CountDownTimerClass {
    DelayTime: i32,
    Accumulated: i32,
}
impl CountDownTimerClass {}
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
            (unsafe { Fancy_Text_Print_7(0, 0, 0, 0, 0, (*this).PrintFlags) });
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_8((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_3))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_4)))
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
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_12() });
        (unsafe { CNC_Record_Input_13((key as i32)) });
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
        (unsafe { CNC_Record_TurnOn_14(((*this).CNC_ID as i32)) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { (*this).Flag_To_Redraw() });
        (unsafe { CNC_Record_TurnOff_15(((*this).CNC_ID as i32)) });
    }
}
impl TextButtonClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct CCMessageBox {
    Caption: i32,
}
impl CCMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(0_i32);
        (*this).Caption = caption;
    }
}
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CCMessageBox::construct(this, 0);
        }
    }
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = <CCMessageBox>::zero_init();
                CCMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
impl CCMessageBox {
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
        let mut input: i32 = 0_i32;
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
        let mut factor: i32 = if ((unsafe {
            GraphicBufferClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        if (!(b1txt).is_null()) && (((*b1txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b1txt = std::ptr::null();
        }
        if (!(b2txt).is_null()) && (((*b2txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b2txt = std::ptr::null();
        }
        if (!(b3txt).is_null()) && (((*b3txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b3txt = std::ptr::null();
        }
        (unsafe { Fancy_Text_Print_7(0, 0, 0, 0, 0, (((6) | (16)) as u16)) });
        let mut b1char: libc::c_char = (0 as libc::c_char);
        let mut b2char: libc::c_char = (0 as libc::c_char);
        let mut b3char: libc::c_char = (0 as libc::c_char);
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
            }) as libc::c_char);
            bheight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_3))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_4)))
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
                }) as libc::c_char);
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
                    }) as libc::c_char);
                }
            } else {
                numbuttons = 1;
            }
        }
        buffer[((511) - (1)) as usize] = (0 as libc::c_char);
        (unsafe { strncpy_16(buffer.as_mut_ptr(), msg, (((511) - (2)) as usize)) });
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
        (unsafe {
            Set_Logic_Page_18(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)))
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
            )
        );
        object_unsafe!(
            button2,
            TextButtonClass(
                2_u32,
                b2txt,
                ((((6) | (16384)) | (16)) as u16),
                (((x) + (width)) - ((bwidth) + ((10) * (factor)))),
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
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
                ((((6) | (16384)) | (16)) as u16),
                0,
                (((y) + (height)) - ((bheight) + ((5) * (factor)))),
                -1_i32,
                -1_i32,
                (false as i32)
            )
        );
        button3.X = ((x) + (((width) - (button3.Width)) >> (1)));
        let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
        curbutton = 0;
        if (numbuttons != 0) {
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
            } else if ((numbuttons) == (2)) {
                (unsafe { GadgetClass::Add(&raw mut button2, &mut (*buttonlist)) });
                buttons[(1) as usize] = (&mut button2 as *mut TextButtonClass);
                realval[(1) as usize] = 2;
                (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
            }
        }
        (unsafe { Hide_Mouse_19() });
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
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
        }
        (unsafe { Show_Mouse_23() });
        if !(buttonlist).is_null() {
            process = true;
            pressed = false;
            'loop_: while process {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0))
                    .SurfacesRestored
                    != 0)
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_0))
                        .SurfacesRestored = 0;
                    (unsafe {
                        GraphicBufferClass::Blit(
                            &raw mut seen_buff_save,
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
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
                        (unsafe { GadgetClass::Draw_All(&raw mut (*buttonlist), true) });
                    }
                    (unsafe { Show_Mouse_23() });
                }
                (unsafe { Call_Back_24() });
                input = (unsafe { GadgetClass::Input(&raw mut (*buttonlist)) });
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
            object_unsafe!(
                timer,
                CountDownTimerClass::construct_1(BaseTimerEnum_BT_SYSTEM, 0)
            );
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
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
            (unsafe { Show_Mouse_23() });
        }
        return (retval);
    }
}
impl CCMessageBox {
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
}
impl CCMessageBox {
    pub unsafe fn Process_4(
        this: *mut Self,
        mut msg: *const libc::c_char,
        mut b1txt: i32,
        mut b2txt: i32,
        mut b3txt: i32,
        mut preserve: bool,
    ) -> i32 {
        return (unsafe {
            let _b1txt: *const libc::c_char = (unsafe { Text_String_26(b1txt) });
            let _b2txt: *const libc::c_char = (unsafe { Text_String_26(b2txt) });
            let _b3txt: *const libc::c_char = (unsafe { Text_String_26(b3txt) });
            CCMessageBox::Process_2(this, msg, _b1txt, _b2txt, _b3txt, preserve)
        });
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
        mut buffer: *mut ::libc::c_void,
    ) {
    }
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
pub static mut StuckOn_6: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FontHeight_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut FontYSpacing_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut FontXSpacing_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn String_Pixel_Width_8(mut text: *const libc::c_char) -> i32 {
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
pub static mut Record_27: std::cell::LazyCell<CNC_MsgBox_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_MsgBox_Record>::default() });
pub static mut InputQueue_28: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut InputHead_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut InputTail_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
impl GraphicBufferClass {}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (320);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (200);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(this: *mut Self, dest: *mut GraphicBufferClass) {
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BlitCalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BlitFrom[(i) as usize] =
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BlitTo[(i) as usize] =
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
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
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveCalls) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveX = x;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveY = y;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveW = w;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveH = h;
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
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
pub unsafe fn Buffer_To_Page_25(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut buffer: *mut ::libc::c_void,
    mut _a5: *mut GraphicBufferClass,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreH = h;
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_18(_a0: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Dialog_Box_20(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Draw_Caption_21(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionID = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionW = w;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .CaptionCalls
        .postfix_inc();
}
pub unsafe fn Record_TextPrint_31(mut which: i32, mut x: i32, mut y: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintCalls) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintWhich
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintCalls)
                as usize] = which;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintX
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintCalls)
                as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintY
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintCalls)
                as usize] = y;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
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
    mut _a0: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut _a3: i32,
    mut _a4: i32,
    mut _a5: u16,
) {
    (unsafe { Record_TextPrint_31(0, x, y) });
}
pub unsafe fn Format_Window_String_17(
    mut text: *mut libc::c_char,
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_23() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Call_Back_24() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .CallBacks
        .postfix_inc();
}
impl Keyboard {
    pub unsafe fn Clear() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
            .KeyboardClearCalls
            .postfix_inc();
    }
}
impl CountDownTimerClass {}
impl CountDownTimerClass {}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, mut set: i32, mut _a1: i32) -> i32 {
        (*this).DelayTime = set;
        (*this).Accumulated = 0;
        return ((*this).DelayTime);
    }
}
impl CountDownTimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
impl CountDownTimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        let mut remaining: i32 = (((*this).DelayTime) - ((*this).Accumulated));
        (*this).Accumulated.postfix_inc();
        return (remaining);
    }
}
pub unsafe fn CNC_Text_33(mut text: i32) -> *const libc::c_char {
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
pub unsafe fn Text_String_26(mut text: i32) -> *const libc::c_char {
    return (unsafe { CNC_Text_33(text) });
}
pub unsafe fn CNC_Record_LogicPage_34() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn CNC_Record_CallBack_35() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .CallBacks
        .postfix_inc();
}
pub unsafe fn CNC_Record_HideMouse_36() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .HideMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_37() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn CNC_Record_DialogBox_38(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Caption_39(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionID = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionW = w;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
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
pub unsafe fn CNC_Record_FormatWindowString_32(mut _a0: *const libc::c_char, mut maxw: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).FormatCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).FormatMaxW = maxw;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .FormatCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_13(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).InputCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Add_9(mut this_id: i32, mut list_id: i32) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).AddCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).AddThisID[(i) as usize] =
            this_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).AddListID[(i) as usize] =
            list_id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .AddCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_10(mut forced: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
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
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitID[(i) as usize] = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitX[(i) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitY[(i) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitW[(i) as usize] = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitH[(i) as usize] = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitRedrew[(i) as usize] =
            redrew;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOn_14(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .TurnOnCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_TurnOff_15(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .TurnOffCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyboardClear_41() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .KeyboardClearCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_42(mut _a0: i32, mut _a1: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BlitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferSave_43(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BufferSaveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BufferRestore_44(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreCalls) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreH = h;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        .BufferRestoreCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_12() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_29))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_30)))
    {
        return (0);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_28))
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_29)).postfix_inc()) % (16))
            as usize]);
}
pub unsafe fn CNC_MsgBox_Record_Get_45() -> *const CNC_MsgBox_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27))
        as *mut CNC_MsgBox_Record)
        .cast_const();
}
pub unsafe fn CNC_MsgBox_Record_Reset_46() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)) = <CNC_MsgBox_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_30)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintWhich
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintX
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).TextPrintY
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BlitFrom
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BlitTo[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).InputKeys
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).AddThisID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).AddListID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitID[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitW[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitH[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).VisitRedrew
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxY = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxW = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxH = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxH
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxW
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BoxY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionID = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionX = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionY = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionW = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionW
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionY
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).CaptionX
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).FormatMaxW = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveY = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveW = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveH = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferSaveH
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreX = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreY = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreY
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreW = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreH = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_27)).BufferRestoreH
    };
}
pub unsafe fn CNC_MsgBox_Push_Input_47(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_28))
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_30)).postfix_inc()) % (16))
            as usize] = key;
}
pub unsafe fn CNC_MsgBox_Surfaces_Restored_48(mut on: i32) {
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
    std::cell::LazyCell::force(&*&raw const StuckOn_6);
    std::cell::LazyCell::force(&*&raw const FontHeight_3);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_4);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_5);
    std::cell::LazyCell::force(&*&raw const Record_27);
    std::cell::LazyCell::force(&*&raw const InputQueue_28);
    std::cell::LazyCell::force(&*&raw const InputHead_29);
    std::cell::LazyCell::force(&*&raw const InputTail_30);
}
