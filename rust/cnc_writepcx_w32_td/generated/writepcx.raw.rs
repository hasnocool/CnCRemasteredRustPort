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
pub struct RGB {
    pub red: libc::c_char,
    pub green: libc::c_char,
    pub blue: libc::c_char,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct PCX_HEADER {
    pub id: libc::c_char,
    pub version: libc::c_char,
    pub encoding: libc::c_char,
    pub pixelsize: libc::c_char,
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub xres: i16,
    pub yres: i16,
    pub ega_palette: [RGB; 16],
    pub nothing: libc::c_char,
    pub color_planes: libc::c_char,
    pub byte_per_line: i16,
    pub palette_type: i16,
    pub filler: [libc::c_char; 58],
}
impl Default for PCX_HEADER {
    fn default() -> Self {
        unsafe {
            PCX_HEADER {
                id: (0 as libc::c_char),
                version: (0 as libc::c_char),
                encoding: (0 as libc::c_char),
                pixelsize: (0 as libc::c_char),
                x: 0_i16,
                y: 0_i16,
                width: 0_i16,
                height: 0_i16,
                xres: 0_i16,
                yres: 0_i16,
                ega_palette: [<RGB>::default(); 16],
                nothing: (0 as libc::c_char),
                color_planes: (0 as libc::c_char),
                byte_per_line: 0_i16,
                palette_type: 0_i16,
                filler: [(0 as libc::c_char); 58],
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct GraphicBufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).Allocated = 0;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe)]
pub struct GraphicViewPortClass {
    #[destroy]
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
        mut buffer: *mut ::libc::c_void,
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
pub static mut Files_0: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut MemCopyCalls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OpenCalls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl GraphicBufferClass {}
impl GraphicViewPortClass {}
pub unsafe fn Open_File_3(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_2)).postfix_inc();
    f = libc::fopen(
        file_name,
        (*if ((mode) == (2)) {
            (&c"wb" as *const [libc::c_char; 3])
        } else {
            (&c"rb" as *const [libc::c_char; 3])
        })
        .as_ptr(),
    );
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
pub unsafe fn Write_File_5(mut handle: i32, mut buf: *const ::libc::c_void, mut bytes: u32) -> i32 {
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
pub unsafe fn Mem_Copy_6(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut length: u32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_1)).postfix_inc();
    {
        let mut __tmp_0 = { (length as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn CNC_WRITEPCX_W32_TD_Reset_7() {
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_2)) = 0;
}
pub unsafe fn CNC_WRITEPCX_W32_TD_MemCopyCalls_8() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MemCopyCalls_1));
}
pub unsafe fn CNC_WRITEPCX_W32_TD_OpenCalls_9() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_2));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Write_PCX_File_10(
    mut name: *mut libc::c_char,
    pic: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) -> i32 {
    let mut palcopy: [u8; 768] = [0_u8; 768];
    let mut i: u32 = 0_u32;
    let mut file_handle: i32 = 0_i32;
    let mut VP_Scan_Line: i32 = 0_i32;
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    let mut pal: *mut RGB = std::ptr::null_mut();
    let mut Graphic_Buffer: *mut GraphicBufferClass = std::ptr::null_mut();
    let mut header: PCX_HEADER = PCX_HEADER {
        id: (10 as libc::c_char),
        version: (5 as libc::c_char),
        encoding: (1 as libc::c_char),
        pixelsize: (8 as libc::c_char),
        x: 0_i16,
        y: 0_i16,
        width: 319_i16,
        height: 199_i16,
        xres: 320_i16,
        yres: 200_i16,
        ega_palette: [
            RGB {
                red: (0 as libc::c_char),
                green: (0 as libc::c_char),
                blue: (0 as libc::c_char),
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
        nothing: (0 as libc::c_char),
        color_planes: (1 as libc::c_char),
        byte_per_line: 320_i16,
        palette_type: 1_i16,
        filler: [(0 as libc::c_char); 58],
    };
    file_handle = (unsafe { Open_File_3((name).cast_const(), 2) });
    if ((file_handle) == (-1_i32)) {
        return 0;
    }
    header.width = (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) }) - (1)) as i16);
    header.height = (((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*pic)) }) - (1)) as i16);
    header.byte_per_line = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) }) as i16);
    (unsafe {
        Write_File_5(
            file_handle,
            ((&mut header as *mut PCX_HEADER) as *const ::libc::c_void),
            (::std::mem::size_of::<PCX_HEADER>() as u32),
        )
    });
    VP_Scan_Line = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*pic)) })
        + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*pic)) }));
    Graphic_Buffer = (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*pic)) });
    ptr = ((unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*Graphic_Buffer)) })
        as *mut libc::c_char);
    ptr = (ptr).wrapping_add(
        (((unsafe { GraphicViewPortClass::Get_YPos(&raw mut (*pic)) }) * (VP_Scan_Line))
            + (unsafe { GraphicViewPortClass::Get_XPos(&raw mut (*pic)) })) as usize,
    );
    i = 0_u32;
    'loop_: while ((i) < ((header.height as u32).wrapping_add(1_u32))) {
        'for_body: {
            (unsafe {
                Write_Pcx_ScanLine_11(
                    file_handle,
                    (header.byte_per_line as i32),
                    (ptr as *mut u8).offset(((i).wrapping_mul((VP_Scan_Line as u32))) as isize),
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        Mem_Copy_6(
            (palette as *const ::libc::c_void),
            (palcopy.as_mut_ptr() as *mut ::libc::c_void),
            (((256) * (3)) as u32),
        )
    });
    pal = (palcopy.as_mut_ptr() as *mut RGB);
    i = 0_u32;
    'loop_: while ((i) < (256_u32)) {
        'for_body: {
            (*pal).red = (((*pal).red as i32) << 2) as libc::c_char;
            (*pal).green = (((*pal).green as i32) << 2) as libc::c_char;
            (*pal).blue = (((*pal).blue as i32) << 2) as libc::c_char;
            pal.postfix_inc();
        }
        i.postfix_inc();
    }
    i = 12_u32;
    (unsafe {
        Write_File_5(
            file_handle,
            ((&mut i as *mut u32) as *const ::libc::c_void),
            1_u32,
        )
    });
    (unsafe {
        Write_File_5(
            file_handle,
            (palcopy.as_mut_ptr() as *const ::libc::c_void),
            (((256_usize).wrapping_mul((::std::mem::size_of::<RGB>() as usize))) as u32),
        )
    });
    (unsafe { Close_File_4(file_handle) });
    return 0;
}
pub unsafe fn Write_Pcx_ScanLine_11(mut file_handle: i32, mut scansize: i32, mut ptr: *mut u8) {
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
            color = (((255) & ((*(*ptr.prefix_inc())) as i32)) as u32);
            if ((color) == (last)) {
                rle.postfix_inc();
                if ((rle) == (63_u32)) {
                    {
                        (*file_ptr.postfix_inc()) = 255_u8;
                        if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                            (unsafe {
                                Write_File_5(
                                    file_handle,
                                    (pool.as_mut_ptr() as *const ::libc::c_void),
                                    2048_u32,
                                )
                            });
                            file_ptr = pool.as_mut_ptr();
                        }
                    };
                    {
                        (*file_ptr.postfix_inc()) = (color as u8);
                        if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                            (unsafe {
                                Write_File_5(
                                    file_handle,
                                    (pool.as_mut_ptr() as *const ::libc::c_void),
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
                            if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                                (unsafe {
                                    Write_File_5(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const ::libc::c_void),
                                        2048_u32,
                                    )
                                });
                                file_ptr = pool.as_mut_ptr();
                            }
                        };
                    } else {
                        {
                            (*file_ptr.postfix_inc()) = (((rle) | (192_u32)) as u8);
                            if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                                (unsafe {
                                    Write_File_5(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const ::libc::c_void),
                                        2048_u32,
                                    )
                                });
                                file_ptr = pool.as_mut_ptr();
                            }
                        };
                        {
                            (*file_ptr.postfix_inc()) = (last as u8);
                            if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                                (unsafe {
                                    Write_File_5(
                                        file_handle,
                                        (pool.as_mut_ptr() as *const ::libc::c_void),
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
                if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                    (unsafe {
                        Write_File_5(
                            file_handle,
                            (pool.as_mut_ptr() as *const ::libc::c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
        } else {
            {
                (*file_ptr.postfix_inc()) = (((rle) | (192_u32)) as u8);
                if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                    (unsafe {
                        Write_File_5(
                            file_handle,
                            (pool.as_mut_ptr() as *const ::libc::c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
            {
                (*file_ptr.postfix_inc()) = (last as u8);
                if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                    (unsafe {
                        Write_File_5(
                            file_handle,
                            (pool.as_mut_ptr() as *const ::libc::c_void),
                            2048_u32,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                }
            };
        }
    }
    (unsafe {
        let _buf: *const ::libc::c_void = (pool.as_mut_ptr() as *const ::libc::c_void);
        let _bytes: u32 = (((file_ptr as i32) - (pool.as_mut_ptr() as i32)) as u32);
        Write_File_5(file_handle, _buf, _bytes)
    });
}
impl CopyAssignableUnsafe for GraphicBufferClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("GraphicBufferClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for GraphicBufferClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("GraphicBufferClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_0);
    std::cell::LazyCell::force(&*&raw const MemCopyCalls_1);
    std::cell::LazyCell::force(&*&raw const OpenCalls_2);
}
