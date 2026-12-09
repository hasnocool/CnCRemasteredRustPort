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
    pub MapWidth: i16,
    pub MapHeight: i16,
    pub Size: i32,
    pub Icons: i32,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub ColorMap: i32,
    pub Map: i32,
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
pub type CompressionType = u32;
pub const CompressionType_NOCOMPRESS: CompressionType = 0;
pub const CompressionType_LZW12: CompressionType = 1;
pub const CompressionType_LZW14: CompressionType = 2;
pub const CompressionType_HORIZONTAL: CompressionType = 3;
pub const CompressionType_LCW: CompressionType = 4;
pub type PicturePlaneType = u32;
pub const PicturePlaneType_BM_AMIGA: PicturePlaneType = 0;
pub const PicturePlaneType_BM_MCGA: PicturePlaneType = 1;
pub const PicturePlaneType_BM_DEFAULT: PicturePlaneType = 1;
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct RGBClass {
    Red: u8,
    Green: u8,
    Blue: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut red: u8, mut green: u8, mut blue: u8) {
        (&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));
        (&raw mut (*this).Green).write((((green as i32) >> (2)) as u8));
        (&raw mut (*this).Blue).write((((blue as i32) >> (2)) as u8));
    }
    pub unsafe fn Adjust(this: *mut Self, mut ratio: i32, rgb: *const RGBClass) {
        ratio &= 255;
        let mut value: i32 = (((*rgb).Red as i32) - ((*this).Red as i32));
        (*this).Red = ((((*this).Red as i32) + (((value) * (ratio)) / (256))) as u8);
        value = (((*rgb).Green as i32) - ((*this).Green as i32));
        (*this).Green = ((((*this).Green as i32) + (((value) * (ratio)) / (256))) as u8);
        value = (((*rgb).Blue as i32) - ((*this).Blue as i32));
        (*this).Blue = ((((*this).Blue as i32) + (((value) * (ratio)) / (256))) as u8);
    }
    pub unsafe fn Difference(this: *const Self, rgb: *const RGBClass) -> i32 {
        let mut r: i32 = (((*this).Red as i32) - ((*rgb).Red as i32));
        if ((r) < (0)) {
            r = -r;
        }
        let mut g: i32 = (((*this).Green as i32) - ((*rgb).Green as i32));
        if ((g) < (0)) {
            g = -g;
        }
        let mut b: i32 = (((*this).Blue as i32) - ((*rgb).Blue as i32));
        if ((b) < (0)) {
            b = -b;
        }
        return ((((r) * (r)) + ((g) * (g))) + ((b) * (b)));
    }
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0_u8);
        (&raw mut (*this).Green).write(0_u8);
        (&raw mut (*this).Blue).write(0_u8);
    }
}
impl CopyAssignableUnsafe for RGBClass {
    unsafe fn copy_assign(this: *mut Self, rgb: *const RGBClass) -> *mut RGBClass {
        if (((this).cast_const()) == (rgb)) {
            return &mut (*this);
        }
        (*this).Red = (*rgb).Red;
        (*this).Green = (*rgb).Green;
        (*this).Blue = (*rgb).Blue;
        return &mut (*this);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = <RGBClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_1 = u32;
pub const anon_1_COLOR_COUNT: anon_1 = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct PaletteClass {
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_1_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_1_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn Get_Data_4(this: *const Self) -> *const ::libc::c_void {
        return ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void);
    }
    pub unsafe fn Get_Data_5(this: *mut Self) -> *mut ::libc::c_void {
        return ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut ::libc::c_void);
    }
    pub unsafe fn Closest_Color(this: *const Self, rgb: *const RGBClass) -> i32 {
        let mut closest: i32 = 0;
        let mut value: i32 = -1_i32;
        let mut ptr: *const RGBClass = (&(*this).Palette[(0) as usize] as *const RGBClass);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_1_COLOR_COUNT as i32)) {
                'for_body: {
                    let mut difference: i32 =
                        (unsafe { RGBClass::Difference(&raw const (*rgb), &(*ptr.postfix_inc())) });
                    if ((value) == (-1_i32)) || ((difference) < (value)) {
                        value = difference;
                        closest = index;
                    }
                }
                index.postfix_inc();
            }
        }
        return (closest);
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Palette).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
}
impl BufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(ptr);
        (&raw mut (*this).Size).write(size);
    }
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
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        return ((!(((*this).Data).is_null())) as i32);
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((*this).OpenFlag);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Rights = rights;
        (*this).Position = 0;
        (*this).OpenFlag = 1;
        return (1);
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
    pub unsafe fn Close(this: *mut Self) -> i32 {
        (*this).OpenFlag = 0;
        return (0);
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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
            strncpy_4(___dest, filename, ___n)
        });
        (*this).Name
            [((::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (*this).Data = (*std::cell::LazyCell::force_mut(&mut *&raw mut CCFile_Test_Data_2));
        (*this).DataSize = (*std::cell::LazyCell::force_mut(&mut *&raw mut CCFile_Test_Size_3));
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Add_Long_To_Pointer_5(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub unsafe fn Mem_Copy_6(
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
pub unsafe fn Small_Icon_8(
    mut iconptr: *const ::libc::c_void,
    mut iconnum: i32,
) -> *mut ::libc::c_void {
    let mut iptr: *const IControl_Type = (iconptr as *const IControl_Type);
    let mut data: *mut u8 = std::ptr::null_mut();
    if !(iconptr).is_null() {
        iconnum = ((*((iptr as *mut libc::c_char).offset(((*iptr).Map) as isize))
            .offset((iconnum) as isize)) as i32);
        data = (&mut (*((iptr as *mut u8).offset(((*iptr).Icons) as isize))
            .offset(((iconnum) * ((24) * (24))) as isize)) as *mut u8);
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
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _icon_9))[(index) as usize] =
                        (*data.offset((_offsets[(index) as usize]) as isize));
                }
                index.postfix_inc();
            }
        }
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _icon_9)).as_mut_ptr()
        as *mut ::libc::c_void);
}
static mut _icon_9: std::cell::LazyCell<[u8; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 9] });
pub unsafe fn Set_Window_10(mut window: i32, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWX) as usize] = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWY) as usize] = y;
}
pub unsafe fn Fatal_11(mut message: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut va: *const VaArg = ::std::ptr::null();
    va = __args.as_ptr();
    (unsafe { Prog_End_12(message, true) });
    (unsafe { vfprintf_13(libcc2rs::stderr_unsafe(), message, va) });
    (unsafe { Mono_Printf_14(message, Box::new([])) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_7)) {
        (unsafe { Emergency_Exit_15(1) });
    }
}
pub unsafe fn Load_Uncompress_16(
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
        sptr = ((sptr as *mut libc::c_char)
            .offset((unsafe { BufferClass::Get_Size(&raw mut (*uncomp_buff)) }) as isize)
            .offset(
                -(((size as usize).wrapping_add((::std::mem::size_of::<CompHeaderType>() as usize)))
                    as isize),
            ) as *mut ::libc::c_void);
    }
    (unsafe {
        let _source: *const ::libc::c_void =
            ((&mut header as *mut CompHeaderType) as *const ::libc::c_void);
        let _bytes_to_copy: u32 = (::std::mem::size_of::<CompHeaderType>() as u32);
        Mem_Copy_6(_source, sptr, _bytes_to_copy)
    });
    (unsafe {
        FileClass::Read(
            &raw mut (*file),
            ((sptr as *mut libc::c_char).offset((::std::mem::size_of::<CompHeaderType>()) as isize)
                as *mut ::libc::c_void),
            (size as i32),
        )
    });
    size = (((unsafe { Uncompress_Data_17((sptr).cast_const(), dptr) }) as u32) as u16);
    if (opened != 0) {
        (unsafe { FileClass::Close(&raw mut (*file)) });
    }
    return (size as i32);
}
pub unsafe fn Load_Picture_18(
    mut filename: *const libc::c_char,
    scratchbuf: *mut BufferClass,
    destbuf: *mut BufferClass,
    mut palette: *mut u8,
    mut _a4: PicturePlaneType,
) -> i32 {
    object_unsafe!(file, CCFileClass::construct_1(filename));
    return ((unsafe {
        Load_Uncompress_16(
            &mut file,
            scratchbuf,
            destbuf,
            (palette as *mut ::libc::c_void),
        )
    }) / (8000));
}
pub unsafe fn Load_Alloc_Data_19(file: *mut FileClass) -> *mut ::libc::c_void {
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
pub unsafe fn Translucent_Table_Size_20(mut count: i32) -> i32 {
    return (((256_i64) + ((256_i64) * (count as i64))) as i32);
}
pub unsafe fn Build_Translucent_Table_21(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if (count != 0) && (!(control).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (Box::leak(
                (0..((unsafe { Translucent_Table_Size_20(count) }) as usize))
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
            table = ((buffer as *mut u8).offset((256) as isize)).cast_const();
            index = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    (*(buffer as *mut u8)
                        .offset(((*control.offset((index) as isize)).SourceColor) as isize)) =
                        (index as u8);
                    (unsafe {
                        let _color: i32 = ((*control.offset((index) as isize)).DestColor as i32);
                        let _frac: i32 = ((*control.offset((index) as isize)).Fading as i32);
                        Build_Fading_Table_22(
                            (unsafe { PaletteClass::Get_Data_4(&raw const (*palette)) }),
                            (table as *mut ::libc::c_void).cast_const(),
                            _color,
                            _frac,
                        )
                    });
                    table = ((table as *mut u8).offset((256) as isize)).cast_const();
                }
                index.postfix_inc();
            }
        }
    }
    return (buffer);
}
pub unsafe fn Conquer_Build_Translucent_Table_23(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut table: *const u8 = std::ptr::null();
    if (count != 0) && (!(control).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (Box::leak(
                (0..((unsafe { Translucent_Table_Size_20(count) }) as usize))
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
            table = ((buffer as *mut u8).offset((256) as isize)).cast_const();
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        (*(buffer as *mut u8)
                            .offset(((*control.offset((index) as isize)).SourceColor) as isize)) =
                            (index as u8);
                        (unsafe {
                            let _color: i32 =
                                ((*control.offset((index) as isize)).DestColor as i32);
                            let _frac: i32 = ((*control.offset((index) as isize)).Fading as i32);
                            Conquer_Build_Fading_Table_24(
                                palette,
                                (table as *mut ::libc::c_void),
                                _color,
                                _frac,
                            )
                        });
                        table = ((table as *mut u8).offset((256) as isize)).cast_const();
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    return (buffer);
}
pub unsafe fn Make_Fading_Table_25(
    palette: *const PaletteClass,
    mut dest: *mut ::libc::c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut ::libc::c_void {
    if !(dest).is_null() {
        let mut ptr: *mut u8 = (dest as *mut u8);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_1_COLOR_COUNT as i32)) {
                'for_body: {
                    let mut trycolor: RGBClass = (*(unsafe {
                        PaletteClass::operator_index_3(&raw const (*palette), (index as u32))
                    }));
                    (unsafe {
                        RGBClass::Adjust(
                            &raw mut trycolor,
                            frac,
                            &(*(unsafe {
                                PaletteClass::operator_index_3(
                                    &raw const (*palette),
                                    (color as u32),
                                )
                            })),
                        )
                    });
                    (*ptr.postfix_inc()) =
                        ((unsafe { PaletteClass::Closest_Color(&raw const (*palette), &trycolor) })
                            as u8);
                }
                index.postfix_inc();
            }
        }
    }
    return (dest);
}
pub unsafe fn Conquer_Build_Fading_Table_24(
    palette: *const PaletteClass,
    mut dest: *mut ::libc::c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut ::libc::c_void {
    if !(dest).is_null() {
        let mut ptr: *mut u8 = (dest as *mut u8);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_1_COLOR_COUNT as i32)) {
                'for_body: {
                    if ((index) > ((anon_1_COLOR_COUNT as i32) - (16))) || ((index) == (0)) {
                        (*ptr.postfix_inc()) = (index as u8);
                    } else {
                        let mut trycolor: RGBClass = (*(unsafe {
                            PaletteClass::operator_index_3(&raw const (*palette), (index as u32))
                        }));
                        (unsafe {
                            RGBClass::Adjust(
                                &raw mut trycolor,
                                frac,
                                &(*(unsafe {
                                    PaletteClass::operator_index_3(
                                        &raw const (*palette),
                                        (color as u32),
                                    )
                                })),
                            )
                        });
                        let mut best: i32 = -1_i32;
                        let mut bvalue: i32 = 0;
                        {
                            let mut id: i32 = ((anon_1_COLOR_COUNT as i32) - (16));
                            'loop_: while ((id) < ((anon_1_COLOR_COUNT as i32) - (1))) {
                                'for_body: {
                                    let mut diff: i32 = (unsafe {
                                        RGBClass::Difference(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index_3(
                                                    &raw const (*palette),
                                                    (id as u32),
                                                )
                                            })),
                                            &trycolor,
                                        )
                                    });
                                    if ((best) == (-1_i32)) || ((diff) < (bvalue)) {
                                        best = id;
                                        bvalue = diff;
                                    }
                                }
                                id.postfix_inc();
                            }
                        }
                        (*ptr.postfix_inc()) = (best as u8);
                    }
                }
                index.postfix_inc();
            }
        }
    }
    return (dest);
}
pub unsafe fn __cpp2rust_init_globals() {}
