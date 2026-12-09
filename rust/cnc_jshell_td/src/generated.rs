use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct CompHeaderType {
    pub Method: c_char,
    pub pad: c_char,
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
#[derive(Copy, Clone, Default)]
pub struct TLucentType {
    pub SourceColor: u8,
    pub DestColor: u8,
    pub Fading: u8,
    pub reserved: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferClass {
    pub Buffer: *mut c_void,
    pub Size: i32,
}
impl BufferClass {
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
pub unsafe fn Add_Long_To_Pointer_1(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
pub unsafe fn Mem_Copy_2(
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
pub unsafe fn Small_Icon_4(
    mut iconptr: *const c_void,
    mut iconnum: i32,
) -> *mut c_void {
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
                    (*_icon_5_get_mut())[(index) as usize] =
                        (*data.offset((_offsets[(index) as usize]) as isize));
                }
                index.postfix_inc();
            }
        }
    }
    return ((*_icon_5_get_mut()).as_mut_ptr()
        as *mut c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _icon_5_SyncCell<T>(T);
impl<T> std::ops::Deref for _icon_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _icon_5_SyncCell<T> {}
unsafe impl<T> Send for _icon_5_SyncCell<T> {}

unsafe fn __static_init__icon_5() -> _icon_5_SyncCell<[u8; 9]> {
    _icon_5_SyncCell(unsafe {  [0_u8; 9] 
    })
}

/// The static, initialised exactly once.
pub static _icon_5: std::sync::OnceLock<_icon_5_SyncCell<[u8; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _icon_5_get() -> &'static [u8; 9] {
    &_icon_5.get_or_init(|| unsafe { __static_init__icon_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _icon_5_get_mut() -> &'static mut [u8; 9] {
    let cell = _icon_5.get_or_init(|| unsafe { __static_init__icon_5() });
    &mut (*(cell as *const _icon_5_SyncCell<[u8; 9]> as *mut _icon_5_SyncCell<[u8; 9]>)).0
}
pub unsafe fn Set_Window_6(mut window: i32, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] = ((w) >> (3));
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] = h;
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWX) as usize] = ((x) >> (3));
    (*&raw mut WindowList_0)[(window) as usize]
        [(WindowIndexType_WINDOWY) as usize] = y;
}
#[allow(deref_nullptr)]
pub unsafe fn Fatal_7(mut message: *const c_char, _args: *const c_void) {
    // The shipped routine formats the message into `stderr` and never
    // returns. Rust cannot define a C-variadic function, so the format
    // expansion is the recorded seam; the shipped non-returning control
    // flow below is kept, and the harness never takes this path.
    Prog_End_8();
    Mono_Printf_10(message);
    GlyphX_Debug_Print_11(c"Fatal".as_ptr());
    GlyphX_Debug_Print_11(message);
    if !(*&raw mut RunningAsDLL_3) {
        std::process::exit(1);
    } else {
        (*(std::ptr::null_mut::<i32>())) = 0;
    }
}
pub unsafe fn Load_Uncompress_12(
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
        let _source: *const c_void =
            ((&mut header as *mut CompHeaderType) as *const c_void);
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
pub unsafe fn Load_Alloc_Data_14(file: *mut FileClass) -> *mut c_void {
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    ptr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
    if !(ptr).is_null() {
        (unsafe { FileClass::Read(&raw mut (*file), ptr, size) });
    }
    return (ptr);
}
pub unsafe fn Translucent_Table_Size_15(mut count: i32) -> i32 {
    return (((256_i64) + ((256_i64) * (count as i64))) as i32);
}
pub unsafe fn Build_Translucent_Table_16(
    mut palette: *const c_void,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if ((count != 0) && (!(control).is_null())) && (!(palette).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { Translucent_Table_Size_15(count) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        }
        if !(buffer).is_null() {
            {
                let mut byte_0 = buffer as *mut u8;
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
                            (table as *mut c_void).cast_const(),
                            _color,
                            _frac,
                        )
                    });
                    table = ((unsafe {
                        Add_Long_To_Pointer_1((table as *mut c_void).cast_const(), 256)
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
    mut palette: *const c_void,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut table: *const u8 = std::ptr::null();
    let mut index: i32 = 0_i32;
    if ((count != 0) && (!(control).is_null())) && (!(palette).is_null()) {
        if !(!(buffer).is_null()) {
            buffer = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((unsafe { Translucent_Table_Size_15(count) }) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        }
        if !(buffer).is_null() {
            {
                let mut byte_0 = buffer as *mut u8;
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
                            (table as *mut c_void),
                            _color,
                            _frac,
                        )
                    });
                    table = ((unsafe {
                        Add_Long_To_Pointer_1((table as *mut c_void).cast_const(), 256)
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

// ---------------------------------------------------------------------------
// The closure's state and its behavioural seams.
//
// `WindowList` (`GLOBALS.CPP:913`) and `RunningAsDLL` (`FUNCTION.H:781`) are
// extern globals the translator references but cannot declare. The recorders
// and the three helpers carry the same spelling as `jshellstub.cpp`; the
// differential harness compares the two sides on every path it drives.
pub static mut WindowList_0: [[i32; 8]; 16] = [[0; 8]; 16];
pub static mut RunningAsDLL_3: bool = false;

unsafe fn Prog_End_8() {}
unsafe fn Mono_Printf_10(_string: *const c_char) -> i32 { 0 }
unsafe fn GlyphX_Debug_Print_11(_text: *const c_char) {}

/// `Uncompress_Data` from `WIN32LIB/LOAD.CPP:330-384`: NOCOMPRESS copies,
/// LCW decodes through the already-migrated `cnc_lcwuncmp`, HORIZONTAL is
/// compiled out in the shipped build.
unsafe fn Uncompress_Data_13(src: *const c_void, dst: *mut c_void) -> u32 {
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

/// `Build_Fading_Table` (`WIN32LIB/MISC.H:233`; body in the Win32 library, not
/// in the tree): each gun moves `(orig-target)*frac/256` toward the target and
/// the nearest of the 256 palette entries is selected. The documented C&C fade.
unsafe fn Build_Fading_Table_17(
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

/// `Conquer_Build_Fading_Table` (`TIBERIANDAWN/SUPPORT.ASM:192-379`), the
/// portable transcription: black stays black, the main sweep covers 1..239, the
/// nearest match is searched in the 16-entry exception range 240..255, and
/// 240..255 are then filled with themselves.
unsafe fn Conquer_Build_Fading_Table_19(
    palette: *const c_void,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    if palette.is_null() || dest.is_null() {
        return dest;
    }
    let pal = palette as *const u8;
    let out = dest as *mut u8;
    let mut frac = frac;
    if frac > 255 { frac = 255; }
    let tr = *pal.add((color * 3) as usize) as i32;
    let tg = *pal.add((color * 3 + 1) as usize) as i32;
    let tb = *pal.add((color * 3 + 2) as usize) as i32;
    *out = 0;
    for index in 1..240i32 {
        let origr = *pal.add((index * 3) as usize) as i32;
        let origg = *pal.add((index * 3 + 1) as usize) as i32;
        let origb = *pal.add((index * 3 + 2) as usize) as i32;
        let half = frac >> 1;
        let idealr = (origr
            - ((((origr - tr) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let idealg = (origg
            - ((((origg - tg) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let idealb = (origb
            - ((((origb - tb) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let mut matchvalue = 0xFFFF_FFFFu32;
        let mut matchcolor = color;
        for id in 240..256i32 {
            let dr = (*pal.add((id * 3) as usize) as i32 - idealr as i32) as i8 as i32;
            let dg = (*pal.add((id * 3 + 1) as usize) as i32 - idealg as i32) as i8 as i32;
            let db = (*pal.add((id * 3 + 2) as usize) as i32 - idealb as i32) as i8 as i32;
            let diff = (dr * dr + dg * dg + db * db) as u32;
            if diff == 0 {
                matchcolor = id;
                break;
            }
            if diff < matchvalue {
                matchvalue = diff;
                matchcolor = id;
            }
        }
        *out.add(index as usize) = matchcolor as u8;
    }
    for index in 240..256i32 {
        *out.add(index as usize) = index as u8;
    }
    dest
}
