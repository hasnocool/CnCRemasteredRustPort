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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [libc::c_char; 4],
}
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
pub unsafe fn Read_Private_Config_Struct_5(
    mut profile: *mut libc::c_char,
    mut config: *mut NewConfigType,
) -> bool {
    (*config).DigitCard =
        (unsafe { WWGetPrivateProfileHex_6(c"Sound".as_ptr(), c"Card".as_ptr(), profile) });
    (*config).IRQ =
        ((unsafe { WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"IRQ".as_ptr(), 0, profile) })
            as u32);
    (*config).DMA =
        ((unsafe { WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"DMA".as_ptr(), 0, profile) })
            as u32);
    (*config).Port =
        (unsafe { WWGetPrivateProfileHex_6(c"Sound".as_ptr(), c"Port".as_ptr(), profile) });
    (*config).BitsPerSample = ((unsafe {
        WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"BitsPerSample".as_ptr(), 0, profile)
    }) as u32);
    (*config).Channels =
        ((unsafe { WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"Channels".as_ptr(), 0, profile) })
            as u32);
    (*config).Reverse =
        ((unsafe { WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"Reverse".as_ptr(), 0, profile) })
            != 0);
    (*config).Speed =
        ((unsafe { WWGetPrivateProfileInt_7(c"Sound".as_ptr(), c"Speed".as_ptr(), 0, profile) })
            as u32);
    (unsafe {
        WWGetPrivateProfileString_8(
            c"Language".as_ptr(),
            c"Language".as_ptr(),
            std::ptr::null(),
            (*config).Language.as_mut_ptr(),
            3,
            profile,
        )
    });
    return (((((*config).DigitCard) == (0_u32)) && (((*config).IRQ) == (0_u32)))
        && (((*config).DMA) == (0_u32)));
}
pub unsafe fn WWGetPrivateProfileHex_6(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> u32 {
    let mut buffer: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut card: u32 = 0_u32;
    {
        let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..15_usize {
            *byte_0.offset(offset as isize) = (('0' as libc::c_char) as i32) as u8;
        }
        __tmp_3
    };
    buffer[(15) as usize] = ('\0' as libc::c_char);
    (unsafe {
        WWGetPrivateProfileString_8(
            section,
            entry,
            c"0".as_ptr(),
            buffer.as_mut_ptr(),
            15,
            profile,
        )
    });
    if ((libc::strlen((buffer.as_mut_ptr()).cast_const())) > (0_usize)) {
        (unsafe {
            sscanf_9(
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
pub unsafe fn WWGetPrivateProfileInt_7(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: i32,
    mut profile: *mut libc::c_char,
) -> i32 {
    let mut buffer: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    (unsafe {
        sprintf_10(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(def).into()]),
        )
    });
    (unsafe {
        let _def: *const libc::c_char = (buffer.as_mut_ptr()).cast_const();
        let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
        WWGetPrivateProfileString_8(section, entry, _def, _retbuffer, 15, profile)
    });
    return (unsafe { atoi_11((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileInt_12(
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
        sprintf_10(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(value).into()]),
        )
    });
    return (unsafe {
        WWWritePrivateProfileString_13(section, entry, (buffer.as_mut_ptr()).cast_const(), profile)
    });
}
pub unsafe fn WWGetPrivateProfileString_8(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut workptr: *mut libc::c_char = std::ptr::null_mut();
    let mut altworkptr: *mut libc::c_char = std::ptr::null_mut();
    let mut sec: [libc::c_char; 50] = [(0 as libc::c_char); 50];
    let mut retval: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut c2: libc::c_char = (0 as libc::c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut libc::c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { strncpy_14(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as libc::c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        sprintf_10(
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
        workptr = (unsafe { strchr_15(workptr, (('[' as libc::c_char) as i32)) });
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
            'loop_: while ((unsafe { isspace_16(((*workptr) as i32)) }) != 0) {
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
            next = (unsafe { strchr_15(workptr, (('[' as libc::c_char) as i32)) });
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
                        strchr_15(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((libc::strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((libc::strlen(entry)) as i32);
                'loop_: while true {
                    workptr = (unsafe { strchr_15(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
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
                            || ((unsafe { isspace_16((c2 as i32)) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { strchr_15(workptr, (('=' as libc::c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { strchr_15(workptr, (('\r' as libc::c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop_: while ((unsafe { isspace_16(((*workptr) as i32)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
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
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop_: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { strchr_15(workptr, (('=' as libc::c_char) as i32)) });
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
                                (unsafe { strchr_15(altworkptr, (('\n' as libc::c_char) as i32)) });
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
    return (retval);
}
pub unsafe fn WWWritePrivateProfileString_13(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut string: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut buffer: [libc::c_char; 250] = [(0 as libc::c_char); 250];
    let mut offset: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_8(
            section,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if (!(!(offset).is_null())) && (!(entry).is_null()) {
        (unsafe {
            sprintf_10(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([(section).into()]),
            )
        });
        (unsafe { strcat_17(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { strchr_15(offset, (('[' as libc::c_char) as i32)) });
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
                    strchr_15(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                });
            } else {
                next = offset.offset((libc::strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { profile_strcpy_4(offset, (next).cast_const()) });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_8(
            section,
            entry,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if !(offset).is_null() {
        let mut eol: i32 = 0_i32;
        eol = ((libc::strcspn((offset).cast_const(), c"\n".as_ptr())) as i32);
        if (eol != 0) {
            (unsafe {
                let _dest: *mut libc::c_char = offset;
                let _src: *const libc::c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                profile_strcpy_4(_dest, _src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString_8(
                section,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
                profile,
            )
        });
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            sprintf_10(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([(entry).into(), (string).into()]),
            )
        });
        {
            let mut __tmp_10 = {
                (offset.offset((libc::strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_11 = { (offset as *const ::libc::c_void) };
            let mut __tmp_12 = { (libc::strlen((offset).cast_const())).wrapping_add(1_usize) };
            if __tmp_12 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, __tmp_12)
            }
            __tmp_10
        };
        {
            let mut __tmp_13 = { (offset as *mut ::libc::c_void) };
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
pub unsafe fn __cpp2rust_init_globals() {}
