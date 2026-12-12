extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = <fixed>::zero_init();
        let mut __tmp_0: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_mul_15(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_1, lvalue);
                                &mut __tmp_1
                            }),
                            &raw mut __tmp_0,
                            rvalue,
                        )
                    });
                    &mut __tmp_0
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_div_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_3: fixed = <fixed>::zero_init();
        let mut __tmp_2: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_div_17(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_3, lvalue);
                                &mut __tmp_3
                            }),
                            &raw mut __tmp_2,
                            rvalue,
                        )
                    });
                    &mut __tmp_2
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_add_3(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_5: fixed = <fixed>::zero_init();
        let mut __tmp_4: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_add_19(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_5, lvalue);
                                &mut __tmp_5
                            }),
                            &raw mut __tmp_4,
                            rvalue,
                        )
                    });
                    &mut __tmp_4
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_sub_4(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_7: fixed = <fixed>::zero_init();
        let mut __tmp_6: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_sub_21(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_7, lvalue);
                                &mut __tmp_7
                            }),
                            &raw mut __tmp_6,
                            rvalue,
                        )
                    });
                    &mut __tmp_6
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_lt_5(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_8: fixed = <fixed>::zero_init();
        (unsafe {
            LessThanComparableUnsafe::less(
                &(*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_gt_6(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater(
                &(*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_le_7(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::less_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ge_8(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_eq_9(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ne_10(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::not_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_mul_assign_11(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_mul_1(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_div_assign_12(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_div_2(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_add_assign_13(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_add_3(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_sub_assign_14(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_sub_4(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn Round_Up_15(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Up(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_Down_16(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Down(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_17(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_18(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_19(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_20(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_21(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Inverse_22(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Inverse(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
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
pub struct anon_29 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_28 {
    pub Composite: anon_29,
    pub Raw: u32,
}
impl Default for anon_28 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
#[cpp_from(f32, construct_3, value)]
#[cpp_from(*const libc::c_char , construct_4, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    Data: anon_28,
}
impl fixed {
    pub unsafe fn construct_5(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        if ((denominator) == (0)) {
            (*this).Data.Raw = 0_u32;
        } else {
            (*this).Data.Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        value += ((1_f32)
            / (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_4(this: *mut Self, mut ascii: *const libc::c_char) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        if (ascii).is_null() {
            (*this).Data.Raw = 0_u32;
            return;
        }
        let mut wholepart: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isspace_30(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isdigit_31(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as libc::c_char) as i32)) {
            (*this).Data.Raw = (((((unsafe { atoi_32(ascii) }) as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Data.Composite.Whole = {
                (*this).Data.Composite.Fraction = 0_u16;
                (*this).Data.Composite.Fraction
            };
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as libc::c_char) as i32))
            {
                (*this).Data.Composite.Whole = ((unsafe { atoi_32(wholepart) }) as u16);
            }
            let mut fracpart: *const libc::c_char =
                (libc::strchr(ascii, (('.' as libc::c_char) as i32)) as *const libc::c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { atoi_32(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const libc::c_char = fracpart;
                'loop_: while ((unsafe { isdigit_31(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Data.Composite.Fraction = ((((frac as u64).wrapping_mul(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
                ))
                .wrapping_div((base as u64)))
                    as u16);
            }
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign_10(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign_11(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Data.Raw) != (0_u32))
            && (((*rvalue).Data.Raw)
                != (*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
            ))
            .wrapping_div(((*rvalue).Data.Raw as u64))) as u32);
        }
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign_12(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        if (rvalue != 0) {
            (*this).Data.Raw = ((*this).Data.Raw).wrapping_div((rvalue as u32));
        }
        return &mut (*this);
    }
    pub unsafe fn operator_add_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_sub((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_15(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_14: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_14, &(*this));
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_15, &(*this));
                                &mut __tmp_15
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_div_17(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_16: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_16, &(*this));
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_17, &(*this));
                                &mut __tmp_17
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_add_19(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_18: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_18, &(*this));
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_19, &(*this));
                                &mut __tmp_19
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_sub_21(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_20: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_20, &(*this));
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_21, &(*this));
                                &mut __tmp_21
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_shr_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw >>= rvalue;
        return &mut (*this);
    }
    pub unsafe fn operator_shl_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw <<= rvalue;
        return &mut (*this);
    }
    pub unsafe fn operator_shr(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_22: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_22, &(*this));
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_23, &(*this));
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0))
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)));
        }
    }
    pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater(&raw const (*this), capvalue) }) {
            assign_unsafe!((*this) = (*capvalue));
        }
    }
    pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0))))
            .wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const (*this), capvalue) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div_17(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_24, 1);
                            &mut __tmp_24
                        }),
                        &raw mut _arg0,
                        &(*this),
                    )
                });
                assign_unsafe!((*this) = _arg0)
            })
        };
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(<anon_28>::default());
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        (*this).Data.Raw = (*rvalue).Data.Raw;
    }
}
impl LessThanComparableUnsafe for fixed {
    unsafe fn less(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) < ((*rvalue).Data.Raw));
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut _1_2_23: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 2);
        __v
    }
});
pub static mut _1_3_24: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 3);
        __v
    }
});
pub static mut _1_4_25: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 4);
        __v
    }
});
pub static mut _3_4_26: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 3, 4);
        __v
    }
});
pub static mut _2_3_27: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 2, 3);
        __v
    }
});
impl fixed {}
impl fixed {}
impl fixed {
    pub unsafe fn To_ASCII(
        this: *const Self,
        mut buffer: *mut libc::c_char,
        mut maxlen: i32,
    ) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        let mut whole: u32 = ((*this).Data.Composite.Whole as u32);
        let mut frac: u32 = (((*this).Data.Composite.Fraction as u32)
            .wrapping_mul((1000_u32 as u32)))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)));
        let mut tbuffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
        if ((frac) == (0_u32)) {
            (unsafe {
                sprintf_33(
                    tbuffer.as_mut_ptr(),
                    c"%u".as_ptr(),
                    Box::new([(whole).into()]),
                )
            });
        } else {
            (unsafe {
                sprintf_33(
                    tbuffer.as_mut_ptr(),
                    c"%u.%02u".as_ptr(),
                    Box::new([(whole).into(), (frac).into()]),
                )
            });
            let mut ptr: *mut libc::c_char = (&mut tbuffer
                [((libc::strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_sub(1_usize))]
                as *mut libc::c_char);
            'loop_: while (((*ptr) as i32) == (('0' as libc::c_char) as i32)) {
                (*ptr) = ('\0' as libc::c_char);
                ptr.postfix_dec();
            }
        }
        if ((maxlen) == (-1_i32)) {
            maxlen = (((libc::strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_add(1_usize))
                as i32);
        }
        (unsafe {
            strncpy_34(
                buffer,
                (tbuffer.as_mut_ptr()).cast_const(),
                (maxlen as usize),
            )
        });
        let mut len: i32 = ((libc::strlen((tbuffer.as_mut_ptr()).cast_const())) as i32);
        if ((len) < ((maxlen) - (1))) {
            return (len);
        }
        return ((maxlen) - (1));
    }
}
impl fixed {
    pub unsafe fn As_ASCII(this: *const Self) -> *const libc::c_char {
        (unsafe {
            let _buffer: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_35)).as_mut_ptr();
            let _maxlen: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
            fixed::To_ASCII(this, _buffer, _maxlen)
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_35)).as_mut_ptr())
            .cast_const();
    }
}
static mut buffer_35: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type ColorType = u16;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_COUNT: MPHType = 1;
pub const MPHType_MPH_FIRST: MPHType = 0;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub type DMonoType = u8;
pub const DMonoType_DMONO_OBJECT: DMonoType = 0;
pub const DMonoType_DMONO_HOUSE: DMonoType = 1;
pub const DMonoType_DMONO_STRESS: DMonoType = 2;
pub const DMonoType_DMONO_EVENTS: DMonoType = 3;
pub const DMonoType_DMONO_COUNT: DMonoType = 4;
pub const DMonoType_DMONO_FIRST: DMonoType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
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
pub struct TeamFormDataStruct {
    pub TeamMaxSpeed: [MPHType; 10],
    pub TeamSpeed: [SpeedType; 10],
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
)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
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
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [libc::c_char; 4],
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct MissionControlClass {
    pub Mission: MissionType,
    pub IsNoThreat: bool,
    pub IsZombie: bool,
    pub IsRecruitable: bool,
    pub IsParalyzed: bool,
    pub IsRetaliate: bool,
    pub IsScatter: bool,
    pub Rate: fixed,
    pub AARate: fixed,
}
impl DefaultConstructibleUnsafe for MissionControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).IsNoThreat).write(false);
        (&raw mut (*this).IsZombie).write(false);
        (&raw mut (*this).IsRecruitable).write(true);
        (&raw mut (*this).IsParalyzed).write(false);
        (&raw mut (*this).IsRetaliate).write(true);
        (&raw mut (*this).IsScatter).write(true);
        fixed::construct_4(&raw mut (*this).Rate, c".016".as_ptr());
        fixed::construct_4(&raw mut (*this).AARate, c".016".as_ptr());
    }
}
impl Default for MissionControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionControlClass = <MissionControlClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_36 = u32;
pub const anon_36_MAX_VALUE: anon_36 = 255;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RGBClass {
    pub Red: i32,
    pub Green: i32,
    pub Blue: i32,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut red: i32, mut green: i32, mut blue: i32) {
        (&raw mut (*this).Red).write(red);
        (&raw mut (*this).Green).write(green);
        (&raw mut (*this).Blue).write(blue);
    }
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0);
        (&raw mut (*this).Green).write(0);
        (&raw mut (*this).Blue).write(0);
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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(RGBClass, construct_1, ptr)]
pub struct PaletteClass {
    pub Red: i32,
    pub Green: i32,
    pub Blue: i32,
}
impl PaletteClass {
    pub unsafe fn construct_1(this: *mut Self, color: *const RGBClass) {
        (&raw mut (*this).Red).write((*color).Red);
        (&raw mut (*this).Green).write((*color).Green);
        (&raw mut (*this).Blue).write((*color).Blue);
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0);
        (&raw mut (*this).Green).write(0);
        (&raw mut (*this).Blue).write(0);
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
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Ptr: *mut ::libc::c_void,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut ptr: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Buffer: *mut GraphicBufferClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(buffer);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GlobalPacketType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for GlobalPacketType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemoteFileTransferType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for RemoteFileTransferType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for RemoteFileTransferType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemoteFileTransferType = <RemoteFileTransferType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CommHeaderType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CommHeaderType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CommHeaderType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CommHeaderType = <CommHeaderType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_37 = u32;
pub const anon_37_COMMAND_AND_CONQUER0: anon_37 = 43520;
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
pub struct IPXGlobalConnClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IPXManagerClass {
    pub Arg1: i32,
    pub Arg2: i32,
    pub Arg3: i32,
    pub Arg4: i32,
    pub Arg5: i32,
    pub Arg6: i32,
}
impl IPXManagerClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut arg1: i32,
        mut arg2: i32,
        mut arg3: i32,
        mut arg4: i32,
        mut arg5: i32,
        mut arg6: i32,
    ) {
        (&raw mut (*this).Arg1).write(arg1);
        (&raw mut (*this).Arg2).write(arg2);
        (&raw mut (*this).Arg3).write(arg3);
        (&raw mut (*this).Arg4).write(arg4);
        (&raw mut (*this).Arg5).write(arg5);
        (&raw mut (*this).Arg6).write(arg6);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TemplateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = <TemplateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for VesselClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = <VesselClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWMouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for WWMouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = <WWMouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WinTimerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for WinTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = <WinTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PKey {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for PKey {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = <PKey>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RandomClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for RandomClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for RandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomClass = <RandomClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RandomStraw {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for RandomStraw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for RandomStraw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomStraw = <RandomStraw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = <LogicClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = <ThemeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapEditClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = <MapEditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CreditClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = <CreditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MonoClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MonoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MonoClass = <MonoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SystemTimerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SystemTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SystemTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SystemTimerClass = <SystemTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CarryoverClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CarryoverClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Buffer {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MFCD {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MFCD {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MFCD = <MFCD>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AircraftClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftClass_ =
                    <TFixedIHeapClass_AircraftClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AnimClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimClass_ =
                    <TFixedIHeapClass_AnimClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingClass_ =
                    <TFixedIHeapClass_BuildingClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BulletClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletClass_ =
                    <TFixedIHeapClass_BulletClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_FactoryClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_FactoryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_FactoryClass_ =
                    <TFixedIHeapClass_FactoryClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_HouseClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_HouseClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_ =
                    <TFixedIHeapClass_HouseClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryClass_ =
                    <TFixedIHeapClass_InfantryClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_OverlayClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_OverlayClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_OverlayClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayClass_ =
                    <TFixedIHeapClass_OverlayClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_SmudgeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeClass_ =
                    <TFixedIHeapClass_SmudgeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamClass_ =
                    <TFixedIHeapClass_TeamClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                    <TFixedIHeapClass_TeamTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TemplateClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TemplateClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TemplateClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateClass_ =
                    <TFixedIHeapClass_TemplateClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TerrainClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainClass_ =
                    <TFixedIHeapClass_TerrainClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TriggerClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerClass_ =
                    <TFixedIHeapClass_TriggerClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitClass_ =
                    <TFixedIHeapClass_UnitClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_VesselClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_VesselClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_VesselClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_VesselClass_ =
                    <TFixedIHeapClass_VesselClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TriggerTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TriggerTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerTypeClass_ =
                    <TFixedIHeapClass_TriggerTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_HouseTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_HouseTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_HouseTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseTypeClass_ =
                    <TFixedIHeapClass_HouseTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BuildingTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BuildingTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BuildingTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingTypeClass_ =
                    <TFixedIHeapClass_BuildingTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AircraftTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AircraftTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AircraftTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftTypeClass_ =
                    <TFixedIHeapClass_AircraftTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_InfantryTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_InfantryTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_InfantryTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryTypeClass_ =
                    <TFixedIHeapClass_InfantryTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BulletTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BulletTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BulletTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletTypeClass_ =
                    <TFixedIHeapClass_BulletTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AnimTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AnimTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AnimTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimTypeClass_ =
                    <TFixedIHeapClass_AnimTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_UnitTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_UnitTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitTypeClass_ =
                    <TFixedIHeapClass_UnitTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_VesselTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_VesselTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_VesselTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_VesselTypeClass_ =
                    <TFixedIHeapClass_VesselTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TemplateTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TemplateTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TemplateTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateTypeClass_ =
                    <TFixedIHeapClass_TemplateTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TerrainTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TerrainTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TerrainTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainTypeClass_ =
                    <TFixedIHeapClass_TerrainTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_OverlayTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_OverlayTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_OverlayTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayTypeClass_ =
                    <TFixedIHeapClass_OverlayTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_SmudgeTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_SmudgeTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_SmudgeTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeTypeClass_ =
                    <TFixedIHeapClass_SmudgeTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__256_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__256_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__256_ =
                    <QueueClass_EventClass__256_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__16384_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__16384_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for QueueClass_EventClass__16384_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__16384_ =
                    <QueueClass_EventClass__16384_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct_1, value)]
pub struct TTimerClass_SystemTimerClass_ {
    pub _stub: i32,
}
impl TTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this)._stub).write(value);
    }
}
pub static mut IsVQ640_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut GameVersion_39: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Debug_MotionCapture_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Rotate_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Quiet_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Cheat_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Remap_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Icon_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Flag_46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Lose_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Win_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Map_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Passable_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Threat_52: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Find_Path_53: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Check_Map_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Playtest_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Heap_Dump_56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Smart_Print_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Trap_Check_Heap_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Modem_Dump_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Print_Events_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Force_Crash_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Aircraft_62: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AircraftClass_ =
                <TFixedIHeapClass_AircraftClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Anims_63: std::cell::LazyCell<TFixedIHeapClass_AnimClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AnimClass_ = <TFixedIHeapClass_AnimClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_64: std::cell::LazyCell<TFixedIHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BuildingClass_ =
                <TFixedIHeapClass_BuildingClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Bullets_65: std::cell::LazyCell<TFixedIHeapClass_BulletClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BulletClass_ =
                <TFixedIHeapClass_BulletClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Factories_66: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_FactoryClass_ =
                <TFixedIHeapClass_FactoryClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Houses_67: std::cell::LazyCell<TFixedIHeapClass_HouseClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_HouseClass_ = <TFixedIHeapClass_HouseClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Infantry_68: std::cell::LazyCell<TFixedIHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_InfantryClass_ =
                <TFixedIHeapClass_InfantryClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Overlays_69: std::cell::LazyCell<TFixedIHeapClass_OverlayClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_OverlayClass_ =
                <TFixedIHeapClass_OverlayClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Smudges_70: std::cell::LazyCell<TFixedIHeapClass_SmudgeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_SmudgeClass_ =
                <TFixedIHeapClass_SmudgeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Teams_71: std::cell::LazyCell<TFixedIHeapClass_TeamClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TeamClass_ = <TFixedIHeapClass_TeamClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TeamTypes_72: std::cell::LazyCell<TFixedIHeapClass_TeamTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                <TFixedIHeapClass_TeamTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Templates_73: std::cell::LazyCell<TFixedIHeapClass_TemplateClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TemplateClass_ =
                <TFixedIHeapClass_TemplateClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Terrains_74: std::cell::LazyCell<TFixedIHeapClass_TerrainClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TerrainClass_ =
                <TFixedIHeapClass_TerrainClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Triggers_75: std::cell::LazyCell<TFixedIHeapClass_TriggerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TriggerClass_ =
                <TFixedIHeapClass_TriggerClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Units_76: std::cell::LazyCell<TFixedIHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_UnitClass_ = <TFixedIHeapClass_UnitClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Vessels_77: std::cell::LazyCell<TFixedIHeapClass_VesselClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_VesselClass_ =
                <TFixedIHeapClass_VesselClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TriggerTypes_78: std::cell::LazyCell<TFixedIHeapClass_TriggerTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TriggerTypeClass_ =
                <TFixedIHeapClass_TriggerTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HouseTypes_79: std::cell::LazyCell<TFixedIHeapClass_HouseTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_HouseTypeClass_ =
                <TFixedIHeapClass_HouseTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BuildingTypes_80: std::cell::LazyCell<TFixedIHeapClass_BuildingTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BuildingTypeClass_ =
                <TFixedIHeapClass_BuildingTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AircraftTypes_81: std::cell::LazyCell<TFixedIHeapClass_AircraftTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AircraftTypeClass_ =
                <TFixedIHeapClass_AircraftTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut InfantryTypes_82: std::cell::LazyCell<TFixedIHeapClass_InfantryTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_InfantryTypeClass_ =
                <TFixedIHeapClass_InfantryTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BulletTypes_83: std::cell::LazyCell<TFixedIHeapClass_BulletTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BulletTypeClass_ =
                <TFixedIHeapClass_BulletTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AnimTypes_84: std::cell::LazyCell<TFixedIHeapClass_AnimTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AnimTypeClass_ =
                <TFixedIHeapClass_AnimTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut UnitTypes_85: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_UnitTypeClass_ =
                <TFixedIHeapClass_UnitTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut VesselTypes_86: std::cell::LazyCell<TFixedIHeapClass_VesselTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_VesselTypeClass_ =
                <TFixedIHeapClass_VesselTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TemplateTypes_87: std::cell::LazyCell<TFixedIHeapClass_TemplateTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TemplateTypeClass_ =
                <TFixedIHeapClass_TemplateTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TerrainTypes_88: std::cell::LazyCell<TFixedIHeapClass_TerrainTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TerrainTypeClass_ =
                <TFixedIHeapClass_TerrainTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OverlayTypes_89: std::cell::LazyCell<TFixedIHeapClass_OverlayTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_OverlayTypeClass_ =
                <TFixedIHeapClass_OverlayTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SmudgeTypes_90: std::cell::LazyCell<TFixedIHeapClass_SmudgeTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_SmudgeTypeClass_ =
                <TFixedIHeapClass_SmudgeTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TeamFormData_91: std::cell::LazyCell<[TeamFormDataStruct; 20]> =
    std::cell::LazyCell::new(|| unsafe { [<TeamFormDataStruct>::default(); 20] });
pub static mut FormMove_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut FormSpeed_93: std::cell::LazyCell<SpeedType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut FormMaxSpeed_94: std::cell::LazyCell<MPHType> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut _staging_buffer_95: std::cell::LazyCell<[libc::c_char; 32000]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32000] });
pub static mut IsTanyaDead_96: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SaveTanya_97: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut AntsEnabled_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NewUnitsEnabled_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SecretUnitsEnabled_100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MTankDistance_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 15 });
pub static mut OverrideNewUnitsEnabled_102: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut CarrierLaunchDelay_103: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 60 });
pub static mut NewINIFormat_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TimeQuake_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PendingTimeQuake_106: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TimeQuakeCenter_107: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut QuakeUnitDamage_108: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    });
pub static mut QuakeBuildingDamage_109: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    });
pub static mut QuakeInfantryDamage_110: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 25 });
pub static mut QuakeDelay_111: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ChronoTankDuration_112: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    });
pub static mut EngineerDamage_113: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, 85);
            __v
        }
    });
