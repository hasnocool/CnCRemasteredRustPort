use std::ffi::{c_void};
pub type anon_1 = u32;
pub const anon_1_MAX_VALUE: anon_1 = 255;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HSVClass {
    Hue: u8,
    Saturation: u8,
    Value: u8,
}
impl HSVClass {
pub unsafe fn construct_1(this: *mut Self, mut hue: u8, mut saturation: u8, mut value: u8) {
        (&raw mut (*this).Hue).write(hue);
        (&raw mut (*this).Saturation).write(saturation);
        (&raw mut (*this).Value).write(value);
    }
pub unsafe fn Hue_Component(this: *const Self) -> i32 {
        return (((*this).Hue) as i32);
    }
pub unsafe fn Saturation_Component(this: *const Self) -> i32 {
        return (((*this).Saturation) as i32);
    }
pub unsafe fn Value_Component(this: *const Self) -> i32 {
        return (((*this).Value) as i32);
    }
pub unsafe fn Adjust(this: *mut Self, mut ratio: i32, hsv: *const HSVClass) {
        ratio &= 255;
        let mut value: i32 = ((unsafe { HSVClass::Value_Component(&raw const (*hsv)) })
            - (unsafe { HSVClass::Value_Component((this).cast_const()) }));
        (*this).Value = (((unsafe { HSVClass::Value_Component((this).cast_const()) })
            + (((value) * (ratio)) / (256))) as u8);
        let mut saturation: i32 = ((unsafe { HSVClass::Saturation_Component(&raw const (*hsv)) })
            - (unsafe { HSVClass::Saturation_Component((this).cast_const()) }));
        (*this).Saturation = (((unsafe { HSVClass::Saturation_Component((this).cast_const()) })
            + (((saturation) * (ratio)) / (256))) as u8);
        let mut hue: i32 = ((unsafe { HSVClass::Hue_Component(&raw const (*hsv)) })
            - (unsafe { HSVClass::Hue_Component((this).cast_const()) }));
        (*this).Hue = (((unsafe { HSVClass::Hue_Component((this).cast_const()) })
            + (((hue) * (ratio)) / (256))) as u8);
    }
pub unsafe fn Difference(this: *const Self, hsv: *const HSVClass) -> i32 {
        let mut hue: i32 = (((*this).Hue as i32) - ((*hsv).Hue as i32));
        if ((hue) < (0)) {
            hue = -hue;
        }
        let mut saturation: i32 = (((*this).Saturation as i32) - ((*hsv).Saturation as i32));
        if ((saturation) < (0)) {
            saturation = -saturation;
        }
        let mut value: i32 = (((*this).Value as i32) - ((*hsv).Value as i32));
        if ((value) < (0)) {
            value = -value;
        }
        return ((((hue) * (hue)) + ((saturation) * (saturation))) + ((value) * (value)));
    }
pub unsafe fn to_RGBClass_3(this: *const Self) -> RGBClass {
        let mut i: u32 = 0_u32;
        let mut f: u32 = 0_u32;
        let mut tmp: u32 = 0_u32;
        let mut values: [u32; 7] = [0_u32; 7];
        let mut hue: i32 = (unsafe { HSVClass::Hue_Component(this) });
        let mut saturation: i32 = (unsafe { HSVClass::Saturation_Component(this) });
        let mut value: i32 = (unsafe { HSVClass::Value_Component(this) });
        let mut red: i32 = 0_i32;
        let mut green: i32 = 0_i32;
        let mut blue: i32 = 0_i32;
        hue *= 6;
        f = (((hue) % (255)) as u32);
        values[(1) as usize] = {
            values[(2) as usize] = (value as u32);
            values[(2) as usize]
        };
        tmp = ((saturation as u32).wrapping_mul(f)).wrapping_div(255_u32);
        values[(3) as usize] =
            ((value as u32).wrapping_mul(((255_u32).wrapping_sub(tmp)))).wrapping_div(255_u32);
        values[(4) as usize] = {
            values[(5) as usize] = ((((value) * ((255) - (saturation))) / (255)) as u32);
            values[(5) as usize]
        };
        tmp = (255_u32).wrapping_sub(
            ((saturation as u32).wrapping_mul(((255_u32).wrapping_sub(f)))).wrapping_div(255_u32),
        );
        values[(6) as usize] = ((value as u32).wrapping_mul(tmp)).wrapping_div(255_u32);
        i = (((hue) / (255)) as u32);
        i = (i).wrapping_add((if ((i) > (4_u32)) { -4_i32 } else { 2 } as u32));
        red = (values[(i) as usize] as i32);
        i = (i).wrapping_add((if ((i) > (4_u32)) { -4_i32 } else { 2 } as u32));
        blue = (values[(i) as usize] as i32);
        i = (i).wrapping_add((if ((i) > (4_u32)) { -4_i32 } else { 2 } as u32));
        green = (values[(i) as usize] as i32);
        return ({
            let mut __v: RGBClass = std::mem::zeroed();
            RGBClass::construct_1(&raw mut __v, (red as u8), (green as u8), (blue as u8));
            __v
        });
    }
pub unsafe fn Set(this: *const Self, mut color: i32) {
        let mut rgb: RGBClass = (unsafe { HSVClass::to_RGBClass_3(&raw const (*this)) });
        // The remainder is `RGBClass::Set` as restored in `cnc_rgb`: the
        // `Raw_*` calls are the Win32 no-ops they are in the original, and the
        // palette write funnels into `cnc_palette`, which owns the storage the
        // `pal.asm` byte array provided.
        (unsafe { RGBClass::Raw_Color_Prep((color as u8)) });
        (unsafe { RGBClass::Raw_Set(&raw const rgb) });
        cnc_palette::set_index(color, rgb.Red, rgb.Green, rgb.Blue);
    }
}
impl Default for HSVClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HSVClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_2 = u32;
pub const anon_2_MAX_VALUE: anon_2 = 255;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RGBClass {
    Red: u8,
    Green: u8,
    Blue: u8,
}
impl RGBClass {
    pub fn red(&self) -> u8 { self.Red }
    pub fn green(&self) -> u8 { self.Green }
    pub fn blue(&self) -> u8 { self.Blue }
}

