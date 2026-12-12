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
pub static mut cnc_errno_slot_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Hard_Error_Occured_1: std::cell::LazyCell<i16> =
    std::cell::LazyCell::new(|| unsafe { 0_i16 });
pub unsafe fn _dos_open_2(
    mut name: *const libc::c_char,
    mut flags: i32,
    mut out: *mut *mut ::libc::FILE,
) -> i32 {
    if (((flags) & (::libc::O_CREAT)) != 0) {
        (*out) = libc::fopen(name, c"r+b".as_ptr());
        if (*out).is_null() {
            (*out) = libc::fopen(name, c"w+b".as_ptr());
        }
    } else {
        (*out) = libc::fopen(name, c"rb".as_ptr());
    }
    if (*out).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)) =
            (*libcc2rs::cpp2rust_errno_unsafe());
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_creat_3(
    mut name: *const libc::c_char,
    mut _a1: i32,
    mut out: *mut *mut ::libc::FILE,
) -> i32 {
    (*out) = libc::fopen(name, c"wb".as_ptr());
    if (*out).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)) =
            (*libcc2rs::cpp2rust_errno_unsafe());
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_read_4(
    mut handle: *mut ::libc::FILE,
    mut buffer: *mut ::libc::c_void,
    mut count: u32,
    mut actual: *mut u32,
) -> i32 {
    (*actual) = ((libcc2rs::fread_unsafe(buffer, 1_usize, (count as usize), handle)) as u32);
    return (0);
}
pub unsafe fn _dos_write_5(
    mut handle: *mut ::libc::FILE,
    mut buffer: *const ::libc::c_void,
    mut count: u32,
    mut actual: *mut u32,
) -> i32 {
    (*actual) = ((libcc2rs::fwrite_unsafe(buffer, 1_usize, (count as usize), handle)) as u32);
    if ((*actual) != (count)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)) =
            (*libcc2rs::cpp2rust_errno_unsafe());
        return (1);
    }
    return (0);
}
pub unsafe fn _dos_close_6(mut handle: *mut ::libc::FILE) -> i32 {
    return (libc::fclose(handle));
}
pub unsafe fn filelength_7(mut handle: *mut ::libc::FILE) -> i32 {
    let mut here: i32 = ((libc::ftell(handle) as i64) as i32);
    let mut end: i32 = 0_i32;
    if ((here) < (0)) {
        return (-1_i32);
    }
    if ((libc::fseek(handle, 0_i64 as ::libc::c_long, ::libc::SEEK_END)) != (0)) {
        return (-1_i32);
    }
    end = ((libc::ftell(handle) as i64) as i32);
    libc::fseek(
        handle,
        ((here as i32) as i64) as ::libc::c_long,
        ::libc::SEEK_SET,
    );
    return (end);
}
pub unsafe fn lseek_8(mut handle: *mut ::libc::FILE, mut pos: i32, mut dir: i32) -> i32 {
    if ((libc::fseek(handle, ((pos as i32) as i64) as ::libc::c_long, dir)) != (0)) {
        return (-1_i32);
    }
    return ((libc::ftell(handle) as i64) as i32);
}
pub unsafe fn _dos_getftime_9(
    mut handle: *mut ::libc::FILE,
    mut date: *mut u16,
    mut time: *mut u16,
) -> i32 {
    return (unsafe { cnc_dos_getftime_10(handle, date, time) });
}
pub unsafe fn _dos_setftime_11(mut handle: *mut ::libc::FILE, mut date: u16, mut time: u16) -> i32 {
    return (unsafe { cnc_dos_setftime_12(handle, date, time) });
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
pub struct RawFileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    pub BiasLength: i32,
    Handle: *mut ::libc::FILE,
    Filename: *const libc::c_char,
    Date: u16,
    Time: u16,
    Allocated: bool,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(0);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(filename);
        (&raw mut (*this).Date).write(0_u16);
        (&raw mut (*this).Time).write(0_u16);
        (&raw mut (*this).Allocated).write(false);
    }
    pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut ::libc::FILE {
        return ((*this).Handle);
    }
    unsafe fn Transfer_Block_Size(this: *mut Self) -> i32 {
        return (((((((2147483647_u32).wrapping_mul((2_u32 as u32)) as u32)
            .wrapping_add((1_u32 as u32))) as i32) as i64)
            - (16_i64)) as i32);
    }
}
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Date).write(0_u16);
        (&raw mut (*this).Time).write(0_u16);
        (&raw mut (*this).Allocated).write(false);
    }
}
impl RawFileClass {
    pub unsafe fn File_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Filename);
    }
}
impl DestructibleUnsafe for RawFileClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { RawFileClass::Close(this) });
        if ((*this).Allocated) && (!((*this).Filename).is_null()) {
            libcc2rs::free_unsafe((((*this).Filename as *mut libc::c_char) as *mut ::libc::c_void));
            (*this).Filename = std::ptr::null();
            (*this).Allocated = false;
        }
    }
}
impl RawFileClass {
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
}
impl RawFileClass {
    pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const libc::c_char) {
    }
}
impl RawFileClass {}
impl RawFileClass {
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
        (unsafe { RawFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (libcc2rs::strdup_unsafe(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, libc::ENOMEM, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
    }
}
impl RawFileClass {
    pub unsafe fn Open_12(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { RawFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::Open_13(this, rights) });
    }
}
impl RawFileClass {
    pub unsafe fn Open_13(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
        }
        (*this).Rights = rights;
        'loop_: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            'switch: {
                match { rights } {
                    __v if __v == 1 => {
                        (unsafe {
                            let _name: *const libc::c_char = (*this).Filename;
                            let _out: *mut *mut ::libc::FILE =
                                (&mut (*this).Handle as *mut *mut ::libc::FILE);
                            _dos_open_2(_name, ((::libc::O_RDONLY) | (0)), _out)
                        });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe {
                            let _name: *const libc::c_char = (*this).Filename;
                            let _out: *mut *mut ::libc::FILE =
                                (&mut (*this).Handle as *mut *mut ::libc::FILE);
                            _dos_creat_3(_name, 0, _out)
                        });
                        break 'switch;
                    }
                    __v if __v == ((1) | (2)) => {
                        (unsafe {
                            let _name: *const libc::c_char = (*this).Filename;
                            let _out: *mut *mut ::libc::FILE =
                                (&mut (*this).Handle as *mut *mut ::libc::FILE);
                            _dos_open_2(_name, (((::libc::O_RDWR) | (::libc::O_CREAT)) | (0)), _out)
                        });
                        break 'switch;
                    }
                    _ => {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)) =
                            libc::EINVAL;
                        break 'switch;
                    }
                }
            };
            if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
                (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_SET) });
            }
            if ((*this).Handle).is_null() {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                } else {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0))
                        == (libc::ENOENT))
                    {
                        (unsafe {
                            let _arg2: *const libc::c_char = (*this).Filename;
                            RawFileClass::Error(this, libc::ENOENT, (true as i32), _arg2)
                        });
                    } else {
                        (unsafe {
                            let _arg2: *const libc::c_char = (*this).Filename;
                            RawFileClass::Error(
                                this,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                                (false as i32),
                                _arg2,
                            )
                        });
                    }
                }
                continue 'loop_;
            }
            break;
        }
        return ((true) as i32);
    }
}
impl RawFileClass {
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        let mut open_failed: bool = false;
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        if (forced != 0) {
            (unsafe { RawFileClass::Open_13(this, 1) });
            (unsafe { RawFileClass::Close(this) });
            return ((true) as i32);
        }
        'loop_: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            open_failed = ((unsafe {
                let _name: *const libc::c_char = (*this).Filename;
                let _out: *mut *mut ::libc::FILE = (&mut (*this).Handle as *mut *mut ::libc::FILE);
                _dos_open_2(_name, ((::libc::O_RDONLY) | (0)), _out)
            }) != 0);
            if (open_failed)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0))
                    == (libc::ENOENT))
            {
                return ((false) as i32);
            }
            if (open_failed)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0))
                    == (libc::EACCES))
            {
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if open_failed {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
            }
            if !(open_failed) {
                break;
            };
        }
        if ((unsafe { _dos_close_6((*this).Handle) }) != 0) {
            (unsafe {
                let _arg2: *const libc::c_char = (*this).Filename;
                RawFileClass::Error(
                    this,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                    (false as i32),
                    _arg2,
                )
            });
        }
        (*this).Handle = (std::ptr::null_mut());
        return ((true) as i32);
    }
}
impl RawFileClass {
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            'loop_: while true {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
                if ((unsafe { _dos_close_6((*this).Handle) }) != 0) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                }
                break;
            }
            (*this).Handle = (std::ptr::null_mut());
        }
    }
}
impl RawFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { RawFileClass::Open_13(this, 1) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        if (((*this).BiasLength) != (-1_i32)) {
            let mut remainder: i32 =
                (((*this).BiasLength) - (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_CUR) }));
            size = if ((size) < (remainder)) {
                size
            } else {
                remainder
            };
        }
        let mut readresult: i32 = 0_i32;
        'loop_: while (size != 0) {
            let mut desired: u32 = 0_u32;
            let mut actual: u32 = 0_u32;
            desired = (if ((size as i64) < (32000_i64)) {
                (size as i64)
            } else {
                32000_i64
            } as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            readresult = (unsafe {
                _dos_read_4((*this).Handle, buffer, desired, (&mut actual as *mut u32))
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((readresult) != (0)) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                            (false as i32),
                            _arg2,
                        )
                    });
                } else {
                    buffer = ((buffer as *mut libc::c_char).offset((actual) as isize)
                        as *mut ::libc::c_void);
                    bytesread = ((bytesread as u32).wrapping_add(actual)) as i32;
                    size = ((size as u32).wrapping_sub(actual)) as i32;
                    if ((actual) != (desired)) {
                        break;
                    }
                }
            }
        }
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
}
impl RawFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { RawFileClass::Open_13(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        let mut writeresult: i32 = 0_i32;
        'loop_: while (size != 0) {
            let mut desired: u32 = 0_u32;
            let mut actual: u32 = 0_u32;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            desired = (size as u32);
            writeresult = (unsafe {
                _dos_write_5((*this).Handle, buffer, desired, (&mut actual as *mut u32))
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((writeresult) != (0)) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                            (false as i32),
                            _arg2,
                        )
                    });
                } else {
                    buffer = ((buffer as *mut libc::c_char).offset((actual) as isize)
                        as *const ::libc::c_void);
                    bytesread = ((bytesread as u32).wrapping_add(actual)) as i32;
                    size = ((size as u32).wrapping_sub(actual)) as i32;
                    if ((actual) != (desired)) {
                        (unsafe {
                            let _arg2: *const libc::c_char = (*this).Filename;
                            RawFileClass::Error(this, libc::ENOSPC, (false as i32), _arg2)
                        });
                    }
                }
            }
        }
        if (((*this).BiasLength) != (-1_i32)) {
            if ((unsafe { RawFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) })
                > (((*this).BiasStart) + ((*this).BiasLength)))
            {
                (*this).BiasLength =
                    ((unsafe { RawFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) })
                        - ((*this).BiasStart));
            }
        }
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
}
impl RawFileClass {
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
                ((unsafe { RawFileClass::Raw_Seek(this, pos, dir) }) - ((*this).BiasStart));
            if ((newpos) < (0)) {
                newpos = ((unsafe {
                    let _pos: i32 = (*this).BiasStart;
                    RawFileClass::Raw_Seek(this, _pos, ::libc::SEEK_SET)
                }) - ((*this).BiasStart));
            }
            if ((newpos) > ((*this).BiasLength)) {
                newpos = ((unsafe {
                    let _pos: i32 = (((*this).BiasStart) + ((*this).BiasLength));
                    RawFileClass::Raw_Seek(this, _pos, ::libc::SEEK_SET)
                }) - ((*this).BiasStart));
            }
            return (newpos);
        }
        return (unsafe { RawFileClass::Raw_Seek(this, pos, dir) });
    }
}
impl RawFileClass {
    pub unsafe fn Size(this: *mut Self) -> i32 {
        let mut size: i32 = 0;
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            'loop_: while true {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
                size = (unsafe { filelength_7((*this).Handle) });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                } else {
                    if ((size) == (-1_i32)) {
                        (unsafe {
                            let _arg2: *const libc::c_char = (*this).Filename;
                            RawFileClass::Error(
                                this,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                                (false as i32),
                                _arg2,
                            )
                        });
                    }
                }
                break;
            }
        } else {
            if ((unsafe { RawFileClass::Open_13(this, 1) }) != 0) {
                size = (unsafe { RawFileClass::Size(this) });
                (unsafe { RawFileClass::Close(this) });
            }
        }
        (*this).BiasLength = ((size) - ((*this).BiasStart));
        return ((*this).BiasLength);
    }
}
impl RawFileClass {
    pub unsafe fn Create(this: *mut Self) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if ((unsafe { RawFileClass::Open_13(this, 2) }) != 0) {
            if (((*this).BiasLength) != (-1_i32)) {
                (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_SET) });
            }
            (unsafe { RawFileClass::Close(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl RawFileClass {
    pub unsafe fn Delete(this: *mut Self) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if !(!((*this).Filename).is_null()) {
            (unsafe { RawFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
        }
        'loop_: while true {
            if !((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                return ((false) as i32);
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            if ((unsafe { remove_13((*this).Filename) }) == (-1_i32)) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                                as i32),
                            (true as i32),
                            _arg2,
                        )
                    });
                    continue 'loop_;
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0))
                    == (libc::ENOENT))
                {
                    break;
                }
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                        (false as i32),
                        _arg2,
                    )
                });
            }
            break;
        }
        return ((true) as i32);
    }
}
impl RawFileClass {
    pub unsafe fn Get_Date_Time(this: *mut Self) -> u32 {
        let mut time: u16 = 0_u16;
        let mut date: u16 = 0_u16;
        let mut datetime: u32 = 0_u32;
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if ((unsafe {
                _dos_getftime_9(
                    (*this).Handle,
                    (&mut date as *mut u16),
                    (&mut time as *mut u16),
                )
            }) != 0)
            {
                return (datetime);
            }
        } else {
            if ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                (unsafe { RawFileClass::Open_13(this, 1) });
                if ((unsafe {
                    _dos_getftime_9(
                        (*this).Handle,
                        (&mut date as *mut u16),
                        (&mut time as *mut u16),
                    )
                }) != 0)
                {
                    (unsafe { RawFileClass::Close(this) });
                    return (datetime);
                }
                (unsafe { RawFileClass::Close(this) });
            } else {
                return (datetime);
            }
        }
        datetime = ((((date as i32) << (16)) + (time as i32)) as u32);
        return (datetime);
    }
}
impl RawFileClass {
    pub unsafe fn Set_Date_Time(this: *mut Self, mut datetime: u32) -> bool {
        let mut time: u16 = 0_u16;
        let mut date: u16 = 0_u16;
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if (((*this).Rights) == (1)) {
                time = (((datetime) & (65535_u32)) as u16);
                date = ((((datetime) >> (16)) & (65535_u32)) as u16);
                if !((unsafe { _dos_setftime_11((*this).Handle, date, time) }) != 0) {
                    return (true);
                }
            }
        } else {
            if ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                (unsafe { RawFileClass::Open_13(this, 1) });
                time = (((datetime) & (65535_u32)) as u16);
                date = ((((datetime) >> (16)) & (65535_u32)) as u16);
                if !((unsafe { _dos_setftime_11((*this).Handle, date, time) }) != 0) {
                    (unsafe { RawFileClass::Close(this) });
                    return (true);
                }
                (unsafe { RawFileClass::Close(this) });
            }
        }
        return (false);
    }
}
impl RawFileClass {
    pub unsafe fn Bias(this: *mut Self, mut start: i32, mut length: i32) {
        if ((start) == (0)) {
            (*this).BiasStart = 0;
            (*this).BiasLength = -1_i32;
            return;
        }
        (*this).BiasLength = (unsafe { RawFileClass::Size(this) });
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
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_SET) });
        }
    }
}
impl RawFileClass {
    unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _arg2: *const libc::c_char = (*this).Filename;
                RawFileClass::Error(this, libc::EBADF, (false as i32), _arg2)
            });
        }
        'loop_: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) = 0_i16;
            pos = (unsafe { lseek_8((*this).Handle, pos, dir) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1)) != 0) {
                (unsafe {
                    let _arg2: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Hard_Error_Occured_1))
                            as i32),
                        (true as i32),
                        _arg2,
                    )
                });
                continue 'loop_;
            } else {
                if ((pos) == (-1_i32)) {
                    (unsafe {
                        let _arg2: *const libc::c_char = (*this).Filename;
                        RawFileClass::Error(
                            this,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_errno_slot_0)),
                            (false as i32),
                            _arg2,
                        )
                    });
                }
            }
            break;
        }
        return (pos);
    }
}
impl CopyAssignableUnsafe for RawFileClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("RawFileClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for RawFileClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("RawFileClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const cnc_errno_slot_0);
    std::cell::LazyCell::force(&*&raw const Hard_Error_Occured_1);
}
