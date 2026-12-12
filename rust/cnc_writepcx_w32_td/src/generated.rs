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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RGB {
    pub red: c_char,
    pub green: c_char,
    pub blue: c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PCX_HEADER {
    pub id: c_char,
    pub version: c_char,
    pub encoding: c_char,
    pub pixelsize: c_char,
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub xres: i16,
    pub yres: i16,
    pub ega_palette: [RGB; 16],
    pub nothing: c_char,
    pub color_planes: c_char,
    pub byte_per_line: i16,
    pub palette_type: i16,
    pub filler: [c_char; 58],
}
impl Default for PCX_HEADER {
    fn default() -> Self {
        unsafe {
            PCX_HEADER {
                id: (0 as c_char),
                version: (0 as c_char),
                encoding: (0 as c_char),
                pixelsize: (0 as c_char),
                x: 0_i16,
                y: 0_i16,
                width: 0_i16,
                height: 0_i16,
                xres: 0_i16,
                yres: 0_i16,
                ega_palette: [<RGB>::default(); 16],
                nothing: (0 as c_char),
                color_planes: (0 as c_char),
                byte_per_line: 0_i16,
                palette_type: 0_i16,
                filler: [(0 as c_char); 58],
            }
        }
    }
}
#[repr(C)]

pub struct GraphicBufferClass {
    pub Buffer: *mut c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).Allocated = 0;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
#[repr(C)]

pub struct GraphicViewPortClass {
    pub GraphicBuffer: GraphicBufferClass,
    pub Width: i32,
    pub Height: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub XAdd: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut size: i32,
        mut width: i32,
        mut height: i32,
        mut xpos: i32,
        mut ypos: i32,
        mut xadd: i32,
    ) {
        GraphicBufferClass::construct(&raw mut (*this).GraphicBuffer, buffer, size);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (*this).Width = width;
        (*this).Height = height;
        (*this).XPos = xpos;
        (*this).YPos = ypos;
        (*this).XAdd = xadd;
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
    pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return ((*this).XPos);
    }
    pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return ((*this).YPos);
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return (&mut (*this).GraphicBuffer as *mut GraphicBufferClass);
    }
}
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
struct MemCopyCalls_1_SyncCell<T>(T);
impl<T> std::ops::Deref for MemCopyCalls_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MemCopyCalls_1_SyncCell<T> {}
unsafe impl<T> Send for MemCopyCalls_1_SyncCell<T> {}