pub static mut EngineerCaptureLevel_114: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_1(&raw mut __v, 64);
            __v
        }
    });
pub static mut Hard_Error_Occured_115: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 0_u16 });
pub static mut WWMouse_116: std::cell::LazyCell<*mut WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SysMemPage_117: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            GraphicBufferClass::construct_1(&raw mut __v, 356, 200, std::ptr::null_mut());
            __v
        }
    });
pub static mut WindowsTimer_118: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScreenWidth_119: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3072 });
pub static mut ScreenHeight_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3072 });
pub static mut ModeXBuff_121: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut InMovie_122: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut hInstance_123: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllDone_124: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GameInFocus_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut FastKey_126: std::cell::LazyCell<PKey> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: PKey = <PKey>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut NameOverride_127: std::cell::LazyCell<[*const libc::c_char; 25]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 25] });
pub static mut NameIDOverride_128: std::cell::LazyCell<[i32; 25]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 25] });
pub static mut MissionControl_129: std::cell::LazyCell<[MissionControlClass; 23]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 23, _>(|_| {
            let mut __v: MissionControlClass = <MissionControlClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TutorialText_130: std::cell::LazyCell<[*const libc::c_char; 225]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 225] });
pub static mut RuleINI_131: std::cell::LazyCell<CCINIClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: CCINIClass = <CCINIClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut AftermathINI_132: std::cell::LazyCell<CCINIClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CCINIClass = <CCINIClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Rule_133: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Keyboard_134: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ColorRemaps_135: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe { [<RemapControlType>::default(); 11] });
pub static mut MetalScheme_136: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub static mut GreyScheme_137: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub static mut NonCriticalRandomNumber_138: std::cell::LazyCell<RandomClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RandomClass = <RandomClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CryptRandom_139: std::cell::LazyCell<RandomStraw> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RandomStraw = <RandomStraw>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CurrentObject_140: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PreserveVQAScreen_141: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut BreakoutAllowed_142: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut Brokeout_143: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SlowPalette_144: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Scen_145: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut SpeakQueue_146: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub static mut ScoresPresent_147: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut AllowVoice_148: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut Frame_149: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerWins_150: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerLoses_151: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerRestarts_152: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerAborts_153: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpeechBuffer_154: std::cell::LazyCell<[*mut ::libc::c_void; 2]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 2] });
pub static mut SpeechRecord_155: std::cell::LazyCell<[VoxType; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 2] });
pub static mut TheaterBuffer_156: std::cell::LazyCell<*mut Buffer> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SpareTicks_157: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PathCount_158: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CellCount_159: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut TargetScan_160: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SidebarRedraws_161: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MonoArray_162: std::cell::LazyCell<[MonoClass; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: MonoClass = <MonoClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut MonoPage_163: std::cell::LazyCell<DMonoType> =
    std::cell::LazyCell::new(|| unsafe { DMonoType_DMONO_STRESS });
pub static mut TheaterData_164: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MoviesMix_165: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GeneralMix_166: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScoreMix_167: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MainMix_168: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ConquerMix_169: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Options_170: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Logic_171: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicClass = <LogicClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Theme_172: std::cell::LazyCell<ThemeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ThemeClass = <ThemeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Map_173: std::cell::LazyCell<MouseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MouseClass = <MouseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Score_174: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScoreClass = <ScoreClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CreditDisplay_175: std::cell::LazyCell<CreditClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CreditClass = <CreditClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Special_176: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PassedProximity_177: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Whom_178: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut ScenarioInit_179: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SpecialFlag_180: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut BuildLevel_181: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut SystemStrings_182: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DebugStrings_183: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut GameActive_184: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut LParam_185: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Metal12FontPtr_186: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut MapFontPtr_187: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut TypeFontPtr_188: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font3Ptr_189: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font6Ptr_190: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut EditorFont_191: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font8Ptr_192: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontLEDPtr_193: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut VCRFontPtr_194: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ScoreFontPtr_195: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut GradFont6Ptr_196: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut PlayerPtr_197: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CCPalette_198: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GamePalette_199: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BlackPalette_200: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __tmp_1: RGBClass = <RGBClass>::zero_init();
            {
                static mut __tmp_0: std::cell::LazyCell<RGBClass> =
                    std::cell::LazyCell::new(|| unsafe {
                        (*{
                            RGBClass::construct_1(&raw mut __tmp_1, 0, 0, 0);
                            &mut __tmp_1
                        })
                    });
                {
                    let mut __v: PaletteClass = <PaletteClass>::zero_init();
                    PaletteClass::construct_1(
                        &raw mut __v,
                        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_0),
                    );
                    __v
                }
            }
        }
    });
