extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn Get_CD_Index_0(mut cd_drive: i32, mut timeout: i32) -> i32 {
    return (unsafe { cnc_cdfile_get_cd_index_1(cd_drive, timeout) });
}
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
pub struct BufferIOFileClass {
    pub Rights: i32,
    pub Filename: *mut libc::c_char,
    pub Handle: *mut ::libc::FILE,
}
impl BufferIOFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(0_i32);
        (&raw mut (*this).Filename).write(std::ptr::null_mut());
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Rights = 0;
        (*this).Filename = std::ptr::null_mut();
        (*this).Handle = std::ptr::null_mut();
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        (unsafe { BufferIOFileClass::Close(this) });
        if !(((*this).Filename).is_null()) {
            libcc2rs::free_unsafe(((*this).Filename as *mut ::libc::c_void));
            (*this).Filename = std::ptr::null_mut();
        }
        if (filename).is_null() {
            return std::ptr::null();
        }
        (*this).Filename = libcc2rs::strdup_unsafe(filename);
        return ((*this).Filename).cast_const();
    }
    pub unsafe fn File_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Filename).cast_const();
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if ((*this).Filename).is_null() {
            return ((false) as i32);
        }
        if ((unsafe { BufferIOFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        };
        let mut probe: *mut ::libc::FILE =
            libc::fopen(((*this).Filename).cast_const(), c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        libc::fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { BufferIOFileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { BufferIOFileClass::Error(this, libc::ENOENT, false, std::ptr::null()) });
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
        (*this).Handle = libc::fopen(((*this).Filename).cast_const(), mode);
        if ((*this).Handle).is_null() {
            (unsafe {
                let _filename: *const libc::c_char = ((*this).Filename).cast_const();
                BufferIOFileClass::Error(
                    this,
                    (*libcc2rs::cpp2rust_errno_unsafe()),
                    false,
                    _filename,
                )
            });
            return ((false) as i32);
        }
        return ((true) as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if !(((*this).Handle).is_null()) {
            libc::fclose((*this).Handle);
            (*this).Handle = std::ptr::null_mut();
        }
    }
    pub unsafe fn Error(
        this: *mut Self,
        mut error: i32,
        mut can_retry: bool,
        mut filename: *const libc::c_char,
    ) {
    }
}
impl DefaultConstructibleUnsafe for BufferIOFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(0_i32);
        (&raw mut (*this).Filename).write(std::ptr::null_mut());
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Rights = 0;
        (*this).Filename = std::ptr::null_mut();
        (*this).Handle = std::ptr::null_mut();
    }
}
impl DestructibleUnsafe for BufferIOFileClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { BufferIOFileClass::Close(this) });
        if !(((*this).Filename).is_null()) {
            libcc2rs::free_unsafe(((*this).Filename as *mut ::libc::c_void));
            (*this).Filename = std::ptr::null_mut();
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
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CDFileClass {
    IsDisabled: u32,
}
impl CDFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).IsDisabled).write((false as u32));
        (unsafe { CDFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Searching(this: *mut Self, mut on: i32) {
        (*this).IsDisabled = (!(on != 0) as u32);
    }
    pub unsafe fn Is_There_Search_Drives() -> bool {
        return (!((*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)).is_null()));
    }
    pub unsafe fn Get_CD_Drive() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_4));
    }
    pub unsafe fn Get_Last_CD_Drive() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCDDrive_5));
    }
    pub unsafe fn Reset_Raw_Path() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_3))[(0) as usize] =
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
static mut First_2: std::cell::LazyCell<*mut CDFileClass_SearchDriveType> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut CurrentCDDrive_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut LastCDDrive_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut RawPath_3: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl CDFileClass {}
pub unsafe fn harderr_handler_6(mut _a0: u32, mut _a1: u32, mut _a2: *mut u32) -> i32 {
    return (0);
}
pub unsafe fn Is_Disk_Inserted_7(mut disk: i32) -> i32 {
    disk;
    return (true as i32);
}
impl CDFileClass {
    pub unsafe fn Open_6(this: *mut Self, mut rights: i32) -> i32 {
        return (unsafe { BufferIOFileClass::Open(this, rights) });
    }
}
impl CDFileClass {
    pub unsafe fn Refresh_Search_Drives() {
        (unsafe { CDFileClass::Clear_Search_Drives() });
        (unsafe {
            CDFileClass::Set_Search_Drives(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_3)).as_mut_ptr(),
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
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_3)).as_mut_ptr()))
        {
            (unsafe {
                strcat_8(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_3)).as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
            (unsafe {
                strcat_8(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RawPath_3)).as_mut_ptr(),
                    (pathlist).cast_const(),
                )
            });
        }
        let mut ptr: *const libc::c_char =
            (unsafe { strtok_9(pathlist, c";".as_ptr()) }).cast_const();
        'loop_: while !((ptr).is_null()) {
            if ((libc::strlen(ptr)) > (0_usize)) {
                let mut path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
                (unsafe { strcpy_10(path.as_mut_ptr(), ptr) });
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
                            (unsafe { strcat_8(path.as_mut_ptr(), c"\\".as_ptr()) });
                            break 'switch;
                        }
                    }
                };
                if ((libc::strncmp((path.as_mut_ptr()).cast_const(), c"?:".as_ptr(), 2_usize))
                    == (0))
                {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_4)) != 0) {
                        found = (true as i32);
                        if ((unsafe {
                            Get_CD_Index_0(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_4)),
                                ((2) * (60)),
                            )
                        }) >= (0))
                        {
                            path[(0) as usize] = (((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentCDDrive_4,
                            )) + (('A' as libc::c_char) as i32))
                                as libc::c_char);
                            (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
                        }
                    }
                    ptr = (unsafe { strtok_9(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
                    continue 'loop_;
                }
                found = (true as i32);
                (unsafe { CDFileClass::Add_Search_Drive(path.as_mut_ptr()) });
            }
            ptr = (unsafe { strtok_9(std::ptr::null_mut(), c";".as_ptr()) }).cast_const();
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
    pub unsafe fn Add_Search_Drive(mut path: *mut libc::c_char) {
        let mut srch: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        srch = (Box::leak(Box::new(<CDFileClass_SearchDriveType>::default()))
            as *mut CDFileClass_SearchDriveType);
        (*srch).Path = (libcc2rs::strdup_unsafe((path).cast_const())).cast_const();
        (*srch).Next = std::ptr::null_mut();
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)) = srch;
        } else {
            let mut chain: *mut CDFileClass_SearchDriveType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2));
            'loop_: while !((*chain).Next).is_null() {
                chain = ((*chain).Next as *mut CDFileClass_SearchDriveType);
            }
            (*chain).Next = (srch as *mut ::libc::c_void);
        }
    }
}
impl CDFileClass {
    pub unsafe fn Set_CD_Drive(mut drive: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCDDrive_5)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_4));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentCDDrive_4)) = drive;
    }
}
impl CDFileClass {
    pub unsafe fn Clear_Search_Drives() {
        let mut chain: *mut CDFileClass_SearchDriveType = std::ptr::null_mut();
        chain = (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2));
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)) = std::ptr::null_mut();
    }
}
impl CDFileClass {
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
        if (((*this).IsDisabled != 0)
            || (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)).is_null())))
            || ((unsafe { BufferIOFileClass::Is_Available(this, (false as i32)) }) != 0)
        {
            return (unsafe { BufferIOFileClass::File_Name(this) });
        }
        let mut srch: *mut CDFileClass_SearchDriveType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2));
        'loop_: while !(srch).is_null() {
            let mut path: [libc::c_char; 260] = [(0 as libc::c_char); 260];
            (unsafe { strcpy_10(path.as_mut_ptr(), (*srch).Path) });
            (unsafe { strcat_8(path.as_mut_ptr(), filename) });
            (unsafe { BufferIOFileClass::Set_Name(this, (path.as_mut_ptr()).cast_const()) });
            if ((unsafe { BufferIOFileClass::Is_Available(this, (false as i32)) }) != 0) {
                return (unsafe { BufferIOFileClass::File_Name(this) });
            }
            srch = ((*srch).Next as *mut CDFileClass_SearchDriveType);
        }
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
        return (unsafe { BufferIOFileClass::File_Name(this) });
    }
}
impl CDFileClass {
    pub unsafe fn Open_5(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { BufferIOFileClass::Close(this) });
        if !(!(filename).is_null()) {
            (unsafe { BufferIOFileClass::Error(this, libc::ENOENT, false, std::ptr::null()) });
        }
        if ((*this).IsDisabled != 0) || ((rights) == (2)) {
            (unsafe { BufferIOFileClass::Set_Name(this, filename) });
            return (unsafe { BufferIOFileClass::Open(this, rights) });
        }
        (unsafe { CDFileClass::Set_Name(this, filename) });
        return (unsafe { BufferIOFileClass::Open(this, rights) });
    }
}
impl CDFileClass {
    pub unsafe fn Get_Search_Path(mut index: i32) -> *const libc::c_char {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2)).is_null() {
            return std::ptr::null();
        }
        let mut sd: *mut CDFileClass_SearchDriveType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut First_2));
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const First_2);
    std::cell::LazyCell::force(&*&raw const CurrentCDDrive_4);
    std::cell::LazyCell::force(&*&raw const LastCDDrive_5);
    std::cell::LazyCell::force(&*&raw const RawPath_3);
}
