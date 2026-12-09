use std::ffi::{c_char, c_void};
pub unsafe fn MIN_0(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
    pub Handle: *mut c_void,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Handle = (std::ptr::null_mut());
        (*this).Name[(0) as usize] = ('\0' as c_char);
        (unsafe { CCFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const c_char,
    ) -> *const c_char {
        (unsafe {
            let ___dest: *mut c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).Name
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        return (((*this).Name).as_mut_ptr()).cast_const();
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if (((*this).Name[(0) as usize] as i32) == (('\0' as c_char) as i32)) {
            return ((false) as i32);
        }
        if ((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        let mut probe: *mut c_void =
            cnc_fopen(((*this).Name.as_mut_ptr()).cast_const(), c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        cnc_fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Open_6(
        this: *mut Self,
        mut filename: *const c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { CCFileClass::Set_Name(this, filename) });
        return (unsafe { CCFileClass::Open_7(this, rights) });
    }
    pub unsafe fn Open_7(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { CCFileClass::Close(this) });
        if (((*this).Name[(0) as usize] as i32) == (('\0' as c_char) as i32)) {
            return ((false) as i32);
        }
        let mut mode: *const c_char = std::ptr::null();
        'switch: {
            match { rights } {
                __v if __v == 1 => {
                    mode = c"rb".as_ptr();
                    break 'switch;
                }
                __v if __v == 2 => {
                    mode = c"wb".as_ptr();
                    break 'switch;
                }
                _ => {
                    return ((false) as i32);
                }
            }
        };
        (*this).Handle = cnc_fopen(((*this).Name.as_mut_ptr()).cast_const(), mode);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        if !((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return (0);
        }
        return ((cnc_fread(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if !((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return (0);
        }
        return ((cnc_fwrite(buffer, 1_usize, (size as usize), (*this).Handle))
            as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            cnc_fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const c_char) {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolationPaletteChanged_3_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolationPaletteChanged_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolationPaletteChanged_3_SyncCell<T> {}
unsafe impl<T> Send for InterpolationPaletteChanged_3_SyncCell<T> {}

unsafe fn __static_init_InterpolationPaletteChanged_3() -> InterpolationPaletteChanged_3_SyncCell<i32> {
    InterpolationPaletteChanged_3_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static InterpolationPaletteChanged_3: std::sync::OnceLock<InterpolationPaletteChanged_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPaletteChanged_3_get() -> &'static i32 {
    &InterpolationPaletteChanged_3.get_or_init(|| unsafe { __static_init_InterpolationPaletteChanged_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPaletteChanged_3_get_mut() -> &'static mut i32 {
    let cell = InterpolationPaletteChanged_3.get_or_init(|| unsafe { __static_init_InterpolationPaletteChanged_3() });
    &mut (*(cell as *const InterpolationPaletteChanged_3_SyncCell<i32> as *mut InterpolationPaletteChanged_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteInterpolationTable_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteInterpolationTable_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteInterpolationTable_4_SyncCell<T> {}
unsafe impl<T> Send for PaletteInterpolationTable_4_SyncCell<T> {}

unsafe fn __static_init_PaletteInterpolationTable_4() -> PaletteInterpolationTable_4_SyncCell<[[u8; 256]; 256]> {
    PaletteInterpolationTable_4_SyncCell(unsafe {  [[0_u8; 256]; 256] 
    })
}

/// The static, initialised exactly once.
pub static PaletteInterpolationTable_4: std::sync::OnceLock<PaletteInterpolationTable_4_SyncCell<[[u8; 256]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteInterpolationTable_4_get() -> &'static [[u8; 256]; 256] {
    &PaletteInterpolationTable_4.get_or_init(|| unsafe { __static_init_PaletteInterpolationTable_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteInterpolationTable_4_get_mut() -> &'static mut [[u8; 256]; 256] {
    let cell = PaletteInterpolationTable_4.get_or_init(|| unsafe { __static_init_PaletteInterpolationTable_4() });
    &mut (*(cell as *const PaletteInterpolationTable_4_SyncCell<[[u8; 256]; 256]> as *mut PaletteInterpolationTable_4_SyncCell<[[u8; 256]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolationPalette_2_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolationPalette_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolationPalette_2_SyncCell<T> {}
unsafe impl<T> Send for InterpolationPalette_2_SyncCell<T> {}

unsafe fn __static_init_InterpolationPalette_2() -> InterpolationPalette_2_SyncCell<*mut u8> {
    InterpolationPalette_2_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static InterpolationPalette_2: std::sync::OnceLock<InterpolationPalette_2_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPalette_2_get() -> &'static *mut u8 {
    &InterpolationPalette_2.get_or_init(|| unsafe { __static_init_InterpolationPalette_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolationPalette_2_get_mut() -> &'static mut *mut u8 {
    let cell = InterpolationPalette_2.get_or_init(|| unsafe { __static_init_InterpolationPalette_2() });
    &mut (*(cell as *const InterpolationPalette_2_SyncCell<*mut u8> as *mut InterpolationPalette_2_SyncCell<*mut u8>)).0
}
pub unsafe fn Read_Interpolation_Palette_5(mut palette_file_name: *const c_char) {
    let mut palette_file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut palette_file, palette_file_name);
    if ((unsafe { CCFileClass::Is_Available(&raw mut palette_file, (false as i32)) }) != 0) {
        (unsafe { CCFileClass::Open_7(&raw mut palette_file, 1) });
        (unsafe {
            CCFileClass::Read(
                &raw mut palette_file,
                ((&mut (*PaletteInterpolationTable_4_get_mut())
                    [(0) as usize][(0) as usize] as *mut u8)
                    as *mut c_void),
                ((256) * (256)),
            )
        });
        (unsafe { CCFileClass::Close(&raw mut palette_file) });
        (*InterpolationPaletteChanged_3_get_mut()) = 0;
    }
}
pub unsafe fn Write_Interpolation_Palette_6(mut palette_file_name: *const c_char) {
    let mut palette_file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut palette_file, palette_file_name);
    if !((unsafe { CCFileClass::Is_Available(&raw mut palette_file, (false as i32)) }) != 0) {
        (unsafe { CCFileClass::Open_7(&raw mut palette_file, 2) });
        (unsafe {
            CCFileClass::Write(
                &raw mut palette_file,
                ((&mut (*PaletteInterpolationTable_4_get_mut())
                    [(0) as usize][(0) as usize] as *mut u8)
                    as *const c_void),
                ((256) * (256)),
            )
        });
        (unsafe { CCFileClass::Close(&raw mut palette_file) });
    }
}
pub unsafe fn Create_Palette_Interpolation_Table_7() {
    (*InterpolationPaletteChanged_3_get_mut()) = 0;
    return;
}
pub unsafe fn Increase_Palette_Luminance_8(
    mut palette: *mut u8,
    mut red_percentage: i32,
    mut green_percentage: i32,
    mut blue_percentage: i32,
    mut cap: i32,
) {
    let mut red: u32 = 0_u32;
    let mut green: u32 = 0_u32;
    let mut blue: u32 = 0_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((256) * (3))) {
            'for_body: {
                red = ((*(palette.offset((i) as isize))) as u32);
                green = ((*(palette.offset((i) as isize).offset((1) as isize))) as u32);
                blue = ((*(palette.offset((i) as isize).offset((2) as isize))) as u32);
                red = (red).wrapping_add(
                    ((red).wrapping_mul((red_percentage as u32))).wrapping_div(100_u32),
                );
                green = (green).wrapping_add(
                    ((green).wrapping_mul((green_percentage as u32))).wrapping_div(100_u32),
                );
                blue = (blue).wrapping_add(
                    ((blue).wrapping_mul((blue_percentage as u32))).wrapping_div(100_u32),
                );
                red = ((unsafe { MIN_0(cap, (red as i32)) }) as u32);
                green = ((unsafe { MIN_0(cap, (green as i32)) }) as u32);
                blue = ((unsafe { MIN_0(cap, (blue as i32)) }) as u32);
                (*(palette.offset((i) as isize))) = (red as u8);
                (*(palette.offset((i) as isize).offset((1) as isize))) = (green as u8);
                (*(palette.offset((i) as isize).offset((2) as isize))) = (blue as u8);
            }
            i += 3;
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CopyType_9_SyncCell<T>(T);
impl<T> std::ops::Deref for CopyType_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CopyType_9_SyncCell<T> {}
unsafe impl<T> Send for CopyType_9_SyncCell<T> {}

unsafe fn __static_init_CopyType_9() -> CopyType_9_SyncCell<i32> {
    CopyType_9_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CopyType_9: std::sync::OnceLock<CopyType_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CopyType_9_get() -> &'static i32 {
    &CopyType_9.get_or_init(|| unsafe { __static_init_CopyType_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CopyType_9_get_mut() -> &'static mut i32 {
    let cell = CopyType_9.get_or_init(|| unsafe { __static_init_CopyType_9() });
    &mut (*(cell as *const CopyType_9_SyncCell<i32> as *mut CopyType_9_SyncCell<i32>)).0
}
pub unsafe fn Interpolate_2X_Scale_10(
    mut source: *mut GraphicBufferClass,
    mut dest: *mut GraphicViewPortClass,
    mut palette_file_name: *const c_char,
) {
}
// Stable entries: the translator's numeric suffixes shift when the
// closure changes; the wrapper and the parity tests call these names.
pub unsafe fn cnc_interpal_td_read(name: *const c_char) {
    Read_Interpolation_Palette_5(name)
}
pub unsafe fn cnc_interpal_td_write(name: *const c_char) {
    Write_Interpolation_Palette_6(name)
}
pub unsafe fn cnc_interpal_td_create_table() {
    Create_Palette_Interpolation_Table_7()
}
pub unsafe fn cnc_interpal_td_increase_luminance(
    palette: *mut u8,
    red_percentage: i32,
    green_percentage: i32,
    blue_percentage: i32,
    cap: i32,
) {
    Increase_Palette_Luminance_8(
        palette,
        red_percentage,
        green_percentage,
        blue_percentage,
        cap,
    )
}
pub unsafe fn cnc_interpal_td_interpolate(
    source: *mut GraphicBufferClass,
    dest: *mut GraphicViewPortClass,
    name: *const c_char,
) {
    Interpolate_2X_Scale_10(source, dest, name)
}
pub unsafe fn cnc_interpal_td_changed() -> i32 {
    *InterpolationPaletteChanged_3_get()
}
pub unsafe fn cnc_interpal_td_set_changed(value: i32) {
    *InterpolationPaletteChanged_3_get_mut() = value;
}
pub unsafe fn cnc_interpal_td_copy_type() -> i32 {
    *CopyType_9_get()
}
pub unsafe fn cnc_interpal_td_set_copy_type(value: i32) {
    *CopyType_9_get_mut() = value;
}
pub unsafe fn cnc_interpal_td_interpolation_palette() -> *mut u8 {
    *InterpolationPalette_2_get()
}
pub unsafe fn cnc_interpal_td_set_interpolation_palette(value: *mut u8) {
    *InterpolationPalette_2_get_mut() = value;
}
pub unsafe fn cnc_interpal_td_table() -> *mut u8 {
    (*PaletteInterpolationTable_4_get_mut()).as_mut_ptr().cast()
}
/// The shipped initial state: the flag FALSE, `CopyType` 0, the pointer null
/// and the table zeroed.
pub unsafe fn cnc_interpal_td_reset() {
    cnc_interpal_td_set_changed(0);
    cnc_interpal_td_set_copy_type(0);
    cnc_interpal_td_set_interpolation_palette(std::ptr::null_mut());
    std::ptr::write_bytes(cnc_interpal_td_table(), 0, 256 * 256);
}

pub unsafe fn __cpp2rust_init_globals() {
    *InterpolationPaletteChanged_3_get();
    *PaletteInterpolationTable_4_get();
    *InterpolationPalette_2_get();
    *CopyType_9_get();
}