pub static mut WhitePalette_201: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __tmp_3: RGBClass = <RGBClass>::zero_init();
            {
                static mut __tmp_2: std::cell::LazyCell<RGBClass> =
                    std::cell::LazyCell::new(|| unsafe {
                        (*{
                            RGBClass::construct_1(
                                &raw mut __tmp_3,
                                (anon_36_MAX_VALUE as i32),
                                (anon_36_MAX_VALUE as i32),
                                (anon_36_MAX_VALUE as i32),
                            );
                            &mut __tmp_3
                        })
                    });
                {
                    let mut __v: PaletteClass = <PaletteClass>::zero_init();
                    PaletteClass::construct_1(
                        &raw mut __v,
                        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_2),
                    );
                    __v
                }
            }
        }
    });
pub static mut OriginalPalette_202: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ScorePalette_203: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OutList_204: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__256_ = <QueueClass_EventClass__256_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DoList_205: std::cell::LazyCell<QueueClass_EventClass__16384_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__16384_ =
                <QueueClass_EventClass__16384_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HouseTriggers_206: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut MapTriggers_207: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MapTriggerID_208: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut LogicTriggers_209: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicTriggerID_210: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Base_211: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Carryover_212: std::cell::LazyCell<*mut CarryoverClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenarioCRC_213: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Session_214: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut NewMaxAheadFrame1_215: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut NewMaxAheadFrame2_216: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut bAftermathMultiplayer_217: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Ipx_218: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXManagerClass = <IPXManagerClass>::zero_init();
            IPXManagerClass::construct(
                &raw mut __v,
                ((if ((::std::mem::size_of::<GlobalPacketType>())
                    > (::std::mem::size_of::<RemoteFileTransferType>()))
                {
                    (::std::mem::size_of::<GlobalPacketType>())
                } else {
                    (::std::mem::size_of::<RemoteFileTransferType>())
                }) as i32),
                (((((((546_usize).wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize)))
                    as usize)
                    .wrapping_div((::std::mem::size_of::<EventClass>() as usize)))
                    as usize)
                    .wrapping_mul((::std::mem::size_of::<EventClass>() as usize)))
                    as i32),
                160,
                32,
                34835,
                (anon_37_COMMAND_AND_CONQUER0 as i32),
            );
            __v
        }
    });
