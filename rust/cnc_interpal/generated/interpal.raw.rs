extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn MIN_0(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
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
pub struct GraphicBufferClass {}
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
    Handle: *mut ::libc::FILE,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Handle = (std::ptr::null_mut());
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
        (unsafe { CCFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(
        this: *mut Self,
        mut filename: *const libc::c_char,
    ) -> *const libc::c_char {
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
            strncpy_1(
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
            [((::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        return (((*this).Name).as_mut_ptr()).cast_const();
    }
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        if (((*this).Name[(0) as usize] as i32) == (('\0' as libc::c_char) as i32)) {
            return ((false) as i32);
        }
        if ((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return ((true) as i32);
        }
        let mut probe: *mut ::libc::FILE =
            libc::fopen(((*this).Name.as_mut_ptr()).cast_const(), c"rb".as_ptr());
        if (probe).is_null() {
            return ((false) as i32);
        }
        libc::fclose(probe);
        return ((true) as i32);
    }
    pub unsafe fn Open_6(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut rights: i32,
    ) -> i32 {
        (unsafe { CCFileClass::Set_Name(this, filename) });
        return (unsafe { CCFileClass::Open_7(this, rights) });
    }
    pub unsafe fn Open_7(this: *mut Self, mut rights: i32) -> i32 {
        (unsafe { CCFileClass::Close(this) });
        if (((*this).Name[(0) as usize] as i32) == (('\0' as libc::c_char) as i32)) {
            return ((false) as i32);
        }
        let mut mode: *const libc::c_char = std::ptr::null();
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
        (*this).Handle = libc::fopen(((*this).Name.as_mut_ptr()).cast_const(), mode);
        return ((!(((*this).Handle).is_null())) as i32);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        if !((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return (0);
        }
        return ((libcc2rs::fread_unsafe(buffer, 1_usize, (size as usize), (*this).Handle)) as i32);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        if !((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            return (0);
        }
        return ((libcc2rs::fwrite_unsafe(buffer, 1_usize, (size as usize), (*this).Handle))
            as i32);
    }
    pub unsafe fn Close(this: *mut Self) {
        if ((unsafe { CCFileClass::Is_Open((this).cast_const()) }) != 0) {
            libc::fclose((*this).Handle);
            (*this).Handle = (std::ptr::null_mut());
        }
    }
    pub unsafe fn Error(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: *const libc::c_char) {
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (*this).Handle = (std::ptr::null_mut());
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
pub static mut InterpolationPaletteChanged_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PaletteInterpolationTable_3: std::cell::LazyCell<[[u8; 256]; 256]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 256]; 256] });
pub static mut InterpolationPalette_4: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Read_Interpolation_Palette_5(mut palette_file_name: *const libc::c_char) {
    object_unsafe!(palette_file, CCFileClass::construct_1(palette_file_name));
    if ((unsafe { CCFileClass::Is_Available(&raw mut palette_file, (false as i32)) }) != 0) {
        (unsafe { CCFileClass::Open_7(&raw mut palette_file, 1) });
        (unsafe {
            CCFileClass::Read(
                &raw mut palette_file,
                ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteInterpolationTable_3))
                    [(0) as usize][(0) as usize] as *mut u8)
                    as *mut ::libc::c_void),
                ((256) * (256)),
            )
        });
        (unsafe { CCFileClass::Close(&raw mut palette_file) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_2)) = 0;
    }
}
pub unsafe fn Write_Interpolation_Palette_6(mut palette_file_name: *const libc::c_char) {
    object_unsafe!(palette_file, CCFileClass::construct_1(palette_file_name));
    if !((unsafe { CCFileClass::Is_Available(&raw mut palette_file, (false as i32)) }) != 0) {
        (unsafe { CCFileClass::Open_7(&raw mut palette_file, 2) });
        (unsafe {
            CCFileClass::Write(
                &raw mut palette_file,
                ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteInterpolationTable_3))
                    [(0) as usize][(0) as usize] as *mut u8)
                    as *const ::libc::c_void),
                ((256) * (256)),
            )
        });
        (unsafe { CCFileClass::Close(&raw mut palette_file) });
    }
}
pub unsafe fn Create_Palette_Interpolation_Table_7() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut p: i32 = 0_i32;
    let mut first_palette_ptr: *mut u8 = std::ptr::null_mut();
    let mut second_palette_ptr: *mut u8 = std::ptr::null_mut();
    let mut match_pal_ptr: *mut u8 = std::ptr::null_mut();
    let mut first_r: i32 = 0_i32;
    let mut first_g: i32 = 0_i32;
    let mut first_b: i32 = 0_i32;
    let mut second_r: i32 = 0_i32;
    let mut second_g: i32 = 0_i32;
    let mut second_b: i32 = 0_i32;
    let mut diff_r: i32 = 0_i32;
    let mut diff_g: i32 = 0_i32;
    let mut diff_b: i32 = 0_i32;
    let mut dest_r: i32 = 0_i32;
    let mut dest_g: i32 = 0_i32;
    let mut dest_b: i32 = 0_i32;
    let mut distance: i32 = 0_i32;
    let mut closest_distance: i32 = 0_i32;
    let mut index_of_closest_color: i32 = 0_i32;
    first_palette_ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_4));
    i = 0;
    'loop_: while ((i) < (256)) {
        'for_body: {
            first_r = ((*first_palette_ptr) as i32);
            first_palette_ptr.postfix_inc();
            first_g = ((*first_palette_ptr) as i32);
            first_palette_ptr.postfix_inc();
            first_b = ((*first_palette_ptr) as i32);
            first_palette_ptr.postfix_inc();
            second_palette_ptr =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_4));
            j = 0;
            'loop_: while ((j) < (256)) {
                'for_body: {
                    second_r = ((*second_palette_ptr) as i32);
                    second_palette_ptr.postfix_inc();
                    second_g = ((*second_palette_ptr) as i32);
                    second_palette_ptr.postfix_inc();
                    second_b = ((*second_palette_ptr) as i32);
                    second_palette_ptr.postfix_inc();
                    dest_r = (((first_r) + (second_r)) >> (1));
                    dest_g = (((first_g) + (second_g)) >> (1));
                    dest_b = (((first_b) + (second_b)) >> (1));
                    index_of_closest_color = 0;
                    closest_distance = 500000;
                    match_pal_ptr =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_4));
                    p = 0;
                    'loop_: while ((p) < (256)) {
                        'for_body: {
                            diff_r = (((*match_pal_ptr) as i32) - (dest_r));
                            match_pal_ptr.postfix_inc();
                            diff_g = (((*match_pal_ptr) as i32) - (dest_g));
                            match_pal_ptr.postfix_inc();
                            diff_b = (((*match_pal_ptr) as i32) - (dest_b));
                            match_pal_ptr.postfix_inc();
                            distance = ((((diff_r) * (diff_r)) + ((diff_g) * (diff_g)))
                                + ((diff_b) * (diff_b)));
                            if ((distance) < (closest_distance)) {
                                closest_distance = distance;
                                index_of_closest_color = p;
                            }
                        }
                        p.postfix_inc();
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteInterpolationTable_3))
                        [(i) as usize][(j) as usize] = (index_of_closest_color as u8);
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_2)) = 0;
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
pub static mut CopyType_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const InterpolationPaletteChanged_2);
    std::cell::LazyCell::force(&*&raw const PaletteInterpolationTable_3);
    std::cell::LazyCell::force(&*&raw const InterpolationPalette_4);
    std::cell::LazyCell::force(&*&raw const CopyType_9);
}