impl RGBClass {
pub unsafe fn construct_1(this: *mut Self, mut red: u8, mut green: u8, mut blue: u8) {
        (&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));
        (&raw mut (*this).Green).write((((green as i32) >> (2)) as u8));
        (&raw mut (*this).Blue).write((((blue as i32) >> (2)) as u8));
    }
pub unsafe fn Red_Component(this: *const Self) -> i32 {
        return ((((*this).Red as i32) << (2)) | (((*this).Red as i32) >> (6)));
    }
pub unsafe fn Green_Component(this: *const Self) -> i32 {
        return ((((*this).Green as i32) << (2)) | (((*this).Green as i32) >> (6)));
    }
pub unsafe fn Blue_Component(this: *const Self) -> i32 {
        return ((((*this).Blue as i32) << (2)) | (((*this).Blue as i32) >> (6)));
    }
unsafe fn Raw_Set(this: *const Self) {}
unsafe fn Raw_Color_Prep(mut color: u8) {}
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
pub unsafe fn to_HSVClass_3(this: *const Self) -> HSVClass {
        let mut hue: i32 = 0_i32;
        let mut saturation: i32 = 0_i32;
        let mut value: i32 = 0_i32;
        let mut red: i32 = (unsafe { RGBClass::Red_Component(this) });
        let mut green: i32 = (unsafe { RGBClass::Green_Component(this) });
        let mut blue: i32 = (unsafe { RGBClass::Blue_Component(this) });
        hue = 0;
        value = if ((red) > (green)) { red } else { green };
        if ((blue) > (value)) {
            value = blue;
        }
        let mut white: i32 = if ((red) < (green)) { red } else { green };
        if ((blue) < (white)) {
            white = blue;
        }
        saturation = 0;
        if (value != 0) {
            saturation = ((((value) - (white)) * (255)) / (value));
        }
        if ((saturation) != (0)) {
            let mut tmp: u32 = (((value) - (white)) as u32);
            let mut r1: u32 = ((((value) - (red)) * (255)) as u32).wrapping_div(tmp);
            let mut g1: u32 = ((((value) - (green)) * (255)) as u32).wrapping_div(tmp);
            let mut b1: u32 = ((((value) - (blue)) * (255)) as u32).wrapping_div(tmp);
            if ((value) == (red)) {
                if ((white) == (green)) {
                    tmp = (((5) * (256)) as u32).wrapping_add(b1);
                } else {
                    tmp = (((1) * (256)) as u32).wrapping_sub(g1);
                }
            } else {
                if ((value) == (green)) {
                    if ((white) == (blue)) {
                        tmp = (((1) * (256)) as u32).wrapping_add(r1);
                    } else {
                        tmp = (((3) * (256)) as u32).wrapping_sub(b1);
                    }
                } else {
                    if ((white) == (red)) {
                        tmp = (((3) * (256)) as u32).wrapping_add(g1);
                    } else {
                        tmp = (((5) * (256)) as u32).wrapping_sub(r1);
                    }
                }
            }
            hue = (((tmp).wrapping_div(6_u32)) as i32);
        }
        return ({
            let mut __v: HSVClass = std::mem::zeroed();
            HSVClass::construct_1(&raw mut __v, (hue as u8), (saturation as u8), (value as u8));
            __v
        });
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackColor_0_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackColor_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackColor_0_SyncCell<T> {}
unsafe impl<T> Send for BlackColor_0_SyncCell<T> {}

unsafe fn __static_init_BlackColor_0() -> BlackColor_0_SyncCell<HSVClass> {
    BlackColor_0_SyncCell(unsafe { 
    {
        let mut __v: HSVClass = std::mem::zeroed();
        HSVClass::construct_1(&raw mut __v, 0_u8, 0_u8, 0_u8);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static BlackColor_0: std::sync::OnceLock<BlackColor_0_SyncCell<HSVClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackColor_0_get() -> &'static HSVClass {
    &BlackColor_0.get_or_init(|| unsafe { __static_init_BlackColor_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackColor_0_get_mut() -> &'static mut HSVClass {
    let cell = BlackColor_0.get_or_init(|| unsafe { __static_init_BlackColor_0() });
    &mut (*(cell as *const BlackColor_0_SyncCell<HSVClass> as *mut BlackColor_0_SyncCell<HSVClass>)).0
}

pub type anon_4 = u32;
pub const anon_4_COLOR_COUNT: anon_4 = 256;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_3(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_4_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_4_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_eq(this: *const Self, palette: *const PaletteClass) -> i32 {
        if ((this) == (palette)) {
            return ((true) as i32);
        }
        return ((({
            let mut sa = core::slice::from_raw_parts(
                ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let mut sb = core::slice::from_raw_parts(
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32);
    }
    pub unsafe fn operator_ne(this: *const Self, palette: *const PaletteClass) -> i32 {
        return ((!((unsafe { PaletteClass::operator_eq(this, palette) }) != 0)) as i32);
    }
    pub unsafe fn Get_Data_8(this: *const Self) -> *const c_void {
        return ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const c_void);
    }
    pub unsafe fn Get_Data_9(this: *mut Self) -> *mut c_void {
        return ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut c_void);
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackColor_3_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackColor_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackColor_3_SyncCell<T> {}
unsafe impl<T> Send for BlackColor_3_SyncCell<T> {}

unsafe fn __static_init_BlackColor_3() -> BlackColor_3_SyncCell<RGBClass> {
    BlackColor_3_SyncCell(unsafe { 
    {
        let mut __v: RGBClass = std::mem::zeroed();
        RGBClass::construct_1(&raw mut __v, 0_u8, 0_u8, 0_u8);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static BlackColor_3: std::sync::OnceLock<BlackColor_3_SyncCell<RGBClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackColor_3_get() -> &'static RGBClass {
    &BlackColor_3.get_or_init(|| unsafe { __static_init_BlackColor_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackColor_3_get_mut() -> &'static mut RGBClass {
    let cell = BlackColor_3.get_or_init(|| unsafe { __static_init_BlackColor_3() });
    &mut (*(cell as *const BlackColor_3_SyncCell<RGBClass> as *mut BlackColor_3_SyncCell<RGBClass>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *BlackColor_0_get();
    *BlackColor_3_get();
}
