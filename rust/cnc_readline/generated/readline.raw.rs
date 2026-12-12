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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe trait FileClass {
    unsafe fn File_Name(&self) -> *const libc::c_char;
    unsafe fn Set_Name(&mut self, filename: *const libc::c_char) -> *const libc::c_char;
    unsafe fn Create(&mut self) -> i32;
    unsafe fn Delete(&mut self) -> i32;
    unsafe fn Is_Available(&mut self, forced: i32) -> i32;
    unsafe fn Is_Open(&self) -> i32;
    unsafe fn Open_8(&mut self, filename: *const libc::c_char, rights: i32) -> i32;
    unsafe fn Open_9(&mut self, rights: i32) -> i32;
    unsafe fn Read(&mut self, buffer: *mut ::libc::c_void, size: i32) -> i32;
    unsafe fn Seek(&mut self, pos: i32, dir: i32) -> i32;
    unsafe fn Size(&mut self) -> i32;
    unsafe fn Write(&mut self, buffer: *const ::libc::c_void, size: i32) -> i32;
    unsafe fn Close(&mut self);
    unsafe fn Get_Date_Time(&mut self) -> u32 {
        return ((0) as u32);
    }
    unsafe fn Set_Date_Time(&mut self, _a0: u32) -> bool {
        return (false);
    }
    unsafe fn Error(&mut self, error: i32, canretry: i32, filename: *const libc::c_char);
    unsafe fn to_pconstlibcc_char(this: *mut Self) -> *const libc::c_char {
        return (unsafe { (*(this).cast_const()).File_Name() });
    }
}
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(*mut dyn FileClass , construct_1, value)]
#[cpp_from(FileClass, construct_2, mut_ptr)]
pub struct FileStraw {
    File: *mut dyn FileClass,
    HasOpened: bool,
}
impl FileStraw {
    pub unsafe fn construct_1(this: *mut Self, mut file: *mut dyn FileClass) {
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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn strtrimcpp_0(mut buffer: *mut libc::c_char) {
    if !(buffer).is_null() {
        let mut source: *mut libc::c_char = buffer;
        'loop_: while ((unsafe { isspace_1(((*source) as i32)) }) != 0) {
            source.postfix_inc();
        }
        if ((source) != (buffer)) {
            (unsafe { strcpy_2(buffer, (source).cast_const()) });
        }
        {
            let mut index: i32 =
                (((libc::strlen((buffer).cast_const())).wrapping_sub(1_usize)) as i32);
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    if ((unsafe { isspace_1(((*buffer.offset((index) as isize)) as i32)) }) != 0) {
                        (*buffer.offset((index) as isize)) = ('\0' as libc::c_char);
                    } else {
                        break 'loop_;
                    }
                }
                index.postfix_dec();
            }
        }
    }
}
pub unsafe fn Read_Line_3(
    file: *mut FileClass,
    mut buffer: *mut libc::c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    object_unsafe!(straw, FileStraw::construct_2(file));
    return (unsafe { Read_Line_4(&mut straw, buffer, len, eof) });
}
pub unsafe fn Read_Line_4(
    file: *mut Straw,
    mut buffer: *mut libc::c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    if ((len) == (0)) || ((buffer).is_null()) {
        return (0);
    }
    let mut count: i32 = 0;
    'loop_: while true {
        let mut c: libc::c_char = (0 as libc::c_char);
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut c as *mut libc::c_char) as *mut ::libc::c_void);
            let _slen: i32 = (::std::mem::size_of::<libc::c_char>() as i32);
            (*file).Get(_buffer, _slen)
        }) as usize)
            != (::std::mem::size_of::<libc::c_char>()))
        {
            (*eof) = true;
            (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            break;
        }
        if ((c as i32) == (('\n' as libc::c_char) as i32)) {
            break;
        }
        if ((c as i32) != (('\r' as libc::c_char) as i32)) && (((count) + (1)) < (len)) {
            (*buffer.offset((count.postfix_inc()) as isize)) = c;
        };
    }
    (*buffer.offset((count) as isize)) = ('\0' as libc::c_char);
    (unsafe { strtrimcpp_0(buffer) });
    return ((libc::strlen((buffer).cast_const())) as i32);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DestructibleUnsafe for FileStraw {
    unsafe fn destroy(this: *mut Self) {
        if (unsafe { FileStraw::Valid_File(this) }) && ((*this).HasOpened) {
            (unsafe { (*(*this).File).Close() });
            (*this).HasOpened = false;
            (*this).File = std::ptr::null_mut();
        }
    }
}
impl CopyAssignableUnsafe for FileStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FileStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("Straw::destroy is never defined")
    }
}
unsafe impl Straw for FileStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((unsafe { FileStraw::Valid_File((self as *mut FileStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            if !((unsafe { (*(self.File).cast_const()).Is_Open() }) != 0) {
                self.HasOpened = true;
                if !((unsafe { (*self.File).Is_Available((false as i32)) }) != 0) {
                    return (0);
                }
                if !((unsafe { (*self.File).Open_9(1) }) != 0) {
                    return (0);
                }
            }
            return (unsafe { (*self.File).Read(source, slen) });
        }
        return (0);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