pub static mut Seed_219: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CustomSeed_220: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_221: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                0,
                0,
                (((40) * (8)) * (2)),
                ((200) * (2)),
                (ColorType_WHITE as i32),
                (ColorType_BLACK as i32),
                0,
                0,
                0_i32,
            ],
            [
                ((1) * (8)),
                75,
                ((38) * (8)),
                100,
                (ColorType_WHITE as i32),
                (ColorType_BLACK as i32),
                0,
                0,
                0_i32,
            ],
            [
                0,
                0,
                (((40) * (8)) * (2)),
                ((200) * (2)),
                (ColorType_WHITE as i32),
                (ColorType_LTGREY as i32),
                0,
                0,
                0_i32,
            ],
            [
                ((12) * (8)),
                ((199) - (42)),
                ((16) * (8)),
                42,
                (ColorType_LTGREY as i32),
                (ColorType_GREY as i32),
                0,
                0,
                0_i32,
            ],
            [0_i32; 9],
            [((5) * (8)), 30, ((30) * (8)), 140, 0, 0, 0, 0, 0_i32],
            [
                0,
                0,
                0,
                0,
                (ColorType_WHITE as i32),
                (ColorType_BLACK as i32),
                0,
                0,
                0_i32,
            ],
            [0_i32; 9],
            [0_i32; 9],
        ]
    });
