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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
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
pub struct anon_0 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union LEPTON_COMPOSITE {
    pub Raw: u16,
    pub Sub: anon_0,
}
impl Default for LEPTON_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct anon_1 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union COORD_COMPOSITE {
    pub Coord: u32,
    pub Sub: anon_1,
}
impl Default for COORD_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Coord_X_2(mut coord: u32) -> u16 {
    return ((coord).Sub.X.Raw);
}
pub unsafe fn Coord_Y_3(mut coord: u32) -> u16 {
    return ((coord).Sub.Y.Raw);
}
pub unsafe fn max_4(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn min_5(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct FileClass {
    pub Rights: i32,
    Handle: *mut ::libc::FILE,
    Filename: *const libc::c_char,
    Allocated: bool,
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (unsafe { FileClass::Set_Name(this, filename) });
    }
    pub unsafe fn File_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Filename);
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        if (!(((*this).Filename).is_null())) && ((*this).Allocated) {
            libcc2rs::free_unsafe((((*this).Filename as *mut libc::c_char) as *mut ::libc::c_void));
            (*this).Filename = std::ptr::null();
            (*this).Allocated = false;
        }
        if (filename).is_null() {
            return std::ptr::null();
        }
        (*this).Filename = (libcc2rs::strdup_unsafe(filename)).cast_const();
        (*this).Allocated = true;
        return ((*this).Filename);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        if (forced != 0) {
            (unsafe { FileClass::Open_8(this, 1) });
            (unsafe { FileClass::Close(this) });
            return ((true) as i32);
        }
        let mut probe: *mut ::libc::FILE = libc::fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        libc::fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_7(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { FileClass::Set_Name(this, filename) });
        return (unsafe { FileClass::Open_8(this, rights) });
    }
    pub unsafe fn Open_8(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { FileClass::Close(this) });
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        (*this).Rights = rights;
        let mut mode: *const libc::c_char = std::ptr::null();
        'switch: {
            match { rights } {
                __v if __v == 1 => {
                    mode = c"rb".as_ptr();
                    break 'switch;
                }
                __v if __v == 2 => {
                    mode = c"wb".as_ptr();
                    break 'switch;
                }
                __v if __v == ((1) | (2)) => {
                    mode = c"rb+".as_ptr();
                    break 'switch;
                }
                _ => {
                    return ((false) as i32);
                }
            }
        };
        (*this).Handle = libc::fopen((*this).Filename, mode);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut got: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_8(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        got = ((libcc2rs::fread_unsafe(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
        libc::fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (got);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut got: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_8(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        got = ((libcc2rs::fwrite_unsafe(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
        libc::fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (got);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            return (-1_i32);
        }
        if ((libc::fseek((*this).Handle, (pos as i64) as ::libc::c_long, dir)) != (0)) {
            return (-1_i32);
        }
        return ((libc::ftell((*this).Handle) as i64) as i32);
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if ((*this).Filename).is_null() {
                return (0);
            }
            let mut probe: *mut ::libc::FILE = libc::fopen((*this).Filename, c"rb".as_ptr());
            if (probe).is_null() {
                return (0);
            }
            libc::fseek(probe, 0_i64 as ::libc::c_long, ::libc::SEEK_END);
            let mut size: i32 = ((libc::ftell(probe) as i64) as i32);
            libc::fclose(probe);
            return (size);
        }
        let mut pos: i32 = (unsafe { FileClass::Seek(this, 0, ::libc::SEEK_CUR) });
        let mut end: i32 = (unsafe { FileClass::Seek(this, 0, ::libc::SEEK_END) });
        (unsafe { FileClass::Seek(this, pos, ::libc::SEEK_SET) });
        return (end);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            libc::fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const libc::c_char) {
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl FileClass {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FuseClass {
    pub Timer: u8,
    Arming: u8,
    HeadTo: u32,
    Proximity: i16,
}
impl FuseClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Timer).write(0_u8);
        (&raw mut (*this).Arming).write(0_u8);
        (&raw mut (*this).HeadTo).write(0_u32);
        (&raw mut (*this).Proximity).write(0_i16);
    }
}
impl DefaultConstructibleUnsafe for FuseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Timer).write(0_u8);
        (&raw mut (*this).Arming).write(0_u8);
        (&raw mut (*this).HeadTo).write(0_u32);
        (&raw mut (*this).Proximity).write(0_i16);
        (*this).Timer = 0_u8;
        (*this).Arming = 0_u8;
        (*this).HeadTo = 0_u32;
        (*this).Proximity = 0_i16;
    }
}
impl DestructibleUnsafe for FuseClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl FuseClass {
    pub unsafe fn Fuse_Target(this: *mut Self) -> u32 {
        return ((*this).HeadTo);
    }
}
impl FuseClass {
    pub unsafe fn Arm_Fuse(
        this: *mut Self,
        mut location: u32,
        mut target: u32,
        mut timeto: i32,
        mut arming: i32,
    ) {
        timeto = (unsafe { max_4(timeto, arming) });
        (*this).Timer = ((unsafe { min_5(timeto, 255) }) as u8);
        (*this).Arming = ((unsafe { min_5(arming, 255) }) as u8);
        (*this).HeadTo = target;
        (*this).Proximity = ((unsafe { Distance_6(location, target) }) as i16);
    }
}
impl FuseClass {
    pub unsafe fn Fuse_Checkup(this: *mut Self, mut newlocation: u32) -> bool {
        let mut proximity: i32 = 0_i32;
        if ((*this).Timer != 0) {
            (*this).Timer.postfix_dec();
        }
        if ((*this).Arming != 0) {
            (*this).Arming.postfix_dec();
        } else {
            if !((*this).Timer != 0) {
                return (true);
            }
            proximity = (unsafe { Distance_6(newlocation, (*this).HeadTo) });
            if ((proximity) < (16)) {
                return (true);
            }
            if ((proximity) < (256)) && ((proximity) > ((*this).Proximity as i32)) {
                return (true);
            }
            (*this).Proximity = (proximity as i16);
        }
        return (false);
    }
}
impl FuseClass {
    pub unsafe fn Fuse_Write(this: *mut Self, file: *mut FileClass) {
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).Timer as *mut u8) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).Arming as *mut u8) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).HeadTo as *mut u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).Proximity as *mut i16) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        });
    }
}
impl FuseClass {
    pub unsafe fn Fuse_Read(this: *mut Self, file: *mut FileClass) {
        (unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).Timer as *mut u8) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).Arming as *mut u8) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u8>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).HeadTo as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
        (unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).Proximity as *mut i16) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i16>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        });
    }
}
pub unsafe fn Distance_6(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_3(coord1) }) as i32) - ((unsafe { Coord_Y_3(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_2(coord1) }) as i32) - ((unsafe { Coord_X_2(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
