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
pub type anon_1 = u32;
pub const anon_1_MINIMUM_BUFFER_SIZE: anon_1 = 1024;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct BufferIOFileClass {
    IsAllocated: u32,
    IsOpen: u32,
    IsDiskOpen: u32,
    IsCached: u32,
    IsChanged: u32,
    UseBuffer: u32,
    BufferRights: i32,
    Buffer: *mut ::libc::c_void,
    BufferSize: i32,
    BufferPos: i32,
    BufferFilePos: i32,
    BufferChangeBeg: i32,
    BufferChangeEnd: i32,
    FileSize: i32,
    FilePos: i32,
    TrueFileStart: i32,
}
impl BufferIOFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).IsAllocated).write((false as u32));
        (&raw mut (*this).IsOpen).write((false as u32));
        (&raw mut (*this).IsDiskOpen).write((false as u32));
        (&raw mut (*this).IsCached).write((false as u32));
        (&raw mut (*this).IsChanged).write((false as u32));
        (&raw mut (*this).UseBuffer).write((false as u32));
        (&raw mut (*this).BufferRights).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).BufferSize).write(0);
        (&raw mut (*this).BufferPos).write(0);
        (&raw mut (*this).BufferFilePos).write(0);
        (&raw mut (*this).BufferChangeBeg).write(-1_i32);
        (&raw mut (*this).BufferChangeEnd).write(-1_i32);
        (&raw mut (*this).FileSize).write(0);
        (&raw mut (*this).FilePos).write(0);
        (&raw mut (*this).TrueFileStart).write(0);
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
    }
}
impl DefaultConstructibleUnsafe for BufferIOFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAllocated).write((false as u32));
        (&raw mut (*this).IsOpen).write((false as u32));
        (&raw mut (*this).IsDiskOpen).write((false as u32));
        (&raw mut (*this).IsCached).write((false as u32));
        (&raw mut (*this).IsChanged).write((false as u32));
        (&raw mut (*this).UseBuffer).write((false as u32));
        (&raw mut (*this).BufferRights).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).BufferSize).write(0);
        (&raw mut (*this).BufferPos).write(0);
        (&raw mut (*this).BufferFilePos).write(0);
        (&raw mut (*this).BufferChangeBeg).write(-1_i32);
        (&raw mut (*this).BufferChangeEnd).write(-1_i32);
        (&raw mut (*this).FileSize).write(0);
        (&raw mut (*this).FilePos).write(0);
        (&raw mut (*this).TrueFileStart).write(0);
    }
}
impl BufferIOFileClass {}
impl DestructibleUnsafe for BufferIOFileClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { BufferIOFileClass::Free(this) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Cache(this: *mut Self, mut size: i32, mut ptr: *mut ::libc::c_void) -> bool {
        if !((*this).Buffer).is_null() {
            if (size != 0) || (!(ptr).is_null()) {
                return (false);
            } else {
                return (true);
            }
        }
        if ((unsafe { BufferIOFileClass::Is_Available(this, (false as i32)) }) != 0) {
            (*this).FileSize = (unsafe { BufferIOFileClass::Size(this) });
        } else {
            (*this).FileSize = 0;
        }
        if (size != 0) {
            if ((size) < (anon_1_MINIMUM_BUFFER_SIZE as i32)) {
                size = (anon_1_MINIMUM_BUFFER_SIZE as i32);
                if !(ptr).is_null() {
                    (unsafe {
                        RawFileClass::Error(this, libc::EINVAL, (false as i32), std::ptr::null())
                    });
                }
            }
            (*this).BufferSize = size;
        } else {
            (*this).BufferSize = (*this).FileSize;
        }
        if (((size) == (0)) && (!(ptr).is_null())) || (!((*this).BufferSize != 0)) {
            return (false);
        }
        if !(ptr).is_null() {
            (*this).Buffer = ptr;
        } else {
            (*this).Buffer = (Box::leak(
                (0..((*this).BufferSize as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
        }
        if !((*this).Buffer).is_null() {
            (*this).IsAllocated = (true as u32);
            (*this).IsDiskOpen = (false as u32);
            (*this).BufferPos = 0;
            (*this).BufferFilePos = 0;
            (*this).BufferChangeBeg = -1_i32;
            (*this).BufferChangeEnd = -1_i32;
            (*this).FilePos = 0;
            (*this).TrueFileStart = 0;
            if ((*this).FileSize != 0) {
                let mut readsize: i32 = 0_i32;
                let mut opened: i32 = (false as i32);
                let mut prevpos: i32 = 0;
                if (((*this).FileSize) <= ((*this).BufferSize)) {
                    readsize = (*this).FileSize;
                } else {
                    readsize = (*this).BufferSize;
                }
                if ((unsafe { BufferIOFileClass::Is_Open((this).cast_const()) }) != 0) {
                    prevpos = (unsafe { BufferIOFileClass::Seek(this, 0, ::libc::SEEK_CUR) });
                    if ((unsafe { RawFileClass::Is_Open((this).cast_const()) }) != 0) {
                        (*this).TrueFileStart =
                            (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_CUR) });
                    } else {
                        (*this).TrueFileStart = prevpos;
                    }
                    if (((*this).FileSize) <= ((*this).BufferSize)) {
                        if (prevpos != 0) {
                            (unsafe { BufferIOFileClass::Seek(this, 0, ::libc::SEEK_SET) });
                        }
                        (*this).BufferPos = prevpos;
                    } else {
                        (*this).BufferFilePos = prevpos;
                    }
                    (*this).FilePos = prevpos;
                } else {
                    if ((unsafe { BufferIOFileClass::Open_11(this, 1) }) != 0) {
                        (*this).TrueFileStart =
                            (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_CUR) });
                        opened = (true as i32);
                    }
                }
                let mut actual: i32 = (unsafe {
                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                    BufferIOFileClass::Read(this, _buffer, readsize)
                });
                if ((actual) != (readsize)) {
                    (unsafe {
                        RawFileClass::Error(this, libc::EIO, (false as i32), std::ptr::null())
                    });
                }
                if (opened != 0) {
                    (unsafe { BufferIOFileClass::Close(this) });
                } else {
                    (unsafe { BufferIOFileClass::Seek(this, prevpos, ::libc::SEEK_SET) });
                }
                (*this).IsCached = (true as u32);
            }
            (*this).UseBuffer = (true as u32);
            return (true);
        }
        (unsafe { RawFileClass::Error(this, libc::ENOMEM, (false as i32), std::ptr::null()) });
        return (false);
    }
}
impl BufferIOFileClass {
    pub unsafe fn Free(this: *mut Self) {
        if !((*this).Buffer).is_null() {
            if ((*this).IsAllocated != 0) {
                {
                    let __p = (*this).Buffer;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<()>(),
                        )))
                    }
                };
                (*this).IsAllocated = (false as u32);
            }
            (*this).Buffer = std::ptr::null_mut();
        }
        (*this).BufferSize = 0;
        (*this).IsOpen = (false as u32);
        (*this).IsCached = (false as u32);
        (*this).IsChanged = (false as u32);
        (*this).UseBuffer = (false as u32);
    }
}
impl BufferIOFileClass {
    pub unsafe fn Commit(this: *mut Self) -> bool {
        let mut size: i32 = 0_i32;
        if ((*this).UseBuffer != 0) {
            if ((*this).IsChanged != 0) {
                size = (((*this).BufferChangeEnd) - ((*this).BufferChangeBeg));
                if ((*this).IsDiskOpen != 0) {
                    (unsafe {
                        let _pos: i32 = ((((*this).TrueFileStart) + ((*this).BufferFilePos))
                            + ((*this).BufferChangeBeg));
                        RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                    });
                    (unsafe {
                        let _buffer: *const ::libc::c_void = ((*this).Buffer).cast_const();
                        RawFileClass::Write(this, _buffer, size)
                    });
                    (unsafe {
                        let _pos: i32 = (((*this).TrueFileStart) + ((*this).FilePos));
                        RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                    });
                } else {
                    (unsafe { RawFileClass::Open_13(this, 1) });
                    (unsafe {
                        let _pos: i32 = ((((*this).TrueFileStart) + ((*this).BufferFilePos))
                            + ((*this).BufferChangeBeg));
                        RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                    });
                    (unsafe {
                        let _buffer: *const ::libc::c_void = ((*this).Buffer).cast_const();
                        RawFileClass::Write(this, _buffer, size)
                    });
                    (unsafe { RawFileClass::Close(this) });
                }
                (*this).IsChanged = (false as u32);
                return (true);
            } else {
                return (false);
            }
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl BufferIOFileClass {
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        if (!(unsafe { RawFileClass::File_Name(this) }).is_null()) && ((*this).UseBuffer != 0) {
            if ((libc::strcmp(filename, (unsafe { RawFileClass::File_Name(this) }))) == (0)) {
                return (unsafe { RawFileClass::File_Name(this) });
            } else {
                (unsafe { BufferIOFileClass::Commit(this) });
                (*this).IsCached = (false as u32);
            }
        }
        (unsafe { RawFileClass::Set_Name(this, filename) });
        return (unsafe { RawFileClass::File_Name(this) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Is_Available(this: *mut Self, mut _a0: i32) -> i32 {
        if ((*this).UseBuffer != 0) {
            return ((true) as i32);
        }
        return (unsafe { RawFileClass::Is_Available(this, (false as i32)) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        if ((*this).IsOpen != 0) && ((*this).UseBuffer != 0) {
            return ((true) as i32);
        }
        return (unsafe { RawFileClass::Is_Open((this).cast_const()) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Open_10(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { BufferIOFileClass::Set_Name(this, filename) });
        return (unsafe { BufferIOFileClass::Open_11(this, rights) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Open_11(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { BufferIOFileClass::Close(this) });
        if ((*this).UseBuffer != 0) {
            (*this).BufferRights = rights;
            if ((rights) != (1))
                || (((rights) == (1)) && (((*this).FileSize) > ((*this).BufferSize)))
            {
                if ((rights) == (2)) {
                    (unsafe { RawFileClass::Open_13(this, rights) });
                    (unsafe { RawFileClass::Close(this) });
                    rights = ((1) | (2));
                    (*this).TrueFileStart = 0;
                }
                if ((*this).TrueFileStart != 0) {
                    (*this).UseBuffer = (false as u32);
                    (unsafe { BufferIOFileClass::Open_11(this, rights) });
                    (*this).UseBuffer = (true as u32);
                } else {
                    (unsafe { RawFileClass::Open_13(this, rights) });
                }
                (*this).IsDiskOpen = (true as u32);
                if (((*this).BufferRights) == (2)) {
                    (*this).FileSize = 0;
                }
            } else {
                (*this).IsDiskOpen = (false as u32);
            }
            (*this).BufferPos = 0;
            (*this).BufferFilePos = 0;
            (*this).BufferChangeBeg = -1_i32;
            (*this).BufferChangeEnd = -1_i32;
            (*this).FilePos = 0;
            (*this).IsOpen = (true as u32);
        } else {
            (unsafe { RawFileClass::Open_13(this, rights) });
        }
        return ((true) as i32);
    }
}
impl BufferIOFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut opened: i32 = (false as i32);
        if !((unsafe { BufferIOFileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { BufferIOFileClass::Open_11(this, 2) }) != 0) {
                return (0);
            }
            (*this).TrueFileStart = (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_CUR) });
            opened = (true as i32);
        }
        if ((*this).UseBuffer != 0) {
            let mut sizewritten: i32 = 0;
            if (((*this).BufferRights) != (1)) {
                'loop_: while (size != 0) {
                    let mut sizetowrite: i32 = 0_i32;
                    if ((size) >= (((*this).BufferSize) - ((*this).BufferPos))) {
                        sizetowrite = (((*this).BufferSize) - ((*this).BufferPos));
                    } else {
                        sizetowrite = size;
                    }
                    if ((sizetowrite) != ((*this).BufferSize)) {
                        if !((*this).IsCached != 0) {
                            let mut readsize: i32 = 0_i32;
                            if (((*this).FileSize) < ((*this).BufferSize)) {
                                readsize = (*this).FileSize;
                                (*this).BufferFilePos = 0;
                            } else {
                                readsize = (*this).BufferSize;
                                (*this).BufferFilePos = (*this).FilePos;
                            }
                            if ((*this).TrueFileStart != 0) {
                                (*this).UseBuffer = (false as u32);
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    let _size: i32 = (*this).BufferSize;
                                    BufferIOFileClass::Read(this, _buffer, _size)
                                });
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (*this).UseBuffer = (true as u32);
                            } else {
                                (unsafe {
                                    let _pos: i32 = (*this).BufferFilePos;
                                    RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    RawFileClass::Read(this, _buffer, readsize)
                                });
                            }
                            (*this).BufferPos = 0;
                            (*this).BufferChangeBeg = -1_i32;
                            (*this).BufferChangeEnd = -1_i32;
                            (*this).IsCached = (true as u32);
                        }
                    }
                    {
                        let mut __tmp_0 = {
                            (((*this).Buffer as *mut libc::c_char)
                                .offset(((*this).BufferPos) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_1 = {
                            ((buffer as *mut libc::c_char).offset((sizewritten) as isize)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_2 = { (sizetowrite as usize) };
                        if __tmp_2 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                        }
                        __tmp_0
                    };
                    (*this).IsChanged = (true as u32);
                    sizewritten += sizetowrite;
                    size -= sizetowrite;
                    if (((*this).BufferChangeBeg) == (-1_i32)) {
                        (*this).BufferChangeBeg = (*this).BufferPos;
                        (*this).BufferChangeEnd = (*this).BufferPos;
                    } else {
                        if (((*this).BufferChangeBeg) > ((*this).BufferPos)) {
                            (*this).BufferChangeBeg = (*this).BufferPos;
                        }
                    }
                    (*this).BufferPos += sizetowrite;
                    if (((*this).BufferChangeEnd) < ((*this).BufferPos)) {
                        (*this).BufferChangeEnd = (*this).BufferPos;
                    }
                    (*this).FilePos = (((*this).BufferFilePos) + ((*this).BufferPos));
                    if (((*this).FileSize) < ((*this).FilePos)) {
                        (*this).FileSize = (*this).FilePos;
                    }
                    if (((*this).BufferPos) == ((*this).BufferSize)) {
                        (unsafe { BufferIOFileClass::Commit(this) });
                        (*this).BufferPos = 0;
                        (*this).BufferFilePos = (*this).FilePos;
                        (*this).BufferChangeBeg = -1_i32;
                        (*this).BufferChangeEnd = -1_i32;
                        if (size != 0) && (((*this).FileSize) > ((*this).FilePos)) {
                            if ((*this).TrueFileStart != 0) {
                                (*this).UseBuffer = (false as u32);
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    let _size: i32 = (*this).BufferSize;
                                    BufferIOFileClass::Read(this, _buffer, _size)
                                });
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (*this).UseBuffer = (true as u32);
                            } else {
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    let _size: i32 = (*this).BufferSize;
                                    RawFileClass::Read(this, _buffer, _size)
                                });
                            }
                        } else {
                            (*this).IsCached = (false as u32);
                        }
                    }
                }
            } else {
                (unsafe {
                    RawFileClass::Error(this, libc::EACCES, (false as i32), std::ptr::null())
                });
            }
            size = sizewritten;
        } else {
            size = (unsafe { RawFileClass::Write(this, buffer, size) });
        }
        if (opened != 0) {
            (unsafe { BufferIOFileClass::Close(this) });
        }
        return (size);
    }
}
impl BufferIOFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut opened: i32 = (false as i32);
        if !((unsafe { BufferIOFileClass::Is_Open((this).cast_const()) }) != 0) {
            if ((unsafe { BufferIOFileClass::Open_11(this, 1) }) != 0) {
                (*this).TrueFileStart = (unsafe { RawFileClass::Seek(this, 0, ::libc::SEEK_CUR) });
                opened = (true as i32);
            }
        }
        if ((*this).UseBuffer != 0) {
            let mut sizeread: i32 = 0;
            if (((*this).BufferRights) != (2)) {
                'loop_: while (size != 0) {
                    let mut sizetoread: i32 = 0_i32;
                    if ((size) >= (((*this).BufferSize) - ((*this).BufferPos))) {
                        sizetoread = (((*this).BufferSize) - ((*this).BufferPos));
                    } else {
                        sizetoread = size;
                    }
                    if !((*this).IsCached != 0) {
                        let mut readsize: i32 = 0_i32;
                        if (((*this).FileSize) < ((*this).BufferSize)) {
                            readsize = (*this).FileSize;
                            (*this).BufferFilePos = 0;
                        } else {
                            readsize = (*this).BufferSize;
                            (*this).BufferFilePos = (*this).FilePos;
                        }
                        if ((*this).TrueFileStart != 0) {
                            (*this).UseBuffer = (false as u32);
                            (unsafe {
                                let _pos: i32 = (*this).FilePos;
                                BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                            });
                            (unsafe {
                                let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                let _size: i32 = (*this).BufferSize;
                                BufferIOFileClass::Read(this, _buffer, _size)
                            });
                            (unsafe {
                                let _pos: i32 = (*this).FilePos;
                                BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                            });
                            (*this).UseBuffer = (true as u32);
                        } else {
                            (unsafe {
                                let _pos: i32 = (*this).BufferFilePos;
                                RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                            });
                            (unsafe {
                                let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                RawFileClass::Read(this, _buffer, readsize)
                            });
                        }
                        (*this).BufferPos = 0;
                        (*this).BufferChangeBeg = -1_i32;
                        (*this).BufferChangeEnd = -1_i32;
                        (*this).IsCached = (true as u32);
                    }
                    {
                        let mut __tmp_3 = {
                            ((buffer as *mut libc::c_char).offset((sizeread) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_4 = {
                            (((*this).Buffer as *mut libc::c_char)
                                .offset(((*this).BufferPos) as isize)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_5 = { (sizetoread as usize) };
                        if __tmp_5 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                        }
                        __tmp_3
                    };
                    sizeread += sizetoread;
                    size -= sizetoread;
                    (*this).BufferPos += sizetoread;
                    (*this).FilePos = (((*this).BufferFilePos) + ((*this).BufferPos));
                    if (((*this).BufferPos) == ((*this).BufferSize)) {
                        (unsafe { BufferIOFileClass::Commit(this) });
                        (*this).BufferPos = 0;
                        (*this).BufferFilePos = (*this).FilePos;
                        (*this).BufferChangeBeg = -1_i32;
                        (*this).BufferChangeEnd = -1_i32;
                        if (size != 0) && (((*this).FileSize) > ((*this).FilePos)) {
                            if ((*this).TrueFileStart != 0) {
                                (*this).UseBuffer = (false as u32);
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    let _size: i32 = (*this).BufferSize;
                                    BufferIOFileClass::Read(this, _buffer, _size)
                                });
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (*this).UseBuffer = (true as u32);
                            } else {
                                (unsafe {
                                    let _pos: i32 = (*this).FilePos;
                                    RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                                });
                                (unsafe {
                                    let _buffer: *mut ::libc::c_void = (*this).Buffer;
                                    let _size: i32 = (*this).BufferSize;
                                    RawFileClass::Read(this, _buffer, _size)
                                });
                            }
                        } else {
                            (*this).IsCached = (false as u32);
                        }
                    }
                }
            } else {
                (unsafe {
                    RawFileClass::Error(this, libc::EACCES, (false as i32), std::ptr::null())
                });
            }
            size = sizeread;
        } else {
            size = (unsafe { RawFileClass::Read(this, buffer, size) });
        }
        if (opened != 0) {
            (unsafe { BufferIOFileClass::Close(this) });
        }
        return (size);
    }
}
impl BufferIOFileClass {
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if ((*this).UseBuffer != 0) {
            let mut adjusted: bool = false;
            'switch: {
                match { dir } {
                    __v if __v == ::libc::SEEK_END => {
                        (*this).FilePos = (*this).FileSize;
                        break 'switch;
                    }
                    __v if __v == ::libc::SEEK_SET => {
                        (*this).FilePos = 0;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if ((*this).TrueFileStart != 0) {
                if ((pos) >= ((*this).TrueFileStart)) {
                    pos -= (*this).TrueFileStart;
                    adjusted = true;
                }
            }
            (*this).FilePos += pos;
            if (((*this).FilePos) < (0)) {
                (*this).FilePos = 0;
            }
            if (((*this).FilePos) > ((*this).FileSize)) {
                (*this).FilePos = (*this).FileSize;
            }
            if (((*this).FileSize) <= ((*this).BufferSize)) {
                (*this).BufferPos = (*this).FilePos;
            } else {
                if (((*this).FilePos) >= ((*this).BufferFilePos))
                    && (((*this).FilePos) < (((*this).BufferFilePos) + ((*this).BufferSize)))
                {
                    (*this).BufferPos = (((*this).FilePos) - ((*this).BufferFilePos));
                } else {
                    (unsafe { BufferIOFileClass::Commit(this) });
                    if ((*this).TrueFileStart != 0) {
                        (*this).UseBuffer = (false as u32);
                        (unsafe {
                            let _pos: i32 = (*this).FilePos;
                            BufferIOFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                        });
                        (*this).UseBuffer = (true as u32);
                    } else {
                        (unsafe {
                            let _pos: i32 = (*this).FilePos;
                            RawFileClass::Seek(this, _pos, ::libc::SEEK_SET)
                        });
                    }
                    (*this).IsCached = (false as u32);
                }
            }
            if ((*this).TrueFileStart != 0) && (adjusted) {
                return (((*this).FilePos) + ((*this).TrueFileStart));
            }
            return ((*this).FilePos);
        }
        return (unsafe { RawFileClass::Seek(this, pos, dir) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Size(this: *mut Self) -> i32 {
        if ((*this).IsOpen != 0) && ((*this).UseBuffer != 0) {
            return ((*this).FileSize);
        }
        return (unsafe { RawFileClass::Size(this) });
    }
}
impl BufferIOFileClass {
    pub unsafe fn Close(this: *mut Self) {
        if ((*this).UseBuffer != 0) {
            (unsafe { BufferIOFileClass::Commit(this) });
            if ((*this).IsDiskOpen != 0) {
                if ((*this).TrueFileStart != 0) {
                    (*this).UseBuffer = (false as u32);
                    (unsafe { BufferIOFileClass::Close(this) });
                    (*this).UseBuffer = (true as u32);
                } else {
                    (unsafe { RawFileClass::Close(this) });
                }
                (*this).IsDiskOpen = (false as u32);
            }
            (*this).IsOpen = (false as u32);
        } else {
            (unsafe { RawFileClass::Close(this) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
