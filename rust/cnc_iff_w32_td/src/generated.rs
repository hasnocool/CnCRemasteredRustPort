use std::ffi::{c_char, c_void};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Files_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Files_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Files_0_SyncCell<T> {}
unsafe impl<T> Send for Files_0_SyncCell<T> {}

unsafe fn __static_init_Files_0() -> Files_0_SyncCell<[*mut c_void; 16]> {
    Files_0_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static Files_0: std::sync::OnceLock<Files_0_SyncCell<[*mut c_void; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Files_0_get() -> &'static [*mut c_void; 16] {
    &Files_0.get_or_init(|| unsafe { __static_init_Files_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Files_0_get_mut() -> &'static mut [*mut c_void; 16] {
    let cell = Files_0.get_or_init(|| unsafe { __static_init_Files_0() });
    &mut (*(cell as *const Files_0_SyncCell<[*mut c_void; 16]> as *mut Files_0_SyncCell<[*mut c_void; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_1_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_1_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_1_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_1() -> OpenCalls_1_SyncCell<i32> {
    OpenCalls_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_1: std::sync::OnceLock<OpenCalls_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_1_get() -> &'static i32 {
    &OpenCalls_1.get_or_init(|| unsafe { __static_init_OpenCalls_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_1_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_1.get_or_init(|| unsafe { __static_init_OpenCalls_1() });
    &mut (*(cell as *const OpenCalls_1_SyncCell<i32> as *mut OpenCalls_1_SyncCell<i32>)).0
}
pub unsafe fn Reverse_Long(mut number: i64) -> i64 {
    let mut n: u64 = (number as u64);
    let mut r: u64 = ((((((n) & (255_u64)) << (24)) | (((n) & (65280_u64)) << (8)))
        | (((n) & (16711680_u64)) >> (8)))
        | (((n) & (4278190080_u64)) >> (24)));
    return (r as i64);
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    let mut f: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*OpenCalls_1_get_mut()).postfix_inc();
    if ((mode) == (2)) {
        f = cnc_fopen(file_name, c"r+b".as_ptr());
        if !(!(f).is_null()) {
            f = cnc_fopen(file_name, c"w+b".as_ptr());
        }
    } else {
        f = cnc_fopen(file_name, c"rb".as_ptr());
    }
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*Files_0_get_mut())[(i) as usize])
                .is_null())
            {
                (*Files_0_get_mut())[(i) as usize] = f;
                return (i);
            }
        }
        i.postfix_inc();
    }
    cnc_fclose(f);
    return (-1_i32);
}
pub unsafe fn Close_File(mut handle: i32) {
    if (((handle) >= (0)) && ((handle) < (16)))
        && (!((*Files_0_get_mut())[(handle) as usize])
            .is_null())
    {
        cnc_fclose((*Files_0_get_mut())[(handle) as usize]);
        (*Files_0_get_mut())[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File(mut handle: i32, mut buf: *mut c_void, mut bytes: u64) -> i64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_0_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as i64);
    }
    return ((cnc_fread(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_0_get_mut())[(handle) as usize],
    )) as i64);
}
pub unsafe fn Write_File(mut handle: i32, mut buf: *const c_void, mut bytes: u64) -> i64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_0_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as i64);
    }
    return ((cnc_fwrite(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_0_get_mut())[(handle) as usize],
    )) as i64);
}
pub unsafe fn Seek_File(mut handle: i32, mut offset: i64, mut starting: i32) -> u64 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_0_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as u64);
    }
    cnc_fseek(
        (*Files_0_get_mut())[(handle) as usize],
        offset as i64,
        starting,
    );
    return ((cnc_ftell(
        (*Files_0_get_mut())[(handle) as usize],
    ) as i64) as u64);
}
pub unsafe fn CNC_IFF_W32_TD_Reset() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*Files_0_get_mut())[(i) as usize]).is_null()
            {
                cnc_fclose(
                    (*Files_0_get_mut())[(i) as usize],
                );
            }
            (*Files_0_get_mut())[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*OpenCalls_1_get_mut()) = 0;
}
pub unsafe fn CNC_IFF_W32_TD_OpenCalls() -> i32 {
    return (*OpenCalls_1_get_mut());
}
pub unsafe fn MIN_10(mut a: u64, mut b: u64) -> u64 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn Open_Iff_File(mut filename: *const c_char) -> i32 {
    let mut fh: i32 = 0_i32;
    let mut type_: i64 = 0_i64;
    fh = (unsafe { Open_File(filename, 1) });
    (unsafe { Read_File(fh, ((&mut type_ as *mut i64) as *mut c_void), 4_u64) });
    if ((type_)
        == (((((('M' as c_char) as i64) << (24))
            | ((('R' as c_char) as i64) << (16)))
            | ((('O' as c_char) as i64) << (8)))
            | (('F' as c_char) as i64)))
    {
        (unsafe { Seek_File(fh, 4_i64, 1) });
    } else {
        (unsafe { Close_File(fh) });
        fh = -1_i32;
    }
    return fh;
}
pub unsafe fn Close_Iff_File(mut fh: i32) {
    if ((fh) != (-1_i32)) {
        (unsafe { Close_File(fh) });
    }
}
pub unsafe fn Get_Iff_Chunk_Size(mut fh: i32, mut id: i64) -> u64 {
    let mut form: i64 = 0_i64;
    let mut chunksize: i64 = 0_i64;
    let mut first_iteration: c_char = (0 as c_char);
    first_iteration = (1 as c_char);
    'loop_: while true {
        if ((unsafe { Read_File(fh, ((&mut form as *mut i64) as *mut c_void), 4_u64) })
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if ((unsafe {
            Read_File(
                fh,
                (((&mut chunksize as *mut i64) as *mut c_char) as *mut c_void),
                4_u64,
            )
        }) != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = (unsafe { Reverse_Long(chunksize) });
        if ((id) == (form)) {
            (unsafe { Seek_File(fh, -8_i64, 1) });
            return ((chunksize) as u64);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File(fh, 12_i64, 0) });
                first_iteration = (0 as c_char);
            } else {
                chunksize = (((chunksize) + (1_i64)) & (4294967294_i64));
                (unsafe { Seek_File(fh, chunksize, 1) });
            }
        };
    }
    return ((0_i64) as u64);
}
pub unsafe fn Read_Iff_Chunk(
    mut fh: i32,
    mut id: i64,
    mut buffer: *mut c_void,
    mut maxsize: u64,
) -> u64 {
    let mut form: i64 = 0_i64;
    let mut chunksize: u64 = 0_u64;
    let mut first_iteration: c_char = (0 as c_char);
    first_iteration = (1 as c_char);
    'loop_: while true {
        if ((unsafe { Read_File(fh, ((&mut form as *mut i64) as *mut c_void), 4_u64) })
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if ((unsafe {
            Read_File(
                fh,
                (((&mut chunksize as *mut u64) as *mut c_char) as *mut c_void),
                4_u64,
            )
        }) != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = ((unsafe { Reverse_Long((chunksize as i64)) }) as u64);
        if ((id) == (form)) {
            maxsize = (unsafe { MIN_10(maxsize, chunksize) });
            (unsafe { Read_File(fh, buffer, maxsize) });
            chunksize = (((chunksize).wrapping_add(1_u64)) & (4294967294_u64));
            if ((maxsize) < (chunksize)) {
                (unsafe {
                    Seek_File(
                        fh,
                        (((chunksize).wrapping_sub(maxsize)) as i64),
                        1,
                    )
                });
            }
            return (maxsize);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File(fh, 12_i64, 0) });
                first_iteration = (0 as c_char);
            } else {
                chunksize = (((chunksize).wrapping_add(1_u64)) & (4294967294_u64));
                (unsafe { Seek_File(fh, (chunksize as i64), 1) });
            }
        };
    }
    return ((0_i64) as u64);
}
pub unsafe fn Write_Iff_Chunk(
    mut file: i32,
    mut id: i64,
    mut buffer: *mut c_void,
    mut length: i64,
) {
    let mut pos: i64 = 0_i64;
    let mut oldpos: i64 = 0_i64;
    let mut endpos: i64 = 0_i64;
    let mut value: i64 = 0_i64;
    let mut odd: i32 = 0_i32;
    let mut pad: c_char = (0 as c_char);
    pos = ((unsafe { Seek_File(file, 0_i64, 1) }) as i64);
    endpos = ((unsafe { Seek_File(file, 0_i64, 2) }) as i64);
    (unsafe { Seek_File(file, pos, 0) });
    if (length != 0) {
        value = id;
        odd = (((length as i16) as i32) & (1));
        (unsafe {
            Write_File(
                file,
                ((&mut value as *mut i64) as *const c_void),
                4_u64,
            )
        });
        oldpos = ((unsafe { Seek_File(file, 0_i64, 1) }) as i64);
        (unsafe {
            Write_File(
                file,
                ((&mut value as *mut i64) as *const c_void),
                4_u64,
            )
        });
        (unsafe { Write_File(file, (buffer).cast_const(), (length as u64)) });
        pos = ((unsafe { Seek_File(file, 0_i64, 1) }) as i64);
        if (odd != 0) {
            (unsafe {
                Write_File(
                    file,
                    ((&mut pad as *mut c_char) as *const c_void),
                    1_u64,
                )
            });
        }
        (unsafe { Seek_File(file, oldpos, 0) });
        value = (unsafe { Reverse_Long((((pos) - (oldpos)) - (4_i64))) });
        (unsafe {
            Write_File(
                file,
                ((&mut value as *mut i64) as *const c_void),
                4_u64,
            )
        });
        if ((endpos) < (pos)) {
            (unsafe { Seek_File(file, 4_i64, 0) });
            value = (unsafe { Reverse_Long((((pos) + (odd as i64)) - (8_i64))) });
            (unsafe {
                Write_File(
                    file,
                    ((&mut value as *mut i64) as *const c_void),
                    4_u64,
                )
            });
        }
        (unsafe { Seek_File(file, 0_i64, 2) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *Files_0_get();
    *OpenCalls_1_get();
}
