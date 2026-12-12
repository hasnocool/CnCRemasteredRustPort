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
pub unsafe fn MIN_0(mut a: u32, mut b: u32) -> u32 {
    return if ((b) < (a)) { b } else { a };
}
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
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
pub struct IControl_Type {
    pub Width: i16,
    pub Height: i16,
    pub Count: i16,
    pub Allocated: i16,
    pub MapWidth: i16,
    pub MapHeight: i16,
    pub Size: i32,
    pub Icons: i32,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub ColorMap: i32,
    pub Map: i32,
}
pub unsafe fn Add_Long_To_Pointer_1(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub static mut Files_2: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut OpenCalls_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Reverse_Long_4(mut number: i32) -> i32 {
    let mut n: u32 = (number as u32);
    let mut r: u32 = (((((((n as u64) & (255_u64)) << (24)) | (((n as u64) & (65280_u64)) << (8)))
        | (((n as u64) & (16711680_u64)) >> (8)))
        | (((n as u64) & (4278190080_u64)) >> (24))) as u32);
    return (r as i32);
}
pub unsafe fn Open_File_5(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_3)).postfix_inc();
    if ((mode) == (2)) {
        f = libc::fopen(file_name, c"r+b".as_ptr());
        if !(!(f).is_null()) {
            f = libc::fopen(file_name, c"w+b".as_ptr());
        }
    } else {
        f = libc::fopen(file_name, c"rb".as_ptr());
    }
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(i) as usize] = f;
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
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize])
            .is_null())
    {
        libc::fclose((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File_7(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fread_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Write_File_8(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fwrite_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Seek_File_9(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize],
        (offset as i64) as ::libc::c_long,
        starting,
    );
    return ((libc::ftell(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(handle) as usize],
    ) as i64) as u32);
}
pub unsafe fn Alloc_10(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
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
pub unsafe fn Free_11(mut pointer: *const ::libc::c_void) {
    libcc2rs::free_unsafe((pointer as *mut ::libc::c_void));
}
pub unsafe fn Open_Iff_File_12(mut filename: *const libc::c_char) -> i32 {
    let mut fh: i32 = 0_i32;
    let mut type_: i32 = 0;
    fh = (unsafe { Open_File_5(filename, 1) });
    (unsafe { Read_File_7(fh, ((&mut type_ as *mut i32) as *mut ::libc::c_void), 4_u32) });
    if ((type_)
        == (((((('M' as libc::c_char) as i32) << (24))
            | ((('R' as libc::c_char) as i32) << (16)))
            | ((('O' as libc::c_char) as i32) << (8)))
            | (('F' as libc::c_char) as i32)))
    {
        (unsafe { Seek_File_9(fh, 4_i32, ::libc::SEEK_CUR) });
    } else {
        (unsafe { Close_File_6(fh) });
        fh = -1_i32;
    }
    return (fh);
}
pub unsafe fn Close_Iff_File_13(mut fh: i32) {
    if ((fh) != (-1_i32)) {
        (unsafe { Close_File_6(fh) });
    }
}
pub unsafe fn Get_Iff_Chunk_Size_14(mut fh: i32, mut id: i32) -> u32 {
    let mut form: i32 = 0;
    let mut chunksize: i32 = 0;
    let mut first_iteration: libc::c_char = (1 as libc::c_char);
    'loop_: while true {
        if (((unsafe { Read_File_7(fh, ((&mut form as *mut i32) as *mut ::libc::c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File_7(
                fh,
                (((&mut chunksize as *mut i32) as *mut libc::c_char) as *mut ::libc::c_void),
                4_u32,
            )
        }) as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = (unsafe { Reverse_Long_4(chunksize) });
        if ((id) == (form)) {
            (unsafe { Seek_File_9(fh, (-8_i64 as i32), ::libc::SEEK_CUR) });
            return (chunksize as u32);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_9(fh, 12_i32, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize = (((((chunksize) + (1)) as i64) & (4294967294_i64)) as i32);
                (unsafe { Seek_File_9(fh, chunksize, ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn Read_Iff_Chunk_15(
    mut fh: i32,
    mut id: i32,
    mut buffer: *mut ::libc::c_void,
    mut maxsize: u32,
) -> u32 {
    let mut form: i32 = 0;
    let mut chunksize: u32 = 0_u32;
    let mut first_iteration: libc::c_char = (1 as libc::c_char);
    'loop_: while true {
        if (((unsafe { Read_File_7(fh, ((&mut form as *mut i32) as *mut ::libc::c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File_7(
                fh,
                (((&mut chunksize as *mut u32) as *mut libc::c_char) as *mut ::libc::c_void),
                4_u32,
            )
        }) as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = ((unsafe { Reverse_Long_4((chunksize as i32)) }) as u32);
        if ((id) == (form)) {
            maxsize = (unsafe { MIN_0(maxsize, chunksize) });
            (unsafe { Read_File_7(fh, buffer, maxsize) });
            chunksize = (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
            if ((maxsize) < (chunksize)) {
                (unsafe {
                    Seek_File_9(
                        fh,
                        (((chunksize).wrapping_sub(maxsize)) as i32),
                        ::libc::SEEK_CUR,
                    )
                });
            }
            return (maxsize);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_9(fh, 12_i32, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize =
                    (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
                (unsafe { Seek_File_9(fh, (chunksize as i32), ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn CNC_ICONSET_W32_Reset_16() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(i) as usize]).is_null()
            {
                libc::fclose(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(i) as usize],
                );
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_2))[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_3)) = 0;
}
pub unsafe fn CNC_ICONSET_W32_OpenCalls_17() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_3));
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
pub static mut Misc_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Load_Icon_Set_19(
    mut filename: *const libc::c_char,
    mut iconsetptr: *mut ::libc::c_void,
    mut buffsize: i32,
) -> *mut ::libc::c_void {
    let mut fh: i32 = 0_i32;
    let mut bytespericon: i32 = 0_i32;
    let mut icons: u32 = 0_u32;
    let mut size: u32 = 0_u32;
    let mut transsize: u32 = 0_u32;
    let mut transptr: *mut ::libc::c_void = std::ptr::null_mut();
    let mut mapsize: u32 = 0_u32;
    let mut mapptr: *mut ::libc::c_void = std::ptr::null_mut();
    let mut returnptr: *mut ::libc::c_void = std::ptr::null_mut();
    let mut allocated: i32 = 0;
    let mut idata: *mut IControl_Type = std::ptr::null_mut();
    let mut id: i32 = 0_i32;
    let mut sinf: anon_20 = <anon_20>::default();
    fh = (unsafe { Open_Iff_File_12(filename) });
    if ((fh) != (-1_i32)) {
        (unsafe {
            Read_File_7(
                fh,
                ((&mut id as *mut i32) as *mut ::libc::c_void),
                (::std::mem::size_of::<i32>() as u32),
            )
        });
        if ((id)
            == (((((('N' as libc::c_char) as i32) << (24))
                | ((('O' as libc::c_char) as i32) << (16)))
                | ((('C' as libc::c_char) as i32) << (8)))
                | (('I' as libc::c_char) as i32)))
        {
            (unsafe {
                let _buffer: *mut ::libc::c_void =
                    ((&mut sinf as *mut anon_20) as *mut ::libc::c_void);
                let _maxsize: u32 = (::std::mem::size_of::<anon_20>() as u32);
                Read_Iff_Chunk_15(
                    fh,
                    (((((('F' as libc::c_char) as i32) << (24))
                        | ((('N' as libc::c_char) as i32) << (16)))
                        | ((('I' as libc::c_char) as i32) << (8)))
                        | (('S' as libc::c_char) as i32)),
                    _buffer,
                    _maxsize,
                )
            });
            bytespericon = (((((sinf.Width as i32) << (3)) * ((sinf.Height as i32) << (3)))
                * (sinf.Bitplanes as i32))
                >> (3));
            size = (unsafe {
                Get_Iff_Chunk_Size_14(
                    fh,
                    (((((('T' as libc::c_char) as i32) << (24))
                        | ((('E' as libc::c_char) as i32) << (16)))
                        | ((('S' as libc::c_char) as i32) << (8)))
                        | (('S' as libc::c_char) as i32)),
                )
            });
            transsize = (unsafe {
                Get_Iff_Chunk_Size_14(
                    fh,
                    (((((('S' as libc::c_char) as i32) << (24))
                        | ((('N' as libc::c_char) as i32) << (16)))
                        | ((('R' as libc::c_char) as i32) << (8)))
                        | (('T' as libc::c_char) as i32)),
                )
            });
            mapsize = (unsafe {
                Get_Iff_Chunk_Size_14(
                    fh,
                    ((((((' ' as libc::c_char) as i32) << (24))
                        | ((('P' as libc::c_char) as i32) << (16)))
                        | ((('A' as libc::c_char) as i32) << (8)))
                        | (('M' as libc::c_char) as i32)),
                )
            });
            allocated = 0;
            if !(!(iconsetptr).is_null()) {
                buffsize = ((((((size).wrapping_add(transsize)).wrapping_add(mapsize)) as usize)
                    .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                    as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Misc_18)) = buffsize;
                iconsetptr = (unsafe { Alloc_10((buffsize as u32), MemoryFlagType_MEM_NORMAL) });
                allocated = ((!((iconsetptr).is_null())) as i32);
            }
            if (!(iconsetptr).is_null())
                && ((((((size).wrapping_add(transsize)).wrapping_add(mapsize)) as usize)
                    .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                    <= ((buffsize as u32) as usize))
            {
                idata = (iconsetptr as *mut IControl_Type);
                {
                    let mut __tmp_0 = { (idata as *mut ::libc::c_void) };
                    let byte_0 = __tmp_0 as *mut u8;
                    for offset in 0..::std::mem::size_of::<IControl_Type>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                (*idata).Width = ((((sinf.Width as i16) as i32) << (3)) as i16);
                (*idata).Height = ((((sinf.Height as i16) as i32) << (3)) as i16);
                (*idata).Allocated = (allocated as i16);
                (*idata).Icons = ((((iconsetptr as i32) as usize)
                    .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                    as i32);
                (*idata).Map = ((((*idata).Icons as u32).wrapping_add(size)) as i32);
                (*idata).TransFlag = ((((::std::mem::size_of::<IControl_Type>() as usize)
                    .wrapping_add((size as usize)))
                .wrapping_add((mapsize as usize))) as i32);
                (*idata).Size = buffsize;
                {
                    let mut val: i32 = 0_i32;
                    val = ((unsafe {
                        Read_Iff_Chunk_15(
                            fh,
                            (((((('T' as libc::c_char) as i32) << (24))
                                | ((('E' as libc::c_char) as i32) << (16)))
                                | ((('S' as libc::c_char) as i32) << (8)))
                                | (('S' as libc::c_char) as i32)),
                            (unsafe {
                                Add_Long_To_Pointer_1(
                                    (iconsetptr).cast_const(),
                                    (::std::mem::size_of::<IControl_Type>() as i32),
                                )
                            }),
                            size,
                        )
                    }) as i32);
                    icons = ((((val) / (bytespericon as i32)) as i32) as u32);
                    idata = (iconsetptr as *mut IControl_Type);
                }
                if (mapsize != 0) {
                    icons = mapsize;
                }
                (*idata).Count = (icons as i16);
                if (((buffsize as u32) as usize)
                    > (((((size).wrapping_add(transsize)).wrapping_add(mapsize)) as usize)
                        .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize))))
                {
                    buffsize = ((((((size).wrapping_add(transsize)).wrapping_add(mapsize))
                        as usize)
                        .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                        as i32);
                }
                transptr = (unsafe {
                    Add_Long_To_Pointer_1((iconsetptr).cast_const(), (*idata).TransFlag)
                });
                (unsafe {
                    Read_Iff_Chunk_15(
                        fh,
                        (((((('S' as libc::c_char) as i32) << (24))
                            | ((('N' as libc::c_char) as i32) << (16)))
                            | ((('R' as libc::c_char) as i32) << (8)))
                            | (('T' as libc::c_char) as i32)),
                        transptr,
                        transsize,
                    )
                });
                idata = (iconsetptr as *mut IControl_Type);
                mapptr = ((*idata).Map as *mut ::libc::c_void);
                (unsafe {
                    Read_Iff_Chunk_15(
                        fh,
                        ((((((' ' as libc::c_char) as i32) << (24))
                            | ((('P' as libc::c_char) as i32) << (16)))
                            | ((('A' as libc::c_char) as i32) << (8)))
                            | (('M' as libc::c_char) as i32)),
                        mapptr,
                        mapsize,
                    )
                });
                returnptr = iconsetptr;
            }
        }
        (unsafe { Close_Iff_File_13(fh) });
    }
    return (returnptr);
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
pub struct anon_20 {
    pub Width: libc::c_char,
    pub Height: libc::c_char,
    pub Format: libc::c_char,
    pub Bitplanes: libc::c_char,
}
pub unsafe fn Free_Icon_Set_21(mut iconset: *const ::libc::c_void) {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        if ((*icontrol).Allocated != 0) {
            (unsafe { Free_11((iconset as *mut ::libc::c_void).cast_const()) });
        }
    }
}
pub unsafe fn Get_Icon_Set_Size_22(mut iconset: *const ::libc::c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut size: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        size = (*icontrol).Size;
    }
    return (size);
}
pub unsafe fn Get_Icon_Set_Width_23(mut iconset: *const ::libc::c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut width: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        width = ((*icontrol).Width as i32);
    }
    return (width);
}
pub unsafe fn Get_Icon_Set_Height_24(mut iconset: *const ::libc::c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut height: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        height = ((*icontrol).Height as i32);
    }
    return (height);
}
pub unsafe fn Get_Icon_Set_Icondata_25(mut iconset: *const ::libc::c_void) -> *mut ::libc::c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        return (unsafe { Add_Long_To_Pointer_1(iconset, (((*icontrol).Icons as i64) as i32)) });
    }
    return std::ptr::null_mut();
}
pub unsafe fn Get_Icon_Set_Trans_26(mut iconset: *const ::libc::c_void) -> *mut ::libc::c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut ptr: *mut ::libc::c_void = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        ptr = (unsafe {
            Add_Long_To_Pointer_1(
                (iconset as *mut ::libc::c_void).cast_const(),
                (*icontrol).TransFlag,
            )
        });
    }
    return (ptr);
}
pub unsafe fn Get_Icon_Set_Count_27(mut iconset: *const ::libc::c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut count: i32 = 0_i32;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        count = ((*icontrol).Count as i32);
    }
    return (count);
}
pub unsafe fn Get_Icon_Set_Map_28(mut iconset: *const ::libc::c_void) -> *mut ::libc::c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        return (unsafe { Add_Long_To_Pointer_1(iconset, (((*icontrol).Map as i64) as i32)) });
    }
    return std::ptr::null_mut();
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_2);
    std::cell::LazyCell::force(&*&raw const OpenCalls_3);
    std::cell::LazyCell::force(&*&raw const Misc_18);
}