unsafe fn __static_init_MemCopyCalls_1() -> MemCopyCalls_1_SyncCell<i32> {
    MemCopyCalls_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MemCopyCalls_1: std::sync::OnceLock<MemCopyCalls_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MemCopyCalls_1_get() -> &'static i32 {
    &MemCopyCalls_1.get_or_init(|| unsafe { __static_init_MemCopyCalls_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MemCopyCalls_1_get_mut() -> &'static mut i32 {
    let cell = MemCopyCalls_1.get_or_init(|| unsafe { __static_init_MemCopyCalls_1() });
    &mut (*(cell as *const MemCopyCalls_1_SyncCell<i32> as *mut MemCopyCalls_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OpenCalls_2_SyncCell<T>(T);
impl<T> std::ops::Deref for OpenCalls_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OpenCalls_2_SyncCell<T> {}
unsafe impl<T> Send for OpenCalls_2_SyncCell<T> {}

unsafe fn __static_init_OpenCalls_2() -> OpenCalls_2_SyncCell<i32> {
    OpenCalls_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OpenCalls_2: std::sync::OnceLock<OpenCalls_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_2_get() -> &'static i32 {
    &OpenCalls_2.get_or_init(|| unsafe { __static_init_OpenCalls_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OpenCalls_2_get_mut() -> &'static mut i32 {
    let cell = OpenCalls_2.get_or_init(|| unsafe { __static_init_OpenCalls_2() });
    &mut (*(cell as *const OpenCalls_2_SyncCell<i32> as *mut OpenCalls_2_SyncCell<i32>)).0
}
pub unsafe fn Open_File(mut file_name: *const c_char, mut mode: i32) -> i32 {
    let mut f: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*OpenCalls_2_get_mut()).postfix_inc();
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
pub unsafe fn Write_File(mut handle: i32, mut buf: *const c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*Files_0_get_mut())[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((cnc_fwrite(
        buf,
        1_usize,
        (bytes as usize),
        (*Files_0_get_mut())[(handle) as usize],
    )) as i32);
}
pub unsafe fn Mem_Copy(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut length: u32,
) {
    (*MemCopyCalls_1_get_mut()).postfix_inc();
    {
        let mut __tmp_0 = { (length as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn CNC_WRITEPCX_W32_TD_Reset() {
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
    (*MemCopyCalls_1_get_mut()) = 0;
    (*OpenCalls_2_get_mut()) = 0;
}
pub unsafe fn CNC_WRITEPCX_W32_TD_MemCopyCalls() -> i32 {
    return (*MemCopyCalls_1_get_mut());
}
pub unsafe fn CNC_WRITEPCX_W32_TD_OpenCalls() -> i32 {
    return (*OpenCalls_2_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Write_PCX_File(
    mut name: *mut c_char,
    pic: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) -> i32 {
    let mut palcopy: [u8; 768] = [0_u8; 768];
    let mut i: u32 = 0_u32;
    let mut file_handle: i32 = 0_i32;
    let mut VP_Scan_Line: i32 = 0_i32;
    let mut ptr: *mut c_char = std::ptr::null_mut();
    let mut pal: *mut RGB = std::ptr::null_mut();
    let mut Graphic_Buffer: *mut GraphicBufferClass = std::ptr::null_mut();
    let mut header: PCX_HEADER = PCX_HEADER {
        id: (10 as c_char),
        version: (5 as c_char),
        encoding: (1 as c_char),
        pixelsize: (8 as c_char),
        x: 0_i16,
        y: 0_i16,
        width: 319_i16,
        height: 199_i16,
        xres: 320_i16,
        yres: 200_i16,
        ega_palette: [
            RGB {
                red: (0 as c_char),
                green: (0 as c_char),
                blue: (0 as c_char),
            },
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
            <RGB>::default(),
        ],
        nothing: (0 as c_char),
        color_planes: (1 as c_char),
        byte_per_line: 320_i16,
        palette_type: 1_i16,
        filler: [(0 as c_char); 58],
    };
    file_handle = (unsafe { Open_File((name).cast_const(), 2) });
    if ((file_handle) == (-1_i32)) {
        return 0;
    }
    header.width = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) }) - (1)) as i16);
    header.height = (((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*pic)) }) - (1)) as i16);
    header.byte_per_line = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) }) as i16);
    (unsafe {
        Write_File(
            file_handle,
            ((&mut header as *mut PCX_HEADER) as *const c_void),
            (::std::mem::size_of::<PCX_HEADER>() as u32),
        )
    });
    VP_Scan_Line = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*pic)) }));
    Graphic_Buffer = (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*pic)) });
    ptr = ((unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*Graphic_Buffer)) })
        as *mut c_char);
    ptr = (ptr).wrapping_add(
        (((unsafe { GraphicViewPortClass::Get_YPos(&raw mut (*pic)) }) * (VP_Scan_Line))
            + (unsafe { GraphicViewPortClass::Get_XPos(&raw mut (*pic)) })) as usize,
    );
    i = 0_u32;
    'loop_: while ((i) < ((header.height as u32).wrapping_add(1_u32))) {
        'for_body: {
            (unsafe {
                Write_Pcx_ScanLine(
                    file_handle,
                    (header.byte_per_line as i32),
                    (ptr as *mut u8).offset(((i).wrapping_mul((VP_Scan_Line as u32))) as isize),
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        Mem_Copy(
            (palette as *const c_void),
            (palcopy.as_mut_ptr() as *mut c_void),
            (((256) * (3)) as u32),
        )
    });
    pal = (palcopy.as_mut_ptr() as *mut RGB);
    i = 0_u32;
    'loop_: while ((i) < (256_u32)) {
        'for_body: {
            (*pal).red = (((*pal).red as i32) << 2) as c_char;
            (*pal).green = (((*pal).green as i32) << 2) as c_char;
            (*pal).blue = (((*pal).blue as i32) << 2) as c_char;
            pal.postfix_inc();
        }
        i.postfix_inc();
    }
    i = 12_u32;
    (unsafe {
        Write_File(
            file_handle,
            ((&mut i as *mut u32) as *const c_void),
            1_u32,
        )
    });
    (unsafe {
        Write_File(
            file_handle,
            (palcopy.as_mut_ptr() as *const c_void),
            (((256_usize).wrapping_mul((::std::mem::size_of::<RGB>() as usize))) as u32),
        )
    });
    (unsafe { Close_File(file_handle) });
    return 0;
}
pub unsafe fn Write_Pcx_ScanLine(mut file_handle: i32, mut scansize: i32, mut ptr: *mut u8) {
    let mut i: u32 = 0_u32;
    let mut rle: u32 = 0_u32;
    let mut color: u32 = 0_u32;
    let mut last: u32 = 0_u32;
    let mut file_ptr: *mut u8 = std::ptr::null_mut();
    let mut pool: [u8; 2048] = [0_u8; 2048];
    file_ptr = pool.as_mut_ptr();
    last = ((*ptr) as u32);
    rle = 1_u32;
    i = 1_u32;
    'loop_: while ((i) < (scansize as u32)) {
        'for_body: {
            color = (((255) & (((ptr.prefix_inc_deref())) as i32)) as u32);
            if ((color) == (last)) {
                rle.postfix_inc();
                if ((rle) == (63_u32)) {
                    {
                        (*file_ptr.postfix_inc()) = 255_u8;
                        if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                            (unsafe {
                                Write_File(
                                    file_handle,
                                    (pool.as_mut_ptr() as *const c_void),
                                    2048_u32,
                                )
                            });
                            file_ptr = pool.as_mut_ptr();
                        }
                    };
                    {
                        (*file_ptr.postfix_inc()) = (color as u8);
                        if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                            (unsafe {
                                Write_File(
                                    file_handle,
                                    (pool.as_mut_ptr() as *const c_void),
                                    2048_u32,
                                )
                            });
                            file_ptr = pool.as_mut_ptr();
                        }
                    };
                    rle = 0_u32;
                }
            } else {
                if (rle != 0) {
                    if ((rle) == (1_u32)) && ((192_u32) != ((192_u32) & (last))) {
                        {
                            (*file_ptr.postfix_inc()) = (last as u8);
                            if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                                (unsafe {
                                    Write_File(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const c_void),
                                        2048_u32,
                                    )
                                });
                                file_ptr = pool.as_mut_ptr();
                            }
                        };
                    } else {
                        {
                            (*file_ptr.postfix_inc()) = (((rle) | (192_u32)) as u8);
                            if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                                (unsafe {
                                    Write_File(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const c_void),
                                        2048_u32,
                                    )
                                });
                                file_ptr = pool.as_mut_ptr();
                            }
                        };
                        {
                            (*file_ptr.postfix_inc()) = (last as u8);
                            if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                                (unsafe {
                                    Write_File(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const c_void),
                                        2048_u32,
                                    )
                                });
                                file_ptr = pool.as_mut_ptr();
                            }
                        };
                    }
                }
                last = color;
                rle = 1_u32;
            }
        }
        i.postfix_inc();
    }
    if (rle != 0) {
        if ((rle) == (1_u32)) && ((192_u32) != ((192_u32) & (last))) {
            {
                (*file_ptr.postfix_inc()) = (last as u8);
                if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                    (unsafe {
                        Write_File(
                            file_handle,
                            (pool.as_mut_ptr() as *const c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
        } else {
            {
                (*file_ptr.postfix_inc()) = (((rle) | (192_u32)) as u8);
                if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                    (unsafe {
                        Write_File(
                            file_handle,
                            (pool.as_mut_ptr() as *const c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
            {
                (*file_ptr.postfix_inc()) = (last as u8);
                if ((file_ptr) >= (pool.as_mut_ptr().add(2048))) {
                    (unsafe {
                        Write_File(
                            file_handle,
                            (pool.as_mut_ptr() as *const c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
        }
    }
    (unsafe {
        let _buf: *const c_void = (pool.as_mut_ptr() as *const c_void);
        let _bytes: u32 = (((file_ptr as i32) - (pool.as_mut_ptr() as i32)) as u32);
        Write_File(file_handle, _buf, _bytes)
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    *Files_0_get();
    *MemCopyCalls_1_get();
    *OpenCalls_2_get();
}
