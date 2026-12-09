extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn memicmp_0(
    mut a: *const ::libc::c_void,
    mut b: *const ::libc::c_void,
    mut n: usize,
) -> i32 {
    return (unsafe { strncasecmp_1((a as *const libc::c_char), (b as *const libc::c_char), n) });
}
pub unsafe fn strupr_2(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as libc::c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn strtrim_3(mut buffer: *mut libc::c_char) {
    if (!(!(buffer).is_null())) || (!((*buffer) != 0)) {
        return;
    }
    let mut src: *mut libc::c_char = buffer;
    'loop_: while (((*src) as i32) == ((' ' as libc::c_char) as i32))
        || (((*src) as i32) == (('\t' as libc::c_char) as i32))
    {
        src.postfix_inc();
    }
    let mut dst: *mut libc::c_char = buffer;
    'loop_: while ((*src) != 0) {
        (*dst.postfix_inc()) = (*src.postfix_inc());
    }
    (*dst) = ('\0' as libc::c_char);
    'loop_: while ((dst) > (buffer))
        && ((((*dst.offset((-1_i32) as isize)) as i32) == ((' ' as libc::c_char) as i32))
            || (((*dst.offset((-1_i32) as isize)) as i32) == (('\t' as libc::c_char) as i32)))
    {
        dst.postfix_dec();
    }
    (*dst) = ('\0' as libc::c_char);
}
pub unsafe fn profile_strcpy_4(
    mut dest: *mut libc::c_char,
    mut src: *const libc::c_char,
) -> *mut libc::c_char {
    let mut start: *mut libc::c_char = dest;
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*dest.postfix_inc())) {
        (__tmp_1, __tmp_2) => {
            (*__tmp_2) = __tmp_1;
            (*__tmp_2)
        }
    }) as i32)
        != (('\0' as libc::c_char) as i32))
    {}
    return start;
}
pub static mut WriteBinBuffer_5: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut WriteBinBufferLen_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WriteBinBufferPos_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WriteBinBufferMax_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReadBinBuffer_9: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ReadBinBufferLen_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReadBinBufferPos_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReadBinBufferMax_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn WWGetPrivateProfileHex_13(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> u32 {
    let mut buffer: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut card: u32 = 0_u32;
    {
        let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 16]>() {
            *byte_0.offset(offset as isize) = (('0' as libc::c_char) as i32) as u8;
        }
        __tmp_3
    };
    buffer[((::std::mem::size_of::<[libc::c_char; 16]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    (unsafe {
        let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[libc::c_char; 16]>() as i32);
        WWGetPrivateProfileString_14(
            section,
            entry,
            c"0".as_ptr(),
            _retbuffer,
            _retlen,
            (profile).cast_const(),
        )
    });
    if ((libc::strlen((buffer.as_mut_ptr()).cast_const())) > (0_usize)) {
        (unsafe {
            sscanf_15(
                (buffer.as_mut_ptr()).cast_const(),
                c"%x".as_ptr(),
                Box::new([(&mut card as *mut u32).into()]),
            )
        });
    } else {
        card = 0_u32;
    }
    return (card);
}
pub unsafe fn WWGetPrivateProfileInt_16(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: i32,
    mut profile: *mut libc::c_char,
) -> i32 {
    let mut buffer: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    (unsafe {
        sprintf_17(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(def).into()]),
        )
    });
    (unsafe {
        let _def: *const libc::c_char = (buffer.as_mut_ptr()).cast_const();
        let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
        let _retlen: i32 =
            (((::std::mem::size_of::<[libc::c_char; 16]>() as usize).wrapping_sub(1_usize)) as i32);
        WWGetPrivateProfileString_14(
            section,
            entry,
            _def,
            _retbuffer,
            _retlen,
            (profile).cast_const(),
        )
    });
    return (unsafe { atoi_18((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileInt_19(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut value: i32,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut buffer: [libc::c_char; 250] = [(0 as libc::c_char); 250];
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    (unsafe {
        sprintf_17(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(value).into()]),
        )
    });
    return (unsafe {
        WWWritePrivateProfileString_20(section, entry, (buffer.as_mut_ptr()).cast_const(), profile)
    });
}
pub unsafe fn WWGetPrivateProfileString_14(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *const libc::c_char,
) -> *mut libc::c_char {
    let mut workptr: *const libc::c_char = std::ptr::null();
    let mut altworkptr: *mut libc::c_char = std::ptr::null_mut();
    let mut sec: [libc::c_char; 50] = [(0 as libc::c_char); 50];
    let mut retval: *const libc::c_char = std::ptr::null();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut c2: libc::c_char = (0 as libc::c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut libc::c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        (*retbuffer.offset((0) as isize)) = ('\0' as libc::c_char);
        if ((retlen) > (1)) || ((retlen) == (0)) {
            (*retbuffer.offset((1) as isize)) = ('\0' as libc::c_char);
        }
        if !(def).is_null() {
            (unsafe { strncpy_21(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as libc::c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        sprintf_17(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([(section).into()]),
        )
    });
    (unsafe { strupr_2(sec.as_mut_ptr()) });
    len = ((libc::strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (libc::strchr(workptr, (('[' as libc::c_char) as i32)) as *const libc::c_char);
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as libc::c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            memicmp_0(
                (workptr as *const ::libc::c_void),
                (sec.as_mut_ptr() as *const ::libc::c_void),
                (len as usize),
            )
        }) == (0))
            && ((c as i32) == (('\n' as libc::c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop_: while ((unsafe { isspace_22(((*workptr) as i32)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<libc::c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as libc::c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = ((libc::strchr(workptr, (('[' as libc::c_char) as i32)) as *const libc::c_char)
                as *mut libc::c_char);
            'loop_: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as libc::c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        strchr_23(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                    });
                } else {
                    next = (workptr as *mut libc::c_char)
                        .offset((libc::strlen(workptr)) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((libc::strlen(entry)) as i32);
                'loop_: while true {
                    workptr = (libc::strchr(workptr, ((*entry) as i32)) as *const libc::c_char);
                    if (!(!(workptr).is_null())) || ((workptr) >= ((next).cast_const())) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe {
                        memicmp_0(
                            (workptr as *const ::libc::c_void),
                            (entry as *const ::libc::c_void),
                            (entrylen as usize),
                        )
                    }) == (0))
                        && ((c as i32) == (('\n' as libc::c_char) as i32)))
                        && (((c2 as i32) == (('=' as libc::c_char) as i32))
                            || ((unsafe { isspace_22((c2 as i32)) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (libc::strchr(workptr, (('=' as libc::c_char) as i32))
                            as *const libc::c_char);
                        if !(workptr).is_null() {
                            altworkptr = ((libc::strchr(workptr, (('\r' as libc::c_char) as i32))
                                as *const libc::c_char)
                                as *mut libc::c_char);
                        }
                        if ((workptr).is_null()) || (((altworkptr).cast_const()) < (workptr)) {
                            return (retval as *mut libc::c_char);
                        }
                        workptr.postfix_inc();
                        'loop_: while ((unsafe { isspace_22(((*workptr) as i32)) }) != 0) {
                            if ((workptr) >= ((altworkptr).cast_const())) {
                                return (retval as *mut libc::c_char);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_4 = { (retbuffer as *mut ::libc::c_void) };
                                let mut __tmp_5 = { (workptr as *const ::libc::c_void) };
                                let mut __tmp_6 = { (len as usize) };
                                if __tmp_6 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                                }
                                __tmp_4
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as libc::c_char);
                            (unsafe { strtrim_3(retbuffer) });
                        }
                        return (retval as *mut libc::c_char);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop_: while (!(workptr).is_null()) && ((workptr) < ((next).cast_const())) {
                        altworkptr = ((libc::strchr(workptr, (('=' as libc::c_char) as i32))
                            as *const libc::c_char)
                            as *mut libc::c_char);
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = 0_i32;
                            length = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_7 = { (retbuffer as *mut ::libc::c_void) };
                                    let mut __tmp_8 = { (workptr as *const ::libc::c_void) };
                                    let mut __tmp_9 = { (length as usize) };
                                    if __tmp_9 != 0 {
                                        ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, __tmp_9)
                                    }
                                    __tmp_7
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as libc::c_char);
                                (unsafe { strtrim_3(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (libc::strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { strchr_23(altworkptr, (('\n' as libc::c_char) as i32)) })
                                    .cast_const();
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                }
                break;
            }
        } else {
            workptr.postfix_inc();
        };
    }
    return (retval as *mut libc::c_char);
}
pub unsafe fn WWWritePrivateProfileString_20(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut string: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut buffer: [libc::c_char; 250] = [(0 as libc::c_char); 250];
    let mut offset: *const libc::c_char = std::ptr::null();
    let mut next: *const libc::c_char = std::ptr::null();
    let mut c: libc::c_char = (0 as libc::c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_14(
            section,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            (profile).cast_const(),
        )
    })
    .cast_const();
    if (!(!(offset).is_null())) && (!(entry).is_null()) {
        (unsafe {
            sprintf_17(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([(section).into()]),
            )
        });
        (unsafe { strcat_24(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (libc::strchr(offset, (('[' as libc::c_char) as i32)) as *const libc::c_char);
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (libc::strchr(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                    as *const libc::c_char);
            } else {
                next = offset.offset((libc::strlen(offset)) as isize);
                break;
            };
        }
        (unsafe {
            profile_strcpy_4(
                (offset as *mut libc::c_char),
                (next as *mut libc::c_char).cast_const(),
            )
        });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_14(
            section,
            entry,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            (profile).cast_const(),
        )
    })
    .cast_const();
    if !(offset).is_null() {
        let mut eol: i32 = 0_i32;
        eol = ((libc::strcspn(offset, c"\n".as_ptr())) as i32);
        if (eol != 0) {
            (unsafe {
                let _dest: *mut libc::c_char = (offset as *mut libc::c_char);
                let _src: *const libc::c_char = offset.offset((eol) as isize).offset((1) as isize);
                profile_strcpy_4(_dest, _src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString_14(
                section,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
                (profile).cast_const(),
            )
        })
        .cast_const();
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            sprintf_17(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([(entry).into(), (string).into()]),
            )
        });
        {
            let mut __tmp_10 = {
                ((offset as *mut libc::c_char)
                    .offset((libc::strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_11 = { (offset as *const ::libc::c_void) };
            let mut __tmp_12 = { (libc::strlen(offset)).wrapping_add(1_usize) };
            if __tmp_12 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, __tmp_12)
            }
            __tmp_10
        };
        {
            let mut __tmp_13 = { ((offset as *mut libc::c_char) as *mut ::libc::c_void) };
            let mut __tmp_14 = { (buffer.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_15 = { libc::strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
            }
            __tmp_13
        };
    }
    return (true);
}
pub unsafe fn Read_Bin_Buffer_25() -> *mut libc::c_char {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9));
}
pub unsafe fn Read_Bin_Init_26(mut buffer: *mut libc::c_char, mut length: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9)) = buffer;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferLen_10)) = length;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12)) = 0;
    return (true);
}
pub unsafe fn Read_Bin_Length_27(mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9))) {
        return (-1_i32);
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_Num_28(
    mut num: *mut ::libc::c_void,
    mut length: i32,
    mut buffer: *mut libc::c_char,
) -> bool {
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    if ((((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9)))
        || ((length) <= (0)))
        || ((length) > (4)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) + (length))
            >= (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferLen_10)))
    {
        return (false);
    } else {
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9))
            .offset((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) as isize);
        {
            let mut __tmp_16 = { (ptr as *const ::libc::c_void) };
            let mut __tmp_17 = { (length as usize) };
            if __tmp_17 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_16, num, __tmp_17)
            }
            num
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) += length;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11))
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11));
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_Pos_29(mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9))) {
        return (-1_i32);
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_PosSet_30(mut pos: u32, mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9))) {
        return (-1_i32);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) = (pos as i32);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_String_31(
    mut string: *mut libc::c_char,
    mut buffer: *mut libc::c_char,
) -> bool {
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    let mut length: u8 = 0_u8;
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9)))
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11))
            >= (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferLen_10)))
    {
        return (false);
    } else {
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBuffer_9))
            .offset((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) as isize);
        length = ((*ptr.postfix_inc()) as u8);
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11))
            + (length as i32))
            + (2))
            <= (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferLen_10)))
        {
            {
                let mut __tmp_18 = { (string as *mut ::libc::c_void) };
                let mut __tmp_19 = { (ptr as *const ::libc::c_void) };
                let mut __tmp_20 = { ((((length as i32) + (1)) as u32) as usize) };
                if __tmp_20 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, __tmp_20)
                }
                __tmp_18
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11)) +=
                ((length as i32) + (2));
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11))
                > (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12)))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferMax_12)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReadBinBufferPos_11));
            }
            return (true);
        } else {
            return (false);
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Buffer_32() -> *mut libc::c_char {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5));
}
pub unsafe fn Write_Bin_Init_33(mut buffer: *mut libc::c_char, mut length: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5)) = buffer;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferLen_6)) = length;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8)) = 0;
    return (true);
}
pub unsafe fn Write_Bin_Length_34(mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5))) {
        return (-1_i32);
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Num_35(
    mut num: *mut ::libc::c_void,
    mut length: i32,
    mut buffer: *mut libc::c_char,
) -> bool {
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    if ((((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5)))
        || ((length) <= (0)))
        || ((length) > (4)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) + (length))
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferLen_6)))
    {
        return (false);
    } else {
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5))
            .offset((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) as isize);
        {
            let mut __tmp_21 = { (ptr as *mut ::libc::c_void) };
            let mut __tmp_22 = { (num).cast_const() };
            let mut __tmp_23 = { (length as usize) };
            if __tmp_23 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_22, __tmp_21, __tmp_23)
            }
            __tmp_21
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) += length;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7))
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7));
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Pos_36(mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5))) {
        return (-1_i32);
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_PosSet_37(mut pos: u32, mut buffer: *mut libc::c_char) -> i32 {
    if ((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5))) {
        return (-1_i32);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) = (pos as i32);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_String_38(
    mut string: *mut libc::c_char,
    mut length: i32,
    mut buffer: *mut libc::c_char,
) -> bool {
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    if ((((buffer) != (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5)))
        || ((length) < (0)))
        || ((length) > (255)))
        || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) + (length))
            + (2))
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferLen_6)))
    {
        return (false);
    } else {
        ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBuffer_5))
            .offset((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) as isize);
        (*ptr.postfix_inc()) = (length as libc::c_char);
        {
            let mut __tmp_24 = { (ptr as *mut ::libc::c_void) };
            let mut __tmp_25 = { (string as *const ::libc::c_void) };
            let mut __tmp_26 = { (((length) + (1)) as usize) };
            if __tmp_26 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, __tmp_26)
            }
            __tmp_24
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7)) += ((length) + (2));
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7))
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferMax_8)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WriteBinBufferPos_7));
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WriteBinBuffer_5);
    std::cell::LazyCell::force(&*&raw const WriteBinBufferLen_6);
    std::cell::LazyCell::force(&*&raw const WriteBinBufferPos_7);
    std::cell::LazyCell::force(&*&raw const WriteBinBufferMax_8);
    std::cell::LazyCell::force(&*&raw const ReadBinBuffer_9);
    std::cell::LazyCell::force(&*&raw const ReadBinBufferLen_10);
    std::cell::LazyCell::force(&*&raw const ReadBinBufferPos_11);
    std::cell::LazyCell::force(&*&raw const ReadBinBufferMax_12);
}
