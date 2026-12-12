use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone, Default)]
pub struct CompHeaderType {
    pub Method: c_char,
    pub pad: c_char,
    pub Size: i32,
    pub Skip: i16,
}
#[repr(C)]

pub struct BufferClass {
    pub Buffer: *mut c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = buffer;
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
pub unsafe fn Add_Long_To_Pointer(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Files_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Files_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Files_1_SyncCell<T> {}
unsafe impl<T> Send for Files_1_SyncCell<T> {}

unsafe fn __static_init_Files_1() -> Files_1_SyncCell<[*mut c_void; 16]> {
    Files_1_SyncCell(unsafe {  [std::ptr::null_mut(); 16]
    })
}

/// The static, initialised exactly once.
pub static Files_1: std::sync::OnceLock<Files_1_SyncCell<[*mut c_void; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Files_1_get() -> &'static [*mut c_void; 16] {
    &Files_1.get_or_init(|| unsafe { __static_init_Files_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Files_1_get_mut() -> &'static mut [*mut c_void; 16] {
    let cell = Files_1.get_or_init(|| unsafe { __static_init_Files_1() });
    &mut (*(cell as *const Files_1_SyncCell<[*mut c_void; 16]> as *mut Files_1_SyncCell<[*mut c_void; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LCWCalls_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LCWCalls_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LCWCalls_2_SyncCell<T> {}
unsafe impl<T> Send for LCWCalls_2_SyncCell<T> {}

unsafe fn __static_init_LCWCalls_2() -> LCWCalls_2_SyncCell<i32> {
    LCWCalls_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LCWCalls_2: std::sync::OnceLock<LCWCalls_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LCWCalls_2_get() -> &'static i32 {
    &LCWCalls_2.get_or_init(|| unsafe { __static_init_LCWCalls_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LCWCalls_2_get_mut() -> &'static mut i32 {
    let cell = LCWCalls_2.get_or_init(|| unsafe { __static_init_LCWCalls_2() });
    &mut (*(cell as *const LCWCalls_2_SyncCell<i32> as *mut LCWCalls_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MemCopyCalls_3_SyncCell<T>(T);
impl<T> std::ops::Deref for MemCopyCalls_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MemCopyCalls_3_SyncCell<T> {}
unsafe impl<T> Send for MemCopyCalls_3_SyncCell<T> {}

unsafe fn __static_init_MemCopyCalls_3() -> MemCopyCalls_3_SyncCell<i32> {
    MemCopyCalls_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MemCopyCalls_3: std::sync::OnceLock<MemCopyCalls_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MemCopyCalls_3_get() -> &'static i32 {
    &MemCopyCalls_3.get_or_init(|| unsafe { __static_init_MemCopyCalls_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MemCopyCalls_3_get_mut() -> &'static mut i32 {
    let cell = MemCopyCalls_3.get_or_init(|| unsafe { __static_init_MemCopyCalls_3() });
    &mut (*(cell as *const MemCopyCalls_3_SyncCell<i32> as *mut MemCopyCalls_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_4_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_4_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_4_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_4() -> OpenCalls_4_SyncCell<i32> {
    OpenCalls_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_4: std::sync::OnceLock<OpenCalls_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_4_get() -> &'static i32 {
    &OpenCalls_4.get_or_init(|| unsafe { __static_init_OpenCalls_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_4_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_4.get_or_init(|| unsafe { __static_init_OpenCalls_4() });
    &mut (*(cell as *const OpenCalls_4_SyncCell<i32> as *mut OpenCalls_4_SyncCell<i32>)).0
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    let mut f: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*OpenCalls_4_get_mut()).postfix_inc();
    f = cnc_fopen(
        file_name,
        (*if ((mode) == (2)) {
            c"wb"
        } else {
            c"rb"
        })
        .as_ptr(),
    );
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*Files_1_get_mut())[(i) as usize])
                .is_null())
            {
                (*Files_1_get_mut())[(i) as usize] = f;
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
        && (!((*Files_1_get_mut())[(handle) as usize])
            .is_null())
    {
        cnc_fclose((*Files_1_get_mut())[(handle) as usize]);
        (*Files_1_get_mut())[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_1_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fread(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_1_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Write_File(mut handle: i32, mut buf: *const c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_1_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fwrite(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_1_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Seek_File(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_1_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    cnc_fseek(
        (*Files_1_get_mut())[(handle) as usize],
        (offset as i64) as i64,
        starting,
    );
    return ((cnc_ftell(
        (*Files_1_get_mut())[(handle) as usize],
    ) as i64) as u32);
}
pub unsafe fn File_Size(mut handle: i32) -> u32 {
    let mut pos: i32 = 0_i32;
    let mut size: i32 = 0_i32;
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_1_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    pos =
        ((cnc_ftell((*Files_1_get_mut())[(handle) as usize])
            as i64) as i32);
    cnc_fseek(
        (*Files_1_get_mut())[(handle) as usize],
        0_i64 as i64,
        2,
    );
    size =
        ((cnc_ftell((*Files_1_get_mut())[(handle) as usize])
            as i64) as i32);
    cnc_fseek(
        (*Files_1_get_mut())[(handle) as usize],
        (pos as i64) as i64,
        0,
    );
    return (size as u32);
}
pub unsafe fn Alloc(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut c_void {
    let mut p: *mut c_void = malloc_unsafe((bytes_to_alloc as usize));
    if (!(p).is_null()) && (((flags as i32) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let mut byte_0 = p as *mut u8;
            for offset in 0..(bytes_to_alloc as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return (p);
}
pub unsafe fn Free(mut pointer: *const c_void) {
    free_unsafe((pointer as *mut c_void));
}
pub unsafe fn Mem_Copy(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut length: u32,
) {
    (*MemCopyCalls_3_get_mut()).postfix_inc();
    {
        let mut __tmp_0 = { (length as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn LCW_Uncompress(
    mut source: *mut c_void,
    mut dest: *mut c_void,
    mut length: u32,
) -> u32 {
    (*LCWCalls_2_get_mut()).postfix_inc();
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
pub unsafe fn CNC_LOAD_W32_TD_Reset() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*Files_1_get_mut())[(i) as usize]).is_null()
            {
                cnc_fclose(
                    (*Files_1_get_mut())[(i) as usize],
                );
            }
            (*Files_1_get_mut())[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*LCWCalls_2_get_mut()) = 0;
    (*MemCopyCalls_3_get_mut()) = 0;
    (*OpenCalls_4_get_mut()) = 0;
}
pub unsafe fn CNC_LOAD_W32_TD_LCWCalls() -> i32 {
    return (*LCWCalls_2_get_mut());
}
pub unsafe fn CNC_LOAD_W32_TD_MemCopyCalls() -> i32 {
    return (*MemCopyCalls_3_get_mut());
}
pub unsafe fn CNC_LOAD_W32_TD_OpenCalls() -> i32 {
    return (*OpenCalls_4_get_mut());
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
pub unsafe fn Load_Data(
    mut name: *const c_char,
    mut ptr: *mut c_void,
    mut size: u32,
) -> u32 {
    let mut fd: i32 = 0_i32;
    fd = (unsafe { Open_File(name, 1) });
    size = ((unsafe { Read_File(fd, ptr, size) }) as u32);
    (unsafe { Close_File(fd) });
    return (size);
}
pub unsafe fn Write_Data(
    mut name: *const c_char,
    mut ptr: *mut c_void,
    mut size: u32,
) -> u32 {
    let mut fd: i32 = 0_i32;
    fd = (unsafe { Open_File(name, 2) });
    size = ((unsafe { Write_File(fd, (ptr).cast_const(), size) }) as u32);
    (unsafe { Close_File(fd) });
    return (size);
}
pub unsafe fn Load_Alloc_Data(
    mut name: *const c_char,
    mut flags: MemoryFlagType,
) -> *mut c_void {
    let mut fd: i32 = 0_i32;
    let mut size: u32 = 0_u32;
    let mut buffer: *mut c_void = std::ptr::null_mut();
    fd = (unsafe { Open_File(name, 1) });
    size = (unsafe { File_Size(fd) });
    buffer = (unsafe { Alloc(size, flags) });
    if !(buffer).is_null() {
        (unsafe { Read_File(fd, buffer, size) });
    }
    (unsafe { Close_File(fd) });
    return (buffer);
}
pub unsafe fn Load_Uncompress(
    mut file: *const c_char,
    uncomp_buff: *mut BufferClass,
    dest_buff: *mut BufferClass,
    mut reserved_data: *mut c_void,
) -> u32 {
    let mut fd: i32 = 0_i32;
    let mut isize: u32 = 0_u32;
    let mut skipsize: u32 = 0_u32;
    let mut uncomp_ptr: *mut c_void = std::ptr::null_mut();
    let mut newuncomp_ptr: *mut c_char = std::ptr::null_mut();
    uncomp_ptr = (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) });
    fd = (unsafe { Open_File(file, 1) });
    (unsafe {
        Read_File(
            fd,
            (((&mut isize as *mut u32) as *mut c_char) as *mut c_void),
            2_u32,
        )
    });
    (unsafe { Read_File(fd, uncomp_ptr, 8_u32) });
    isize = (isize).wrapping_sub(8_u32);
    skipsize = ((*((uncomp_ptr as *mut i16).offset((3) as isize))) as u32);
    if (!(reserved_data).is_null()) && (skipsize != 0) {
        (unsafe { Read_File(fd, reserved_data, (skipsize as u32)) });
    } else {
        (unsafe { Seek_File(fd, (skipsize as i32), 1) });
    }
    (*((uncomp_ptr as *mut i16).offset((3) as isize))) = 0_i16;
    isize = (isize).wrapping_sub(skipsize);
    newuncomp_ptr = ((unsafe {
        let _ptr: *const c_void =
            (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) }).cast_const();
        let _size: i32 = ((((unsafe { BufferClass::Get_Size(&raw mut (*uncomp_buff)) }) as i64)
            - ((isize as i64) + (8_i64))) as i32);
        Add_Long_To_Pointer(_ptr, _size)
    }) as *mut c_char);
    (unsafe {
        Mem_Copy(
            (uncomp_ptr).cast_const(),
            (newuncomp_ptr as *mut c_void),
            8_u32,
        )
    });
    (unsafe {
        Read_File(
            fd,
            (newuncomp_ptr.offset((8) as isize) as *mut c_void),
            (isize as u32),
        )
    });
    (unsafe { Close_File(fd) });
    return (unsafe {
        Uncompress_Data(
            (newuncomp_ptr as *const c_void),
            (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) }),
        )
    });
}
pub unsafe fn Uncompress_Data(
    mut src: *const c_void,
    mut dst: *mut c_void,
) -> u32 {
    let mut skip: u32 = 0_u32;
    let mut method: CompressionType = 0_u32;
    let mut uncomp_size: u32 = 0u32;
    if (!(!(src).is_null())) || (!(!(dst).is_null())) {
        return 0u32;
    }
    uncomp_size = ((*(src as *mut CompHeaderType)).Size as u32);
    skip = ((*(src as *mut CompHeaderType)).Skip as u32);
    method = (((*(src as *mut CompHeaderType)).Method) as CompressionType);
    src = (unsafe {
        Add_Long_To_Pointer(
            (src as *mut c_void).cast_const(),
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
                (unsafe { LCW_Uncompress((src as *mut c_void), dst, uncomp_size) });
                break 'switch;
            }
            _ => {
                (unsafe {
                    Mem_Copy((src as *mut c_void).cast_const(), dst, uncomp_size)
                });
                break 'switch;
            }
        }
    };
    return (uncomp_size);
}
pub unsafe fn __cpp2rust_init_globals() {
    *Files_1_get();
    *LCWCalls_2_get();
    *MemCopyCalls_3_get();
    *OpenCalls_4_get();
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
