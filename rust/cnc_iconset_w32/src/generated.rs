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
#[derive(Copy, Clone, Default)]
pub struct IControl_Type {
    pub Width: i16,
    pub Height: i16,
    pub Count: i16,
    pub Allocated: i16,
    pub MapWidth: i16,
    pub MapHeight: i16,
    pub Size: i32,
    pub Icons: i64,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub ColorMap: i32,
    pub Map: i64,
}
pub unsafe fn Add_Long_To_Pointer_1(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Files_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Files_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Files_2_SyncCell<T> {}
unsafe impl<T> Send for Files_2_SyncCell<T> {}

unsafe fn __static_init_Files_2() -> Files_2_SyncCell<[*mut c_void; 16]> {
    Files_2_SyncCell(unsafe {  [std::ptr::null_mut(); 16]
    })
}

/// The static, initialised exactly once.
pub static Files_2: std::sync::OnceLock<Files_2_SyncCell<[*mut c_void; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Files_2_get() -> &'static [*mut c_void; 16] {
    &Files_2.get_or_init(|| unsafe { __static_init_Files_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Files_2_get_mut() -> &'static mut [*mut c_void; 16] {
    let cell = Files_2.get_or_init(|| unsafe { __static_init_Files_2() });
    &mut (*(cell as *const Files_2_SyncCell<[*mut c_void; 16]> as *mut Files_2_SyncCell<[*mut c_void; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_3_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_3_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_3_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_3() -> OpenCalls_3_SyncCell<i32> {
    OpenCalls_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_3: std::sync::OnceLock<OpenCalls_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_3_get() -> &'static i32 {
    &OpenCalls_3.get_or_init(|| unsafe { __static_init_OpenCalls_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_3_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_3.get_or_init(|| unsafe { __static_init_OpenCalls_3() });
    &mut (*(cell as *const OpenCalls_3_SyncCell<i32> as *mut OpenCalls_3_SyncCell<i32>)).0
}
pub unsafe fn Reverse_Long(mut number: i32) -> i32 {
    let mut n: u32 = (number as u32);
    let mut r: u32 = (((((((n as u64) & (255_u64)) << (24)) | (((n as u64) & (65280_u64)) << (8)))
        | (((n as u64) & (16711680_u64)) >> (8)))
        | (((n as u64) & (4278190080_u64)) >> (24))) as u32);
    return (r as i32);
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    let mut f: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*OpenCalls_3_get_mut()).postfix_inc();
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
            if !(!((*Files_2_get_mut())[(i) as usize])
                .is_null())
            {
                (*Files_2_get_mut())[(i) as usize] = f;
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
        && (!((*Files_2_get_mut())[(handle) as usize])
            .is_null())
    {
        cnc_fclose((*Files_2_get_mut())[(handle) as usize]);
        (*Files_2_get_mut())[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File(mut handle: i32, mut buf: *mut c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_2_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fread(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_2_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Write_File(mut handle: i32, mut buf: *const c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_2_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fwrite(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_2_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Seek_File(mut handle: i32, mut offset: i32, mut starting: i32) -> u32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_2_get_mut())[(handle) as usize])
            .is_null()))
    {
        return ((0) as u32);
    }
    cnc_fseek(
        (*Files_2_get_mut())[(handle) as usize],
        (offset as i64) as i64,
        starting,
    );
    return ((cnc_ftell(
        (*Files_2_get_mut())[(handle) as usize],
    ) as i64) as u32);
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
pub unsafe fn Open_Iff_File(mut filename: *const c_char) -> i32 {
    let mut fh: i32 = 0_i32;
    let mut type_: i32 = 0;
    fh = (unsafe { Open_File(filename, 1) });
    (unsafe { Read_File(fh, ((&mut type_ as *mut i32) as *mut c_void), 4_u32) });
    if ((type_)
        == (((((('M' as c_char) as i32) << (24))
            | ((('R' as c_char) as i32) << (16)))
            | ((('O' as c_char) as i32) << (8)))
            | (('F' as c_char) as i32)))
    {
        (unsafe { Seek_File(fh, 4_i32, 1) });
    } else {
        (unsafe { Close_File(fh) });
        fh = -1_i32;
    }
    return (fh);
}
pub unsafe fn Close_Iff_File(mut fh: i32) {
    if ((fh) != (-1_i32)) {
        (unsafe { Close_File(fh) });
    }
}
pub unsafe fn Get_Iff_Chunk_Size(mut fh: i32, mut id: i32) -> u32 {
    let mut form: i32 = 0;
    let mut chunksize: i32 = 0;
    let mut first_iteration: c_char = (1 as c_char);
    'loop_: while true {
        if (((unsafe { Read_File(fh, ((&mut form as *mut i32) as *mut c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File(
                fh,
                (((&mut chunksize as *mut i32) as *mut c_char) as *mut c_void),
                4_u32,
            )
        }) as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = (unsafe { Reverse_Long(chunksize) });
        if ((id) == (form)) {
            (unsafe { Seek_File(fh, (-8_i64 as i32), 1) });
            return (chunksize as u32);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File(fh, 12_i32, 0) });
                first_iteration = (0 as c_char);
            } else {
                chunksize = (((((chunksize) + (1)) as i64) & (4294967294_i64)) as i32);
                (unsafe { Seek_File(fh, chunksize, 1) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn Read_Iff_Chunk(
    mut fh: i32,
    mut id: i32,
    mut buffer: *mut c_void,
    mut maxsize: u32,
) -> u32 {
    let mut form: i32 = 0;
    let mut chunksize: u32 = 0_u32;
    let mut first_iteration: c_char = (1 as c_char);
    'loop_: while true {
        if (((unsafe { Read_File(fh, ((&mut form as *mut i32) as *mut c_void), 4_u32) })
            as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        if (((unsafe {
            Read_File(
                fh,
                (((&mut chunksize as *mut u32) as *mut c_char) as *mut c_void),
                4_u32,
            )
        }) as i64)
            != (4_i64))
            && (!(first_iteration != 0))
        {
            break;
        }
        chunksize = ((unsafe { Reverse_Long((chunksize as i32)) }) as u32);
        if ((id) == (form)) {
            maxsize = (unsafe { MIN_0(maxsize, chunksize) });
            (unsafe { Read_File(fh, buffer, maxsize) });
            chunksize = (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
            if ((maxsize) < (chunksize)) {
                (unsafe {
                    Seek_File(
                        fh,
                        (((chunksize).wrapping_sub(maxsize)) as i32),
                        1,
                    )
                });
            }
            return (maxsize);
        } else {
            if (first_iteration != 0) {
                (unsafe { Seek_File(fh, 12_i32, 0) });
                first_iteration = (0 as c_char);
            } else {
                chunksize =
                    (((((chunksize).wrapping_add(1_u32)) as i64) & (4294967294_i64)) as u32);
                (unsafe { Seek_File(fh, (chunksize as i32), 1) });
            }
        };
    }
    return ((0_i64) as u32);
}
pub unsafe fn CNC_ICONSET_W32_Reset() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*Files_2_get_mut())[(i) as usize]).is_null()
            {
                cnc_fclose(
                    (*Files_2_get_mut())[(i) as usize],
                );
            }
            (*Files_2_get_mut())[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*OpenCalls_3_get_mut()) = 0;
}
pub unsafe fn CNC_ICONSET_W32_OpenCalls() -> i32 {
    return (*OpenCalls_3_get_mut());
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Misc_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Misc_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Misc_18_SyncCell<T> {}
unsafe impl<T> Send for Misc_18_SyncCell<T> {}

unsafe fn __static_init_Misc_18() -> Misc_18_SyncCell<i32> {
    Misc_18_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static Misc_18: std::sync::OnceLock<Misc_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Misc_18_get() -> &'static i32 {
    &Misc_18.get_or_init(|| unsafe { __static_init_Misc_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Misc_18_get_mut() -> &'static mut i32 {
    let cell = Misc_18.get_or_init(|| unsafe { __static_init_Misc_18() });
    &mut (*(cell as *const Misc_18_SyncCell<i32> as *mut Misc_18_SyncCell<i32>)).0
}
pub unsafe fn Load_Icon_Set(
    mut filename: *const c_char,
    mut iconsetptr: *mut c_void,
    mut buffsize: i32,
) -> *mut c_void {
    let mut fh: i32 = 0_i32;
    let mut bytespericon: i32 = 0_i32;
    let mut icons: u32 = 0_u32;
    let mut size: u32 = 0_u32;
    let mut transsize: u32 = 0_u32;
    let mut transptr: *mut c_void = std::ptr::null_mut();
    let mut mapsize: u32 = 0_u32;
    let mut mapptr: *mut c_void = std::ptr::null_mut();
    let mut returnptr: *mut c_void = std::ptr::null_mut();
    let mut allocated: i32 = 0;
    let mut idata: *mut IControl_Type = std::ptr::null_mut();
    let mut id: i32 = 0_i32;
    let mut sinf: anon_20 = <anon_20>::default();
    fh = (unsafe { Open_Iff_File(filename) });
    if ((fh) != (-1_i32)) {
        (unsafe {
            Read_File(
                fh,
                ((&mut id as *mut i32) as *mut c_void),
                (::std::mem::size_of::<i32>() as u32),
            )
        });
        if ((id)
            == (((((('N' as c_char) as i32) << (24))
                | ((('O' as c_char) as i32) << (16)))
                | ((('C' as c_char) as i32) << (8)))
                | (('I' as c_char) as i32)))
        {
            (unsafe {
                let _buffer: *mut c_void =
                    ((&mut sinf as *mut anon_20) as *mut c_void);
                let _maxsize: u32 = (::std::mem::size_of::<anon_20>() as u32);
                Read_Iff_Chunk(
                    fh,
                    (((((('F' as c_char) as i32) << (24))
                        | ((('N' as c_char) as i32) << (16)))
                        | ((('I' as c_char) as i32) << (8)))
                        | (('S' as c_char) as i32)),
                    _buffer,
                    _maxsize,
                )
            });
            bytespericon = (((((sinf.Width as i32) << (3)) * ((sinf.Height as i32) << (3)))
                * (sinf.Bitplanes as i32))
                >> (3));
            size = (unsafe {
                Get_Iff_Chunk_Size(
                    fh,
                    (((((('T' as c_char) as i32) << (24))
                        | ((('E' as c_char) as i32) << (16)))
                        | ((('S' as c_char) as i32) << (8)))
                        | (('S' as c_char) as i32)),
                )
            });
            transsize = (unsafe {
                Get_Iff_Chunk_Size(
                    fh,
                    (((((('S' as c_char) as i32) << (24))
                        | ((('N' as c_char) as i32) << (16)))
                        | ((('R' as c_char) as i32) << (8)))
                        | (('T' as c_char) as i32)),
                )
            });
            mapsize = (unsafe {
                Get_Iff_Chunk_Size(
                    fh,
                    ((((((' ' as c_char) as i32) << (24))
                        | ((('P' as c_char) as i32) << (16)))
                        | ((('A' as c_char) as i32) << (8)))
                        | (('M' as c_char) as i32)),
                )
            });
            allocated = 0;
            if !(!(iconsetptr).is_null()) {
                buffsize = ((((((size).wrapping_add(transsize)).wrapping_add(mapsize)) as usize)
                    .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                    as i32);
                (*Misc_18_get_mut()) = buffsize;
                iconsetptr = (unsafe { Alloc((buffsize as u32), MemoryFlagType_MEM_NORMAL) });
                allocated = ((!((iconsetptr).is_null())) as i32);
            }
            if (!(iconsetptr).is_null())
                && ((((((size).wrapping_add(transsize)).wrapping_add(mapsize)) as usize)
                    .wrapping_add((::std::mem::size_of::<IControl_Type>() as usize)))
                    <= ((buffsize as u32) as usize))
            {
                idata = (iconsetptr as *mut IControl_Type);
                {
                    let mut __tmp_0 = { (idata as *mut c_void) };
                    let mut byte_0 = __tmp_0 as *mut u8;
                    for offset in 0..::std::mem::size_of::<IControl_Type>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                (*idata).Width = ((((sinf.Width as i16) as i32) << (3)) as i16);
                (*idata).Height = ((((sinf.Height as i16) as i32) << (3)) as i16);
                (*idata).Allocated = (allocated as i16);
                (*idata).Icons = ((iconsetptr as usize).wrapping_add(::std::mem::size_of::<IControl_Type>() as usize) as i64);
                (*idata).Map = (((*idata).Icons as u64).wrapping_add(size as u64)) as i64;
                (*idata).TransFlag = ((((::std::mem::size_of::<IControl_Type>() as usize)
                    .wrapping_add((size as usize)))
                .wrapping_add((mapsize as usize))) as i32);
                (*idata).Size = buffsize;
                {
                    let mut val: i32 = 0_i32;
                    val = ((unsafe {
                        Read_Iff_Chunk(
                            fh,
                            (((((('T' as c_char) as i32) << (24))
                                | ((('E' as c_char) as i32) << (16)))
                                | ((('S' as c_char) as i32) << (8)))
                                | (('S' as c_char) as i32)),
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
                    Read_Iff_Chunk(
                        fh,
                        (((((('S' as c_char) as i32) << (24))
                            | ((('N' as c_char) as i32) << (16)))
                            | ((('R' as c_char) as i32) << (8)))
                            | (('T' as c_char) as i32)),
                        transptr,
                        transsize,
                    )
                });
                idata = (iconsetptr as *mut IControl_Type);
                mapptr = ((*idata).Map as *mut c_void);
                (unsafe {
                    Read_Iff_Chunk(
                        fh,
                        ((((((' ' as c_char) as i32) << (24))
                            | ((('P' as c_char) as i32) << (16)))
                            | ((('A' as c_char) as i32) << (8)))
                            | (('M' as c_char) as i32)),
                        mapptr,
                        mapsize,
                    )
                });
                returnptr = iconsetptr;
            }
        }
        (unsafe { Close_Iff_File(fh) });
    }
    return (returnptr);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_20 {
    pub Width: c_char,
    pub Height: c_char,
    pub Format: c_char,
    pub Bitplanes: c_char,
}
pub unsafe fn Free_Icon_Set(mut iconset: *const c_void) {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        if ((*icontrol).Allocated != 0) {
            (unsafe { Free((iconset as *mut c_void).cast_const()) });
        }
    }
}
pub unsafe fn Get_Icon_Set_Size(mut iconset: *const c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut size: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        size = (*icontrol).Size;
    }
    return (size);
}
pub unsafe fn Get_Icon_Set_Width(mut iconset: *const c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut width: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        width = ((*icontrol).Width as i32);
    }
    return (width);
}
pub unsafe fn Get_Icon_Set_Height(mut iconset: *const c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut height: i32 = 0;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        height = ((*icontrol).Height as i32);
    }
    return (height);
}
pub unsafe fn Get_Icon_Set_Icondata(mut iconset: *const c_void) -> *mut c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        return (unsafe { ((iconset as *mut u8).wrapping_add((*icontrol).Icons as usize) as *mut c_void) });
    }
    return std::ptr::null_mut();
}
pub unsafe fn Get_Icon_Set_Trans(mut iconset: *const c_void) -> *mut c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut ptr: *mut c_void = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        ptr = (unsafe {
            Add_Long_To_Pointer_1(
                (iconset as *mut c_void).cast_const(),
                (*icontrol).TransFlag,
            )
        });
    }
    return (ptr);
}
pub unsafe fn Get_Icon_Set_Count(mut iconset: *const c_void) -> i32 {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    let mut count: i32 = 0_i32;
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        count = ((*icontrol).Count as i32);
    }
    return (count);
}
pub unsafe fn Get_Icon_Set_Map(mut iconset: *const c_void) -> *mut c_void {
    let mut icontrol: *mut IControl_Type = std::ptr::null_mut();
    icontrol = (iconset as *mut IControl_Type);
    if !(icontrol).is_null() {
        return (unsafe { ((iconset as *mut u8).wrapping_add((*icontrol).Map as usize) as *mut c_void) });
    }
    return std::ptr::null_mut();
}
pub unsafe fn __cpp2rust_init_globals() {
    *Files_2_get();
    *OpenCalls_3_get();
    *Misc_18_get();
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
