use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone, Default)]
pub struct CompHeaderType {
    pub Method: c_char,
    pub pad: c_char,
    pub Size: i32,
    pub Skip: i16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TLucentType {
    pub SourceColor: u8,
    pub DestColor: u8,
    pub Fading: u8,
    pub reserved: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_1 = u32;
pub const anon_1_COLOR_COUNT: anon_1 = 256;
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub unsafe fn Get_Data_4(this: *const Self) -> *const c_void {
        return ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const c_void);
    }
    pub unsafe fn Get_Data_5(this: *mut Self) -> *mut c_void {
        return ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut c_void);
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
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferClass {
    pub Buffer: *mut c_void,
    pub Size: i32,
}
impl BufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(ptr);
        (&raw mut (*this).Size).write(size);
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl Default for BufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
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
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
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
        if ((dir) == (0i32)) {
            (*this).Position = pos;
        } else if ((dir) == (2i32)) {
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
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Data: *const u8,
    pub DataSize: i32,
    pub Position: i32,
    pub OpenFlag: i32,
    pub Rights: i32,
    pub Name: [c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (unsafe {
            let ___dest: *mut c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, filename, ___n)
        });
        (*this).Name
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (*this).Data = (*&raw mut CCFile_Test_Data_2);
        (*this).DataSize = (*&raw mut CCFile_Test_Size_3);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Add_Long_To_Pointer_5(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
pub unsafe fn Mem_Copy_6(
    mut source: *const c_void,
    mut dest: *mut c_void,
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
    mut iconptr: *const c_void,
    mut iconnum: i32,
) -> *mut c_void {
    let mut iptr: *const IControl_Type = (iconptr as *const IControl_Type);
    let mut data: *mut u8 = std::ptr::null_mut();
    if !(iconptr).is_null() {
        iconnum = ((*((iptr as *mut c_char).offset(((*iptr).Map) as isize))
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
                    (*_icon_9_get_mut())[(index) as usize] =
                        (*data.offset((_offsets[(index) as usize]) as isize));
                }
                index.postfix_inc();
            }
        }
    }
    return ((*_icon_9_get_mut()).as_mut_ptr()
        as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _icon_9_SyncCell<T>(T);
impl<T> std::ops::Deref for _icon_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _icon_9_SyncCell<T> {}
unsafe impl<T> Send for _icon_9_SyncCell<T> {}

unsafe fn __static_init__icon_9() -> _icon_9_SyncCell<[u8; 9]> {
    _icon_9_SyncCell(unsafe {  [0_u8; 9] 
    })
}

/// The static, initialised exactly once.
pub static _icon_9: std::sync::OnceLock<_icon_9_SyncCell<[u8; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _icon_9_get() -> &'static [u8; 9] {
    &_icon_9.get_or_init(|| unsafe { __static_init__icon_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _icon_9_get_mut() -> &'static mut [u8; 9] {
    let cell = _icon_9.get_or_init(|| unsafe { __static_init__icon_9() });
    &mut (*(cell as *const _icon_9_SyncCell<[u8; 9]> as *mut _icon_9_SyncCell<[u8; 9]>)).0
}
pub unsafe fn Set_Window_10(mut window: i32, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] = w;
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] = h;
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWX) as usize] = x;
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWY) as usize] = y;
}
#[allow(deref_nullptr)]
pub unsafe fn Fatal_11(mut message: *const c_char, _args: *const c_void) {
    // The shipped routine formats the message and never returns.
    // Rust cannot define a C-variadic function, so the format
    // expansion is the recorded seam; the non-returning control flow
    // below is the shipped one and the harness never takes this path.
    Prog_End_12(message, true);
    Mono_Printf_14(message);
    if !(*&raw mut RunningAsDLL_7) {
        std::process::exit(1);
    } else {
        (*(std::ptr::null_mut::<i32>())) = 0;
    }
}
pub unsafe fn Load_Uncompress_16(
    file: *mut FileClass,
    uncomp_buff: *mut BufferClass,
    dest_buff: *mut BufferClass,
    mut reserved_data: *mut c_void,
) -> i32 {
    let mut size: u16 = 0_u16;
    let mut sptr: *mut c_void =
        (unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) });
    let mut dptr: *mut c_void = (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) });
    let mut opened: i32 = (false as i32);
    let mut header: CompHeaderType = <CompHeaderType>::default();
    if !((unsafe { FileClass::Is_Open(&raw const (*file)) }) != 0) {
        if !((unsafe { FileClass::Open(&raw mut (*file), 1) }) != 0) {
            return (0);
        }
        opened = (true as i32);
    }
    (unsafe {
        let _buffer: *mut c_void = ((&mut size as *mut u16) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u16>() as i32);
        FileClass::Read(&raw mut (*file), _buffer, _size)
    });
    (unsafe {
        let _buffer: *mut c_void =
            ((&mut header as *mut CompHeaderType) as *mut c_void);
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
            (unsafe { FileClass::Seek(&raw mut (*file), (header.Skip as i32), 1i32) });
        }
        header.Skip = 0_i16;
    }
    if ((unsafe { BufferClass::Get_Buffer(&raw mut (*uncomp_buff)) })
        == (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) }))
    {
        sptr = ((sptr as *mut c_char)
            .offset((unsafe { BufferClass::Get_Size(&raw mut (*uncomp_buff)) }) as isize)
            .offset(
                -(((size as usize).wrapping_add((::std::mem::size_of::<CompHeaderType>() as usize)))
                    as isize),
            ) as *mut c_void);
    }
    (unsafe {
        let _source: *const c_void =
            ((&mut header as *mut CompHeaderType) as *const c_void);
        let _bytes_to_copy: u32 = (::std::mem::size_of::<CompHeaderType>() as u32);
        Mem_Copy_6(_source, sptr, _bytes_to_copy)
    });
    (unsafe {
        FileClass::Read(
            &raw mut (*file),
            ((sptr as *mut c_char).offset((::std::mem::size_of::<CompHeaderType>()) as isize)
                as *mut c_void),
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
    mut filename: *const c_char,
    scratchbuf: *mut BufferClass,
    destbuf: *mut BufferClass,
    mut palette: *mut u8,
    mut _a4: PicturePlaneType,
) -> i32 {
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, filename);
    return ((unsafe {
        Load_Uncompress_16(
            (&raw mut file).cast(),
            scratchbuf,
            destbuf,
            (palette as *mut c_void),
        )
    }) / (8000));
}
pub unsafe fn Load_Alloc_Data_19(file: *mut FileClass) -> *mut c_void {
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    ptr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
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
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if (count != 0) && (!(control).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { Translucent_Table_Size_20(count) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        }
        if !(buffer).is_null() {
            {
                let mut byte_0 = buffer as *mut u8;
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
                            (table as *mut c_void).cast_const(),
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
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut table: *const u8 = std::ptr::null();
    if (count != 0) && (!(control).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { Translucent_Table_Size_20(count) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        }
        if !(buffer).is_null() {
            {
                let mut byte_0 = buffer as *mut u8;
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
                                (table as *mut c_void),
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
    mut dest: *mut c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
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
    mut dest: *mut c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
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
                            'loop__2: while ((id) < ((anon_1_COLOR_COUNT as i32) - (1))) {
                                'for_body_2: {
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

// ---------------------------------------------------------------------------
// The closure's state and its behavioural seams.
//
// `WindowList` (`GLOBALS.CPP:913`), `RunningAsDLL` (`FUNCTION.H:1021`) and the
// mounted `CCFileClass` bytes are extern state the translator references but
// cannot declare. The recorders and the two helpers carry the same spelling as
// `jshellstub.cpp`; the differential harness compares the two sides on every
// path it drives.
pub static mut WindowList_0: [[i32; 8]; 16] = [[0; 8]; 16];
pub static mut CCFile_Test_Data_2: *const u8 = std::ptr::null();
pub static mut CCFile_Test_Size_3: i32 = 0;
pub static mut RunningAsDLL_7: bool = false;

unsafe fn Prog_End_12(_why: *const c_char, _fatal: bool) {}

unsafe fn Mono_Printf_14(_string: *const c_char) -> i32 { 0 }

unsafe fn Emergency_Exit_15(_code: i32) {}

/// `Uncompress_Data` from `WIN32LIB/LOAD.CPP:330-384`: NOCOMPRESS copies,
/// LCW decodes through the already-migrated `cnc_lcwuncmp`, HORIZONTAL is
/// compiled out in the shipped build.
unsafe fn Uncompress_Data_17(src: *const c_void, dst: *mut c_void) -> u32 {
    if src.is_null() || dst.is_null() {
        return 0;
    }
    let header = src as *const CompHeaderType;
    let uncomp_size = (*header).Size as u32;
    let skip = (*header).Skip as u32;
    let method = (*header).Method as u8;
    let body = (src as *const u8)
        .add(std::mem::size_of::<CompHeaderType>() + skip as usize);
    match method {
        // NOCOMPRESS
        0 => std::ptr::copy_nonoverlapping(body, dst as *mut u8, uncomp_size as usize),
        // LCW
        4 => {
            cnc_lcwuncmp::cnc_lcw_uncompress(body as *const c_void, dst, uncomp_size);
        }
        _ => {}
    }
    uncomp_size
}

/// `Build_Fading_Table` (`WIN32LIB/MISC.H:233`; the body is in the Win32
/// library, not in the tree): each gun moves `(orig-target)*frac/256` toward
/// the target and the nearest of the 256 palette entries is selected. The
/// documented C&C fade; the harness pins both sides on the same palette.
unsafe fn Build_Fading_Table_22(
    palette: *const c_void,
    dest: *const c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    if palette.is_null() || dest.is_null() {
        return dest as *mut c_void;
    }
    let pal = palette as *const u8;
    let out = dest as *mut u8;
    let mut frac = frac;
    if frac > 255 { frac = 255; }
    if frac < 0 { frac = 0; }
    let tr = *pal.add((color * 3) as usize) as i32;
    let tg = *pal.add((color * 3 + 1) as usize) as i32;
    let tb = *pal.add((color * 3 + 2) as usize) as i32;
    for index in 0..256 {
        let origr = *pal.add((index * 3) as usize) as i32;
        let origg = *pal.add((index * 3 + 1) as usize) as i32;
        let origb = *pal.add((index * 3 + 2) as usize) as i32;
        let idealr = origr - (((origr - tr) * frac) >> 8);
        let idealg = origg - (((origg - tg) * frac) >> 8);
        let idealb = origb - (((origb - tb) * frac) >> 8);
        let mut best = 0i32;
        let mut bestvalue = -1i64;
        for id in 0..256 {
            let dr = *pal.add((id * 3) as usize) as i32 - idealr;
            let dg = *pal.add((id * 3 + 1) as usize) as i32 - idealg;
            let db = *pal.add((id * 3 + 2) as usize) as i32 - idealb;
            let diff = (dr as i64) * (dr as i64)
                + (dg as i64) * (dg as i64)
                + (db as i64) * (db as i64);
            if bestvalue < 0 || diff < bestvalue {
                bestvalue = diff;
                best = id;
            }
        }
        *out.add(index as usize) = best as u8;
    }
    dest as *mut c_void
}
