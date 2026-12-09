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
pub struct IControl_Type {
    pub Width: i16,
    pub Height: i16,
    pub Count: i16,
    pub Allocated: i16,
    pub Size: i32,
    pub Icons: *mut u8,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub Map: *mut u8,
}
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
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
pub struct CompHeaderType {
    pub Method: libc::c_char,
    pub pad: libc::c_char,
    pub Size: i32,
    pub Skip: i16,
}
pub type CompressionType = u32;
pub const CompressionType_NOCOMPRESS: CompressionType = 0;
pub const CompressionType_LZW12: CompressionType = 1;
pub const CompressionType_LZW14: CompressionType = 2;
pub const CompressionType_HORIZONTAL: CompressionType = 3;
pub const CompressionType_LCW: CompressionType = 4;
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
pub struct TLucentType {
    pub SourceColor: u8,
    pub DestColor: u8,
    pub Fading: u8,
    pub reserved: u8,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
}
impl BufferClass {
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl DefaultConstructibleUnsafe for BufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0);
    }
}
impl Default for BufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BufferClass = <BufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Data: *const u8,
    pub DataSize: i32,
    pub Position: i32,
    pub OpenFlag: i32,
    pub Rights: i32,
}
impl FileClass {
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((*this).OpenFlag);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Rights = rights;
        (*this).Position = 0;
        (*this).OpenFlag = 1;
        return (1);
    }
    pub unsafe fn Close(this: *mut Self) -> i32 {
        (*this).OpenFlag = 0;
        return (0);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).DataSize) - ((*this).Position));
        if ((avail) < (0)) {
            avail = 0;
        }
        if ((size) > (avail)) {
            size = avail;
        }
        if ((size) > (0)) && (!((*this).Data).is_null()) {
            {
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const ::libc::c_void) };
                let mut __tmp_1 = { (size as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                }
                buffer
            };
        }
        (*this).Position += size;
        return (size);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if ((dir) == (::libc::SEEK_SET)) {
            (*this).Position = pos;
        } else if ((dir) == (::libc::SEEK_END)) {
            (*this).Position = (((*this).DataSize) + (pos));
        } else {
            (*this).Position += pos;
        }
        if (((*this).Position) < (0)) {
            (*this).Position = 0;
        }
        return ((*this).Position);
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return ((*this).DataSize);
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null());
        (&raw mut (*this).DataSize).write(0);
        (&raw mut (*this).Position).write(0);
        (&raw mut (*this).OpenFlag).write(0);
        (&raw mut (*this).Rights).write(0);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Add_Long_To_Pointer_1(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub unsafe fn Mem_Copy_2(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut bytes_to_copy: u32,
) {
    {
        let mut __tmp_2 = { (bytes_to_copy as usize) };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_2)
        }
        dest
    };
}
pub unsafe fn Small_Icon_4(
    mut iconptr: *const ::libc::c_void,
    mut iconnum: i32,
) -> *mut ::libc::c_void {
    let mut iptr: *const IControl_Type = (iconptr as *const IControl_Type);
    let mut data: *mut u8 = std::ptr::null_mut();
    if !(iconptr).is_null() {
        iconnum = ((*(*iptr).Map.offset((iconnum) as isize)) as i32);
        data = (&mut (*(*iptr).Icons.offset(((iconnum) * ((24) * (24))) as isize)) as *mut u8);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (9)) {
                'for_body: {
                    let mut _offsets: [i32; 9] = [
                        ((4) + ((4) * (24))),
                        ((12) + ((4) * (24))),
                        ((20) + ((4) * (24))),
                        ((4) + ((12) * (24))),
                        ((12) + ((12) * (24))),
                        ((20) + ((12) * (24))),
                        ((4) + ((20) * (24))),
                        ((12) + ((20) * (24))),
                        ((20) + ((20) * (24))),
                    ];
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _icon_5))[(index) as usize] =
                        (*data.offset((_offsets[(index) as usize]) as isize));
                }
                index.postfix_inc();
            }
        }
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _icon_5)).as_mut_ptr()
        as *mut ::libc::c_void);
}
static mut _icon_5: std::cell::LazyCell<[u8; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 9] });
pub unsafe fn Set_Window_6(mut window: i32, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] = ((w) >> (3));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWX) as usize] = ((x) >> (3));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWY) as usize] = y;
}
pub unsafe fn Fatal_7(mut message: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut va: *const VaArg = ::std::ptr::null();
    va = __args.as_ptr();
    (unsafe { Prog_End_8() });
    (unsafe { vfprintf_9(libcc2rs::stderr_unsafe(), message, va) });
    (unsafe { Mono_Printf_10(message, Box::new([])) });
    (unsafe { GlyphX_Debug_Print_11(c"Fatal".as_ptr()) });
    (unsafe { GlyphX_Debug_Print_11(message) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_3)) {
        libcc2rs::cpp2rust_exit(1);
    } else {
        (*(std::ptr::null_mut())) = 0;
    }
}
pub unsafe fn Load_Uncompress_12(
    file: *mut FileClass,
    uncomp_buff: *mut BufferClass,
    dest_buff: *mut BufferClass,
    mut reserved_data: *mut ::libc::c_void,
) -> i32 {
    let mut size: u16 = 0_u16;
    let mut sptr: *mut ::libc::c_void =
        (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) });
    let mut dptr: *mut ::libc::c_void = (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) });
    let mut opened: i32 = (false as i32);
    let mut header: CompHeaderType = <CompHeaderType>::default();
    if !((unsafe { FileClass::Is_Open(&raw const (*file)) }) != 0) {
        if !((unsafe { FileClass::Open(&raw mut (*file), 1) }) != 0) {
            return (0);
        }
        opened = (true as i32);
    }
    (unsafe {
        let _buffer: *mut ::libc::c_void = ((&mut size as *mut u16) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u16>() as i32);
        FileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut ::libc::c_void =
            ((&mut header as *mut CompHeaderType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<CompHeaderType>() as i32);
        FileClass::Read(&raw mut (*file), _buffer, _size)
    });
    size =
        ((size as usize).wrapping_sub((::std::mem::size_of::<CompHeaderType>() as usize))) as u16;
    if (header.Skip != 0) {
        size = ((size as i32) - (header.Skip as i32)) as u16;
        if !(reserved_data).is_null() {
            (unsafe { FileClass::Read(&raw mut (*file), reserved_data, (header.Skip as i32)) });
        } else {
            (unsafe { FileClass::Seek(&raw mut (*file), (header.Skip as i32), ::libc::SEEK_CUR) });
        }
        header.Skip = 0_i16;
    }
    if ((unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) })
        == (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) }))
    {
        sptr = (unsafe {
            Add_Long_To_Pointer_1(
                (sptr).cast_const(),
                ((((unsafe { BufferClass::Get_Size(&raw mut (*uncomp_buff)) }) as usize)
                    .wrapping_sub(
                        ((size as usize)
                            .wrapping_add((::std::mem::size_of::<CompHeaderType>() as usize))),
                    )) as i32),
            )
        });
    }
    (unsafe {
        let _source: *const ::libc::c_void =
            ((&mut header as *mut CompHeaderType) as *const ::libc::c_void);
        let _bytes_to_copy: u32 = (::std::mem::size_of::<CompHeaderType>() as u32);
        Mem_Copy_2(_source, sptr, _bytes_to_copy)
    });
    (unsafe {
        FileClass::Read(
            &raw mut (*file),
            (unsafe {
                Add_Long_To_Pointer_1(
                    (sptr).cast_const(),
                    (::std::mem::size_of::<CompHeaderType>() as i32),
                )
            }),
            (size as i32),
        )
    });
    size = (((unsafe { Uncompress_Data_13((sptr).cast_const(), dptr) }) as u32) as u16);
    if (opened != 0) {
        (unsafe { FileClass::Close(&raw mut (*file)) });
    }
    return (size as i32);
}
pub unsafe fn Load_Alloc_Data_14(file: *mut FileClass) -> *mut ::libc::c_void {
    let mut ptr: *mut ::libc::c_void = std::ptr::null_mut();
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    ptr = (Box::leak(
        (0..(size as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    ) as *mut ::libc::c_void);
    if !(ptr).is_null() {
        (unsafe { FileClass::Read(&raw mut (*file), ptr, size) });
    }
    return (ptr);
}
pub unsafe fn Translucent_Table_Size_15(mut count: i32) -> i32 {
    return (((256_i64) + ((256_i64) * (count as i64))) as i32);
}
pub unsafe fn Build_Translucent_Table_16(
    mut palette: *const ::libc::c_void,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if ((count != 0) && (!(control).is_null())) && (!(palette).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (Box::leak(
                (0..((unsafe { Translucent_Table_Size_15(count) }) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
        }
        if !(buffer).is_null() {
            {
                let byte_0 = buffer as *mut u8;
                for offset in 0..256_usize {
                    *byte_0.offset(offset as isize) = -1_i32 as u8;
                }
                buffer
            };
            table = ((unsafe { Add_Long_To_Pointer_1((buffer).cast_const(), 256) }) as *mut u8)
                .cast_const();
            index = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    (*(buffer as *mut u8)
                        .offset(((*control.offset((index) as isize)).SourceColor) as isize)) =
                        (index as u8);
                    (unsafe {
                        let _color: i32 = ((*control.offset((index) as isize)).DestColor as i32);
                        let _frac: i32 = ((*control.offset((index) as isize)).Fading as i32);
                        Build_Fading_Table_17(
                            palette,
                            (table as *mut ::libc::c_void).cast_const(),
                            _color,
                            _frac,
                        )
                    });
                    table = ((unsafe {
                        Add_Long_To_Pointer_1((table as *mut ::libc::c_void).cast_const(), 256)
                    }) as *mut u8)
                        .cast_const();
                }
                index.postfix_inc();
            }
        }
    }
    return (buffer);
}
pub unsafe fn Conquer_Build_Translucent_Table_18(
    mut palette: *const ::libc::c_void,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if ((count != 0) && (!(control).is_null())) && (!(palette).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (Box::leak(
                (0..((unsafe { Translucent_Table_Size_15(count) }) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
        }
        if !(buffer).is_null() {
            {
                let byte_0 = buffer as *mut u8;
                for offset in 0..256_usize {
                    *byte_0.offset(offset as isize) = -1_i32 as u8;
                }
                buffer
            };
            table = ((unsafe { Add_Long_To_Pointer_1((buffer).cast_const(), 256) }) as *mut u8)
                .cast_const();
            index = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    (*(buffer as *mut u8)
                        .offset(((*control.offset((index) as isize)).SourceColor) as isize)) =
                        (index as u8);
                    (unsafe {
                        let _color: i32 = ((*control.offset((index) as isize)).DestColor as i32);
                        let _frac: i32 = ((*control.offset((index) as isize)).Fading as i32);
                        Conquer_Build_Fading_Table_19(
                            palette,
                            (table as *mut ::libc::c_void),
                            _color,
                            _frac,
                        )
                    });
                    table = ((unsafe {
                        Add_Long_To_Pointer_1((table as *mut ::libc::c_void).cast_const(), 256)
                    }) as *mut u8)
                        .cast_const();
                }
                index.postfix_inc();
            }
        }
    }
    return (buffer);
}
pub unsafe fn __cpp2rust_init_globals() {}
