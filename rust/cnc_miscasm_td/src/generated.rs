use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Offset: i32,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub Pitch: i32,
}
pub unsafe fn Mem_Copy_3(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut bytes_to_copy: u32,
) {
    {
        let mut __tmp_0 = { (bytes_to_copy as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn Distance_Coord_4(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut dist_xa: u16 = (((coord1) & (65535_u32)) as u16);
    let mut dist_xb: u16 = (((coord2) & (65535_u32)) as u16);
    let mut dist_dx: u16 = (((dist_xa as i32) - (dist_xb as i32)) as u16);
    {
        let mut dist_sf: i32 = (((dist_dx as i32) >> (15)) & (1));
        let mut dist_of: i32 = ((((((dist_xa as i32) >> (15)) & (1))
            != (((dist_xb as i32) >> (15)) & (1)))
            && ((((dist_dx as i32) >> (15)) & (1)) != (((dist_xa as i32) >> (15)) & (1))))
            as i32);
        if ((dist_dx as i32) == (0)) || ((dist_sf) != (dist_of)) {
            dist_dx = (((0_u32 as u32).wrapping_sub((dist_dx as u32))) as u16);
        }
    }
    let mut dist_ya: u16 = ((((coord1) >> (16)) & (65535_u32)) as u16);
    let mut dist_yb: u16 = ((((coord2) >> (16)) & (65535_u32)) as u16);
    let mut dist_ax: u16 = (((dist_ya as i32) - (dist_yb as i32)) as u16);
    {
        let mut dist_sf: i32 = (((dist_ax as i32) >> (15)) & (1));
        let mut dist_of: i32 = ((((((dist_ya as i32) >> (15)) & (1))
            != (((dist_yb as i32) >> (15)) & (1)))
            && ((((dist_ax as i32) >> (15)) & (1)) != (((dist_ya as i32) >> (15)) & (1))))
            as i32);
        if ((dist_ax as i32) == (0)) || ((dist_sf) != (dist_of)) {
            dist_ax = (((0_u32 as u32).wrapping_sub((dist_ax as u32))) as u16);
        }
    }
    if (((dist_ax as i16) as i32) <= ((dist_dx as i16) as i32)) {
        let mut dist_t: u16 = dist_ax;
        dist_ax = dist_dx;
        dist_dx = dist_t;
    }
    dist_dx = (((dist_dx as i32) >> (1)) as u16);
    return ((((dist_ax as i32) + (dist_dx as i32)) as u16) as i32);
}
pub unsafe fn Desired_Facing16_5(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32 {
    let mut f16_index: u32 = 0_u32;
    let mut f16_dy: u32 = (((y1) - (y2)) as u32);
    if ((f16_dy as i32) < (0)) {
        f16_index = (f16_index).wrapping_add(1_u32);
        f16_dy = (0_u32 as u32).wrapping_sub(f16_dy);
    }
    f16_index <<= 1;
    let mut f16_dx: u32 = (((x2) - (x1)) as u32);
    if ((f16_dx as i32) < (0)) {
        f16_index = (f16_index).wrapping_add(1_u32);
        f16_dx = (0_u32 as u32).wrapping_sub(f16_dx);
    }
    let mut f16_cf: u32 = 0_u32;
    if ((f16_dx) < (f16_dy)) {
        f16_cf = 1_u32;
    } else {
        let mut f16_t: u32 = f16_dx;
        f16_dx = f16_dy;
        f16_dy = f16_t;
        f16_cf = 0_u32;
    }
    f16_index = (((f16_index) << (1)) | (f16_cf));
    let mut f16_quarter: u32 =
        (((((f16_dy).wrapping_add(1_u32)) >> (1)).wrapping_add(1_u32)) >> (1));
    f16_cf = if ((f16_dx) < (f16_quarter)) {
        1_u32
    } else {
        0_u32
    };
    f16_index = (((f16_index) << (1)) | (f16_cf));
    f16_dy = (f16_dy).wrapping_sub(f16_quarter);
    f16_cf = if ((f16_dy) < (f16_dx)) { 1_u32 } else { 0_u32 };
    f16_index = (((f16_index) << (1)) | (f16_cf));
    return (((((*_new_facing16_6_get_mut())
        [(f16_index) as usize] as u8) as u32)
        << (4)) as i32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _new_facing16_6_SyncCell<T>(T);
impl<T> std::ops::Deref for _new_facing16_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _new_facing16_6_SyncCell<T> {}
unsafe impl<T> Send for _new_facing16_6_SyncCell<T> {}

unsafe fn __static_init__new_facing16_6() -> _new_facing16_6_SyncCell<[c_char; 32]> {
    _new_facing16_6_SyncCell(unsafe { 
        [
            (3 as c_char),
            (2 as c_char),
            (4 as c_char),
            (-1_i32 as c_char),
            (1 as c_char),
            (2 as c_char),
            (0 as c_char),
            (-1_i32 as c_char),
            (13 as c_char),
            (14 as c_char),
            (12 as c_char),
            (-1_i32 as c_char),
            (15 as c_char),
            (14 as c_char),
            (0 as c_char),
            (-1_i32 as c_char),
            (5 as c_char),
            (6 as c_char),
            (4 as c_char),
            (-1_i32 as c_char),
            (7 as c_char),
            (6 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
            (11 as c_char),
            (10 as c_char),
            (12 as c_char),
            (-1_i32 as c_char),
            (9 as c_char),
            (10 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _new_facing16_6: std::sync::OnceLock<_new_facing16_6_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _new_facing16_6_get() -> &'static [c_char; 32] {
    &_new_facing16_6.get_or_init(|| unsafe { __static_init__new_facing16_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _new_facing16_6_get_mut() -> &'static mut [c_char; 32] {
    let cell = _new_facing16_6.get_or_init(|| unsafe { __static_init__new_facing16_6() });
    &mut (*(cell as *const _new_facing16_6_SyncCell<[c_char; 32]> as *mut _new_facing16_6_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn Desired_Facing256_7(
    mut srcx: i32,
    mut srcy: i32,
    mut dstx: i32,
    mut dsty: i32,
) -> i32 {
    let mut f256_ebx: u32 = 0_u32;
    let mut f256_ecx: u32 = (((dstx) - (srcx)) as u32);
    if ((f256_ecx as i32) < (0)) {
        f256_ecx = (0_u32 as u32).wrapping_sub(f256_ecx);
        f256_ebx = 192_u32;
    }
    let mut f256_eax: u32 = (((srcy) - (dsty)) as u32);
    if ((f256_eax as i32) < (0)) {
        f256_ebx ^= 64_u32;
        f256_eax = (0_u32 as u32).wrapping_sub(f256_eax);
    }
    let mut f256_edx: u32 = (((f256_ebx) & (64_u32)) ^ (64_u32));
    if !((f256_eax) < (f256_ecx)) {
        let mut f256_t: u32 = f256_eax;
        f256_eax = f256_ecx;
        f256_ecx = f256_t;
        f256_edx ^= 64_u32;
    }
    let mut f256_saved: u32 = f256_edx;
    'loop_: while (((f256_eax) & (4294967040_u32)) == (0_u32)) {
        if (((f256_ecx) & (4294967040_u32)) == (0_u32)) {
            break;
        }
        f256_ecx >>= 1;
        f256_eax >>= 1;
    }
    if ((f256_ecx) == (0_u32)) {
        f256_eax = 4294967295_u32;
    } else {
        let mut f256_dividend: u64 =
            (((((f256_eax) >> (24)) as u64) << (32)) | (((f256_eax) << (8)) as u64));
        f256_eax = (((f256_dividend).wrapping_div((f256_ecx as u64))) as u32);
    }
    f256_eax >>= 3;
    f256_edx = f256_saved;
    if ((f256_edx) != (0_u32)) {
        f256_edx = (f256_edx).wrapping_sub(1_u32);
        f256_eax = (0_u32 as u32).wrapping_sub(f256_eax);
    }
    f256_eax = ((f256_eax).wrapping_add(f256_edx)).wrapping_add(f256_ebx);
    f256_eax &= 255_u32;
    return (f256_eax as i32);
}
pub unsafe fn Desired_Facing8_8(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32 {
    let mut f8_index: u32 = 0_u32;
    let mut f8_dy: u32 = (((y1) - (y2)) as u32);
    if ((f8_dy as i32) < (0)) {
        f8_index = (f8_index).wrapping_add(1_u32);
        f8_dy = (0_u32 as u32).wrapping_sub(f8_dy);
    }
    f8_index <<= 1;
    let mut f8_dx: u32 = (((x2) - (x1)) as u32);
    if ((f8_dx as i32) < (0)) {
        f8_index = (f8_index).wrapping_add(1_u32);
        f8_dx = (0_u32 as u32).wrapping_sub(f8_dx);
    }
    let mut f8_cf: u32 = 0_u32;
    if ((f8_dx) < (f8_dy)) {
        f8_cf = 1_u32;
    } else {
        let mut f8_t: u32 = f8_dx;
        f8_dx = f8_dy;
        f8_dy = f8_t;
        f8_cf = 0_u32;
    }
    f8_index = (((f8_index) << (1)) | (f8_cf));
    let mut f8_quarter: u32 = (((f8_dy).wrapping_add(1_u32)) >> (1));
    f8_cf = if ((f8_dx) < (f8_quarter)) {
        1_u32
    } else {
        0_u32
    };
    f8_index = (((f8_index) << (1)) | (f8_cf));
    return (((((*_new_facing8_9_get_mut())[(f8_index) as usize]
        as u8) as u32)
        << (5)) as i32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _new_facing8_9_SyncCell<T>(T);
impl<T> std::ops::Deref for _new_facing8_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _new_facing8_9_SyncCell<T> {}
unsafe impl<T> Send for _new_facing8_9_SyncCell<T> {}

unsafe fn __static_init__new_facing8_9() -> _new_facing8_9_SyncCell<[c_char; 16]> {
    _new_facing8_9_SyncCell(unsafe { 
        [
            (1 as c_char),
            (2 as c_char),
            (1 as c_char),
            (0 as c_char),
            (7 as c_char),
            (6 as c_char),
            (7 as c_char),
            (0 as c_char),
            (3 as c_char),
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (6 as c_char),
            (5 as c_char),
            (4 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _new_facing8_9: std::sync::OnceLock<_new_facing8_9_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _new_facing8_9_get() -> &'static [c_char; 16] {
    &_new_facing8_9.get_or_init(|| unsafe { __static_init__new_facing8_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _new_facing8_9_get_mut() -> &'static mut [c_char; 16] {
    let cell = _new_facing8_9.get_or_init(|| unsafe { __static_init__new_facing8_9() });
    &mut (*(cell as *const _new_facing8_9_SyncCell<[c_char; 16]> as *mut _new_facing8_9_SyncCell<[c_char; 16]>)).0
}
pub unsafe fn Cardinal_To_Fixed_10(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((((cardinal) << (8)) as u64).wrapping_div((base as u64))) as u32);
}
pub unsafe fn Fixed_To_Cardinal_11(mut base: u32, mut fixed: u32) -> u32 {
    {
        let mut fx_prod: u32 = ((base).wrapping_mul(fixed)).wrapping_add((128_u32 as u32));
        if (((fx_prod) & (4278190080_u32)) != (0_u32)) {
            return (65535_u32);
        }
        return ((fx_prod) >> (8));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Set_Bit_12(mut array: *mut c_void, mut bit: i32, mut value: i32) {
    {
        let mut sb_word: u32 = ((bit as u32) >> (5));
        let mut sb_off: u32 = ((bit as u32) & (31_u32));
        let mut sb_words: *mut u32 = (array as *mut u32);
        (*sb_words.offset((sb_word) as isize)) &= !((1_u32) << (sb_off));
        if ((value) != (0)) {
            (*sb_words.offset((sb_word) as isize)) |= ((1_u32) << (sb_off));
        }
    }
}
pub unsafe fn Get_Bit_13(mut array: *const c_void, mut bit: i32) -> i32 {
    {
        let mut gb_word: u32 = ((bit as u32) >> (5));
        let mut gb_off: u32 = ((bit as u32) & (31_u32));
        let mut gb_words: *const u32 = (array as *const u32);
        return ((((*gb_words.offset((gb_word) as isize)) >> (gb_off)) & (1_u32)) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn First_True_Bit_14(mut array: *const c_void) -> i32 {
    {
        let mut ft_words: *const u32 = (array as *const u32);
        let mut ft_index: i32 = 0;
        'loop_: while true {
            let mut ft_word: u32 = (*ft_words.offset((ft_index) as isize));
            if ((ft_word) != (0_u32)) {
                let mut ft_bit: i32 = 0;
                'loop__2: while ((((ft_word) >> (ft_bit)) & (1_u32)) == (0_u32)) {
                    ft_bit.postfix_inc();
                }
                return (((ft_index) * (32)) + (ft_bit));
            }
            ft_index.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn First_False_Bit_15(mut array: *const c_void) -> i32 {
    {
        let mut ff_words: *const u32 = (array as *const u32);
        let mut ff_index: i32 = 0;
        'loop_: while true {
            let mut ff_word: u32 = !(*ff_words.offset((ff_index) as isize));
            if ((ff_word) != (0_u32)) {
                let mut ff_bit: i32 = 0;
                'loop__3: while ((((ff_word) >> (ff_bit)) & (1_u32)) == (0_u32)) {
                    ff_bit.postfix_inc();
                }
                return (((ff_index) * (32)) + (ff_bit));
            }
            ff_index.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Bound_16(mut original: i32, mut min: i32, mut max: i32) -> i32 {
    {
        let mut bd_lo: i32 = min;
        let mut bd_hi: i32 = max;
        let mut bd_result: i32 = original;
        if ((bd_lo) > (bd_hi)) {
            let mut bd_t: i32 = bd_lo;
            bd_lo = bd_hi;
            bd_hi = bd_t;
        }
        if ((bd_result) <= (bd_lo)) {
            bd_result = bd_lo;
        }
        if ((bd_result) >= (bd_hi)) {
            bd_result = bd_hi;
        }
        return (bd_result);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Coord_Cell_17(mut coord: u32) -> i16 {
    {
        let mut cc_eax: u32 = (coord as u32);
        let mut cc_ebx: u32 = cc_eax;
        cc_eax >>= 16;
        cc_eax &= !255_u32;
        cc_eax >>= 2;
        cc_eax |= (((cc_ebx) >> (8)) & (255_u32));
        return ((cc_eax as u16) as i16);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Shake_Screen_18(mut shakes: i32) {
    shakes;
}
pub unsafe fn Conquer_Build_Fading_Table_19(
    mut palette: *const c_void,
    mut dest: *mut c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
    let mut matchvalue: i32 = 0;
    let mut targetred: u8 = 0_u8;
    let mut targetgreen: u8 = 0_u8;
    let mut targetblue: u8 = 0_u8;
    let mut idealred: u8 = 0_u8;
    let mut idealgreen: u8 = 0_u8;
    let mut idealblue: u8 = 0_u8;
    let mut matchcolor: u8 = 0_u8;
    {
        let mut ft_pal: *const u8 = std::ptr::null();
        let mut ft_out: *mut u8 = std::ptr::null_mut();
        let mut ft_frac: u32 = 0_u32;
        let mut ft_tr: i32 = 0_i32;
        let mut ft_tg: i32 = 0_i32;
        let mut ft_tb: i32 = 0_i32;
        let mut ft_index: i32 = 0_i32;
        if ((palette).is_null()) || ((dest).is_null()) {
            return (dest);
        }
        ft_pal = (palette as *const u8);
        ft_out = (dest as *mut u8);
        ft_frac = (frac as u32);
        if ((ft_frac) >= (256_u32)) {
            ft_frac = 255_u32;
        }
        ft_tr = ((*ft_pal.offset((((color) * (3)) + (0)) as isize)) as i32);
        ft_tg = ((*ft_pal.offset((((color) * (3)) + (1)) as isize)) as i32);
        ft_tb = ((*ft_pal.offset((((color) * (3)) + (2)) as isize)) as i32);
        (*ft_out.offset((0) as isize)) = 0_u8;
        ft_index = 1;
        'loop_: while ((ft_index) < (240)) {
            'for_body: {
                let mut ft_origr: i32 =
                    ((*ft_pal.offset((((ft_index) * (3)) + (0)) as isize)) as i32);
                let mut ft_origg: i32 =
                    ((*ft_pal.offset((((ft_index) * (3)) + (1)) as isize)) as i32);
                let mut ft_origb: i32 =
                    ((*ft_pal.offset((((ft_index) * (3)) + (2)) as isize)) as i32);
                let mut ft_half: i32 = (((ft_frac) >> (1)) as i32);
                let mut ft_idealr: i32 = ((((ft_origr)
                    - (((((((((((ft_origr) - (ft_tr)) as i8) as i32) * ((ft_half as i8) as i32))
                        as i16) as i32)
                        << (1))
                        >> (8)) as u8) as i32)) as u8)
                    as i32);
                let mut ft_idealg: i32 = ((((ft_origg)
                    - (((((((((((ft_origg) - (ft_tg)) as i8) as i32) * ((ft_half as i8) as i32))
                        as i16) as i32)
                        << (1))
                        >> (8)) as u8) as i32)) as u8)
                    as i32);
                let mut ft_idealb: i32 = ((((ft_origb)
                    - (((((((((((ft_origb) - (ft_tb)) as i8) as i32) * ((ft_half as i8) as i32))
                        as i16) as i32)
                        << (1))
                        >> (8)) as u8) as i32)) as u8)
                    as i32);
                let mut ft_matchvalue: u32 = 4294967295_u32;
                let mut ft_matchcolor: i32 = color;
                let mut ft_id: i32 = 0_i32;
                ft_id = 240;
                'loop__4: while ((ft_id) < (256)) {
                    'for_body_2: {
                        let mut ft_dr: i32 =
                            (((((*ft_pal.offset((((ft_id) * (3)) + (0)) as isize)) as i32)
                                - (ft_idealr)) as i8) as i32);
                        let mut ft_dg: i32 =
                            (((((*ft_pal.offset((((ft_id) * (3)) + (1)) as isize)) as i32)
                                - (ft_idealg)) as i8) as i32);
                        let mut ft_db: i32 =
                            (((((*ft_pal.offset((((ft_id) * (3)) + (2)) as isize)) as i32)
                                - (ft_idealb)) as i8) as i32);
                        let mut ft_diff: u32 = (((((ft_dr) * (ft_dr)) + ((ft_dg) * (ft_dg)))
                            + ((ft_db) * (ft_db)))
                            as u32);
                        if ((ft_diff) == (0_u32)) {
                            ft_matchcolor = ft_id;
                            break 'loop__4;
                        }
                        if ((ft_diff) < (ft_matchvalue)) {
                            ft_matchvalue = ft_diff;
                            ft_matchcolor = ft_id;
                        }
                    }
                    ft_id.postfix_inc();
                }
                (*ft_out.offset((ft_index) as isize)) = (ft_matchcolor as u8);
            }
            ft_index.postfix_inc();
        }
        ft_index = 240;
        'loop_: while ((ft_index) < (256)) {
            'for_body: {
                (*ft_out.offset((ft_index) as isize)) = (ft_index as u8);
            }
            ft_index.postfix_inc();
        }
        return (dest);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Reverse_Long_20(mut number: i32) -> i32 {
    {
        let mut rl_u: u32 = (number as u32);
        return (((((((rl_u) & (255_u32)) << (24)) | (((rl_u) & (65280_u32)) << (8)))
            | (((rl_u) >> (8)) & (65280_u32)))
            | (((rl_u) >> (24)) & (255_u32))) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Reverse_Short_21(mut number: i16) -> i16 {
    {
        let mut rs_u: u16 = (number as u16);
        return (((((rs_u as u32) & (255_u32)) << (8))
            | ((((rs_u as i32) >> (8)) as u32) & (255_u32))) as i16);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Swap_Long_22(mut number: i32) -> i32 {
    {
        let mut sl_u: u32 = (number as u32);
        return ((((sl_u) >> (16)) | (((sl_u) & (65535_u32)) << (16))) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn strtrim_23(mut buffer: *mut c_char) {
    if (buffer).is_null() {
        return;
    }
    {
        let mut st_src: *mut c_char = buffer;
        'loop_: while (((*st_src) as i32) == ((' ' as c_char) as i32))
            || (((*st_src) as i32) == (('\t' as c_char) as i32))
        {
            st_src.postfix_inc();
        }
        if ((st_src) != (buffer)) {
            let mut st_dst: *mut c_char = buffer;
            'loop_: while ((({
                (*st_dst) = (*st_src);
                (*st_dst)
            }) as i32)
                != (('\0' as c_char) as i32))
            {
                st_dst.postfix_inc();
                st_src.postfix_inc();
            }
        }
        let mut st_end: *mut c_char = buffer;
        'loop_: while (((*st_end) as i32) != (('\0' as c_char) as i32)) {
            st_end.postfix_inc();
        }
        'loop_: while ((st_end) > (buffer))
            && ((((*st_end.offset((-1_i32) as isize)) as i32) == ((' ' as c_char) as i32))
                || (((*st_end.offset((-1_i32) as isize)) as i32)
                    == (('\t' as c_char) as i32)))
        {
            st_end.prefix_dec();
            (*st_end) = ('\0' as c_char);
        }
    }
}
pub unsafe fn Fat_Put_Pixel_24(
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut siz: i32,
    gpage: *mut GraphicViewPortClass,
) {
    if ((siz) == (0)) {
        return;
    }
    if ((y as u32) >= ((*gpage).Height as u32)) {
        return;
    }
    {
        let mut fp_stride: u32 = (((((*gpage).Width) + ((*gpage).XAdd)) + ((*gpage).Pitch)) as u32);
        let mut fp_addr: usize = 0_usize;
        let mut fp_row: *mut u8 = std::ptr::null_mut();
        let mut fp_color: u8 = (color as u8);
        let mut fp_r: i32 = 0_i32;
        if (((*gpage).Width as u32) <= (x as u32)) {
            return;
        }
        fp_addr = ((((*gpage).Offset as u32) as usize)
            .wrapping_add(((((y as u32).wrapping_mul(fp_stride)) as u32) as usize)))
        .wrapping_add(((x as u32) as usize));
        fp_row = (fp_addr as *mut u8);
        fp_r = 0;
        'loop_: while ((fp_r) < (siz)) {
            'for_body: {
                let mut fp_i: i32 = 0_i32;
                fp_i = 0;
                'loop__5: while ((fp_i) < (siz)) {
                    'for_body_3: {
                        (*fp_row.offset((fp_i) as isize)) = fp_color;
                    }
                    fp_i.postfix_inc();
                }
                fp_row = (fp_row).wrapping_add(fp_stride as usize);
            }
            fp_r.postfix_inc();
        }
    }
}
pub unsafe fn Calculate_CRC_25(mut buffer: *mut c_void, mut length: i32) -> i32 {
    let mut crc: u32 = 0_u32;
    let mut local_length: u32 = (length as u32);
    {
        let mut crc_ebx: u32 = 0_u32;
        let mut crc_p: *const u8 = (buffer as *const u8);
        let mut crc_len: u32 = (local_length as u32);
        if ((crc_len) != (0_u32)) {
            let mut crc_count: u32 = ((crc_len) >> (2));
            let mut crc_rem: u32 = 0_u32;
            'loop_: while ((crc_count) != (0_u32)) {
                let mut crc_word: u32 = (((((*crc_p.offset((0) as isize)) as u32)
                    | (((*crc_p.offset((1) as isize)) as u32) << (8)))
                    | (((*crc_p.offset((2) as isize)) as u32) << (16)))
                    | (((*crc_p.offset((3) as isize)) as u32) << (24)));
                crc_ebx = (((crc_ebx) << (1)) | ((crc_ebx) >> (31)));
                crc_ebx = (crc_ebx).wrapping_add(crc_word);
                crc_p = (crc_p).wrapping_add((4 as i32) as usize);
                crc_count.postfix_dec();
            }
            crc_rem = ((crc_len) & (3_u32));
            if ((crc_rem) != (0_u32)) {
                let mut crc_eax: u32 = 0_u32;
                let mut crc_rot: u32 = 0_u32;
                let mut crc_i: u32 = 0_u32;
                crc_i = 0_u32;
                'loop_: while ((crc_i) < (crc_rem)) {
                    'for_body: {
                        crc_eax = (((crc_eax) & (4294967040_u32))
                            | ((*crc_p.offset((crc_i) as isize)) as u32));
                        crc_eax = (((crc_eax) >> (8)) | (((crc_eax) & (255_u32)) << (24)));
                    }
                    crc_i.postfix_inc();
                }
                crc_rot = ((4_u32 as u32).wrapping_sub(crc_rem)).wrapping_mul((8_u32 as u32));
                crc_eax = (((crc_eax) >> (crc_rot))
                    | ((crc_eax) << ((32_u32 as u32).wrapping_sub(crc_rot))));
                crc_ebx = (((crc_ebx) << (1)) | ((crc_ebx) >> (31)));
                crc_ebx = (crc_ebx).wrapping_add(crc_eax);
            }
        }
        crc = crc_ebx;
    }
    return (crc as i32);
}
pub unsafe fn Set_Palette_Range_26(mut palette: *mut c_void) {
    if (palette).is_null() {
        return;
    }
    {
        let mut __tmp_1 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                (crate::current_palette_ptr() as *mut c_void),
                768_usize,
            )
        }
        (crate::current_palette_ptr() as *mut c_void)
    };
    (unsafe { crate::Set_DD_Palette(palette) });
}
pub unsafe fn __cpp2rust_init_globals() {}
