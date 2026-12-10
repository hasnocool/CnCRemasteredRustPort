extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut Files_0: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut OpenCalls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Reverse_Long_2(mut number: i64) -> i64 {
    let mut n: u64 = (number as u64);
    let mut r: u64 = ((((((n) & (255_u64)) << (24)) | (((n) & (65280_u64)) << (8)))
        | (((n) & (16711680_u64)) >> (8)))
        | (((n) & (4278190080_u64)) >> (24)));
    return (r as i64);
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
pub unsafe fn Read_File_5(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u64) -> i64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return ((0) as i64);
    }
    return ((libcc2rs::fread_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    )) as i64);
}
pub unsafe fn Write_File_6(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u64) -> i64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return ((0) as i64);
    }
    return ((libcc2rs::fwrite_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    )) as i64);
}
pub unsafe fn Seek_File_7(mut handle: i32, mut offset: i64, mut starting: i32) -> u64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize])
            .is_null()))
    {
        return ((0) as u64);
    }
    libc::fseek(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
        offset as ::libc::c_long,
        starting,
    );
    return ((libc::ftell(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_0))[(handle) as usize],
    ) as i64) as u64);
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
pub unsafe fn MIN_10(mut a: u64, mut b: u64) -> u64 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn Open_Iff_File_11(mut filename: *const libc::c_char) -> i32 {
    let mut fh: i32 = 0_i32;
    let mut type_: i64 = 0_i64;
    fh = (unsafe { Open_File_3(filename, 1) });
    (unsafe { Read_File_5(fh, ((&mut type_ as *mut i64) as *mut ::libc::c_void), 4_u64) });
    if ((type_)
        == (((((('M' as libc::c_char) as i64) << (24))
            | ((('R' as libc::c_char) as i64) << (16)))
            | ((('O' as libc::c_char) as i64) << (8)))
            | (('F' as libc::c_char) as i64)))
    {
        (unsafe { Seek_File_7(fh, 4_i64, ::libc::SEEK_CUR) });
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
pub unsafe fn Get_Iff_Chunk_Size_13(mut fh: i32, mut id: i64) -> u64 {
    let mut form: i64 = 0_i64;
    let mut chunksize: i64 = 0_i64;
    let mut first_iteration: libc::c_char = (0 as libc::c_char);
    first_iteration = (1 as libc::c_char);
    'loop_: while true {
        if ((unsafe { Read_File_5(fh, ((&mut form as *mut i64) as *mut ::libc::c_void), 4_u64) })
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if ((unsafe {
            Read_File_5(
                fh,
                (((&mut chunksize as *mut i64) as *mut libc::c_char) as *mut ::libc::c_void),
                4_u64,
            )
        }) != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = (unsafe { Reverse_Long_2(chunksize) });
        if ((id) == (form)) {
            (unsafe { Seek_File_7(fh, -8_i64, ::libc::SEEK_CUR) });
            return ((chunksize) as u64);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_7(fh, 12_i64, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize = (((chunksize) + (1_i64)) & (4294967294_i64));
                (unsafe { Seek_File_7(fh, chunksize, ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u64);
}
pub unsafe fn Read_Iff_Chunk_14(
    mut fh: i32,
    mut id: i64,
    mut buffer: *mut ::libc::c_void,
    mut maxsize: u64,
) -> u64 {
    let mut form: i64 = 0_i64;
    let mut chunksize: u64 = 0_u64;
    let mut first_iteration: libc::c_char = (0 as libc::c_char);
    first_iteration = (1 as libc::c_char);
    'loop_: while true {
        if ((unsafe { Read_File_5(fh, ((&mut form as *mut i64) as *mut ::libc::c_void), 4_u64) })
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if ((unsafe {
            Read_File_5(
                fh,
                (((&mut chunksize as *mut u64) as *mut libc::c_char) as *mut ::libc::c_void),
                4_u64,
            )
        }) != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = ((unsafe { Reverse_Long_2((chunksize as i64)) }) as u64);
        if ((id) == (form)) {
            maxsize = (unsafe { MIN_10(maxsize, chunksize) });
            (unsafe { Read_File_5(fh, buffer, maxsize) });
            chunksize = (((chunksize).wrapping_add(1_u64)) & (4294967294_u64));
            if ((maxsize) < (chunksize)) {
                (unsafe {
                    Seek_File_7(
                        fh,
                        (((chunksize).wrapping_sub(maxsize)) as i64),
                        ::libc::SEEK_CUR,
                    )
                });
            }
            return (maxsize);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File_7(fh, 12_i64, ::libc::SEEK_SET) });
                first_iteration = (0 as libc::c_char);
            } else {
                chunksize = (((chunksize).wrapping_add(1_u64)) & (4294967294_u64));
                (unsafe { Seek_File_7(fh, (chunksize as i64), ::libc::SEEK_CUR) });
            }
        };
    }
    return ((0_i64) as u64);
}
pub unsafe fn Write_Iff_Chunk_15(
    mut file: i32,
    mut id: i64,
    mut buffer: *mut ::libc::c_void,
    mut length: i64,
) {
    let mut pos: i64 = 0_i64;
    let mut oldpos: i64 = 0_i64;
    let mut endpos: i64 = 0_i64;
    let mut value: i64 = 0_i64;
    let mut odd: i32 = 0_i32;
    let mut pad: libc::c_char = (0 as libc::c_char);
    pos = ((unsafe { Seek_File_7(file, 0_i64, ::libc::SEEK_CUR) }) as i64);
    endpos = ((unsafe { Seek_File_7(file, 0_i64, ::libc::SEEK_END) }) as i64);
    (unsafe { Seek_File_7(file, pos, ::libc::SEEK_SET) });
    if (length != 0) {
        value = id;
        odd = (((length as i16) as i32) & (1));
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i64) as *const ::libc::c_void),
                4_u64,
            )
        });
        oldpos = ((unsafe { Seek_File_7(file, 0_i64, ::libc::SEEK_CUR) }) as i64);
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i64) as *const ::libc::c_void),
                4_u64,
            )
        });
        (unsafe { Write_File_6(file, (buffer).cast_const(), (length as u64)) });
        pos = ((unsafe { Seek_File_7(file, 0_i64, ::libc::SEEK_CUR) }) as i64);
        if (odd != 0) {
            (unsafe {
                Write_File_6(
                    file,
                    ((&mut pad as *mut libc::c_char) as *const ::libc::c_void),
                    1_u64,
                )
            });
        }
        (unsafe { Seek_File_7(file, oldpos, ::libc::SEEK_SET) });
        value = (unsafe { Reverse_Long_2((((pos) - (oldpos)) - (4_i64))) });
        (unsafe {
            Write_File_6(
                file,
                ((&mut value as *mut i64) as *const ::libc::c_void),
                4_u64,
            )
        });
        if ((endpos) < (pos)) {
            (unsafe { Seek_File_7(file, 4_i64, ::libc::SEEK_SET) });
            value = (unsafe { Reverse_Long_2((((pos) + (odd as i64)) - (8_i64))) });
            (unsafe {
                Write_File_6(
                    file,
                    ((&mut value as *mut i64) as *const ::libc::c_void),
                    4_u64,
                )
            });
        }
        (unsafe { Seek_File_7(file, 0_i64, ::libc::SEEK_END) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_0);
    std::cell::LazyCell::force(&*&raw const OpenCalls_1);
}
