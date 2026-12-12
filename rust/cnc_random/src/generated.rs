const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type anon_0 = u32;
pub const anon_0_SIGNIFICANT_BITS: anon_0 = 15;
pub type anon_1 = u32;
pub const anon_1_MULT_CONSTANT: anon_1 = 1103515245;
pub const anon_1_ADD_CONSTANT: anon_1 = 12345;
pub const anon_1_THROW_AWAY_BITS: anon_1 = 10;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RandomClass {
    pub Seed: u32,
}
impl RandomClass {
pub unsafe fn construct(this: *mut Self, mut seed: u32) {
        (&raw mut (*this).Seed).write(seed);
    }
pub unsafe fn to_i32(this: *mut Self) -> i32 {
        return (unsafe { RandomClass::operator_call_3(this) });
    }
pub unsafe fn operator_call_3(this: *mut Self) -> i32 {
        (*this).Seed = (((*this).Seed).wrapping_mul((anon_1_MULT_CONSTANT as u32)))
            .wrapping_add((anon_1_ADD_CONSTANT as u32));
        return (((((*this).Seed) >> (anon_1_THROW_AWAY_BITS as i32))
            & ((!((!0) << (anon_0_SIGNIFICANT_BITS as i32))) as u32)) as i32);
    }
pub unsafe fn operator_call_4(this: *mut Self, mut minval: i32, mut maxval: i32) -> i32 {
        if ((minval) == (maxval)) {
            return (minval);
        }
        if ((minval) > (maxval)) {
            let mut temp: i32 = minval;
            minval = maxval;
            maxval = temp;
        }
        let mut magnitude: i32 = ((maxval) - (minval));
        let mut highbit: i32 = ((anon_0_SIGNIFICANT_BITS as i32) - (1));
        'loop_: while (((magnitude) & ((1) << (highbit))) == (0)) && ((highbit) > (0)) {
            highbit.postfix_dec();
        }
        let mut mask: i32 = !((!0) << ((highbit) + (1)));
        let mut pick: i32 = ((magnitude) + (1));
        'loop_: while ((pick) > (magnitude)) {
            pick = ((unsafe { RandomClass::operator_call_3(this) }) & (mask));
        }
        return ((pick) + (minval));
    }
}
impl Default for RandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomClass = std::mem::zeroed();
                RandomClass::construct(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
