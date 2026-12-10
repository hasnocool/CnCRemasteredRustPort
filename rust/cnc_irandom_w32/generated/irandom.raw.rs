extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut RandNumb_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 305436790_u32 });
pub unsafe fn IRandom_1(mut minval: i32, mut maxval: i32) -> i32 {
    let mut num: i32 = 0_i32;
    let mut mask: i32 = 0_i32;
    if ((minval) > (maxval)) {
        minval ^= maxval;
        maxval ^= minval;
        minval ^= maxval;
    }
    mask = (unsafe { Get_Random_Mask_2(((maxval) - (minval))) });
    'loop_: while (({
        num = (((unsafe { rand_3() }) & (mask)) + (minval));
        num
    }) > (maxval))
    {}
    return (num);
}
pub unsafe fn Random_4() -> u8 {
    let mut rp: *mut u8 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RandNumb_0))
        as *mut u32) as *mut u8);
    let mut ral: u8 = (*rp.offset((0) as isize));
    let mut rcf: u32 = 0_u32;
    ral = (((ral as i32) >> (1)) as u8);
    ral = (((ral as i32) >> (1)) as u8);
    rcf = (((((*rp.offset((0) as isize)) as i32) >> (1)) as u32) & (1_u32));
    {
        let mut rncf: u32 = (((((*rp.offset((2) as isize)) as i32) >> (7)) as u32) & (1_u32));
        (*rp.offset((2) as isize)) =
            ((((((*rp.offset((2) as isize)) as i32) << (1)) as u32) | (rcf)) as u8);
        rcf = rncf;
    }
    {
        let mut rncf: u32 = (((((*rp.offset((1) as isize)) as i32) >> (7)) as u32) & (1_u32));
        (*rp.offset((1) as isize)) =
            ((((((*rp.offset((1) as isize)) as i32) << (1)) as u32) | (rcf)) as u8);
        rcf = rncf;
    }
    rcf = (!(rcf != 0) as u32);
    {
        let mut rsub: u32 =
            ((ral as u32).wrapping_sub(((*rp.offset((0) as isize)) as u32))).wrapping_sub(rcf);
        rcf = (((rsub) >> (8)) & (1_u32));
        ral = (rsub as u8);
    }
    rcf = ((ral as u32) & (1_u32));
    ral = (((ral as i32) >> (1)) as u8);
    (*rp.offset((0) as isize)) =
        ((((((*rp.offset((0) as isize)) as i32) >> (1)) as u32) | ((rcf) << (7))) as u8);
    return ((((*rp.offset((0) as isize)) as i32) ^ ((*rp.offset((1) as isize)) as i32)) as u8);
}
pub unsafe fn Get_Random_Mask_2(mut maxval: i32) -> i32 {
    if ((maxval as u32) == (0_u32)) {
        return (1);
    }
    {
        let mut mval: u32 = (maxval as u32);
        let mut mpos: u32 = (31_u32 as u32).wrapping_sub(((mval.leading_zeros() as i32) as u32));
        let mut mcount: u32 = (((mpos).wrapping_add((1_u32 as u32))) & (31_u32));
        return ((((1_u32) << (mcount)).wrapping_sub((1_u32 as u32))) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RandNumb_0);
}
