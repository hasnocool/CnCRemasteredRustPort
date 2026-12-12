extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn XMP_Digits_To_Bits_1(mut digits: i32) -> i32 {
    return ((digits) << (5));
}
pub unsafe fn XMP_Bits_To_Digits_2(mut bits: i32) -> i32 {
    return (((bits) + ((32) - (1))) / (32));
}
pub unsafe fn XMP_Bits_To_Mask_3(mut bits: i32) -> u32 {
    if !(bits != 0) {
        return ((0) as u32);
    }
    return (((1) << (((bits) - (1)) % (32))) as u32);
}
pub unsafe fn XMP_Is_Negative_4(mut r: *const u32, mut precision: i32) -> bool {
    return (((*(r.offset(((precision) - (1)) as isize))) as i32) < (0));
}
pub unsafe fn XMP_Test_Eq_Int_5(mut r: *const u32, mut i: i32, mut p: i32) -> bool {
    return (((*r) == (i as u32)) && ((unsafe { XMP_Significance_6(r, p) }) <= (1)));
}
pub unsafe fn XMP_Set_Bit_7(mut r: *mut u32, mut bit: u32) {
    (*r.offset(((bit) >> (5)) as isize)) |= ((1_u32) << ((bit) & (((32) - (1)) as u32)));
}
pub unsafe fn XMP_Test_Bit_8(mut r: *const u32, mut bit: u32) -> bool {
    return (((*r.offset(((bit) >> (5)) as isize)) & ((1_u32) << ((bit) & (((32) - (1)) as u32))))
        != 0);
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut Error_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Carry_10: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut Borrow_11: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut Remainder_12: std::cell::LazyCell<Int_64_> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Int_64_ = <Int_64_>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Int_64_ {
    reg: [u32; 64],
}
impl Int_64_ {}
impl DefaultConstructibleUnsafe for Int_64_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).reg).write([0_u32; 64]);
        (unsafe { XMP_Init_13((&mut (*this).reg[(0) as usize] as *mut u32), 0_u32, 64) });
    }
}
impl Default for Int_64_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Int_64_ = <Int_64_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl PartiallyOrderedWithUnsafe for Int_64_ {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_gt(lhs, rhs)) != 0)
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_le(lhs, rhs)) != 0)
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_ge(lhs, rhs)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Error_9);
    std::cell::LazyCell::force(&*&raw const Carry_10);
    std::cell::LazyCell::force(&*&raw const Borrow_11);
    std::cell::LazyCell::force(&*&raw const Remainder_12);
}
