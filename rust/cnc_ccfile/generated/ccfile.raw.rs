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
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct MixFileClass {
    pub Filename: *const libc::c_char,
}
impl MixFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Filename).write(filename);
    }
}
pub unsafe fn Force_CD_Available_2(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Prog_End_3(mut _a0: *const libc::c_char, mut _a1: bool) {}
pub unsafe fn Emergency_Exit_4(mut _a0: i32) {}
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
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CDFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    Handle: *mut ::libc::FILE,
    Filename: *const libc::c_char,
    Allocated: bool,
    IsDisabled: u32,
}
impl CDFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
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
        (unsafe { CDFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (libcc2rs::strdup_unsafe(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { CDFileClass::Error(this, libc::ENOMEM, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
    }
    pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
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
    pub unsafe fn Open_9(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { CDFileClass::Open_10(this, rights) });
    }
    pub unsafe fn Open_10(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { CDFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { CDFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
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
        if ((*this).Handle).is_null() {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                CDFileClass::Error(
                    this,
                    (*libcc2rs::cpp2rust_errno_unsafe()),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
            (unsafe { CDFileClass::Seek(this, 0, ::libc::SEEK_SET) });
        }
        return ((true) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { CDFileClass::Open_10(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        if (((*this).BiasLength) != (-1_i32)) {
            let mut remainder: i32 =
                (((*this).BiasLength) - (unsafe { CDFileClass::Seek(this, 0, ::libc::SEEK_CUR) }));
            size = if ((size) < (remainder)) {
                size
            } else {
                remainder
            };
        }
        'loop_: while ((size) > (0)) {
            let mut desired: i32 = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as i32);
            let mut actual: usize =
                libcc2rs::fread_unsafe(buffer, 1_usize, (desired as usize), (*this).Handle);
            buffer =
                ((buffer as *mut libc::c_char).offset((actual) as isize) as *mut ::libc::c_void);
            bytesread += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                break;
            }
        }
        if (opened != 0) {
            (unsafe { CDFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            'switch: {
                match { dir } {
                    __v if __v == ::libc::SEEK_SET => {
                        if ((pos) > ((*this).BiasLength)) {
                            pos = (*this).BiasLength;
                        }
                        pos += (*this).BiasStart;
                        break 'switch;
                    }
                    __v if __v == ::libc::SEEK_CUR => {
                        break 'switch;
                    }
                    __v if __v == ::libc::SEEK_END => {
                        dir = ::libc::SEEK_SET;
                        pos += (((*this).BiasStart) + ((*this).BiasLength));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            let mut newpos: i32 =
                ((unsafe { CDFileClass::Raw_Seek(this, pos, dir) }) - ((*this).BiasStart));
            if ((newpos) < (0)) {
                newpos = ((unsafe {
                    let _pos: i32 = (*this).BiasStart;
                    CDFileClass::Raw_Seek(this, _pos, ::libc::SEEK_SET)
                }) - ((*this).BiasStart));
            }
            if ((newpos) > ((*this).BiasLength)) {
                newpos = ((unsafe {
                    let _pos: i32 = (((*this).BiasStart) + ((*this).BiasLength));
                    CDFileClass::Raw_Seek(this, _pos, ::libc::SEEK_SET)
                }) - ((*this).BiasStart));
            }
            return (newpos);
        }
        return (unsafe { CDFileClass::Raw_Seek(this, pos, dir) });
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            let mut pos: i32 = (unsafe { CDFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) });
            let mut end: i32 = (unsafe { CDFileClass::Raw_Seek(this, 0, ::libc::SEEK_END) });
            (unsafe { CDFileClass::Raw_Seek(this, pos, ::libc::SEEK_SET) });
            return (end);
        }
        let mut probe: *mut ::libc::FILE = if !((*this).Filename).is_null() {
            libc::fopen((*this).Filename, c"rb".as_ptr())
        } else {
            std::ptr::null_mut()
        };
        if (probe).is_null() {
            return (0);
        }
        libc::fseek(probe, 0_i64 as ::libc::c_long, ::libc::SEEK_END);
        let mut size: i32 = ((libc::ftell(probe) as i64) as i32);
        libc::fclose(probe);
        return (size);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { CDFileClass::Open_10(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        'loop_: while ((size) > (0)) {
            let mut desired: i32 = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as i32);
            let mut actual: usize =
                libcc2rs::fwrite_unsafe(buffer, 1_usize, (desired as usize), (*this).Handle);
            buffer =
                ((buffer as *mut libc::c_char).offset((actual) as isize) as *const ::libc::c_void);
            bytesread += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                (unsafe {
                    let _filename: *const libc::c_char = (*this).Filename;
                    CDFileClass::Error(this, libc::ENOSPC, (false as i32), _filename)
                });
                break;
            }
        }
        if (((*this).BiasLength) != (-1_i32)) {
            if ((unsafe { CDFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) })
                > (((*this).BiasStart) + ((*this).BiasLength)))
            {
                (*this).BiasLength =
                    ((unsafe { CDFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) })
                        - ((*this).BiasStart));
            }
        }
        libc::fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { CDFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            libc::fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Get_Date_Time(this: *mut Self) -> u32 {
        return ((0) as u32);
    }
    pub unsafe fn Set_Date_Time(this: *mut Self, mut datetime: u32) -> bool {
        return (true);
    }
    pub unsafe fn Error(
        this: *mut Self,
        mut error: i32,
        mut canretry: i32,
        mut filename: *const libc::c_char,
    ) {
    }
    pub unsafe fn Bias(this: *mut Self, mut start: i32, mut length: i32) {
        if ((start) == (0)) {
            (*this).BiasStart = 0;
            (*this).BiasLength = -1_i32;
            return;
        }
        (*this).BiasLength = ((unsafe { CDFileClass::Size(this) }) as i32);
        (*this).BiasStart += start;
        if ((length) != (-1_i32)) {
            (*this).BiasLength = if (((*this).BiasLength) < (length)) {
                (*this).BiasLength
            } else {
                length
            };
        }
        (*this).BiasLength = if (((*this).BiasLength) > (0)) {
            (*this).BiasLength
        } else {
            0
        };
        if ((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { CDFileClass::Seek(this, 0, ::libc::SEEK_SET) });
        }
    }
    pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut ::libc::FILE {
        return ((*this).Handle);
    }
    unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { CDFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                CDFileClass::Error(this, libc::EBADF, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((libc::fseek((*this).Handle, (pos as i64) as ::libc::c_long, dir)) != (0)) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                CDFileClass::Error(
                    this,
                    (*libcc2rs::cpp2rust_errno_unsafe()),
                    (false as i32),
                    _filename,
                )
            });
            return (-1_i32);
        }
        return ((libc::ftell((*this).Handle) as i64) as i32);
    }
}
impl DefaultConstructibleUnsafe for CDFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (&raw mut (*this).IsDisabled).write((false as u32));
    }
}
impl CDFileClass {}
impl DestructibleUnsafe for CDFileClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { CDFileClass::Close(this) });
        if ((*this).Allocated) && (!((*this).Filename).is_null()) {
            libcc2rs::free_unsafe((((*this).Filename as *mut libc::c_char) as *mut ::libc::c_void));
            (*this).Filename = std::ptr::null();
            (*this).Allocated = false;
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    Data: Buffer,
    Position: i32,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        Buffer::construct_1(&raw mut (*this).Data, std::ptr::null_mut(), 0);
        (&raw mut (*this).Position).write(0);
        (unsafe { CDFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Is_Resident(this: *const Self) -> bool {
        return (!((unsafe { Buffer::Get_Buffer(&raw const (*this).Data) }).is_null()));
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        Buffer::construct_1(&raw mut (*this).Data, std::ptr::null_mut(), 0);
        (&raw mut (*this).Position).write(0);
    }
}
impl DestructibleUnsafe for CCFileClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Position = 0;
        DestructibleUnsafe::destroy(&raw mut (*this).Data);
    }
}
impl CCFileClass {}
impl CCFileClass {
    unsafe fn Error(&mut self, _a0: i32, _a1: i32, _a2: *const libc::c_char) {
        if !(unsafe {
            Force_CD_Available_2((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_0)))
        }) {
            (unsafe { Prog_End_3(c"CCFileClass::Error CD not found".as_ptr(), true) });
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_1)) != 0) {
                (unsafe { Emergency_Exit_4(1) });
            }
        }
    }
}
impl CCFileClass {
    unsafe fn Write(&mut self, buffer: *const ::libc::c_void, size: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            (unsafe {
                let _arg2: *const libc::c_char =
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) });
                self.Error(libc::EACCES, (false as i32), _arg2)
            });
        }
        return (unsafe { CDFileClass::Write((self as *mut CCFileClass), buffer, size) });
    }
}
impl CCFileClass {
    unsafe fn Read(&mut self, buffer: *mut ::libc::c_void, size: i32) -> i32 {
        let opened: bool = false;
        if !((unsafe { self.Is_Open() }) != 0) {
            if ((unsafe { self.Open_8(1) }) != 0) {
                opened = true;
            }
        }
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            let maximum: i32 =
                ((unsafe { Buffer::Get_Size(&raw const self.Data) }) - (self.Position));
            size = if ((maximum) < (size)) { maximum } else { size };
            if (size != 0) {
                {
                    let mut __tmp_2 = {
                        ((unsafe { Buffer::to_pmutlibcc_char(&raw const self.Data) })
                            .offset((self.Position) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_3 = { (size as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, buffer, __tmp_3)
                    }
                    buffer
                };
                self.Position += size;
            }
            if opened {
                (unsafe { self.Close() });
            }
            return (size);
        }
        let s: i32 = (unsafe { CDFileClass::Read((self as *mut CCFileClass), buffer, size) });
        if opened {
            (unsafe { self.Close() });
        }
        return (s);
    }
}
impl CCFileClass {
    unsafe fn Seek(&mut self, pos: i32, dir: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            'switch: {
                match { dir } {
                    __v if __v == ::libc::SEEK_END => {
                        self.Position = (unsafe { Buffer::Get_Size(&raw const self.Data) });
                        break 'switch;
                    }
                    __v if __v == ::libc::SEEK_SET => {
                        self.Position = 0;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            self.Position += pos;
            self.Position = if ((self.Position) < (0)) {
                0
            } else {
                self.Position
            };
            self.Position =
                if ((self.Position) > (unsafe { Buffer::Get_Size(&raw const self.Data) })) {
                    (unsafe { Buffer::Get_Size(&raw const self.Data) })
                } else {
                    self.Position
                };
            return (self.Position);
        }
        return (unsafe { CDFileClass::Seek((self as *mut CCFileClass), pos, dir) });
    }
}
impl CCFileClass {
    unsafe fn Size(&mut self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            return (unsafe { Buffer::Get_Size(&raw const self.Data) });
        }
        if !((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) })
            != 0)
        {
            let length: i32 = 0;
            (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    (&mut length as *mut i32),
                )
            });
            return (length);
        }
        return (unsafe { CDFileClass::Size((self as *mut CCFileClass)) });
    }
}
impl CCFileClass {
    unsafe fn Is_Available(&mut self, _a0: i32) -> i32 {
        if ((unsafe { self.Is_Open() }) != 0) {
            return ((true) as i32);
        }
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) });
    }
}
impl CCFileClass {
    unsafe fn Is_Open(&self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *const CCFileClass)) }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Open((self as *const CCFileClass).cast_const()) });
    }
}
impl CCFileClass {
    unsafe fn Close(&mut self) {
        {
            let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
            Buffer::construct_1(__p, std::ptr::null_mut(), 0);
            __p
        };
        self.Position = 0;
        (unsafe { CDFileClass::Close((self as *mut CCFileClass)) });
    }
}
impl CCFileClass {
    unsafe fn Open_8(&mut self, rights: i32) -> i32 {
        (unsafe { self.Close() });
        if (((rights) & (2)) != 0)
            || ((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) })
                != 0)
        {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass), rights) });
        }
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        let pointer: *mut ::libc::c_void = std::ptr::null_mut();
        let length: i32 = 0;
        let start: i32 = 0;
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                (&mut pointer as *mut *mut ::libc::c_void),
                (&mut mixfile as *mut *mut MixFileClass),
                (&mut start as *mut i32),
                (&mut length as *mut i32),
            )
        }) {
            assert!(!((mixfile).is_null()));
            if ((pointer).is_null()) && (!((mixfile).is_null())) {
                let dupfile: *mut libc::c_char = libcc2rs::strdup_unsafe(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                );
                (unsafe { self.Open_7((*mixfile).Filename, 1) });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass), (false as i32)) });
                (unsafe {
                    CDFileClass::Set_Name((self as *mut CCFileClass), (dupfile).cast_const())
                });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass), (true as i32)) });
                libcc2rs::free_unsafe((dupfile as *mut ::libc::c_void));
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass), 0, -1_i32) });
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass), start, length) });
                (unsafe { self.Seek(0, ::libc::SEEK_SET) });
            } else {
                {
                    let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
                    Buffer::construct_1(__p, pointer, length);
                    __p
                };
                self.Position = 0;
            }
        } else {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass), rights) });
        }
        return ((true) as i32);
    }
}
impl CCFileClass {
    unsafe fn Get_Date_Time(&mut self) -> u32 {
        let datetime: u32 = 0_u32;
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        datetime = (unsafe { CDFileClass::Get_Date_Time((self as *mut CCFileClass)) });
        if !(datetime != 0) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = <CCFileClass>::zero_init();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Get_Date_Time()
                });
            }
        }
        return (datetime);
    }
}
impl CCFileClass {
    unsafe fn Set_Date_Time(&mut self, datetime: u32) -> bool {
        let status: bool = false;
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        status = (unsafe { CDFileClass::Set_Date_Time((self as *mut CCFileClass), datetime) });
        if !(status) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = <CCFileClass>::zero_init();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Set_Date_Time(datetime)
                });
            }
        }
        return (status);
    }
}
pub static mut Handles_5: std::cell::LazyCell<[CCFileClass; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub unsafe fn Open_File_6(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (((::std::mem::size_of::<[CCFileClass; 10]>() as usize)
                .wrapping_div((::std::mem::size_of::<CCFileClass>() as usize)))
                as i32))
        {
            'for_body: {
                if !((unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(index) as usize]
                        .Is_Open()
                }) != 0)
                {
                    if ((unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))
                            [(index) as usize]
                            .Open_7(file_name, mode)
                    }) != 0)
                    {
                        return (index);
                    }
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn Close_File_7(mut handle: i32) {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Is_Open()
        }) != 0)
    {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Close()
        });
    }
}
pub unsafe fn Read_File_8(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize]
                .Read(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Write_File_9(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u32) -> i32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Is_Open()
        }) != 0)
    {
        return (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize]
                .Write(buf, (bytes as i32))
        });
    }
    return (0);
}
pub unsafe fn Find_File_10(mut file_name: *const libc::c_char) -> i32 {
    object_unsafe!(file, CCFileClass::construct_2(file_name));
    return (unsafe { file.Is_Available((false as i32)) });
}
pub unsafe fn Load_Alloc_Data_11(
    mut name: *const libc::c_char,
    mut _a1: i32,
) -> *mut ::libc::c_void {
    object_unsafe!(file, CCFileClass::construct_2(name));
    return (unsafe { Load_Alloc_Data_12(&mut file) });
}
pub unsafe fn File_Size_13(mut handle: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Size()
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn Seek_File_14(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if ((handle) != (-1_i32))
        && ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize].Is_Open()
        }) != 0)
    {
        return ((unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Handles_5))[(handle) as usize]
                .Seek(offset, starting)
        }) as u32);
    }
    return ((0) as u32);
}
pub unsafe fn Unfragment_File_Cache_15() {}
impl Buffer {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut libc::c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_1(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_3(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_4(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (Box::leak(
                (0..(size as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
            (*this).IsAllocated = true;
        }
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, buffer: *const Buffer) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).IsAllocated).write(false);
        (*this).BufferPtr = (*buffer).BufferPtr;
        (*this).Size = (*buffer).Size;
    }
}
pub static mut RequiredCD_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut RunningAsDLL_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, buffer: *const Buffer) -> *mut Buffer {
        if ((buffer) != ((this).cast_const())) {
            if (*this).IsAllocated {
                {
                    let __p = (*this).BufferPtr;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<()>(),
                        )))
                    }
                };
            }
            (*this).IsAllocated = false;
            (*this).BufferPtr = (*buffer).BufferPtr;
            (*this).Size = (*buffer).Size;
        }
        return &mut (*this);
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { Buffer::Reset(this) });
    }
}
impl Buffer {
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let __p = (*this).BufferPtr;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
pub static mut CNC_Mix_Payload_16: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ('M' as libc::c_char),
            ('I' as libc::c_char),
            ('X' as libc::c_char),
            ('-' as libc::c_char),
            ('P' as libc::c_char),
            ('A' as libc::c_char),
            ('Y' as libc::c_char),
            ('L' as libc::c_char),
            ('O' as libc::c_char),
            ('A' as libc::c_char),
            ('D' as libc::c_char),
            ('-' as libc::c_char),
            ('0' as libc::c_char),
            ('1' as libc::c_char),
            ('2' as libc::c_char),
            ('3' as libc::c_char),
        ]
    });