pub static mut MenuList_222: std::cell::LazyCell<[[i32; 8]; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [[
            1,
            3,
            12,
            3,
            0,
            (ColorType_WHITE as i32),
            (ColorType_PINK as i32),
            0,
        ]]
    });
pub static mut VisiblePage_223: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_224: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_225: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_223))
                    as *mut GraphicBufferClass),
                0,
                0,
                3072,
                3072,
            );
            __v
        }
    });
pub static mut HidPage_226: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_224))
                    as *mut GraphicBufferClass),
                0,
                0,
                3072,
                3072,
            );
            __v
        }
    });
pub static mut SoundOn_227: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FrameTimer_228: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                <CDTimerClass_SystemTimerClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CountDownTimer_229: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                <CDTimerClass_SystemTimerClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut NewConfig_230: std::cell::LazyCell<NewConfigType> =
    std::cell::LazyCell::new(|| unsafe { <NewConfigType>::default() });
pub static mut LastTheater_231: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut SpecialDialog_232: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| unsafe { SpecialDialogType_SDLG_NONE });
pub static mut RequiredCD_233: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut CurrentCD_234: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut MouseInstalled_235: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut LogLevel_236: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LogLevelTime_237: std::cell::LazyCell<[u32; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 10] });
pub static mut LogLastTime_238: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut LogDump_Print_239: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TickCount_240: std::cell::LazyCell<TTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TTimerClass_SystemTimerClass_ =
                <TTimerClass_SystemTimerClass_>::zero_init();
            TTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0);
            __v
        }
    });
