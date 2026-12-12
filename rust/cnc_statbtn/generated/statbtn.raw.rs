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
pub type anon_0 = u32;
pub const anon_0_TPF_8POINT: anon_0 = 2;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_RIGHT: anon_0 = 512;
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
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut libc::c_char {
        return ((*this).BufferPtr as *mut libc::c_char);
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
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
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,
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
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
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
    }
    pub unsafe fn Set_Color_Scheme(mut scheme: *mut RemapControlType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_5)) = scheme;
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_5));
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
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
impl GadgetClass {}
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
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct StaticButtonClass {
    #[destroy]
    Background: Buffer,
    String: *mut libc::c_char,
    PrintFlags: u16,
}
impl StaticButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: u32,
        mut text: *const libc::c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).PrintFlags).write(style);
        (unsafe { (*this).Set_Text(text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width =
                    ((unsafe { String_Pixel_Width_6(((*this).String).cast_const()) }) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32);
            }
        }
    }
}
impl DefaultConstructibleUnsafe for StaticButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).PrintFlags).write((anon_0_TPF_8POINT as u16));
    }
}
impl StaticButtonClass {}
impl StaticButtonClass {
    unsafe fn Set_Text(&mut self, text: *const libc::c_char, resize: bool) {
        if !((self.String).is_null()) {
            {
                let __p = self.String;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            self.String = std::ptr::null_mut();
        }
        if !((text).is_null()) {
            self.String = Box::leak(
                (0..(libc::strlen(text)).wrapping_add(1_usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            if !((self.String).is_null()) {
                (unsafe { strcpy_9(self.String, text) });
            }
        }
        (unsafe { self.Flag_To_Redraw() });
        if (resize) && (!((self.String).is_null())) {
            (unsafe { self.Draw_Background() });
            self.Width = ((unsafe { String_Pixel_Width_6((self.String).cast_const()) }) as i32);
            self.Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)));
            (unsafe {
                let mut _buffer: Buffer = <Buffer>::zero_init();
                Buffer::construct_1(&raw mut _buffer, std::ptr::null_mut(), 0);
                assign_unsafe!(self.Background = _buffer)
            });
        }
    }
}
impl StaticButtonClass {
    unsafe fn Draw_Background(&mut self) {
        if (((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null())
            && ((self.Width) > (0)))
            && ((self.Height) > (0))
        {
            {
                let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
                Buffer::construct_2(__p, ((self.Width) * (self.Height)));
                __p
            };
            if !((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()) {
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    let _buff: *mut ::libc::c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                    let _size: i32 = (unsafe { Buffer::Get_Size(&raw const self.Background) });
                    GraphicViewPortClass::To_Buffer(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _x,
                        _y,
                        _w,
                        _h,
                        _buff,
                        _size,
                    )
                });
            }
        }
        if (!((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()))
            && ((unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) != 0)
        {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                let _Buffer: *mut ::libc::c_void =
                    (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                Buffer_To_Page_10(
                    _x,
                    _y,
                    _w,
                    _h,
                    _Buffer,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            });
            (unsafe {
                GraphicViewPortClass::Unlock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            });
        }
    }
}
impl StaticButtonClass {
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if !((self.String).is_null()) {
            let x: i32 = self.X;
            if (((self.PrintFlags as i32) & (anon_0_TPF_CENTER as i32)) != 0) {
                x += ((self.Width) / (2));
            }
            if (((self.PrintFlags as i32) & (anon_0_TPF_RIGHT as i32)) != 0) {
                x += ((self.Width) - (1));
            }
            (unsafe {
                let _y: u32 = (self.Y as u32);
                let _flag: u16 = self.PrintFlags;
                Fancy_Text_Print_11(
                    text,
                    (x as u32),
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    _flag,
                    Box::new([]),
                )
            });
        }
    }
}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Buffer::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("Buffer::copy_constructor is never defined")
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("Buffer::destroy is never defined")
    }
}
unsafe impl GadgetClass for StaticButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Text(&mut self, text: *const libc::c_char, resize: bool) {
        if !((self.String).is_null()) {
            {
                let __p = self.String;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            self.String = std::ptr::null_mut();
        }
        if !((text).is_null()) {
            self.String = Box::leak(
                (0..(libc::strlen(text)).wrapping_add(1_usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            if !((self.String).is_null()) {
                (unsafe { strcpy_9(self.String, text) });
            }
        }
        (unsafe { self.Flag_To_Redraw() });
        if (resize) && (!((self.String).is_null())) {
            (unsafe { self.Draw_Background() });
            self.Width = ((unsafe { String_Pixel_Width_6((self.String).cast_const()) }) as i32);
            self.Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)));
            (unsafe {
                let mut _buffer: Buffer = <Buffer>::zero_init();
                Buffer::construct_1(&raw mut _buffer, std::ptr::null_mut(), 0);
                assign_unsafe!(self.Background = _buffer)
            });
        }
    }
    unsafe fn Draw_Background(&mut self) {
        if (((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null())
            && ((self.Width) > (0)))
            && ((self.Height) > (0))
        {
            {
                let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
                Buffer::construct_2(__p, ((self.Width) * (self.Height)));
                __p
            };
            if !((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()) {
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    let _buff: *mut ::libc::c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                    let _size: i32 = (unsafe { Buffer::Get_Size(&raw const self.Background) });
                    GraphicViewPortClass::To_Buffer(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _x,
                        _y,
                        _w,
                        _h,
                        _buff,
                        _size,
                    )
                });
            }
        }
        if (!((unsafe { Buffer::Get_Buffer(&raw const self.Background) }).is_null()))
            && ((unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) != 0)
        {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                let _Buffer: *mut ::libc::c_void =
                    (unsafe { Buffer::to_pmutlibcc_void(&raw const self.Background) });
                Buffer_To_Page_10(
                    _x,
                    _y,
                    _w,
                    _h,
                    _Buffer,
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            });
            (unsafe {
                GraphicViewPortClass::Unlock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            });
        }
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if !((self.String).is_null()) {
            let x: i32 = self.X;
            if (((self.PrintFlags as i32) & (anon_0_TPF_CENTER as i32)) != 0) {
                x += ((self.Width) / (2));
            }
            if (((self.PrintFlags as i32) & (anon_0_TPF_RIGHT as i32)) != 0) {
                x += ((self.Width) - (1));
            }
            (unsafe {
                let _y: u32 = (self.Y as u32);
                let _flag: u16 = self.PrintFlags;
                Fancy_Text_Print_11(
                    text,
                    (x as u32),
                    _y,
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    _flag,
                    Box::new([]),
                )
            });
        }
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = (self.String).cast_const();
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