pub static mut CNC_Mix_Archive_17: std::cell::LazyCell<MixFileClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: MixFileClass = <MixFileClass>::zero_init();
            MixFileClass::construct(&raw mut __v, c"ARCHIVE.MIX".as_ptr());
            __v
        }
    });
impl MixFileClass {
    pub unsafe fn Offset(
        mut filename: *const libc::c_char,
        mut realptr: *mut *mut ::libc::c_void,
        mut mixfile: *mut *mut MixFileClass,
        mut offset: *mut i32,
        mut size: *mut i32,
    ) -> bool {
        if (filename).is_null() {
            return (false);
        }
        if ((libc::strncmp(filename, c"MIX!".as_ptr(), 4_usize)) == (0)) {
            if !(realptr).is_null() {
                (*realptr) = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Mix_Payload_16))
                    .as_mut_ptr() as *mut ::libc::c_void);
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Mix_Archive_17))
                        as *mut MixFileClass);
            }
            if !(offset).is_null() {
                (*offset) = 0;
            }
            if !(size).is_null() {
                (*size) = 16;
            }
            return (true);
        }
        if ((libc::strncmp(filename, c"MIXDISK!".as_ptr(), 8_usize)) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Mix_Archive_17)).Filename =
                (libcc2rs::strdup_unsafe(filename.offset((8) as isize))).cast_const();
            if !(realptr).is_null() {
                (*realptr) = std::ptr::null_mut();
            }
            if !(mixfile).is_null() {
                (*mixfile) =
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Mix_Archive_17))
                        as *mut MixFileClass);
            }
            if !(offset).is_null() {
                (*offset) = 4;
            }
            if !(size).is_null() {
                (*size) = 8;
            }
            return (true);
        }
        return (false);
    }
}
pub unsafe fn Load_Alloc_Data_12(_a0: *mut CCFileClass) -> *mut ::libc::c_void {
    return std::ptr::null_mut();
}
impl CopyAssignableUnsafe for CCFileClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CCFileClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for CCFileClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("CCFileClass::copy_constructor is never defined")
    }
}
unsafe impl CDFileClass for CCFileClass {
    unsafe fn Is_Available(&mut self, _a0: i32) -> i32 {
        if ((unsafe { self.Is_Open() }) != 0) {
            return ((true) as i32);
        }
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) });
    }
    unsafe fn Is_Open(&self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *const CCFileClass)) }) {
            return ((true) as i32);
        }
        return (unsafe { CDFileClass::Is_Open((self as *const CCFileClass).cast_const()) });
    }
    unsafe fn Open_7(&mut self, filename: *const libc::c_char, rights: i32) -> i32 {
        (unsafe { CDFileClass::Set_Name((self as *mut CCFileClass), filename) });
        return (unsafe { self.Open_8(rights) });
    }
    unsafe fn Open_8(&mut self, rights: i32) -> i32 {
        (unsafe { self.Close() });
        if (((rights) & (2)) != 0)
            || ((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) })
                != 0)
        {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass), rights) });
        }
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        let pointer: *mut ::libc::c_void = std::ptr::null_mut();
        let length: i32 = 0;
        let start: i32 = 0;
        if (unsafe {
            MixFileClass::Offset(
                (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                (&mut pointer as *mut *mut ::libc::c_void),
                (&mut mixfile as *mut *mut MixFileClass),
                (&mut start as *mut i32),
                (&mut length as *mut i32),
            )
        }) {
            assert!(!((mixfile).is_null()));
            if ((pointer).is_null()) && (!((mixfile).is_null())) {
                let dupfile: *mut libc::c_char = libcc2rs::strdup_unsafe(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                );
                (unsafe { self.Open_7((*mixfile).Filename, 1) });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass), (false as i32)) });
                (unsafe {
                    CDFileClass::Set_Name((self as *mut CCFileClass), (dupfile).cast_const())
                });
                (unsafe { CDFileClass::Searching((self as *mut CCFileClass), (true as i32)) });
                libcc2rs::free_unsafe((dupfile as *mut ::libc::c_void));
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass), 0, -1_i32) });
                (unsafe { CDFileClass::Bias((self as *mut CCFileClass), start, length) });
                (unsafe { self.Seek(0, ::libc::SEEK_SET) });
            } else {
                {
                    let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
                    Buffer::construct_1(__p, pointer, length);
                    __p
                };
                self.Position = 0;
            }
        } else {
            return (unsafe { CDFileClass::Open_10((self as *mut CCFileClass), rights) });
        }
        return ((true) as i32);
    }
    unsafe fn Read(&mut self, buffer: *mut ::libc::c_void, size: i32) -> i32 {
        let opened: bool = false;
        if !((unsafe { self.Is_Open() }) != 0) {
            if ((unsafe { self.Open_8(1) }) != 0) {
                opened = true;
            }
        }
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            let maximum: i32 =
                ((unsafe { Buffer::Get_Size(&raw const self.Data) }) - (self.Position));
            size = if ((maximum) < (size)) { maximum } else { size };
            if (size != 0) {
                {
                    let mut __tmp_0 = {
                        ((unsafe { Buffer::to_pmutlibcc_char(&raw const self.Data) })
                            .offset((self.Position) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_1 = { (size as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                    }
                    buffer
                };
                self.Position += size;
            }
            if opened {
                (unsafe { self.Close() });
            }
            return (size);
        }
        let s: i32 = (unsafe { CDFileClass::Read((self as *mut CCFileClass), buffer, size) });
        if opened {
            (unsafe { self.Close() });
        }
        return (s);
    }
    unsafe fn Seek(&mut self, pos: i32, dir: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            'switch: {
                match { dir } {
                    __v if __v == ::libc::SEEK_END => {
                        self.Position = (unsafe { Buffer::Get_Size(&raw const self.Data) });
                        break 'switch;
                    }
                    __v if __v == ::libc::SEEK_SET => {
                        self.Position = 0;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            self.Position += pos;
            self.Position = if ((self.Position) < (0)) {
                0
            } else {
                self.Position
            };
            self.Position =
                if ((self.Position) > (unsafe { Buffer::Get_Size(&raw const self.Data) })) {
                    (unsafe { Buffer::Get_Size(&raw const self.Data) })
                } else {
                    self.Position
                };
            return (self.Position);
        }
        return (unsafe { CDFileClass::Seek((self as *mut CCFileClass), pos, dir) });
    }
    unsafe fn Size(&mut self) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            return (unsafe { Buffer::Get_Size(&raw const self.Data) });
        }
        if !((unsafe { CDFileClass::Is_Available((self as *mut CCFileClass), (false as i32)) })
            != 0)
        {
            let length: i32 = 0;
            (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    (&mut length as *mut i32),
                )
            });
            return (length);
        }
        return (unsafe { CDFileClass::Size((self as *mut CCFileClass)) });
    }
    unsafe fn Write(&mut self, buffer: *const ::libc::c_void, size: i32) -> i32 {
        if (unsafe { CCFileClass::Is_Resident((self as *mut CCFileClass).cast_const()) }) {
            (unsafe {
                let _arg2: *const libc::c_char =
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) });
                self.Error(libc::EACCES, (false as i32), _arg2)
            });
        }
        return (unsafe { CDFileClass::Write((self as *mut CCFileClass), buffer, size) });
    }
    unsafe fn Close(&mut self) {
        {
            let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
            Buffer::construct_1(__p, std::ptr::null_mut(), 0);
            __p
        };
        self.Position = 0;
        (unsafe { CDFileClass::Close((self as *mut CCFileClass)) });
    }
    unsafe fn Get_Date_Time(&mut self) -> u32 {
        let datetime: u32 = 0_u32;
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        datetime = (unsafe { CDFileClass::Get_Date_Time((self as *mut CCFileClass)) });
        if !(datetime != 0) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = <CCFileClass>::zero_init();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Get_Date_Time()
                });
            }
        }
        return (datetime);
    }
    unsafe fn Set_Date_Time(&mut self, datetime: u32) -> bool {
        let status: bool = false;
        let mixfile: *mut MixFileClass = std::ptr::null_mut();
        status = (unsafe { CDFileClass::Set_Date_Time((self as *mut CCFileClass), datetime) });
        if !(status) {
            if (unsafe {
                MixFileClass::Offset(
                    (unsafe { CDFileClass::File_Name((self as *mut CCFileClass)) }),
                    std::ptr::null_mut(),
                    (&mut mixfile as *mut *mut MixFileClass),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            }) {
                return (unsafe {
                    {
                        let mut __v: CCFileClass = <CCFileClass>::zero_init();
                        CCFileClass::construct_2(&raw mut __v, (*mixfile).Filename);
                        __v
                    }
                    .Set_Date_Time(datetime)
                });
            }
        }
        return (status);
    }
    unsafe fn Error(&mut self, _a0: i32, _a1: i32, _a2: *const libc::c_char) {
        if !(unsafe {
            Force_CD_Available_2((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_0)))
        }) {
            (unsafe { Prog_End_3(c"CCFileClass::Error CD not found".as_ptr(), true) });
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_1)) != 0) {
                (unsafe { Emergency_Exit_4(1) });
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Handles_5);
    std::cell::LazyCell::force(&*&raw const RequiredCD_0);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_1);
    std::cell::LazyCell::force(&*&raw const CNC_Mix_Payload_16);
    std::cell::LazyCell::force(&*&raw const CNC_Mix_Archive_17);
}
