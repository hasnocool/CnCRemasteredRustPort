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
pub static mut Files_0: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut OpenCalls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Reverse_Long_2(mut number: i32) -> i32 {
    let mut n: u32 = (number as u32);
    let mut r: u32 = (((((((n as u64) & (255_u64)) << (24)) | (((n as u64) & (65280_u64)) << (8)))
        | (((n as u64) & (16711680_u64)) >> (8)))
        | (((n as u64) & (4278190080_u64)) >> (24))) as u32);
    return (r as i32);
}
pub unsafe fn Open_File_3(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_1)).postfix_inc();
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
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(i) as usize] = f;
                return (i);
            }
        }
        i.postfix_inc();
    }
    libc::fclose(f);
    return (-1_i32);
}
pub unsafe fn Close_File_4(mut handle: i32) {
    if (((handle) >= (0)) && ((handle) < (16)))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null())
    {
        libc::fclose((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File_5(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fread_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Write_File_6(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fwrite_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Seek_File_7(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
        (offset as i64) as ::libc::c_long,
        starting,
    );
    return ((libc::ftell(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    ) as i64) as u32);
}
pub unsafe fn CNC_IFF_W32_TD_Reset_8() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(i) as usize]).is_null()
            {
                libc::fclose(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(i) as usize],
                );
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_1)) = 0;
}
pub unsafe fn CNC_IFF_W32_TD_OpenCalls_9() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_1));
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
pub unsafe fn MIN_10(mut a: u32, mut b: u32) -> u32 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn Open_Iff_File_11(mut filename: *const libc::c_char) -> i32 {
    let mut fh: i32 = 0_i32;
    let mut type_: i32 = 0_i32;
    fh = (unsafe { Open_File_3(filename, 1) });
    (unsafe { Read_File_5(fh, ((&mut type_ as *mut i32) as *mut ::libc::c_void), 4_u32) });
    if ((type_)
        == (((((('M' as libc::c_char) as i32) << (24))
            | ((('R' as libc::c_char) as i32) << (16)))
            | ((('O' as libc::c_char) as i32) << (8)))
            | (('F' as libc::c_char) as i32)))
    {
        (unsafe { Seek_File_7(fh, 4_i32, ::libc::SEEK_CUR) });
    } else {
        (unsafe { Close_File_4(fh) });
        fh = -1_i32;
    }
    return fh;
}
pub unsafe fn Close_Iff_File_12(mut fh: i32) {
    if ((fh) != (-1_i32)) {
        (unsafe { Close_File_4(fh) });
    }
}
pub unsafe fn Get_Iff_Chunk_Size_13(mut fh: i32, mut id: i32) -> u32 {
    let mut form: i32 = 0_i32;
    let mut chunksize: i32 = 0_i32;
    let mut first_iteration: libc::c_char = (0 as libc::c_char);
    first_iteration = (1 as libc::c_char);
    'loop_: while true {
        if (((unsafe { Read_File_5(fh, ((&mut form as *mut i32) as *mut ::libc::c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File_5(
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
        chunksize = (unsafe { Reverse_Long_2(chunksize) });
        if ((id) == (form)) {
            (unsafe { Seek_File_7(fh, (-8_i64 as i32), ::libc::SEEK_CUR) });
            return ((chunksize) as u32);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_7(fh, 12_i32, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize = (((((chunksize) + (1)) as i64) & (4294967294_i64)) as i32);
                (unsafe { Seek_File_7(fh, chunksize, ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn Read_Iff_Chunk_14(
    mut fh: i32,
    mut id: i32,
    mut buffer: *mut ::libc::c_void,
    mut maxsize: u32,
) -> u32 {
    let mut form: i32 = 0_i32;
    let mut chunksize: u32 = 0_u32;
    let mut first_iteration: libc::c_char = (0 as libc::c_char);
    first_iteration = (1 as libc::c_char);
    'loop_: while true {
        if (((unsafe { Read_File_5(fh, ((&mut form as *mut i32) as *mut ::libc::c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File_5(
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
        chunksize = ((unsafe { Reverse_Long_2((chunksize as i32)) }) as u32);
        if ((id) == (form)) {
            maxsize = (unsafe { MIN_10(maxsize, chunksize) });
            (unsafe { Read_File_5(fh, buffer, maxsize) });
            chunksize = (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
            if ((maxsize) < (chunksize)) {
                (unsafe {
                    Seek_File_7(
                        fh,
                        (((chunksize).wrapping_sub(maxsize)) as i32),
                        ::libc::SEEK_CUR,
                    )
                });
            }
            return (maxsize);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_7(fh, 12_i32, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize =
                    (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
                (unsafe { Seek_File_7(fh, (chunksize as i32), ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn Write_Iff_Chunk_15(
    mut file: i32,
    mut id: i32,
    mut buffer: *mut ::libc::c_void,
    mut length: i32,
) {
    let mut pos: i32 = 0_i32;
    let mut oldpos: i32 = 0_i32;
    let mut endpos: i32 = 0_i32;
    let mut value: i32 = 0_i32;
    let mut odd: i32 = 0_i32;
    let mut pad: libc::c_char = (0 as libc::c_char);
    pos = ((unsafe { Seek_File_7(file, 0_i32, ::libc::SEEK_CUR) }) as i32);
    endpos = ((unsafe { Seek_File_7(file, 0_i32, ::libc::SEEK_END) }) as i32);
    (unsafe { Seek_File_7(file, pos, ::libc::SEEK_SET) });
    if (length != 0) {
        value = id;
        odd = (((length as i16) as i32) & (1));
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i32) as *const ::libc::c_void),
                4_u32,
            )
        });
        oldpos = ((unsafe { Seek_File_7(file, 0_i32, ::libc::SEEK_CUR) }) as i32);
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i32) as *const ::libc::c_void),
                4_u32,
            )
        });
        (unsafe { Write_File_6(file, (buffer).cast_const(), (length as u32)) });
        pos = ((unsafe { Seek_File_7(file, 0_i32, ::libc::SEEK_CUR) }) as i32);
        if (odd != 0) {
            (unsafe {
                Write_File_6(
                    file,
                    ((&mut pad as *mut libc::c_char) as *const ::libc::c_void),
                    1_u32,
                )
            });
        }
        (unsafe { Seek_File_7(file, oldpos, ::libc::SEEK_SET) });
        value = (unsafe { Reverse_Long_2((((pos) - (oldpos)) - (4))) });
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i32) as *const ::libc::c_void),
                4_u32,
            )
        });
        if ((endpos) < (pos)) {
            (unsafe { Seek_File_7(file, 4_i32, ::libc::SEEK_SET) });
            value = (unsafe { Reverse_Long_2((((pos) + (odd)) - (8))) });
            (unsafe {
                Write_File_6(
                    file,
                    ((&mut value as *mut i32) as *const ::libc::c_void),
                    4_u32,
                )
            });
        }
        (unsafe { Seek_File_7(file, 0_i32, ::libc::SEEK_END) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_0);
    std::cell::LazyCell::force(&*&raw const OpenCalls_1);
}
