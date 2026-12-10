use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [c_char; 4],
}
pub unsafe fn memicmp_0(
    mut a: *const c_void,
    mut b: *const c_void,
    mut n: usize,
) -> i32 {
    return (unsafe { profile_strncasecmp((a as *const c_char), (b as *const c_char), n) });
}
pub unsafe fn strupr_2(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = (({
                    let mut __tmp_0 = { (((*p) as u8) as i32) };
                    if (0..=255).contains(&__tmp_0) {
                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_0
                    }
                }) as c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
pub unsafe fn strtrim_3(mut buffer: *mut c_char) {
    if (!(!(buffer).is_null())) || (!((*buffer) != 0)) {
        return;
    }
    let mut src: *mut c_char = buffer;
    'loop_: while (((*src) as i32) == ((' ' as c_char) as i32))
        || (((*src) as i32) == (('\t' as c_char) as i32))
    {
        src.postfix_inc();
    }
    let mut dst: *mut c_char = buffer;
    'loop_: while ((*src) != 0) {
        (*dst.postfix_inc()) = (*src.postfix_inc());
    }
    (*dst) = ('\0' as c_char);
    'loop_: while ((dst) > (buffer))
        && ((((*dst.offset((-1_i32) as isize)) as i32) == ((' ' as c_char) as i32))
            || (((*dst.offset((-1_i32) as isize)) as i32) == (('\t' as c_char) as i32)))
    {
        dst.postfix_dec();
    }
    (*dst) = ('\0' as c_char);
}
pub unsafe fn profile_strcpy_4(
    mut dest: *mut c_char,
    mut src: *const c_char,
) -> *mut c_char {
    let mut start: *mut c_char = dest;
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*dest.postfix_inc())) {
        (__tmp_1, __tmp_2) => {
            (*__tmp_2) = __tmp_1;
            (*__tmp_2)
        }
    }) as i32)
        != (('\0' as c_char) as i32))
    {}
    return start;
}
pub unsafe fn Read_Private_Config_Struct(
    mut profile: *mut c_char,
    mut config: *mut NewConfigType,
) -> bool {
    (*config).DigitCard =
        (unsafe { WWGetPrivateProfileHex(c"Sound".as_ptr(), c"Card".as_ptr(), profile) });
    (*config).IRQ =
        ((unsafe { WWGetPrivateProfileInt(c"Sound".as_ptr(), c"IRQ".as_ptr(), 0, profile) })
            as u32);
    (*config).DMA =
        ((unsafe { WWGetPrivateProfileInt(c"Sound".as_ptr(), c"DMA".as_ptr(), 0, profile) })
            as u32);
    (*config).Port =
        (unsafe { WWGetPrivateProfileHex(c"Sound".as_ptr(), c"Port".as_ptr(), profile) });
    (*config).BitsPerSample = ((unsafe {
        WWGetPrivateProfileInt(c"Sound".as_ptr(), c"BitsPerSample".as_ptr(), 0, profile)
    }) as u32);
    (*config).Channels =
        ((unsafe { WWGetPrivateProfileInt(c"Sound".as_ptr(), c"Channels".as_ptr(), 0, profile) })
            as u32);
    (*config).Reverse =
        ((unsafe { WWGetPrivateProfileInt(c"Sound".as_ptr(), c"Reverse".as_ptr(), 0, profile) })
            != 0);
    (*config).Speed =
        ((unsafe { WWGetPrivateProfileInt(c"Sound".as_ptr(), c"Speed".as_ptr(), 0, profile) })
            as u32);
    (unsafe {
        WWGetPrivateProfileString(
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
pub unsafe fn WWGetPrivateProfileHex(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut profile: *mut c_char,
) -> u32 {
    let mut buffer: [c_char; 16] = [(0 as c_char); 16];
    let mut card: u32 = 0_u32;
    {
        let mut __tmp_3 = { (buffer.as_mut_ptr() as *mut c_void) };
        let mut byte_0 = __tmp_3 as *mut u8;
        for offset in 0..15_usize {
            *byte_0.offset(offset as isize) = (('0' as c_char) as i32) as u8;
        }
        __tmp_3
    };
    buffer[(15) as usize] = ('\0' as c_char);
    (unsafe {
        WWGetPrivateProfileString(
            section,
            entry,
            c"0".as_ptr(),
            buffer.as_mut_ptr(),
            15,
            profile,
        )
    });
    if ((cnc_strlen((buffer.as_mut_ptr()).cast_const())) > (0_usize)) {
        (unsafe { profile_sscanf_hex((buffer.as_mut_ptr()).cast_const(), &mut card); });
    } else {
        card = 0_u32;
    }
    return (card);
}
pub unsafe fn WWGetPrivateProfileInt(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: i32,
    mut profile: *mut c_char,
) -> i32 {
    let mut buffer: [c_char; 16] = [(0 as c_char); 16];
    (unsafe {
        cnc_sprintf(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(def).into()]),
        )
    });
    (unsafe {
        let _def: *const c_char = (buffer.as_mut_ptr()).cast_const();
        let _retbuffer: *mut c_char = buffer.as_mut_ptr();
        WWGetPrivateProfileString(section, entry, _def, _retbuffer, 15, profile)
    });
    return (unsafe { cnc_atoi((buffer.as_mut_ptr()).cast_const()) });
}
pub unsafe fn WWWritePrivateProfileInt(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut value: i32,
    mut profile: *mut c_char,
) -> bool {
    let mut buffer: [c_char; 250] = [(0 as c_char); 250];
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    (unsafe {
        cnc_sprintf(
            buffer.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(value).into()]),
        )
    });
    return (unsafe {
        WWWritePrivateProfileString(section, entry, (buffer.as_mut_ptr()).cast_const(), profile)
    });
}
pub unsafe fn WWGetPrivateProfileString(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> *mut c_char {
    let mut workptr: *mut c_char = std::ptr::null_mut();
    let mut altworkptr: *mut c_char = std::ptr::null_mut();
    let mut sec: [c_char; 50] = [(0 as c_char); 50];
    let mut retval: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    let mut c2: c_char = (0 as c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { cnc_strncpy(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        cnc_sprintf(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([CrtArg::Str(section)]),
        )
    });
    (unsafe { strupr_2(sec.as_mut_ptr()) });
    len = ((cnc_strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            memicmp_0(
                (workptr as *const c_void),
                (sec.as_mut_ptr() as *const c_void),
                (len as usize),
            )
        }) == (0))
            && ((c as i32) == (('\n' as c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop__2: while ((unsafe { cnc_isspace(((*workptr) as i32)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
            'loop__3: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((cnc_strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((cnc_strlen(entry)) as i32);
                'loop__4: while true {
                    workptr = (unsafe { cnc_strchr(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe {
                        memicmp_0(
                            (workptr as *const c_void),
                            (entry as *const c_void),
                            (entrylen as usize),
                        )
                    }) == (0))
                        && ((c as i32) == (('\n' as c_char) as i32)))
                        && (((c2 as i32) == (('=' as c_char) as i32))
                            || ((unsafe { cnc_isspace((c2 as i32)) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { cnc_strchr(workptr, (('\r' as c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop__5: while ((unsafe { cnc_isspace(((*workptr) as i32)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_4 = { (retbuffer as *mut c_void) };
                                let mut __tmp_5 = { (workptr as *const c_void) };
                                let mut __tmp_6 = { (len as usize) };
                                if __tmp_6 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                                }
                                __tmp_4
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as c_char);
                            (unsafe { strtrim_3(retbuffer) });
                        }
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop__6: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = 0_i32;
                            length = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_7 = { (retbuffer as *mut c_void) };
                                    let mut __tmp_8 = { (workptr as *const c_void) };
                                    let mut __tmp_9 = { (length as usize) };
                                    if __tmp_9 != 0 {
                                        ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, __tmp_9)
                                    }
                                    __tmp_7
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as c_char);
                                (unsafe { strtrim_3(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (cnc_strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { cnc_strchr(altworkptr, (('\n' as c_char) as i32)) });
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
                }
                break;
            }
        } else {
            workptr.postfix_inc();
        };
    }
    return (retval);
}
pub unsafe fn WWWritePrivateProfileString(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut string: *const c_char,
    mut profile: *mut c_char,
) -> bool {
    let mut buffer: [c_char; 250] = [(0 as c_char); 250];
    let mut offset: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString(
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
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([CrtArg::Str(section)]),
            )
        });
        (unsafe { profile_strcat(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { cnc_strchr(offset, (('[' as c_char) as i32)) });
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (unsafe {
                    cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                });
            } else {
                next = offset.offset((cnc_strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { profile_strcpy_4(offset, (next).cast_const()) });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString(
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
        eol = ((profile_strcspn((offset).cast_const(), c"\n".as_ptr())) as i32);
        if (eol != 0) {
            (unsafe {
                let _dest: *mut c_char = offset;
                let _src: *const c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                profile_strcpy_4(_dest, _src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString(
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
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),
            )
        });
        (unsafe { profile_memmove((offset.offset((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as isize) as *mut c_char), offset, (cnc_strlen((offset).cast_const())).wrapping_add(1)); });
        {
            let mut __tmp_13 = { (offset as *mut c_void) };
            let mut __tmp_14 = { (buffer.as_mut_ptr() as *const c_void) };
            let mut __tmp_15 = { cnc_strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
            }
            __tmp_13
        };
    }
    return (true);
}

// ---------------------------------------------------------------------------
// The C-library calls the shim does not carry.
//
// They are the closure's own helper seam, not the module's API: the C++ side
// resolves the same names to glibc, and the differential harness drives both
// through the same buffers. `strncasecmp` stops at a NUL byte, so the
// comparison does too -- that is the glibc behaviour the C++ side gets, and a
// loop that kept reading past NUL would compare bytes the shipped code never
// saw.
// ---------------------------------------------------------------------------
unsafe fn profile_strncasecmp(
    mut a: *const c_char,
    mut b: *const c_char,
    n: usize,
) -> i32 {
    let mut i = 0usize;
    while i < n {
        let ca = *a.add(i) as u8;
        let cb = *b.add(i) as u8;
        if ca == 0 && cb == 0 {
            return 0;
        }
        let la = ca.to_ascii_lowercase();
        let lb = cb.to_ascii_lowercase();
        if la != lb {
            return (la as i32) - (lb as i32);
        }
        i += 1;
    }
    0
}

/// `sscanf(source, "%x", &value)`: skip white space, take an optional sign and
/// an optional `0x` prefix, then hexadecimal digits. Returns 1 when a
/// conversion happened and 0 when there were no digits -- the shipped call
/// ignores the answer, but the shape has to stay the same.
unsafe fn profile_sscanf_hex(source: *const c_char, out: *mut u32) -> i32 {
    let mut p = source as *const u8;
    while cnc_isspace(*p as i32) != 0 {
        p = p.add(1);
    }
    let mut negative = false;
    if *p == b'+' || *p == b'-' {
        negative = *p == b'-';
        p = p.add(1);
    }
    if *p == b'0' && (*p.add(1) == b'x' || *p.add(1) == b'X') {
        p = p.add(2);
    }
    let mut value: u64 = 0;
    let mut any = false;
    loop {
        let digit = match *p {
            d @ b'0'..=b'9' => (d - b'0') as u64,
            d @ b'a'..=b'f' => (d - b'a' + 10) as u64,
            d @ b'A'..=b'F' => (d - b'A' + 10) as u64,
            _ => break,
        };
        any = true;
        value = value.wrapping_mul(16).wrapping_add(digit);
        p = p.add(1);
    }
    if !any {
        return 0;
    }
    *out = if negative {
        (0u64.wrapping_sub(value)) as u32
    } else {
        value as u32
    };
    1
}

/// `strcspn(s, reject)`: the number of leading bytes that are not in `reject`.
unsafe fn profile_strcspn(s: *const c_char, reject: *const c_char) -> usize {
    let mut n = 0usize;
    while *s.add(n) != 0 {
        let mut r = reject;
        let mut hit = false;
        while *r != 0 {
            if *r == *s.add(n) {
                hit = true;
                break;
            }
            r = r.add(1);
        }
        if hit {
            break;
        }
        n += 1;
    }
    n
}

/// `strcat(dest, src)`: append `src`'s bytes, NUL included, at `dest`'s end.
unsafe fn profile_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut end = dest;
    while *end != 0 {
        end = end.add(1);
    }
    let mut p = src;
    loop {
        *end = *p;
        if *p == 0 {
            break;
        }
        end = end.add(1);
        p = p.add(1);
    }
    dest
}

/// `memmove` for the one insertion site whose ranges overlap: making room for
/// the new entry shifts the tail to the right, so cpp2rust's usual
/// `copy_nonoverlapping` lowering is wrong there (and the debug profile's
/// precondition check aborts on it).
unsafe fn profile_memmove(dest: *mut c_char, src: *const c_char, n: usize) -> *mut c_char {
    std::ptr::copy(src, dest, n);
    dest
}

pub unsafe fn __cpp2rust_init_globals() {}
