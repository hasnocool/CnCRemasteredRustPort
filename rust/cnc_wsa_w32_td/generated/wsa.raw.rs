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
pub type WSAType = u32;
pub const WSAType_WSA_NORMAL: WSAType = 0;
pub const WSAType_WSA_GHOST: WSAType = 4096;
pub const WSAType_WSA_PRIORITY2: WSAType = 8192;
pub const WSAType_WSA_TRANS: WSAType = 16384;
pub const WSAType_WSA_PRIORITY: WSAType = 32768;
pub type WSAOpenType = u32;
pub const WSAOpenType_WSA_OPEN_FROM_MEM: WSAOpenType = 0;
pub const WSAOpenType_WSA_OPEN_INDIRECT: WSAOpenType = 0;
pub const WSAOpenType_WSA_OPEN_FROM_DISK: WSAOpenType = 1;
pub const WSAOpenType_WSA_OPEN_DIRECT: WSAOpenType = 2;
pub const WSAOpenType_WSA_OPEN_TO_PAGE: WSAOpenType = 2;
pub const WSAOpenType_WSA_OPEN_TO_BUFFER: WSAOpenType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Offset: i32,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub Pitch: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
    pub unsafe fn Get_Pitch(this: *mut Self) -> i32 {
        return ((*this).Pitch);
    }
    pub unsafe fn Get_Offset(this: *mut Self) -> i32 {
        return ((*this).Offset);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Offset).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (&raw mut (*this).Pitch).write(0_i32);
        (*this).Offset = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).XAdd = 0;
        (*this).Pitch = 0;
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Buffer_To_Page_0(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut Buffer: *mut ::libc::c_void,
    view: *mut GraphicViewPortClass,
) -> i32 {
    let mut return_code: i32 = 0;
    if ((unsafe { GraphicViewPortClass::Lock(&raw mut (*view)) }) != 0) {
        return_code =
            (unsafe { Buffer_To_Page_1(x, y, w, h, Buffer, ((view) as *mut ::libc::c_void)) });
    }
    (unsafe { GraphicViewPortClass::Unlock(&raw mut (*view)) });
    return (return_code);
}
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
pub unsafe fn Add_Long_To_Pointer_2(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub static mut LockCalls_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnlockCalls_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCalls_3)).postfix_inc();
        return (1);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCalls_4)).postfix_inc();
        return (1);
    }
}
pub static mut BufferToPageCalls_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Buffer_To_Page_1(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut Buffer: *mut ::libc::c_void,
    mut view: *mut ::libc::c_void,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferToPageCalls_5)).postfix_inc();
    let mut v: *mut GraphicViewPortClass = (view as *mut GraphicViewPortClass);
    let mut dest: *mut libc::c_char =
        ((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*v)) }) as *mut libc::c_char);
    let mut stride: i32 = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*v)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*v)) }))
        + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*v)) }));
    let mut src: *mut libc::c_char = (Buffer as *mut libc::c_char);
    {
        let mut row: i32 = 0;
        'loop_: while ((row) < (h)) {
            'for_body: {
                {
                    let mut __tmp_0 = {
                        (dest
                            .offset((((y) + (row)) * (stride)) as isize)
                            .offset((x) as isize) as *mut ::libc::c_void)
                    };
                    let mut __tmp_1 =
                        { (src.offset(((row) * (w)) as isize) as *const ::libc::c_void) };
                    let mut __tmp_2 = { (w as usize) };
                    if __tmp_2 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                    }
                    __tmp_0
                };
            }
            row.postfix_inc();
        }
    }
    return (0);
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
)]
pub struct VFile {
    pub name: [libc::c_char; 64],
    pub data: *mut u8,
    pub length: i32,
    pub pos: i32,
    pub is_open: i32,
}
impl Default for VFile {
    fn default() -> Self {
        unsafe {
            VFile {
                name: [(0 as libc::c_char); 64],
                data: std::ptr::null_mut(),
                length: 0_i32,
                pos: 0_i32,
                is_open: 0_i32,
            }
        }
    }
}
pub static mut Files_6: std::cell::LazyCell<[VFile; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<VFile>::default(); 8] });
pub static mut RamFreeValue_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (28)) });
pub static mut FramePixels_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AllocCalls_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FreeCalls_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAllocSizeValue_11: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut OpenCalls_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CloseCalls_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LCWCalls_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut XorCalls_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut XorPageCalls_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastXorCopyValue_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Open_File_18(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                    .data)
                    .is_null())
                    && ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                            .name
                            .as_mut_ptr())
                        .cast_const(),
                        file_name,
                    )) == (0)))
                    && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                        .is_open
                        != 0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize].pos = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                        .is_open = 1;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_12)).postfix_inc();
                    return ((i) + (1));
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn Close_File_19(mut handle: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_13)).postfix_inc();
    if ((handle) >= (1)) && ((handle) <= (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[((handle) - (1)) as usize]
            .is_open = 0;
    }
}
pub unsafe fn Read_File_20(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (1)) || ((handle) > (8)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))
            [((handle) - (1)) as usize]
            .data)
            .is_null()))
    {
        return (0);
    }
    let mut f: *mut VFile = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))
        [((handle) - (1)) as usize] as *mut VFile);
    let mut avail: i32 = (((*f).length) - ((*f).pos));
    if ((avail) <= (0)) {
        return (0);
    }
    let mut n: i32 = if ((bytes as i32) < (avail)) {
        (bytes as i32)
    } else {
        avail
    };
    if ((n) > (0)) {
        {
            let mut __tmp_3 = { ((*f).data.offset(((*f).pos) as isize) as *const ::libc::c_void) };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
            }
            buf
        };
        (*f).pos += n;
    }
    return (n);
}
pub unsafe fn Seek_File_21(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (1)) || ((handle) > (8)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))
            [((handle) - (1)) as usize]
            .data)
            .is_null()))
    {
        return ((0) as u32);
    }
    let mut f: *mut VFile = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))
        [((handle) - (1)) as usize] as *mut VFile);
    if ((starting) == (::libc::SEEK_SET)) {
        (*f).pos = offset;
    } else if ((starting) == (::libc::SEEK_CUR)) {
        (*f).pos += offset;
    } else if ((starting) == (::libc::SEEK_END)) {
        (*f).pos = (((*f).length) + (offset));
    }
    if (((*f).pos) < (0)) {
        (*f).pos = 0;
    }
    return ((*f).pos as u32);
}
pub unsafe fn Alloc_22(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSizeValue_11)) = bytes_to_alloc;
    let mut p: *mut ::libc::c_void = libcc2rs::malloc_unsafe(
        (if (bytes_to_alloc != 0) {
            bytes_to_alloc
        } else {
            1_u32
        } as usize),
    );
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
pub unsafe fn Free_23(mut pointer: *const ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_10)).postfix_inc();
    libcc2rs::free_unsafe((pointer as *mut ::libc::c_void));
}
pub unsafe fn Ram_Free_24(mut flag: MemoryFlagType) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RamFreeValue_7));
}
pub unsafe fn Mem_Copy_25(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut bytes_to_copy: u32,
) {
    let mut d: *mut u8 = (dest as *mut u8);
    let mut s: *const u8 = (source as *const u8);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (bytes_to_copy)) {
            'for_body: {
                (*d.offset((i) as isize)) = (*s.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn LCW_Uncompress_26(
    mut source: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut length: u32,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_14)).postfix_inc();
    let mut d: *mut u8 = (dest as *mut u8);
    let mut s: *const u8 = (source as *const u8);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (length)) {
            'for_body: {
                (*d.offset((i) as isize)) = (*s.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    return (length);
}
pub unsafe fn Apply_XOR_Delta_27(
    mut source_ptr: *mut libc::c_char,
    mut delta_ptr: *mut libc::c_char,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut XorCalls_15)).postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8))) {
            'for_body: {
                (*source_ptr.offset((i) as isize)) = (((*source_ptr.offset((i) as isize)) as i32)
                    ^ ((*delta_ptr.offset((i) as isize)) as i32))
                    as libc::c_char;
            }
            i.postfix_inc();
        }
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8)) as u32);
}
pub unsafe fn Apply_XOR_Delta_To_Page_Or_Viewport_28(
    mut target: *mut ::libc::c_void,
    mut delta: *mut ::libc::c_void,
    mut width: i32,
    mut nextrow: i32,
    mut copy: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut XorPageCalls_16)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastXorCopyValue_17)) = copy;
    let mut t: *mut u8 = (target as *mut u8);
    let mut d: *mut u8 = (delta as *mut u8);
    if (copy != 0) {
        {
            let mut __tmp_5 = { (t as *mut ::libc::c_void) };
            let mut __tmp_6 = { (d as *const ::libc::c_void) };
            let mut __tmp_7 =
                { ((*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8)) as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8))) {
                'for_body: {
                    (*t.offset((i) as isize)) = (((*t.offset((i) as isize)) as i32)
                        ^ ((*d.offset((i) as isize)) as i32))
                        as u8;
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_WSA_W32_TD_Reset_29() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                libcc2rs::free_unsafe(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize].data
                        as *mut ::libc::c_void),
                );
                {
                    let mut __tmp_8 = {
                        ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))
                            [(i) as usize] as *mut VFile)
                            as *mut ::libc::c_void)
                    };
                    let byte_0 = __tmp_8 as *mut u8;
                    for offset in 0..::std::mem::size_of::<VFile>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_8
                };
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RamFreeValue_7)) = ((1) << (28));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSizeValue_11)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_14)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut XorCalls_15)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut XorPageCalls_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastXorCopyValue_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferToPageCalls_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCalls_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCalls_4)) = 0;
}
pub unsafe fn CNC_WSA_W32_TD_SetFile_30(
    mut name: *const libc::c_char,
    mut data: *const ::libc::c_void,
    mut length: i32,
) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                    .data)
                    .is_null())
                {
                    (unsafe {
                        let ___dest: *mut libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                                .name
                                .as_mut_ptr();
                        let ___n: usize = (::std::mem::size_of::<[libc::c_char; 64]>() as usize)
                            .wrapping_sub(1_usize);
                        strncpy_31(___dest, name, ___n)
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize].data =
                        ((libcc2rs::malloc_unsafe(
                            (if (length != 0) { length } else { 1 } as usize),
                        )) as *mut u8);
                    {
                        let mut __tmp_9 = {
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                                .data as *mut ::libc::c_void)
                        };
                        let mut __tmp_10 = { (length as usize) };
                        if __tmp_10 != 0 {
                            ::std::ptr::copy_nonoverlapping(data, __tmp_9, __tmp_10)
                        }
                        __tmp_9
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                        .length = length;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize].pos = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]
                        .is_open = 0;
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_WSA_W32_TD_SetRamFree_32(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RamFreeValue_7)) = value;
}
pub unsafe fn CNC_WSA_W32_TD_SetFramePixels_33(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FramePixels_8)) = value;
}
pub unsafe fn CNC_WSA_W32_TD_AllocCount_34() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9));
}
pub unsafe fn CNC_WSA_W32_TD_FreeCount_35() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_10));
}
pub unsafe fn CNC_WSA_W32_TD_LastAllocSize_36() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSizeValue_11));
}
pub unsafe fn CNC_WSA_W32_TD_OpenCount_37() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_12));
}
pub unsafe fn CNC_WSA_W32_TD_CloseCount_38() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_13));
}
pub unsafe fn CNC_WSA_W32_TD_LCWCount_39() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LCWCalls_14));
}
pub unsafe fn CNC_WSA_W32_TD_XorCount_40() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut XorCalls_15));
}
pub unsafe fn CNC_WSA_W32_TD_XorPageCount_41() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut XorPageCalls_16));
}
pub unsafe fn CNC_WSA_W32_TD_LastXorCopy_42() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastXorCopyValue_17));
}
pub unsafe fn CNC_WSA_W32_TD_BufferToPageCount_43() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BufferToPageCalls_5));
}
pub unsafe fn CNC_WSA_W32_TD_LockCount_44() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCalls_3));
}
pub unsafe fn CNC_WSA_W32_TD_UnlockCount_45() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCalls_4));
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
pub unsafe fn ABS_46(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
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
pub struct SysAnimHeaderType {
    pub current_frame: u16,
    pub total_frames: u16,
    pub pixel_x: u16,
    pub pixel_y: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
    pub largest_frame_size: u16,
    pub delta_buffer: *mut libc::c_char,
    pub file_buffer: *mut libc::c_char,
    pub file_name: [libc::c_char; 13],
    pub flags: i16,
    pub file_handle: i16,
    pub anim_mem_size: u32,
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
pub struct WSA_FileHeaderType {
    pub total_frames: u16,
    pub pixel_x: u16,
    pub pixel_y: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
    pub frame0_offset: u32,
    pub frame0_end: u32,
}
pub unsafe fn Open_Animation_47(
    mut file_name: *const libc::c_char,
    mut user_buffer: *mut libc::c_char,
    mut user_buffer_size: i32,
    mut user_flags: WSAOpenType,
    mut palette: *mut u8,
) -> *mut ::libc::c_void {
    let mut fh: i32 = 0_i32;
    let mut anim_flags: i32 = 0_i32;
    let mut palette_adjust: i32 = 0_i32;
    let mut offsets_size: u32 = 0_u32;
    let mut frame0_size: u32 = 0_u32;
    let mut target_buffer_size: i32 = 0_i32;
    let mut delta_buffer_size: i32 = 0_i32;
    let mut file_buffer_size: i32 = 0_i32;
    let mut max_buffer_size: i32 = 0_i32;
    let mut min_buffer_size: i32 = 0_i32;
    let mut sys_anim_header_buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut target_buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut delta_buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut delta_back: *mut libc::c_char = std::ptr::null_mut();
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    let mut file_header: WSA_FileHeaderType = <WSA_FileHeaderType>::default();
    anim_flags = 0;
    fh = (unsafe { Open_File_18(file_name, 1) });
    (unsafe {
        Read_File_20(
            fh,
            (((&mut file_header as *mut WSA_FileHeaderType) as *mut libc::c_char)
                as *mut ::libc::c_void),
            (::std::mem::size_of::<WSA_FileHeaderType>() as u32),
        )
    });
    if (((file_header.flags as i32) & (1)) != 0) {
        anim_flags |= 256;
        palette_adjust = 768;
        if !((palette).is_null()) {
            (unsafe {
                Seek_File_21(
                    fh,
                    (((::std::mem::size_of::<u32>() as usize)
                        .wrapping_mul(((file_header.total_frames) as usize)))
                        as i32),
                    ::libc::SEEK_CUR,
                )
            });
            (unsafe { Read_File_20(fh, (palette as *mut ::libc::c_void), 768_u32) });
        }
    } else {
        palette_adjust = 0;
    }
    if (((file_header.flags as i32) & (2)) != 0) {
        anim_flags |= 512;
    }
    file_buffer_size = ((unsafe { Seek_File_21(fh, 0_i32, ::libc::SEEK_END) }) as i32);
    if (file_header.frame0_offset != 0) {
        let mut tlong: i32 = 0_i32;
        tlong = (((file_header.frame0_end).wrapping_sub(file_header.frame0_offset)) as i32);
        frame0_size = ((tlong as u16) as u32);
    } else {
        anim_flags |= 64;
        frame0_size = 0_u32;
    }
    file_buffer_size = ((file_buffer_size as usize).wrapping_sub(
        (((palette_adjust as u32).wrapping_add(frame0_size)) as usize).wrapping_add(
            (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
            )) as usize),
        ),
    )) as i32;
    if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_DIRECT as i32)) != 0) {
        target_buffer_size = 0_i32;
    } else {
        anim_flags |= 16;
        target_buffer_size = (((file_header.pixel_width as u32)
            .wrapping_mul((file_header.pixel_height as u32))) as i32);
    }
    delta_buffer_size = ((((file_header.largest_frame_size as u32) as usize).wrapping_add(
        (((::std::mem::size_of::<i16>() as usize)
            .wrapping_add((::std::mem::size_of::<u32>() as usize))) as usize),
    )) as i32);
    min_buffer_size = ((target_buffer_size) + (delta_buffer_size));
    max_buffer_size = ((min_buffer_size) + (file_buffer_size));
    if (!(user_buffer).is_null()) && ((user_buffer_size) < (min_buffer_size)) {
        (unsafe { Close_File_19(fh) });
        return std::ptr::null_mut();
    }
    if (user_buffer).is_null() {
        if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_FROM_DISK as i32)) != 0) {
            user_buffer_size = min_buffer_size;
        } else if !(user_buffer_size != 0) {
            user_buffer_size = max_buffer_size;
        } else if ((user_buffer_size) < (max_buffer_size)) {
            user_buffer_size = min_buffer_size;
        } else {
            user_buffer_size = max_buffer_size;
        }
        if ((user_buffer_size) > (unsafe { Ram_Free_24(MemoryFlagType_MEM_NORMAL) })) {
            if ((min_buffer_size) > (unsafe { Ram_Free_24(MemoryFlagType_MEM_NORMAL) })) {
                (unsafe { Close_File_19(fh) });
                return std::ptr::null_mut();
            }
            user_buffer_size = min_buffer_size;
        }
        user_buffer = ((unsafe { Alloc_22((user_buffer_size as u32), MemoryFlagType_MEM_CLEAR) })
            as *mut libc::c_char);
        anim_flags |= 2;
    } else {
        if (((user_flags as i32) & (WSAOpenType_WSA_OPEN_FROM_DISK as i32)) != 0)
            || ((user_buffer_size) < (max_buffer_size))
        {
            user_buffer_size = min_buffer_size;
        } else {
            user_buffer_size = max_buffer_size;
        }
        anim_flags |= 1;
    }
    sys_anim_header_buffer = user_buffer;
    target_buffer = ((unsafe {
        Add_Long_To_Pointer_2(
            (sys_anim_header_buffer as *const ::libc::c_void),
            (::std::mem::size_of::<SysAnimHeaderType>() as i32),
        )
    }) as *mut libc::c_char);
    delta_buffer = ((unsafe {
        Add_Long_To_Pointer_2((target_buffer as *const ::libc::c_void), target_buffer_size)
    }) as *mut libc::c_char);
    if (target_buffer_size != 0) {
        {
            let mut __tmp_0 = { (target_buffer as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((target_buffer_size as u16) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
    sys_header = (sys_anim_header_buffer as *mut SysAnimHeaderType);
    (*sys_header).current_frame = {
        (*sys_header).total_frames = file_header.total_frames;
        (*sys_header).total_frames
    };
    (*sys_header).pixel_x = file_header.pixel_x;
    (*sys_header).pixel_y = file_header.pixel_y;
    (*sys_header).pixel_width = file_header.pixel_width;
    (*sys_header).pixel_height = file_header.pixel_height;
    (*sys_header).anim_mem_size = (user_buffer_size as u32);
    (*sys_header).delta_buffer = delta_buffer;
    (*sys_header).largest_frame_size = (((delta_buffer_size as usize)
        .wrapping_sub((::std::mem::size_of::<SysAnimHeaderType>() as usize)))
        as u16);
    (unsafe { strcpy_48((*sys_header).file_name.as_mut_ptr(), file_name) });
    offsets_size = ((((file_header.total_frames as i32) + (2)) << (2)) as u32);
    if ((user_buffer_size) == (max_buffer_size)) {
        (*sys_header).file_buffer = ((unsafe {
            Add_Long_To_Pointer_2(
                (delta_buffer as *const ::libc::c_void),
                ((*sys_header).largest_frame_size as i32),
            )
        }) as *mut libc::c_char);
        (unsafe {
            Seek_File_21(
                fh,
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as i32),
                ::libc::SEEK_SET,
            )
        });
        (unsafe {
            Read_File_20(
                fh,
                ((*sys_header).file_buffer as *mut ::libc::c_void),
                offsets_size,
            )
        });
        (unsafe {
            Seek_File_21(
                fh,
                (((frame0_size).wrapping_add((palette_adjust as u32))) as i32),
                ::libc::SEEK_CUR,
            )
        });
        (unsafe {
            let _buf: *mut ::libc::c_void =
                ((*sys_header).file_buffer.offset((offsets_size) as isize) as *mut ::libc::c_void);
            let _bytes: u32 = (file_buffer_size as u32).wrapping_sub(offsets_size);
            Read_File_20(fh, _buf, _bytes)
        });
        if ((unsafe {
            let _file_buffer: *mut libc::c_char = (*sys_header).file_buffer;
            let _frame: i32 = (((*sys_header).total_frames as i32) + (1));
            Get_Resident_Frame_Offset_49(_file_buffer, _frame)
        }) != 0)
        {
            anim_flags |= 8;
        } else {
            anim_flags |= ((32) | (8));
        }
    } else {
        if ((unsafe {
            Get_File_Frame_Offset_50(
                fh,
                (((*sys_header).total_frames as i32) + (1)),
                palette_adjust,
            )
        }) != 0)
        {
            anim_flags |= 4;
        } else {
            anim_flags |= ((32) | (4));
        }
        (*sys_header).file_buffer = std::ptr::null_mut();
    }
    delta_back = ((unsafe {
        Add_Long_To_Pointer_2(
            (delta_buffer as *const ::libc::c_void),
            ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame0_size)) as i32),
        )
    }) as *mut libc::c_char);
    (unsafe {
        Seek_File_21(
            fh,
            ((((((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
            )) as usize)
                .wrapping_add((offsets_size as usize)))
            .wrapping_add((palette_adjust as usize))) as i32),
            ::libc::SEEK_SET,
        )
    });
    (unsafe { Read_File_20(fh, (delta_back as *mut ::libc::c_void), frame0_size) });
    if (((anim_flags) & (8)) != 0) {
        (*sys_header).file_handle = (-1_i32 as i16);
        (unsafe { Close_File_19(fh) });
    } else {
        (*sys_header).file_handle = (fh as i16);
    }
    (unsafe {
        LCW_Uncompress_26(
            (delta_back as *mut ::libc::c_void),
            (delta_buffer as *mut ::libc::c_void),
            ((*sys_header).largest_frame_size as u32),
        )
    });
    (*sys_header).flags = (anim_flags as i16);
    return ((user_buffer) as *mut ::libc::c_void);
}
pub unsafe fn Close_Animation_51(mut handle: *mut ::libc::c_void) {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    sys_header = (handle as *mut SysAnimHeaderType);
    if ((((*sys_header).flags as i32) & (4)) != 0) {
        (unsafe { Close_File_19(((*sys_header).file_handle as i32)) });
    }
    if (!(handle).is_null()) && ((((*sys_header).flags as i32) & (2)) != 0) {
        (unsafe { Free_23((handle).cast_const()) });
    }
}
pub unsafe fn Animate_Frame_52(
    mut handle: *mut ::libc::c_void,
    view: *mut GraphicViewPortClass,
    mut frame_number: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut flags_and_prio: WSAType,
    mut magic_cols: *mut ::libc::c_void,
    mut magic: *mut ::libc::c_void,
) -> i32 {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    let mut curr_frame: i32 = 0_i32;
    let mut total_frames: i32 = 0_i32;
    let mut distance: i32 = 0_i32;
    let mut search_dir: i32 = 0_i32;
    let mut search_frames: i32 = 0_i32;
    let mut loop_: i32 = 0_i32;
    let mut frame_buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut direct_to_dest: i32 = 0_i32;
    let mut dest_width: i32 = 0_i32;
    sys_header = (handle as *mut SysAnimHeaderType);
    total_frames = ((*sys_header).total_frames as i32);
    if (!(!(handle).is_null())) || ((total_frames) <= (frame_number)) {
        return 0;
    }
    if ((unsafe { GraphicViewPortClass::Lock(&raw mut (*view)) }) != (1)) {
        return (0);
    }
    dest_width = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*view)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*view)) }))
        + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*view)) }));
    x_pixel += (((*sys_header).pixel_x as i16) as i32);
    y_pixel += (((*sys_header).pixel_y as i16) as i32);
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        frame_buffer = ((unsafe {
            Add_Long_To_Pointer_2(
                (sys_header as *const ::libc::c_void),
                (::std::mem::size_of::<SysAnimHeaderType>() as i32),
            )
        }) as *mut libc::c_char);
        direct_to_dest = 0;
    } else {
        frame_buffer =
            ((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*view)) }) as *mut libc::c_char);
        frame_buffer =
            (frame_buffer).wrapping_add((((y_pixel) * (dest_width)) + (x_pixel)) as usize);
        direct_to_dest = 1;
    }
    if (((*sys_header).current_frame as i32) == (total_frames)) {
        if !((((*sys_header).flags as i32) & (64)) != 0) {
            if (direct_to_dest != 0) {
                (unsafe {
                    let _delta: *mut ::libc::c_void =
                        ((*sys_header).delta_buffer as *mut ::libc::c_void);
                    let _width: i32 = ((*sys_header).pixel_width as i32);
                    let _copy: i32 = if ((((*sys_header).flags as i32) & (512)) != 0) {
                        0
                    } else {
                        1
                    };
                    Apply_XOR_Delta_To_Page_Or_Viewport_28(
                        (frame_buffer as *mut ::libc::c_void),
                        _delta,
                        _width,
                        dest_width,
                        _copy,
                    )
                });
            } else {
                (unsafe { Apply_XOR_Delta_27(frame_buffer, (*sys_header).delta_buffer) });
            }
        }
        (*sys_header).current_frame = 0_u16;
    }
    curr_frame = ((*sys_header).current_frame as i32);
    distance = (unsafe { ABS_46(((curr_frame) - (frame_number))) });
    search_dir = 1;
    if ((frame_number) > (curr_frame)) {
        search_frames = (((total_frames) - (frame_number)) + (curr_frame));
        if ((search_frames) < (distance)) && (!((((*sys_header).flags as i32) & (32)) != 0)) {
            search_dir = -1_i32;
        } else {
            search_frames = distance;
        }
    } else {
        search_frames = (((total_frames) - (curr_frame)) + (frame_number));
        if ((search_frames) >= (distance)) || ((((*sys_header).flags as i32) & (32)) != 0) {
            search_dir = -1_i32;
            search_frames = distance;
        }
    }
    if ((search_dir) > (0)) {
        loop_ = 0;
        'loop_: while ((loop_) < (search_frames)) {
            'for_body: {
                curr_frame += search_dir;
                (unsafe { Apply_Delta_53(sys_header, curr_frame, frame_buffer, dest_width) });
                if ((curr_frame) == (total_frames)) {
                    curr_frame = 0;
                }
            }
            loop_.postfix_inc();
        }
    } else {
        loop_ = 0;
        'loop_: while ((loop_) < (search_frames)) {
            'for_body: {
                if ((curr_frame) == (0)) {
                    curr_frame = total_frames;
                }
                (unsafe { Apply_Delta_53(sys_header, curr_frame, frame_buffer, dest_width) });
                curr_frame += search_dir;
            }
            loop_.postfix_inc();
        }
    }
    (*sys_header).current_frame = ((frame_number as i16) as u16);
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        (unsafe {
            let _w: i32 = ((*sys_header).pixel_width as i32);
            let _h: i32 = ((*sys_header).pixel_height as i32);
            Buffer_To_Page_0(
                x_pixel,
                y_pixel,
                _w,
                _h,
                (frame_buffer as *mut ::libc::c_void),
                view,
            )
        });
    }
    (unsafe { GraphicViewPortClass::Unlock(&raw mut (*view)) });
    return 1;
}
pub unsafe fn Get_Animation_Frame_Count_54(mut handle: *mut ::libc::c_void) -> i32 {
    let mut sys_header: *mut SysAnimHeaderType = std::ptr::null_mut();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType);
    return (((*sys_header).total_frames as i16) as i32);
}
pub unsafe fn Get_Animation_X_55(mut handle: *const ::libc::c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_x) as i32);
}
pub unsafe fn Get_Animation_Y_56(mut handle: *const ::libc::c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_y) as i32);
}
pub unsafe fn Get_Animation_Width_57(mut handle: *const ::libc::c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_width) as i32);
}
pub unsafe fn Get_Animation_Height_58(mut handle: *const ::libc::c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).pixel_height) as i32);
}
pub unsafe fn Get_Animation_Palette_59(mut handle: *const ::libc::c_void) -> i32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return (((*sys_header).flags as i32) & (256));
}
pub unsafe fn Get_Animation_Size_60(mut handle: *const ::libc::c_void) -> u32 {
    let mut sys_header: *const SysAnimHeaderType = std::ptr::null();
    if !(!(handle).is_null()) {
        return 0_u32;
    }
    sys_header = (handle as *mut SysAnimHeaderType).cast_const();
    return ((*sys_header).anim_mem_size);
}
pub unsafe fn Get_Resident_Frame_Offset_49(
    mut file_buffer: *mut libc::c_char,
    mut frame: i32,
) -> u32 {
    let mut frame0_size: u32 = 0_u32;
    let mut lptr: *mut u32 = std::ptr::null_mut();
    lptr = (file_buffer as *mut u32);
    if ((*lptr) != 0) {
        frame0_size = (*lptr.offset((1) as isize)).wrapping_sub((*lptr));
    } else {
        frame0_size = 0_u32;
    }
    lptr = (lptr).wrapping_add(frame as usize);
    if ((*lptr) != 0) {
        return ((((*lptr) as usize).wrapping_sub(
            ((frame0_size as usize).wrapping_add(
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as usize),
            )),
        )) as u32);
    } else {
        return ((0_i64) as u32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Get_File_Frame_Offset_50(
    mut file_handle: i32,
    mut frame: i32,
    mut palette_adjust: i32,
) -> u32 {
    let mut offset: u32 = 0_u32;
    (unsafe {
        Seek_File_21(
            file_handle,
            (((((frame) << (2)) as usize).wrapping_add(
                (((::std::mem::size_of::<WSA_FileHeaderType>() as usize).wrapping_sub(
                    (((2_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as usize),
                )) as usize),
            )) as i32),
            ::libc::SEEK_SET,
        )
    });
    if (((unsafe {
        Read_File_20(
            file_handle,
            (((&mut offset as *mut u32) as *mut libc::c_char) as *mut ::libc::c_void),
            (::std::mem::size_of::<u32>() as u32),
        )
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        offset = 0_u32;
    }
    offset = (offset).wrapping_add((palette_adjust as u32));
    return (offset);
}
pub unsafe fn Apply_Delta_53(
    mut sys_header: *mut SysAnimHeaderType,
    mut curr_frame: i32,
    mut dest_ptr: *mut libc::c_char,
    mut dest_w: i32,
) -> i32 {
    let mut data_ptr: *mut libc::c_char = std::ptr::null_mut();
    let mut delta_back: *mut libc::c_char = std::ptr::null_mut();
    let mut file_handle: i32 = 0_i32;
    let mut palette_adjust: i32 = 0_i32;
    let mut frame_data_size: u32 = 0_u32;
    let mut frame_offset: u32 = 0_u32;
    palette_adjust = (if ((((*sys_header).flags as i32) & (256)) != 0) {
        768
    } else {
        0
    });
    delta_back = (*sys_header).delta_buffer;
    if ((((*sys_header).flags as i32) & (8)) != 0) {
        frame_offset =
            (unsafe { Get_Resident_Frame_Offset_49((*sys_header).file_buffer, curr_frame) });
        frame_data_size = (unsafe {
            Get_Resident_Frame_Offset_49((*sys_header).file_buffer, ((curr_frame) + (1)))
        })
        .wrapping_sub(frame_offset);
        data_ptr = ((unsafe {
            Add_Long_To_Pointer_2(
                ((*sys_header).file_buffer as *const ::libc::c_void),
                (frame_offset as i32),
            )
        }) as *mut libc::c_char);
        delta_back = ((unsafe {
            Add_Long_To_Pointer_2(
                (delta_back as *const ::libc::c_void),
                ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame_data_size)) as i32),
            )
        }) as *mut libc::c_char);
        (unsafe {
            Mem_Copy_25(
                (data_ptr as *const ::libc::c_void),
                (delta_back as *mut ::libc::c_void),
                frame_data_size,
            )
        });
    } else if ((((*sys_header).flags as i32) & (4)) != 0) {
        file_handle = ((*sys_header).file_handle as i32);
        (unsafe { Seek_File_21(file_handle, 0_i32, ::libc::SEEK_SET) });
        frame_offset =
            (unsafe { Get_File_Frame_Offset_50(file_handle, curr_frame, palette_adjust) });
        frame_data_size = (unsafe {
            Get_File_Frame_Offset_50(file_handle, ((curr_frame) + (1)), palette_adjust)
        })
        .wrapping_sub(frame_offset);
        if (!(frame_offset != 0)) || (!(frame_data_size != 0)) {
            return (0);
        }
        (unsafe { Seek_File_21(file_handle, (frame_offset as i32), ::libc::SEEK_SET) });
        delta_back = ((unsafe {
            Add_Long_To_Pointer_2(
                (delta_back as *const ::libc::c_void),
                ((((*sys_header).largest_frame_size as u32).wrapping_sub(frame_data_size)) as i32),
            )
        }) as *mut libc::c_char);
        if (((unsafe {
            Read_File_20(
                file_handle,
                (delta_back as *mut ::libc::c_void),
                frame_data_size,
            )
        }) as u32)
            != (frame_data_size))
        {
            return (0);
        }
    }
    (unsafe {
        let _dest: *mut ::libc::c_void = ((*sys_header).delta_buffer as *mut ::libc::c_void);
        let _length: u32 = ((*sys_header).largest_frame_size as u32);
        LCW_Uncompress_26((delta_back as *mut ::libc::c_void), _dest, _length)
    });
    if ((((*sys_header).flags as i32) & (16)) != 0) {
        (unsafe { Apply_XOR_Delta_27(dest_ptr, (*sys_header).delta_buffer) });
    } else {
        (unsafe {
            let _delta: *mut ::libc::c_void = ((*sys_header).delta_buffer as *mut ::libc::c_void);
            let _width: i32 = ((*sys_header).pixel_width as i32);
            Apply_XOR_Delta_To_Page_Or_Viewport_28(
                (dest_ptr as *mut ::libc::c_void),
                _delta,
                _width,
                dest_w,
                0,
            )
        });
    }
    return (1);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const LockCalls_3);
    std::cell::LazyCell::force(&*&raw const UnlockCalls_4);
    std::cell::LazyCell::force(&*&raw const BufferToPageCalls_5);
    std::cell::LazyCell::force(&*&raw const Files_6);
    std::cell::LazyCell::force(&*&raw const RamFreeValue_7);
    std::cell::LazyCell::force(&*&raw const FramePixels_8);
    std::cell::LazyCell::force(&*&raw const AllocCalls_9);
    std::cell::LazyCell::force(&*&raw const FreeCalls_10);
    std::cell::LazyCell::force(&*&raw const LastAllocSizeValue_11);
    std::cell::LazyCell::force(&*&raw const OpenCalls_12);
    std::cell::LazyCell::force(&*&raw const CloseCalls_13);
    std::cell::LazyCell::force(&*&raw const LCWCalls_14);
    std::cell::LazyCell::force(&*&raw const XorCalls_15);
    std::cell::LazyCell::force(&*&raw const XorPageCalls_16);
    std::cell::LazyCell::force(&*&raw const LastXorCopyValue_17);
}
