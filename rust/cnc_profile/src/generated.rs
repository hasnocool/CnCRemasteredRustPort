use std::ffi::{c_char, c_void};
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WriteBinBuffer_5_SyncCell<T>(T);
impl<T> std::ops::Deref for WriteBinBuffer_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WriteBinBuffer_5_SyncCell<T> {}
unsafe impl<T> Send for WriteBinBuffer_5_SyncCell<T> {}

unsafe fn __static_init_WriteBinBuffer_5() -> WriteBinBuffer_5_SyncCell<*mut c_char> {
    WriteBinBuffer_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WriteBinBuffer_5: std::sync::OnceLock<WriteBinBuffer_5_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBuffer_5_get() -> &'static *mut c_char {
    &WriteBinBuffer_5.get_or_init(|| unsafe { __static_init_WriteBinBuffer_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBuffer_5_get_mut() -> &'static mut *mut c_char {
    let cell = WriteBinBuffer_5.get_or_init(|| unsafe { __static_init_WriteBinBuffer_5() });
    &mut (*(cell as *const WriteBinBuffer_5_SyncCell<*mut c_char> as *mut WriteBinBuffer_5_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WriteBinBufferLen_6_SyncCell<T>(T);
impl<T> std::ops::Deref for WriteBinBufferLen_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WriteBinBufferLen_6_SyncCell<T> {}
unsafe impl<T> Send for WriteBinBufferLen_6_SyncCell<T> {}

unsafe fn __static_init_WriteBinBufferLen_6() -> WriteBinBufferLen_6_SyncCell<i32> {
    WriteBinBufferLen_6_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WriteBinBufferLen_6: std::sync::OnceLock<WriteBinBufferLen_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferLen_6_get() -> &'static i32 {
    &WriteBinBufferLen_6.get_or_init(|| unsafe { __static_init_WriteBinBufferLen_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferLen_6_get_mut() -> &'static mut i32 {
    let cell = WriteBinBufferLen_6.get_or_init(|| unsafe { __static_init_WriteBinBufferLen_6() });
    &mut (*(cell as *const WriteBinBufferLen_6_SyncCell<i32> as *mut WriteBinBufferLen_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WriteBinBufferPos_7_SyncCell<T>(T);
impl<T> std::ops::Deref for WriteBinBufferPos_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WriteBinBufferPos_7_SyncCell<T> {}
unsafe impl<T> Send for WriteBinBufferPos_7_SyncCell<T> {}

unsafe fn __static_init_WriteBinBufferPos_7() -> WriteBinBufferPos_7_SyncCell<i32> {
    WriteBinBufferPos_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WriteBinBufferPos_7: std::sync::OnceLock<WriteBinBufferPos_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferPos_7_get() -> &'static i32 {
    &WriteBinBufferPos_7.get_or_init(|| unsafe { __static_init_WriteBinBufferPos_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferPos_7_get_mut() -> &'static mut i32 {
    let cell = WriteBinBufferPos_7.get_or_init(|| unsafe { __static_init_WriteBinBufferPos_7() });
    &mut (*(cell as *const WriteBinBufferPos_7_SyncCell<i32> as *mut WriteBinBufferPos_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WriteBinBufferMax_8_SyncCell<T>(T);
impl<T> std::ops::Deref for WriteBinBufferMax_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WriteBinBufferMax_8_SyncCell<T> {}
unsafe impl<T> Send for WriteBinBufferMax_8_SyncCell<T> {}

unsafe fn __static_init_WriteBinBufferMax_8() -> WriteBinBufferMax_8_SyncCell<i32> {
    WriteBinBufferMax_8_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WriteBinBufferMax_8: std::sync::OnceLock<WriteBinBufferMax_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferMax_8_get() -> &'static i32 {
    &WriteBinBufferMax_8.get_or_init(|| unsafe { __static_init_WriteBinBufferMax_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WriteBinBufferMax_8_get_mut() -> &'static mut i32 {
    let cell = WriteBinBufferMax_8.get_or_init(|| unsafe { __static_init_WriteBinBufferMax_8() });
    &mut (*(cell as *const WriteBinBufferMax_8_SyncCell<i32> as *mut WriteBinBufferMax_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadBinBuffer_9_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadBinBuffer_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadBinBuffer_9_SyncCell<T> {}
unsafe impl<T> Send for ReadBinBuffer_9_SyncCell<T> {}

unsafe fn __static_init_ReadBinBuffer_9() -> ReadBinBuffer_9_SyncCell<*mut c_char> {
    ReadBinBuffer_9_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ReadBinBuffer_9: std::sync::OnceLock<ReadBinBuffer_9_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBuffer_9_get() -> &'static *mut c_char {
    &ReadBinBuffer_9.get_or_init(|| unsafe { __static_init_ReadBinBuffer_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBuffer_9_get_mut() -> &'static mut *mut c_char {
    let cell = ReadBinBuffer_9.get_or_init(|| unsafe { __static_init_ReadBinBuffer_9() });
    &mut (*(cell as *const ReadBinBuffer_9_SyncCell<*mut c_char> as *mut ReadBinBuffer_9_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadBinBufferLen_10_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadBinBufferLen_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadBinBufferLen_10_SyncCell<T> {}
unsafe impl<T> Send for ReadBinBufferLen_10_SyncCell<T> {}

unsafe fn __static_init_ReadBinBufferLen_10() -> ReadBinBufferLen_10_SyncCell<i32> {
    ReadBinBufferLen_10_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReadBinBufferLen_10: std::sync::OnceLock<ReadBinBufferLen_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferLen_10_get() -> &'static i32 {
    &ReadBinBufferLen_10.get_or_init(|| unsafe { __static_init_ReadBinBufferLen_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferLen_10_get_mut() -> &'static mut i32 {
    let cell = ReadBinBufferLen_10.get_or_init(|| unsafe { __static_init_ReadBinBufferLen_10() });
    &mut (*(cell as *const ReadBinBufferLen_10_SyncCell<i32> as *mut ReadBinBufferLen_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadBinBufferPos_11_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadBinBufferPos_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadBinBufferPos_11_SyncCell<T> {}
unsafe impl<T> Send for ReadBinBufferPos_11_SyncCell<T> {}

unsafe fn __static_init_ReadBinBufferPos_11() -> ReadBinBufferPos_11_SyncCell<i32> {
    ReadBinBufferPos_11_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReadBinBufferPos_11: std::sync::OnceLock<ReadBinBufferPos_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferPos_11_get() -> &'static i32 {
    &ReadBinBufferPos_11.get_or_init(|| unsafe { __static_init_ReadBinBufferPos_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferPos_11_get_mut() -> &'static mut i32 {
    let cell = ReadBinBufferPos_11.get_or_init(|| unsafe { __static_init_ReadBinBufferPos_11() });
    &mut (*(cell as *const ReadBinBufferPos_11_SyncCell<i32> as *mut ReadBinBufferPos_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadBinBufferMax_12_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadBinBufferMax_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadBinBufferMax_12_SyncCell<T> {}
unsafe impl<T> Send for ReadBinBufferMax_12_SyncCell<T> {}

unsafe fn __static_init_ReadBinBufferMax_12() -> ReadBinBufferMax_12_SyncCell<i32> {
    ReadBinBufferMax_12_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReadBinBufferMax_12: std::sync::OnceLock<ReadBinBufferMax_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferMax_12_get() -> &'static i32 {
    &ReadBinBufferMax_12.get_or_init(|| unsafe { __static_init_ReadBinBufferMax_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadBinBufferMax_12_get_mut() -> &'static mut i32 {
    let cell = ReadBinBufferMax_12.get_or_init(|| unsafe { __static_init_ReadBinBufferMax_12() });
    &mut (*(cell as *const ReadBinBufferMax_12_SyncCell<i32> as *mut ReadBinBufferMax_12_SyncCell<i32>)).0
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
        for offset in 0..::std::mem::size_of::<[c_char; 16]>() {
            *byte_0.offset(offset as isize) = (('0' as c_char) as i32) as u8;
        }
        __tmp_3
    };
    buffer[((::std::mem::size_of::<[c_char; 16]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
    (unsafe {
        let _retbuffer: *mut c_char = buffer.as_mut_ptr();
        let _retlen: i32 = (::std::mem::size_of::<[c_char; 16]>() as i32);
        WWGetPrivateProfileString(
            section,
            entry,
            c"0".as_ptr(),
            _retbuffer,
            _retlen,
            (profile).cast_const(),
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
        let _retlen: i32 =
            (((::std::mem::size_of::<[c_char; 16]>() as usize).wrapping_sub(1_usize)) as i32);
        WWGetPrivateProfileString(
            section,
            entry,
            _def,
            _retbuffer,
            _retlen,
            (profile).cast_const(),
        )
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
    mut profile: *const c_char,
) -> *mut c_char {
    let mut workptr: *const c_char = std::ptr::null();
    let mut altworkptr: *mut c_char = std::ptr::null_mut();
    let mut sec: [c_char; 50] = [(0 as c_char); 50];
    let mut retval: *const c_char = std::ptr::null();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    let mut c2: c_char = (0 as c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        (*retbuffer.offset((0) as isize)) = ('\0' as c_char);
        if ((retlen) > (1)) || ((retlen) == (0)) {
            (*retbuffer.offset((1) as isize)) = ('\0' as c_char);
        }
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
        workptr = (cnc_strchr(workptr, (('[' as c_char) as i32)) as *const c_char);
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
            next = ((cnc_strchr(workptr, (('[' as c_char) as i32)) as *const c_char)
                as *mut c_char);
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
                    next = (workptr as *mut c_char)
                        .offset((cnc_strlen(workptr)) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((cnc_strlen(entry)) as i32);
                'loop__4: while true {
                    workptr = (cnc_strchr(workptr, ((*entry) as i32)) as *const c_char);
                    if (!(!(workptr).is_null())) || ((workptr) >= ((next).cast_const())) {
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
                        workptr = (cnc_strchr(workptr, (('=' as c_char) as i32))
                            as *const c_char);
                        if !(workptr).is_null() {
                            altworkptr = ((cnc_strchr(workptr, (('\r' as c_char) as i32))
                                as *const c_char)
                                as *mut c_char);
                        }
                        if ((workptr).is_null()) || (((altworkptr).cast_const()) < (workptr)) {
                            return (retval as *mut c_char);
                        }
                        workptr.postfix_inc();
                        'loop__5: while ((unsafe { cnc_isspace(((*workptr) as i32)) }) != 0) {
                            if ((workptr) >= ((altworkptr).cast_const())) {
                                return (retval as *mut c_char);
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
                        return (retval as *mut c_char);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop__6: while (!(workptr).is_null()) && ((workptr) < ((next).cast_const())) {
                        altworkptr = ((cnc_strchr(workptr, (('=' as c_char) as i32))
                            as *const c_char)
                            as *mut c_char);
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
                                (unsafe { cnc_strchr(altworkptr, (('\n' as c_char) as i32)) })
                                    .cast_const();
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
    return (retval as *mut c_char);
}
pub unsafe fn WWWritePrivateProfileString(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut string: *const c_char,
    mut profile: *mut c_char,
) -> bool {
    let mut buffer: [c_char; 250] = [(0 as c_char); 250];
    let mut offset: *const c_char = std::ptr::null();
    let mut next: *const c_char = std::ptr::null();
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
            (profile).cast_const(),
        )
    })
    .cast_const();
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
        next = (cnc_strchr(offset, (('[' as c_char) as i32)) as *const c_char);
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
                next = (cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                    as *const c_char);
            } else {
                next = offset.offset((cnc_strlen(offset)) as isize);
                break;
            };
        }
        (unsafe {
            profile_strcpy_4(
                (offset as *mut c_char),
                (next as *mut c_char).cast_const(),
            )
        });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString(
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
        eol = ((profile_strcspn(offset, c"\n".as_ptr())) as i32);
        if (eol != 0) {
            (unsafe {
                let _dest: *mut c_char = (offset as *mut c_char);
                let _src: *const c_char = offset.offset((eol) as isize).offset((1) as isize);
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
                (profile).cast_const(),
            )
        })
        .cast_const();
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),
            )
        });
        (unsafe { profile_memmove(((offset as *mut c_char).offset((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as isize)), offset, (cnc_strlen(offset)).wrapping_add(1)); });
        {
            let mut __tmp_13 = { ((offset as *mut c_char) as *mut c_void) };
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
pub unsafe fn Read_Bin_Buffer() -> *mut c_char {
    return (*ReadBinBuffer_9_get_mut());
}
pub unsafe fn Read_Bin_Init(mut buffer: *mut c_char, mut length: i32) -> bool {
    (*ReadBinBuffer_9_get_mut()) = buffer;
    (*ReadBinBufferLen_10_get_mut()) = length;
    (*ReadBinBufferPos_11_get_mut()) = 0;
    (*ReadBinBufferMax_12_get_mut()) = 0;
    return (true);
}
pub unsafe fn Read_Bin_Length(mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*ReadBinBuffer_9_get_mut())) {
        return (-1_i32);
    } else {
        return (*ReadBinBufferMax_12_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_Num(
    mut num: *mut c_void,
    mut length: i32,
    mut buffer: *mut c_char,
) -> bool {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    if ((((buffer) != (*ReadBinBuffer_9_get_mut()))
        || ((length) <= (0)))
        || ((length) > (4)))
        || (((*ReadBinBufferPos_11_get_mut()) + (length))
            >= (*ReadBinBufferLen_10_get_mut()))
    {
        return (false);
    } else {
        ptr = (*ReadBinBuffer_9_get_mut())
            .offset((*ReadBinBufferPos_11_get_mut()) as isize);
        {
            let mut __tmp_16 = { (ptr as *const c_void) };
            let mut __tmp_17 = { (length as usize) };
            if __tmp_17 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_16, num, __tmp_17)
            }
            num
        };
        (*ReadBinBufferPos_11_get_mut()) += length;
        if ((*ReadBinBufferPos_11_get_mut())
            > (*ReadBinBufferMax_12_get_mut()))
        {
            (*ReadBinBufferMax_12_get_mut()) =
                (*ReadBinBufferPos_11_get_mut());
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_Pos(mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*ReadBinBuffer_9_get_mut())) {
        return (-1_i32);
    } else {
        return (*ReadBinBufferPos_11_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_PosSet(mut pos: u32, mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*ReadBinBuffer_9_get_mut())) {
        return (-1_i32);
    } else {
        (*ReadBinBufferPos_11_get_mut()) = (pos as i32);
        return (*ReadBinBufferPos_11_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Read_Bin_String(
    mut string: *mut c_char,
    mut buffer: *mut c_char,
) -> bool {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    let mut length: u8 = 0_u8;
    if ((buffer) != (*ReadBinBuffer_9_get_mut()))
        || ((*ReadBinBufferPos_11_get_mut())
            >= (*ReadBinBufferLen_10_get_mut()))
    {
        return (false);
    } else {
        ptr = (*ReadBinBuffer_9_get_mut())
            .offset((*ReadBinBufferPos_11_get_mut()) as isize);
        length = ((*ptr.postfix_inc()) as u8);
        if ((((*ReadBinBufferPos_11_get_mut())
            + (length as i32))
            + (2))
            <= (*ReadBinBufferLen_10_get_mut()))
        {
            {
                let mut __tmp_18 = { (string as *mut c_void) };
                let mut __tmp_19 = { (ptr as *const c_void) };
                let mut __tmp_20 = { ((((length as i32) + (1)) as u32) as usize) };
                if __tmp_20 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, __tmp_20)
                }
                __tmp_18
            };
            (*ReadBinBufferPos_11_get_mut()) +=
                ((length as i32) + (2));
            if ((*ReadBinBufferPos_11_get_mut())
                > (*ReadBinBufferMax_12_get_mut()))
            {
                (*ReadBinBufferMax_12_get_mut()) =
                    (*ReadBinBufferPos_11_get_mut());
            }
            return (true);
        } else {
            return (false);
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Buffer() -> *mut c_char {
    return (*WriteBinBuffer_5_get_mut());
}
pub unsafe fn Write_Bin_Init(mut buffer: *mut c_char, mut length: i32) -> bool {
    (*WriteBinBuffer_5_get_mut()) = buffer;
    (*WriteBinBufferLen_6_get_mut()) = length;
    (*WriteBinBufferPos_7_get_mut()) = 0;
    (*WriteBinBufferMax_8_get_mut()) = 0;
    return (true);
}
pub unsafe fn Write_Bin_Length(mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*WriteBinBuffer_5_get_mut())) {
        return (-1_i32);
    } else {
        return (*WriteBinBufferMax_8_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Num(
    mut num: *mut c_void,
    mut length: i32,
    mut buffer: *mut c_char,
) -> bool {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    if ((((buffer) != (*WriteBinBuffer_5_get_mut()))
        || ((length) <= (0)))
        || ((length) > (4)))
        || (((*WriteBinBufferPos_7_get_mut()) + (length))
            > (*WriteBinBufferLen_6_get_mut()))
    {
        return (false);
    } else {
        ptr = (*WriteBinBuffer_5_get_mut())
            .offset((*WriteBinBufferPos_7_get_mut()) as isize);
        {
            let mut __tmp_21 = { (ptr as *mut c_void) };
            let mut __tmp_22 = { (num).cast_const() };
            let mut __tmp_23 = { (length as usize) };
            if __tmp_23 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_22, __tmp_21, __tmp_23)
            }
            __tmp_21
        };
        (*WriteBinBufferPos_7_get_mut()) += length;
        if ((*WriteBinBufferPos_7_get_mut())
            > (*WriteBinBufferMax_8_get_mut()))
        {
            (*WriteBinBufferMax_8_get_mut()) =
                (*WriteBinBufferPos_7_get_mut());
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_Pos(mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*WriteBinBuffer_5_get_mut())) {
        return (-1_i32);
    } else {
        return (*WriteBinBufferPos_7_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_PosSet(mut pos: u32, mut buffer: *mut c_char) -> i32 {
    if ((buffer) != (*WriteBinBuffer_5_get_mut())) {
        return (-1_i32);
    } else {
        (*WriteBinBufferPos_7_get_mut()) = (pos as i32);
        return (*WriteBinBufferPos_7_get_mut());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Write_Bin_String(
    mut string: *mut c_char,
    mut length: i32,
    mut buffer: *mut c_char,
) -> bool {
    let mut ptr: *mut c_char = std::ptr::null_mut();
    if ((((buffer) != (*WriteBinBuffer_5_get_mut()))
        || ((length) < (0)))
        || ((length) > (255)))
        || ((((*WriteBinBufferPos_7_get_mut()) + (length))
            + (2))
            > (*WriteBinBufferLen_6_get_mut()))
    {
        return (false);
    } else {
        ptr = (*WriteBinBuffer_5_get_mut())
            .offset((*WriteBinBufferPos_7_get_mut()) as isize);
        (*ptr.postfix_inc()) = (length as c_char);
        {
            let mut __tmp_24 = { (ptr as *mut c_void) };
            let mut __tmp_25 = { (string as *const c_void) };
            let mut __tmp_26 = { (((length) + (1)) as usize) };
            if __tmp_26 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, __tmp_26)
            }
            __tmp_24
        };
        (*WriteBinBufferPos_7_get_mut()) += ((length) + (2));
        if ((*WriteBinBufferPos_7_get_mut())
            > (*WriteBinBufferMax_8_get_mut()))
        {
            (*WriteBinBufferMax_8_get_mut()) =
                (*WriteBinBufferPos_7_get_mut());
        }
        return (true);
    }
    panic!("ub: non-void function does not return a value")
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

pub unsafe fn __cpp2rust_init_globals() {
    *WriteBinBuffer_5_get();
    *WriteBinBufferLen_6_get();
    *WriteBinBufferPos_7_get();
    *WriteBinBufferMax_8_get();
    *ReadBinBuffer_9_get();
    *ReadBinBufferLen_10_get();
    *ReadBinBufferPos_11_get();
    *ReadBinBufferMax_12_get();
}