pub static mut InDebugger_241: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ReadyToQuit_242: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnitBuildPenalty_243: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 100 });
pub static mut bAutoSonarPulse_244: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MMXAvailable_245: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_246: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningFromEditor_247: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
impl DefaultConstructibleUnsafe for TTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TTimerClass_SystemTimerClass_::default_constructor is never defined")
    }
}
impl PartiallyOrderedWithUnsafe for fixed {
    unsafe fn greater(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) > ((*rvalue).Data.Raw));
    }
    unsafe fn less_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) <= ((*rvalue).Data.Raw));
    }
    unsafe fn greater_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) >= ((*rvalue).Data.Raw));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe for fixed {
    unsafe fn equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) == ((*rvalue).Data.Raw));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) != ((*rvalue).Data.Raw));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
    std::cell::LazyCell::force(&*&raw const _1_2_23);
    std::cell::LazyCell::force(&*&raw const _1_3_24);
    std::cell::LazyCell::force(&*&raw const _1_4_25);
    std::cell::LazyCell::force(&*&raw const _3_4_26);
    std::cell::LazyCell::force(&*&raw const _2_3_27);
    std::cell::LazyCell::force(&*&raw const IsVQ640_38);
    std::cell::LazyCell::force(&*&raw const GameVersion_39);
    std::cell::LazyCell::force(&*&raw const Debug_MotionCapture_40);
    std::cell::LazyCell::force(&*&raw const Debug_Rotate_41);
    std::cell::LazyCell::force(&*&raw const Debug_Quiet_42);
    std::cell::LazyCell::force(&*&raw const Debug_Cheat_43);
    std::cell::LazyCell::force(&*&raw const Debug_Remap_44);
    std::cell::LazyCell::force(&*&raw const Debug_Icon_45);
    std::cell::LazyCell::force(&*&raw const Debug_Flag_46);
    std::cell::LazyCell::force(&*&raw const Debug_Lose_47);
    std::cell::LazyCell::force(&*&raw const Debug_Win_48);
    std::cell::LazyCell::force(&*&raw const Debug_Map_49);
    std::cell::LazyCell::force(&*&raw const Debug_Passable_50);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_51);
    std::cell::LazyCell::force(&*&raw const Debug_Threat_52);
    std::cell::LazyCell::force(&*&raw const Debug_Find_Path_53);
    std::cell::LazyCell::force(&*&raw const Debug_Check_Map_54);
    std::cell::LazyCell::force(&*&raw const Debug_Playtest_55);
    std::cell::LazyCell::force(&*&raw const Debug_Heap_Dump_56);
    std::cell::LazyCell::force(&*&raw const Debug_Smart_Print_57);
    std::cell::LazyCell::force(&*&raw const Debug_Trap_Check_Heap_58);
    std::cell::LazyCell::force(&*&raw const Debug_Modem_Dump_59);
    std::cell::LazyCell::force(&*&raw const Debug_Print_Events_60);
    std::cell::LazyCell::force(&*&raw const Debug_Force_Crash_61);
    std::cell::LazyCell::force(&*&raw const Aircraft_62);
    std::cell::LazyCell::force(&*&raw const Anims_63);
    std::cell::LazyCell::force(&*&raw const Buildings_64);
    std::cell::LazyCell::force(&*&raw const Bullets_65);
    std::cell::LazyCell::force(&*&raw const Factories_66);
    std::cell::LazyCell::force(&*&raw const Houses_67);
    std::cell::LazyCell::force(&*&raw const Infantry_68);
    std::cell::LazyCell::force(&*&raw const Overlays_69);
    std::cell::LazyCell::force(&*&raw const Smudges_70);
    std::cell::LazyCell::force(&*&raw const Teams_71);
    std::cell::LazyCell::force(&*&raw const TeamTypes_72);
    std::cell::LazyCell::force(&*&raw const Templates_73);
    std::cell::LazyCell::force(&*&raw const Terrains_74);
    std::cell::LazyCell::force(&*&raw const Triggers_75);
    std::cell::LazyCell::force(&*&raw const Units_76);
    std::cell::LazyCell::force(&*&raw const Vessels_77);
    std::cell::LazyCell::force(&*&raw const TriggerTypes_78);
    std::cell::LazyCell::force(&*&raw const HouseTypes_79);
    std::cell::LazyCell::force(&*&raw const BuildingTypes_80);
    std::cell::LazyCell::force(&*&raw const AircraftTypes_81);
    std::cell::LazyCell::force(&*&raw const InfantryTypes_82);
    std::cell::LazyCell::force(&*&raw const BulletTypes_83);
    std::cell::LazyCell::force(&*&raw const AnimTypes_84);
    std::cell::LazyCell::force(&*&raw const UnitTypes_85);
    std::cell::LazyCell::force(&*&raw const VesselTypes_86);
    std::cell::LazyCell::force(&*&raw const TemplateTypes_87);
    std::cell::LazyCell::force(&*&raw const TerrainTypes_88);
    std::cell::LazyCell::force(&*&raw const OverlayTypes_89);
    std::cell::LazyCell::force(&*&raw const SmudgeTypes_90);
    std::cell::LazyCell::force(&*&raw const TeamFormData_91);
    std::cell::LazyCell::force(&*&raw const FormMove_92);
    std::cell::LazyCell::force(&*&raw const FormSpeed_93);
    std::cell::LazyCell::force(&*&raw const FormMaxSpeed_94);
    std::cell::LazyCell::force(&*&raw const _staging_buffer_95);
    std::cell::LazyCell::force(&*&raw const IsTanyaDead_96);
    std::cell::LazyCell::force(&*&raw const SaveTanya_97);
    std::cell::LazyCell::force(&*&raw const AntsEnabled_98);
    std::cell::LazyCell::force(&*&raw const NewUnitsEnabled_99);
    std::cell::LazyCell::force(&*&raw const SecretUnitsEnabled_100);
    std::cell::LazyCell::force(&*&raw const MTankDistance_101);
    std::cell::LazyCell::force(&*&raw const OverrideNewUnitsEnabled_102);
    std::cell::LazyCell::force(&*&raw const CarrierLaunchDelay_103);
    std::cell::LazyCell::force(&*&raw const NewINIFormat_104);
    std::cell::LazyCell::force(&*&raw const TimeQuake_105);
    std::cell::LazyCell::force(&*&raw const PendingTimeQuake_106);
    std::cell::LazyCell::force(&*&raw const TimeQuakeCenter_107);
    std::cell::LazyCell::force(&*&raw const QuakeUnitDamage_108);
    std::cell::LazyCell::force(&*&raw const QuakeBuildingDamage_109);
    std::cell::LazyCell::force(&*&raw const QuakeInfantryDamage_110);
    std::cell::LazyCell::force(&*&raw const QuakeDelay_111);
    std::cell::LazyCell::force(&*&raw const ChronoTankDuration_112);
    std::cell::LazyCell::force(&*&raw const EngineerDamage_113);
    std::cell::LazyCell::force(&*&raw const EngineerCaptureLevel_114);
    std::cell::LazyCell::force(&*&raw const Hard_Error_Occured_115);
    std::cell::LazyCell::force(&*&raw const WWMouse_116);
    std::cell::LazyCell::force(&*&raw const SysMemPage_117);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_118);
    std::cell::LazyCell::force(&*&raw const ScreenWidth_119);
    std::cell::LazyCell::force(&*&raw const ScreenHeight_120);
    std::cell::LazyCell::force(&*&raw const ModeXBuff_121);
    std::cell::LazyCell::force(&*&raw const InMovie_122);
    std::cell::LazyCell::force(&*&raw const hInstance_123);
    std::cell::LazyCell::force(&*&raw const AllDone_124);
    std::cell::LazyCell::force(&*&raw const GameInFocus_125);
    std::cell::LazyCell::force(&*&raw const FastKey_126);
    std::cell::LazyCell::force(&*&raw const NameOverride_127);
    std::cell::LazyCell::force(&*&raw const NameIDOverride_128);
    std::cell::LazyCell::force(&*&raw const MissionControl_129);
    std::cell::LazyCell::force(&*&raw const TutorialText_130);
    std::cell::LazyCell::force(&*&raw const RuleINI_131);
    std::cell::LazyCell::force(&*&raw const AftermathINI_132);
    std::cell::LazyCell::force(&*&raw const Rule_133);
    std::cell::LazyCell::force(&*&raw const Keyboard_134);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_135);
    std::cell::LazyCell::force(&*&raw const MetalScheme_136);
    std::cell::LazyCell::force(&*&raw const GreyScheme_137);
    std::cell::LazyCell::force(&*&raw const NonCriticalRandomNumber_138);
    std::cell::LazyCell::force(&*&raw const CryptRandom_139);
    std::cell::LazyCell::force(&*&raw const CurrentObject_140);
    std::cell::LazyCell::force(&*&raw const PreserveVQAScreen_141);
    std::cell::LazyCell::force(&*&raw const BreakoutAllowed_142);
    std::cell::LazyCell::force(&*&raw const Brokeout_143);
    std::cell::LazyCell::force(&*&raw const SlowPalette_144);
    std::cell::LazyCell::force(&*&raw const Scen_145);
    std::cell::LazyCell::force(&*&raw const SpeakQueue_146);
    std::cell::LazyCell::force(&*&raw const ScoresPresent_147);
    std::cell::LazyCell::force(&*&raw const AllowVoice_148);
    std::cell::LazyCell::force(&*&raw const Frame_149);
    std::cell::LazyCell::force(&*&raw const PlayerWins_150);
    std::cell::LazyCell::force(&*&raw const PlayerLoses_151);
    std::cell::LazyCell::force(&*&raw const PlayerRestarts_152);
    std::cell::LazyCell::force(&*&raw const PlayerAborts_153);
    std::cell::LazyCell::force(&*&raw const SpeechBuffer_154);
    std::cell::LazyCell::force(&*&raw const SpeechRecord_155);
    std::cell::LazyCell::force(&*&raw const TheaterBuffer_156);
    std::cell::LazyCell::force(&*&raw const SpareTicks_157);
    std::cell::LazyCell::force(&*&raw const PathCount_158);
    std::cell::LazyCell::force(&*&raw const CellCount_159);
    std::cell::LazyCell::force(&*&raw const TargetScan_160);
    std::cell::LazyCell::force(&*&raw const SidebarRedraws_161);
    std::cell::LazyCell::force(&*&raw const MonoArray_162);
    std::cell::LazyCell::force(&*&raw const MonoPage_163);
    std::cell::LazyCell::force(&*&raw const TheaterData_164);
    std::cell::LazyCell::force(&*&raw const MoviesMix_165);
    std::cell::LazyCell::force(&*&raw const GeneralMix_166);
    std::cell::LazyCell::force(&*&raw const ScoreMix_167);
    std::cell::LazyCell::force(&*&raw const MainMix_168);
    std::cell::LazyCell::force(&*&raw const ConquerMix_169);
    std::cell::LazyCell::force(&*&raw const Options_170);
    std::cell::LazyCell::force(&*&raw const Logic_171);
    std::cell::LazyCell::force(&*&raw const Theme_172);
    std::cell::LazyCell::force(&*&raw const Map_173);
    std::cell::LazyCell::force(&*&raw const Score_174);
    std::cell::LazyCell::force(&*&raw const CreditDisplay_175);
    std::cell::LazyCell::force(&*&raw const Special_176);
    std::cell::LazyCell::force(&*&raw const PassedProximity_177);
    std::cell::LazyCell::force(&*&raw const Whom_178);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_179);
    std::cell::LazyCell::force(&*&raw const SpecialFlag_180);
    std::cell::LazyCell::force(&*&raw const BuildLevel_181);
    std::cell::LazyCell::force(&*&raw const SystemStrings_182);
    std::cell::LazyCell::force(&*&raw const DebugStrings_183);
    std::cell::LazyCell::force(&*&raw const GameActive_184);
    std::cell::LazyCell::force(&*&raw const LParam_185);
    std::cell::LazyCell::force(&*&raw const Metal12FontPtr_186);
    std::cell::LazyCell::force(&*&raw const MapFontPtr_187);
    std::cell::LazyCell::force(&*&raw const TypeFontPtr_188);
    std::cell::LazyCell::force(&*&raw const Font3Ptr_189);
    std::cell::LazyCell::force(&*&raw const Font6Ptr_190);
    std::cell::LazyCell::force(&*&raw const EditorFont_191);
    std::cell::LazyCell::force(&*&raw const Font8Ptr_192);
    std::cell::LazyCell::force(&*&raw const FontLEDPtr_193);
    std::cell::LazyCell::force(&*&raw const VCRFontPtr_194);
    std::cell::LazyCell::force(&*&raw const ScoreFontPtr_195);
    std::cell::LazyCell::force(&*&raw const GradFont6Ptr_196);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_197);
    std::cell::LazyCell::force(&*&raw const CCPalette_198);
    std::cell::LazyCell::force(&*&raw const GamePalette_199);
    std::cell::LazyCell::force(&*&raw const BlackPalette_200);
    std::cell::LazyCell::force(&*&raw const WhitePalette_201);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_202);
    std::cell::LazyCell::force(&*&raw const ScorePalette_203);
    std::cell::LazyCell::force(&*&raw const OutList_204);
    std::cell::LazyCell::force(&*&raw const DoList_205);
    std::cell::LazyCell::force(&*&raw const HouseTriggers_206);
    std::cell::LazyCell::force(&*&raw const MapTriggers_207);
    std::cell::LazyCell::force(&*&raw const MapTriggerID_208);
    std::cell::LazyCell::force(&*&raw const LogicTriggers_209);
    std::cell::LazyCell::force(&*&raw const LogicTriggerID_210);
    std::cell::LazyCell::force(&*&raw const Base_211);
    std::cell::LazyCell::force(&*&raw const Carryover_212);
    std::cell::LazyCell::force(&*&raw const ScenarioCRC_213);
    std::cell::LazyCell::force(&*&raw const Session_214);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame1_215);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame2_216);
    std::cell::LazyCell::force(&*&raw const bAftermathMultiplayer_217);
    std::cell::LazyCell::force(&*&raw const Ipx_218);
    std::cell::LazyCell::force(&*&raw const Seed_219);
    std::cell::LazyCell::force(&*&raw const CustomSeed_220);
    std::cell::LazyCell::force(&*&raw const WindowList_221);
    std::cell::LazyCell::force(&*&raw const MenuList_222);
    std::cell::LazyCell::force(&*&raw const VisiblePage_223);
    std::cell::LazyCell::force(&*&raw const HiddenPage_224);
    std::cell::LazyCell::force(&*&raw const SeenBuff_225);
    std::cell::LazyCell::force(&*&raw const HidPage_226);
    std::cell::LazyCell::force(&*&raw const SoundOn_227);
    std::cell::LazyCell::force(&*&raw const FrameTimer_228);
    std::cell::LazyCell::force(&*&raw const CountDownTimer_229);
    std::cell::LazyCell::force(&*&raw const NewConfig_230);
    std::cell::LazyCell::force(&*&raw const LastTheater_231);
    std::cell::LazyCell::force(&*&raw const SpecialDialog_232);
    std::cell::LazyCell::force(&*&raw const RequiredCD_233);
    std::cell::LazyCell::force(&*&raw const CurrentCD_234);
    std::cell::LazyCell::force(&*&raw const MouseInstalled_235);
    std::cell::LazyCell::force(&*&raw const LogLevel_236);
    std::cell::LazyCell::force(&*&raw const LogLevelTime_237);
    std::cell::LazyCell::force(&*&raw const LogLastTime_238);
    std::cell::LazyCell::force(&*&raw const LogDump_Print_239);
    std::cell::LazyCell::force(&*&raw const TickCount_240);
    std::cell::LazyCell::force(&*&raw const InDebugger_241);
    std::cell::LazyCell::force(&*&raw const ReadyToQuit_242);
    std::cell::LazyCell::force(&*&raw const UnitBuildPenalty_243);
    std::cell::LazyCell::force(&*&raw const bAutoSonarPulse_244);
    std::cell::LazyCell::force(&*&raw const MMXAvailable_245);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_246);
    std::cell::LazyCell::force(&*&raw const RunningFromEditor_247);
}
