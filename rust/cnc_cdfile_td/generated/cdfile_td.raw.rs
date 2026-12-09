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
    Allocated: bool,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        (unsafe { RawFileClass::Set_Name(this, filename) });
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
        (unsafe { RawFileClass::Bias(this, 0, -1_i32) });
        (*this).Filename = (libcc2rs::strdup_unsafe(filename)).cast_const();
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, libc::ENOMEM, (false as i32), filename) });
        }
        (*this).Allocated = true;
        return ((*this).Filename);
    }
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
    pub unsafe fn Delete(this: *mut Self) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if !(!((*this).Filename).is_null()) {
            (unsafe { RawFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
        }
        'loop_: while true {
            if !((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                return ((false) as i32);
            }
            if ((unsafe { remove_0((*this).Filename) }) == (-1_i32)) {
                if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) {
                    break;
                }
                (unsafe {
                    let _filename: *const libc::c_char = (*this).Filename;
                    RawFileClass::Error(
                        this,
                        (*libcc2rs::cpp2rust_errno_unsafe()),
                        (false as i32),
                        _filename,
                    )
                });
                break;
            }
            break;
        }
        return ((true) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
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
        let mut probe: *mut ::libc::FILE = libc::fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) {
                return ((false) as i32);
            }
            return ((false) as i32);
        }
        libc::fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Open_12(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { RawFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::Open_13(this, rights) });
    }
    pub unsafe fn Open_13(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { RawFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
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
                RawFileClass::Error(
                    this,
                    (*libcc2rs::cpp2rust_errno_unsafe()),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        if (((*this).BiasStart) != (0)) || (((*this).BiasLength) != (-1_i32)) {
            (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_SET) });
        }
        return ((true) as i32);
    }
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
        'loop_: while (size != 0) {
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
            (unsafe { RawFileClass::Close(this) });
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
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if (((*this).BiasLength) != (-1_i32)) {
            return ((*this).BiasLength);
        }
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            let mut pos: i32 = (unsafe { RawFileClass::Raw_Seek(this, 0, ::libc::SEEK_CUR) });
            let mut end: i32 = (unsafe { RawFileClass::Raw_Seek(this, 0, ::libc::SEEK_END) });
            (unsafe { RawFileClass::Raw_Seek(this, pos, ::libc::SEEK_SET) });
            return (end);
        }
        let mut probe: *mut ::libc::FILE = libc::fopen((*this).Filename, c"rb".as_ptr());
        if (probe).is_null() {
            if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) {
                return (0);
            }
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
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { RawFileClass::Open_13(this, 2) }) != 0) {
                return (0);
            }
            opened = (true as i32);
        }
        'loop_: while (size != 0) {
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
                    RawFileClass::Error(this, libc::ENOSPC, (false as i32), _filename)
                });
                break;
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
        libc::fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { RawFileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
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
    pub unsafe fn Get_File_Handle(this: *mut Self) -> *mut ::libc::FILE {
        return ((*this).Handle);
    }
    unsafe fn Transfer_Block_Size(this: *mut Self) -> i32 {
        return (((((((2147483647_u32).wrapping_mul((2_u32 as u32)) as u32)
            .wrapping_add((1_u32 as u32))) as i32) as i64)
            - (16_i64)) as i32);
    }
    unsafe fn Raw_Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                RawFileClass::Error(this, libc::EBADF, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((libc::fseek((*this).Handle, (pos as i64) as ::libc::c_long, dir)) != (0)) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                RawFileClass::Error(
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
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
    }
}
impl CopyConstructibleUnsafe for RawFileClass {
    unsafe fn copy_constructor(this: *mut Self, f: *const RawFileClass) {
        (&raw mut (*this).Rights).write((*f).Rights);
        (&raw mut (*this).BiasStart).write((*f).BiasStart);
        (&raw mut (*this).BiasLength).write((*f).BiasLength);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
        if !(((*f).Filename).is_null()) {
            (unsafe { RawFileClass::Set_Name(this, (*f).Filename) });
        }
    }
}
impl RawFileClass {}
impl CopyAssignableUnsafe for RawFileClass {
    unsafe fn copy_assign(this: *mut Self, f: *const RawFileClass) -> *mut RawFileClass {
        if (((this).cast_const()) != (f)) {
            (unsafe { RawFileClass::Close(this) });
            if (!(((*this).Filename).is_null())) && ((*this).Allocated) {
                libcc2rs::free_unsafe(
                    (((*this).Filename as *mut libc::c_char) as *mut ::libc::c_void),
                );
                (*this).Filename = std::ptr::null();
                (*this).Allocated = false;
            }
            (*this).Rights = (*f).Rights;
            (*this).BiasStart = (*f).BiasStart;
            (*this).BiasLength = (*f).BiasLength;
            if !(((*f).Filename).is_null()) {
                (unsafe { RawFileClass::Set_Name(this, (*f).Filename) });
            }
        }
        return &mut (*this);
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
struct CDFileClass_SearchDriveType {
    pub Next: *mut ::libc::c_void,
    pub Path: *const libc::c_char,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CDFileClass {
    IsDisabled: u32,
}
impl CDFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr()
                as *mut ::libc::c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 512]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
    }
    pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
    pub unsafe fn Is_There_Search_Drives() -> bool {
        return (!((*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)).is_null()));
    }
    pub unsafe fn Get_CD_Drive() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_3));
    }
    pub unsafe fn Get_Last_CD_Drive() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCDDrive_4));
    }
    pub unsafe fn Reset_Raw_Path() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2))[(0) as usize] =
            (0 as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for CDFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDisabled).write((false as u32));
    }
}
impl DestructibleUnsafe for CDFileClass {
    unsafe fn destroy(this: *mut Self) {}
}
static mut First_1: std::cell::LazyCell<*mut CDFileClass_SearchDriveType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut CurrentCDDrive_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut LastCDDrive_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut RawPath_2: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn Is_Disk_Inserted_5(mut disk: i32) -> i32 {
    return (true as i32);
}
impl CDFileClass {}
impl CDFileClass {
    pub unsafe fn Open_6(this: *mut Self, mut rights: i32) -> i32 {
        return (unsafe { RawFileClass::Open_13(this, rights) });
    }
}
impl CDFileClass {
    pub unsafe fn Refresh_Search_Drives() {
        (unsafe { CDFileClass::Clear_Search_Drives() });
        (unsafe {
            CDFileClass::Set_Search_Drives(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr(),
            )
        });
    }
}
impl CDFileClass {
    pub unsafe fn Set_Search_Drives(mut pathlist: *mut libc::c_char) -> i32 {
        let mut found: i32 = 0;
        let mut empty: i32 = 0;
        if !(!(pathlist).is_null()) {
            return (0);
        }
        if ((pathlist)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr()))
        {
            (unsafe {
                strcat_6(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
            (unsafe {
                strcat_6(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_2)).as_mut_ptr(),
                    (pathlist).cast_const(),
                )
            });
        }
        let mut ptr: *const libc::c_char =
            (unsafe { strtok_7(pathlist, c";".as_ptr()) }).cast_const();
        'loop_: while !(ptr).is_null() {
            if (libc::strlen(ptr) != 0) {
                let mut path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
                (unsafe { strcpy_8(path.as_mut_ptr(), ptr) });
                'switch: {
                    match {
                        (path[((libc::strlen((path.as_mut_ptr()).cast_const()))
                            .wrapping_sub(1_usize))] as i32)
                    } {
                        __v if __v == ((':' as libc::c_char) as i32)
                            || __v == (('\\' as libc::c_char) as i32) =>
                        {
                            break 'switch;
                        }
                        _ => {
                            (unsafe { strcat_6(path.as_mut_ptr(), c"\\".as_ptr()) });
                            break 'switch;
                        }
                    }
                };
                if ((libc::strncmp((path.as_mut_ptr()).cast_const(), c"?:".as_ptr(), 2_usize))
                    == (0))
                {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_3)) != 0) {
                        found = 1;
                        if ((unsafe {
                            Get_CD_Index_9(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_3)),
                                ((2) * (60)),
                            )
                        }) >= (0))
                        {
                            path[(0) as usize] = (((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentCDDrive_3,
                            )) + (('A' as libc::c_char) as i32))
                                as libc::c_char);
                            (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
                        }
                    }
                    ptr = (unsafe { strtok_7(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
                    continue 'loop_;
                }
                found = 1;
                (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
            }
            ptr = (unsafe { strtok_7(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
        }
        if !(found != 0) {
            return (1);
        }
        if (empty != 0) {
            return (2);
        }
        return (0);
    }
}
impl CDFileClass {
    pub unsafe fn Set_CD_Drive(mut drive: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCDDrive_4)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_3));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_3)) = drive;
    }
}
impl CDFileClass {
    pub unsafe fn Add_Search_Drive(mut path: *mut libc::c_char) {
        let mut srch: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        srch = (Box::leak(Box::new(<CDFileClass_SearchDriveType>::default()))
            as *mut CDFileClass_SearchDriveType);
        (*srch).Path = (libcc2rs::strdup_unsafe((path).cast_const())).cast_const();
        (*srch).Next = std::ptr::null_mut();
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)) = srch;
        } else {
            let mut chain: *mut CDFileClass_SearchDriveType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1));
            'loop_: while !((*chain).Next).is_null() {
                chain = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            }
            (*chain).Next = (srch as *mut ::libc::c_void);
        }
    }
}
impl CDFileClass {
    pub unsafe fn Clear_Search_Drives() {
        let mut chain: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        chain = (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1));
        'loop_: while !(chain).is_null() {
            let mut next: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
            next = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            if !((*chain).Path).is_null() {
                libcc2rs::free_unsafe(
                    (((*chain).Path as *mut libc::c_char) as *mut ::libc::c_void),
                );
            }
            {
                let __p = chain;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            chain = next;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)) = std::ptr::null_mut();
    }
}
impl CDFileClass {
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        (unsafe { RawFileClass::Set_Name(this, filename) });
        if (((*this).IsDisabled != 0)
            || (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)).is_null())))
            || ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0)
        {
            return (unsafe { RawFileClass::File_Name(this) });
        }
        let mut srch: *mut CDFileClass_SearchDriveType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1));
        'loop_: while !(srch).is_null() {
            let mut path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
            (unsafe { strcpy_8(path.as_mut_ptr(), (*srch).Path) });
            (unsafe { strcat_6(path.as_mut_ptr(), filename) });
            (unsafe { RawFileClass::Set_Name(this, (path.as_mut_ptr()).cast_const()) });
            if ((unsafe { RawFileClass::Is_Available(this, (false as i32)) }) != 0) {
                return (unsafe { RawFileClass::File_Name(this) });
            }
            srch = ((*srch).Next as *mut CDFileClass_SearchDriveType);
        }
        (unsafe { RawFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::File_Name(this) });
    }
}
impl CDFileClass {
    pub unsafe fn Open_5(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { RawFileClass::Close(this) });
        if !(!(filename).is_null()) {
            (unsafe { RawFileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
        }
        if ((*this).IsDisabled != 0) || ((rights) == (2)) {
            return (unsafe { RawFileClass::Open_12(this, filename, rights) });
        }
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::Open_13(this, rights) });
    }
}
pub unsafe fn Get_CD_Drive_10() -> i32 {
    return (0);
}
impl CDFileClass {
    pub unsafe fn Get_Search_Path(mut index: i32) -> *const libc::c_char {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1)).is_null() {
            return std::ptr::null();
        }
        let mut sd: *mut CDFileClass_SearchDriveType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_1));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) <= (index)) {
                'for_body: {
                    if ((i) == (index)) {
                        return (*sd).Path;
                    }
                    sd = ((*sd).Next as *mut CDFileClass_SearchDriveType);
                    if (sd).is_null() {
                        return std::ptr::null();
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null();
    }
}
pub unsafe fn Get_CD_Index_9(mut _a0: i32, mut _a1: i32) -> i32 {
    return (-1_i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const First_1);
    std::cell::LazyCell::force(&*&raw const CurrentCDDrive_3);
    std::cell::LazyCell::force(&*&raw const LastCDDrive_4);
    std::cell::LazyCell::force(&*&raw const RawPath_2);
}
