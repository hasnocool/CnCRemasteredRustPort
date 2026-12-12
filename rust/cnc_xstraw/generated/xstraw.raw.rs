extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub struct FileClass {
    pub Rights: i32,
    pub BiasStart: i32,
    Handle: *mut ::libc::FILE,
    Filename: *const libc::c_char,
    Allocated: bool,
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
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
        if ((*this).Filename).is_null() {
            (unsafe { FileClass::Error(this, libc::ENOMEM, (false as i32), filename) });
        }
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
            (unsafe { FileClass::Open_9(this, 1) });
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
    pub unsafe fn Open_8(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { FileClass::Set_Name(this, filename) });
        return (unsafe { FileClass::Open_9(this, rights) });
    }
    pub unsafe fn Open_9(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { FileClass::Close(this) });
        if ((*this).Filename).is_null() {
            (unsafe { FileClass::Error(this, libc::ENOENT, (false as i32), std::ptr::null()) });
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
                FileClass::Error(
                    this,
                    (*libcc2rs::cpp2rust_errno_unsafe()),
                    (false as i32),
                    _filename,
                )
            });
            return ((false) as i32);
        }
        return ((true) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut bytesread: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_9(this, 1) }) != 0) {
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
            (unsafe { FileClass::Close(this) });
        }
        return (bytesread);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                FileClass::Error(this, libc::EBADF, (false as i32), _filename)
            });
            return (-1_i32);
        }
        if ((libc::fseek((*this).Handle, (pos as i64) as ::libc::c_long, dir)) != (0)) {
            (unsafe {
                let _filename: *const libc::c_char = (*this).Filename;
                FileClass::Error(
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut byteswritten: i32 = 0;
        let mut opened: i32 = (false as i32);
        if !((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
            if !((unsafe { FileClass::Open_9(this, 2) }) != 0) {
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
            byteswritten += (actual as i32);
            size -= (actual as i32);
            if ((actual) != (desired as usize)) {
                (unsafe {
                    let _filename: *const libc::c_char = (*this).Filename;
                    FileClass::Error(this, libc::ENOSPC, (false as i32), _filename)
                });
                break;
            }
        }
        libc::fflush((*this).Handle);
        if (opened != 0) {
            (unsafe { FileClass::Close(this) });
        }
        return (byteswritten);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { FileClass::Is_Open((this).cast_const()) }) != 0) {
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
    pub unsafe fn Bias(this: *mut Self, mut bias: i32) {
        (*this).BiasStart += bias;
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).Handle).write((std::ptr::null_mut()));
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Allocated).write(false);
    }
}
impl FileClass {}
impl DestructibleUnsafe for FileClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { FileClass::Close(this) });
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
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferStraw {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *const ::libc::c_void, mut length: i32) {
        Buffer::construct_1(
            &raw mut (*this).BufferPtr,
            (buffer as *mut ::libc::c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(*mut FileClass , construct_1, value)]
#[cpp_from(FileClass, construct_2, mut_ptr)]
pub struct FileStraw {
    File: *mut FileClass,
    HasOpened: bool,
}
impl FileStraw {
    pub unsafe fn construct_1(this: *mut Self, mut file: *mut FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
    unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
}
impl DestructibleUnsafe for FileStraw {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { FileStraw::Valid_File(this) }) && ((*this).HasOpened) {
            (unsafe { FileClass::Close(&raw mut (*(*this).File)) });
            (*this).HasOpened = false;
            (*this).File = std::ptr::null_mut();
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferPipe {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, length);
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(*mut FileClass , construct_1, value)]
#[cpp_from(FileClass, construct_2, mut_ptr)]
pub struct FilePipe {
    File: *mut FileClass,
    HasOpened: bool,
}
impl FilePipe {
    pub unsafe fn construct_1(this: *mut Self, mut file: *mut FileClass) {
        (&raw mut (*this).File).write(file);
        (&raw mut (*this).HasOpened).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).File).write((file));
        (&raw mut (*this).HasOpened).write(false);
    }
    unsafe fn Valid_File(this: *mut Self) -> bool {
        return (!(((*this).File).is_null()));
    }
}
impl DestructibleUnsafe for FilePipe {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { FilePipe::Valid_File(this) }) && ((*this).HasOpened) {
            (*this).HasOpened = false;
            (unsafe { FileClass::Close(&raw mut (*(*this).File)) });
            (*this).File = std::ptr::null_mut();
        }
    }
}
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Straw = (*this).ChainTo;
                (*(*this).ChainFrom).Get_From_3(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Straw {
    unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
}
impl Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
impl DestructibleUnsafe for Pipe {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Pipe = (*this).ChainTo;
                (*(*this).ChainFrom).Put_To_5(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Pipe {
    unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
}
impl Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
}
impl Pipe {
    unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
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
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, buffer: *const Buffer) -> *mut Buffer {
        if ((unsafe { Buffer::to_pmutlibcc_void(&raw const (*buffer)) })
            != (this as *mut ::libc::c_void))
        {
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
impl CopyAssignableUnsafe for BufferPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for BufferStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for FilePipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FilePipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for FileStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FileStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Pipe for BufferPipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                    }
                    __tmp_0
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_2, __tmp_3)
                    }
                    __tmp_2
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
unsafe impl Pipe for FilePipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                (unsafe { FileClass::Open_9(&raw mut (*self.File), 2) });
            }
            return (unsafe { FileClass::Write(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
    unsafe fn End(&mut self) -> i32 {
        let total: i32 = (unsafe { self.End() });
        if (unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (self.HasOpened) {
            self.HasOpened = false;
            (unsafe { FileClass::Close(&raw mut (*self.File)) });
        }
        return (total);
    }
    unsafe fn End(&mut self) -> i32 {
        let total: i32 = (unsafe { self.End() });
        if (unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (self.HasOpened) {
            self.HasOpened = false;
            (unsafe { FileClass::Close(&raw mut (*self.File)) });
        }
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((unsafe { FilePipe::Valid_File((self as *mut FilePipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                (unsafe { FileClass::Open_9(&raw mut (*self.File), 2) });
            }
            return (unsafe { FileClass::Write(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
}
unsafe impl Straw for BufferStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
unsafe impl Straw for FileStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((unsafe { FileStraw::Valid_File((self as *mut FileStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                if !((unsafe { FileClass::Is_Available(&raw mut (*self.File), (false as i32)) })
                    != 0)
                {
                    return (0);
                }
                if !((unsafe { FileClass::Open_9(&raw mut (*self.File), 1) }) != 0) {
                    return (0);
                }
            }
            return (unsafe { FileClass::Read(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((unsafe { FileStraw::Valid_File((self as *mut FileStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { FileClass::Is_Open(&raw const (*(self.File).cast_const())) }) != 0) {
                self.HasOpened = true;
                if !((unsafe { FileClass::Is_Available(&raw mut (*self.File), (false as i32)) })
                    != 0)
                {
                    return (0);
                }
                if !((unsafe { FileClass::Open_9(&raw mut (*self.File), 1) }) != 0) {
                    return (0);
                }
            }
            return (unsafe { FileClass::Read(&raw mut (*self.File), source, slen) });
        }
        return (0);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
