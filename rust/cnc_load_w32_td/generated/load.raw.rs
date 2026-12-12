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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
pub type CompressionType = u32;
pub const CompressionType_NOCOMPRESS: CompressionType = 0;
pub const CompressionType_LZW12: CompressionType = 1;
pub const CompressionType_LZW14: CompressionType = 2;
pub const CompressionType_HORIZONTAL: CompressionType = 3;
pub const CompressionType_LCW: CompressionType = 4;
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
pub struct CompHeaderType {
    pub Method: libc::c_char,
    pub pad: libc::c_char,
    pub Size: i32,
    pub Skip: i16,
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
#[cpp_from(i32, construct_1, value)]
pub struct BufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = buffer;
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (Box::leak(
                (0..((*this).Size as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            ) as *mut ::libc::c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        (*this).Buffer = (Box::leak(
            (0..((*this).Size as usize))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        ) as *mut ::libc::c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl DefaultConstructibleUnsafe for BufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
}
pub unsafe fn Add_Long_To_Pointer_0(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub static mut Files_1: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut LCWCalls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MemCopyCalls_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OpenCalls_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl BufferClass {}
impl BufferClass {}
impl DestructibleUnsafe for BufferClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*this).Allocated != 0) {
            {
                let __p = ((*this).Buffer as *mut u8);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
    }
}
pub unsafe fn Open_File_5(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_4)).postfix_inc();
    f = libc::fopen(
        file_name,
        (*if ((mode) == (2)) {
            (&c"wb" as *const [libc::c_char; 3])
        } else {
            (&c"rb" as *const [libc::c_char; 3])
        })
        .as_ptr(),
    );
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(i) as usize] = f;
                return (i);
            }
        }
        i.postfix_inc();
    }
    libc::fclose(f);
    return (-1_i32);
}
pub unsafe fn Close_File_6(mut handle: i32) {
    if (((handle) >= (0)) && ((handle) < (16)))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            .is_null())
    {
        libc::fclose((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File_7(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fread_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Write_File_8(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fwrite_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Seek_File_9(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
        (offset as i64) as ::libc::c_long,
        starting,
    );
    return ((libc::ftell(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
    ) as i64) as u32);
}
pub unsafe fn File_Size_10(mut handle: i32) -> u32 {
    let mut pos: i32 = 0_i32;
    let mut size: i32 = 0_i32;
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    pos =
        ((libc::ftell((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            as i64) as i32);
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
        0_i64 as ::libc::c_long,
        ::libc::SEEK_END,
    );
    size =
        ((libc::ftell((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize])
            as i64) as i32);
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(handle) as usize],
        (pos as i64) as ::libc::c_long,
        ::libc::SEEK_SET,
    );
    return (size as u32);
}
pub unsafe fn Alloc_11(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
    let mut p: *mut ::libc::c_void = libcc2rs::malloc_unsafe((bytes_to_alloc as usize));
    if (!(p).is_null()) && (((flags as i32) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let byte_0 = p as *mut u8;
            for offset in 0..(bytes_to_alloc as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return (p);
}
pub unsafe fn Free_12(mut pointer: *const ::libc::c_void) {
    libcc2rs::free_unsafe((pointer as *mut ::libc::c_void));
}
pub unsafe fn Mem_Copy_13(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut length: u32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_3)).postfix_inc();
    {
        let mut __tmp_0 = { (length as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn LCW_Uncompress_14(
    mut source: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut length: u32,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_2)).postfix_inc();
    {
        let mut __tmp_1 = { (source).cast_const() };
        let mut __tmp_2 = { (length as usize) };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, dest, __tmp_2)
        }
        dest
    };
    return (length);
}
pub unsafe fn CNC_LOAD_W32_TD_Reset_15() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(i) as usize]).is_null()
            {
                libc::fclose(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(i) as usize],
                );
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_1))[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_2)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_4)) = 0;
}
pub unsafe fn CNC_LOAD_W32_TD_LCWCalls_16() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_2));
}
pub unsafe fn CNC_LOAD_W32_TD_MemCopyCalls_17() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_3));
}
pub unsafe fn CNC_LOAD_W32_TD_OpenCalls_18() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_4));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Load_Data_19(
    mut name: *const libc::c_char,
    mut ptr: *mut ::libc::c_void,
    mut size: u32,
) -> u32 {
    let mut fd: i32 = 0_i32;
    fd = (unsafe { Open_File_5(name, 1) });
    size = ((unsafe { Read_File_7(fd, ptr, size) }) as u32);
    (unsafe { Close_File_6(fd) });
    return (size);
}
pub unsafe fn Write_Data_20(
    mut name: *const libc::c_char,
    mut ptr: *mut ::libc::c_void,
    mut size: u32,
) -> u32 {
    let mut fd: i32 = 0_i32;
    fd = (unsafe { Open_File_5(name, 2) });
    size = ((unsafe { Write_File_8(fd, (ptr).cast_const(), size) }) as u32);
    (unsafe { Close_File_6(fd) });
    return (size);
}
pub unsafe fn Load_Alloc_Data_21(
    mut name: *const libc::c_char,
    mut flags: MemoryFlagType,
) -> *mut ::libc::c_void {
    let mut fd: i32 = 0_i32;
    let mut size: u32 = 0_u32;
    let mut buffer: *mut ::libc::c_void = std::ptr::null_mut();
    fd = (unsafe { Open_File_5(name, 1) });
    size = (unsafe { File_Size_10(fd) });
    buffer = (unsafe { Alloc_11(size, flags) });
    if !(buffer).is_null() {
        (unsafe { Read_File_7(fd, buffer, size) });
    }
    (unsafe { Close_File_6(fd) });
    return (buffer);
}
pub unsafe fn Load_Uncompress_22(
    mut file: *const libc::c_char,
    uncomp_buff: *mut BufferClass,
    dest_buff: *mut BufferClass,
    mut reserved_data: *mut ::libc::c_void,
) -> u32 {
    let mut fd: i32 = 0_i32;
    let mut isize: u32 = 0_u32;
    let mut skipsize: u32 = 0_u32;
    let mut uncomp_ptr: *mut ::libc::c_void = std::ptr::null_mut();
    let mut newuncomp_ptr: *mut libc::c_char = std::ptr::null_mut();
    uncomp_ptr = (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) });
    fd = (unsafe { Open_File_5(file, 1) });
    (unsafe {
        Read_File_7(
            fd,
            (((&mut isize as *mut u32) as *mut libc::c_char) as *mut ::libc::c_void),
            2_u32,
        )
    });
    (unsafe { Read_File_7(fd, uncomp_ptr, 8_u32) });
    isize = (isize).wrapping_sub(8_u32);
    skipsize = ((*((uncomp_ptr as *mut i16).offset((3) as isize))) as u32);
    if (!(reserved_data).is_null()) && (skipsize != 0) {
        (unsafe { Read_File_7(fd, reserved_data, (skipsize as u32)) });
    } else {
        (unsafe { Seek_File_9(fd, (skipsize as i32), ::libc::SEEK_CUR) });
    }
    (*((uncomp_ptr as *mut i16).offset((3) as isize))) = 0_i16;
    isize = (isize).wrapping_sub(skipsize);
    newuncomp_ptr = ((unsafe {
        let _ptr: *const ::libc::c_void =
            (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) }).cast_const();
        let _size: i32 = ((((unsafe { BufferClass::Get_Size(&raw mut (*uncomp_buff)) }) as i64)
            - ((isize as i64) + (8_i64))) as i32);
        Add_Long_To_Pointer_0(_ptr, _size)
    }) as *mut libc::c_char);
    (unsafe {
        Mem_Copy_13(
            (uncomp_ptr).cast_const(),
            (newuncomp_ptr as *mut ::libc::c_void),
            8_u32,
        )
    });
    (unsafe {
        Read_File_7(
            fd,
            (newuncomp_ptr.offset((8) as isize) as *mut ::libc::c_void),
            (isize as u32),
        )
    });
    (unsafe { Close_File_6(fd) });
    return (unsafe {
        Uncompress_Data_23(
            (newuncomp_ptr as *const ::libc::c_void),
            (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) }),
        )
    });
}
pub unsafe fn Uncompress_Data_23(
    mut src: *const ::libc::c_void,
    mut dst: *mut ::libc::c_void,
) -> u32 {
    let mut skip: u32 = 0_u32;
    let mut method: CompressionType = 0_u32;
    let mut uncomp_size: u32 = (Default::default() as u32);
    if (!(!(src).is_null())) || (!(!(dst).is_null())) {
        return ((Default::default()) as u32);
    }
    uncomp_size = ((*(src as *mut CompHeaderType)).Size as u32);
    skip = ((*(src as *mut CompHeaderType)).Skip as u32);
    method = (((*(src as *mut CompHeaderType)).Method) as CompressionType);
    src = (unsafe {
        Add_Long_To_Pointer_0(
            (src as *mut ::libc::c_void).cast_const(),
            ((::std::mem::size_of::<CompHeaderType>() as i32) + (skip as i32)),
        )
    })
    .cast_const();
    'switch: {
        match { (method as i32) } {
            __v if __v == (CompressionType_HORIZONTAL as i32) => {
                break 'switch;
            }
            __v if __v == (CompressionType_LCW as i32) => {
                (unsafe { LCW_Uncompress_14((src as *mut ::libc::c_void), dst, uncomp_size) });
                break 'switch;
            }
            _ => {
                (unsafe {
                    Mem_Copy_13((src as *mut ::libc::c_void).cast_const(), dst, uncomp_size)
                });
                break 'switch;
            }
        }
    };
    return (uncomp_size);
}
impl CopyAssignableUnsafe for BufferClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for BufferClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("BufferClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_1);
    std::cell::LazyCell::force(&*&raw const LCWCalls_2);
    std::cell::LazyCell::force(&*&raw const MemCopyCalls_3);
    std::cell::LazyCell::force(&*&raw const OpenCalls_4);
}
