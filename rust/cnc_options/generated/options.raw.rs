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
pub type anon_34 = u32;
pub const anon_34_MAX_VALUE: anon_34 = 255;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(RGBClass, to_RGBClass)]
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
}
impl DefaultConstructibleUnsafe for HSVClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Hue).write(0_u8);
        (&raw mut (*this).Saturation).write(0_u8);
        (&raw mut (*this).Value).write(0_u8);
    }
}
impl Default for HSVClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HSVClass = <HSVClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_35 = u32;
pub const anon_35_MAX_VALUE: anon_35 = 255;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[cpp_into(HSVClass, to_HSVClass)]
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
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0_u8);
        (&raw mut (*this).Green).write(0_u8);
        (&raw mut (*this).Blue).write(0_u8);
    }
}
impl CopyAssignableUnsafe for RGBClass {
    unsafe fn copy_assign(this: *mut Self, rgb: *const RGBClass) -> *mut RGBClass {
        if (((this).cast_const()) == (rgb)) {
            return &mut (*this);
        }
        (*this).Red = (*rgb).Red;
        (*this).Green = (*rgb).Green;
        (*this).Blue = (*rgb).Blue;
        return &mut (*this);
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
pub type anon_37 = u32;
pub const anon_37_COLOR_COUNT: anon_37 = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct PaletteClass {
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_3(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_37_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_37_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_eq(this: *const Self, palette: *const PaletteClass) -> i32 {
        return ((({
            let sa = core::slice::from_raw_parts(
                ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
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
    pub unsafe fn Get_Data_8(this: *const Self) -> *const ::libc::c_void {
        return ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void);
    }
    pub unsafe fn Get_Data_9(this: *mut Self) -> *mut ::libc::c_void {
        return ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut ::libc::c_void);
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Palette).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub type WWKey_Type = u32;
pub const WWKey_Type_WWKEY_SHIFT_BIT: WWKey_Type = 256;
pub const WWKey_Type_WWKEY_CTRL_BIT: WWKey_Type = 512;
pub const WWKey_Type_WWKEY_ALT_BIT: WWKey_Type = 1024;
pub const WWKey_Type_WWKEY_RLS_BIT: WWKey_Type = 2048;
pub const WWKey_Type_WWKEY_VK_BIT: WWKey_Type = 4096;
pub const WWKey_Type_WWKEY_DBL_BIT: WWKey_Type = 8192;
pub const WWKey_Type_WWKEY_BTN_BIT: WWKey_Type = 32768;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
    KeyState: [u8; 256],
    Buffer: [u16; 256],
    Head: i32,
    Tail: i32,
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            WWKeyboardClass {
                MouseQX: 0_i32,
                MouseQY: 0_i32,
                KeyState: [0_u8; 256],
                Buffer: [0_u16; 256],
                Head: 0_i32,
                Tail: 0_i32,
            }
        }
    }
}
pub type anon_39 = u32;
pub const anon_39_KA_NONE: anon_39 = 0;
pub const anon_39_KA_MORE: anon_39 = 1;
pub const anon_39_KA_SETBKGDCOL: anon_39 = 2;
pub const anon_39_KA_SETFORECOL: anon_39 = 6;
pub const anon_39_KA_FORMFEED: anon_39 = 12;
pub const anon_39_KA_SPCTAB: anon_39 = 20;
pub const anon_39_KA_SETX: anon_39 = 25;
pub const anon_39_KA_SETY: anon_39 = 26;
pub const anon_39_KA_SPACE: anon_39 = 32;
pub const anon_39_KA_EXCLAMATION: anon_39 = 33;
pub const anon_39_KA_DQUOTE: anon_39 = 34;
pub const anon_39_KA_POUND: anon_39 = 35;
pub const anon_39_KA_DOLLAR: anon_39 = 36;
pub const anon_39_KA_PERCENT: anon_39 = 37;
pub const anon_39_KA_AMPER: anon_39 = 38;
pub const anon_39_KA_SQUOTE: anon_39 = 39;
pub const anon_39_KA_LPAREN: anon_39 = 40;
pub const anon_39_KA_RPAREN: anon_39 = 41;
pub const anon_39_KA_ASTERISK: anon_39 = 42;
pub const anon_39_KA_PLUS: anon_39 = 43;
pub const anon_39_KA_COMMA: anon_39 = 44;
pub const anon_39_KA_MINUS: anon_39 = 45;
pub const anon_39_KA_PERIOD: anon_39 = 46;
pub const anon_39_KA_SLASH: anon_39 = 47;
pub const anon_39_KA_0: anon_39 = 48;
pub const anon_39_KA_1: anon_39 = 49;
pub const anon_39_KA_2: anon_39 = 50;
pub const anon_39_KA_3: anon_39 = 51;
pub const anon_39_KA_4: anon_39 = 52;
pub const anon_39_KA_5: anon_39 = 53;
pub const anon_39_KA_6: anon_39 = 54;
pub const anon_39_KA_7: anon_39 = 55;
pub const anon_39_KA_8: anon_39 = 56;
pub const anon_39_KA_9: anon_39 = 57;
pub const anon_39_KA_COLON: anon_39 = 58;
pub const anon_39_KA_SEMICOLON: anon_39 = 59;
pub const anon_39_KA_LESS_THAN: anon_39 = 60;
pub const anon_39_KA_EQUAL: anon_39 = 61;
pub const anon_39_KA_GREATER_THAN: anon_39 = 62;
pub const anon_39_KA_QUESTION: anon_39 = 63;
pub const anon_39_KA_AT: anon_39 = 64;
pub const anon_39_KA_A: anon_39 = 65;
pub const anon_39_KA_B: anon_39 = 66;
pub const anon_39_KA_C: anon_39 = 67;
pub const anon_39_KA_D: anon_39 = 68;
pub const anon_39_KA_E: anon_39 = 69;
pub const anon_39_KA_F: anon_39 = 70;
pub const anon_39_KA_G: anon_39 = 71;
pub const anon_39_KA_H: anon_39 = 72;
pub const anon_39_KA_I: anon_39 = 73;
pub const anon_39_KA_J: anon_39 = 74;
pub const anon_39_KA_K: anon_39 = 75;
pub const anon_39_KA_L: anon_39 = 76;
pub const anon_39_KA_M: anon_39 = 77;
pub const anon_39_KA_N: anon_39 = 78;
pub const anon_39_KA_O: anon_39 = 79;
pub const anon_39_KA_P: anon_39 = 80;
pub const anon_39_KA_Q: anon_39 = 81;
pub const anon_39_KA_R: anon_39 = 82;
pub const anon_39_KA_S: anon_39 = 83;
pub const anon_39_KA_T: anon_39 = 84;
pub const anon_39_KA_U: anon_39 = 85;
pub const anon_39_KA_V: anon_39 = 86;
pub const anon_39_KA_W: anon_39 = 87;
pub const anon_39_KA_X: anon_39 = 88;
pub const anon_39_KA_Y: anon_39 = 89;
pub const anon_39_KA_Z: anon_39 = 90;
pub const anon_39_KA_LBRACKET: anon_39 = 91;
pub const anon_39_KA_BACKSLASH: anon_39 = 92;
pub const anon_39_KA_RBRACKET: anon_39 = 93;
pub const anon_39_KA_CARROT: anon_39 = 94;
pub const anon_39_KA_UNDERLINE: anon_39 = 95;
pub const anon_39_KA_GRAVE: anon_39 = 96;
pub const anon_39_KA_a: anon_39 = 97;
pub const anon_39_KA_b: anon_39 = 98;
pub const anon_39_KA_c: anon_39 = 99;
pub const anon_39_KA_d: anon_39 = 100;
pub const anon_39_KA_e: anon_39 = 101;
pub const anon_39_KA_f: anon_39 = 102;
pub const anon_39_KA_g: anon_39 = 103;
pub const anon_39_KA_h: anon_39 = 104;
pub const anon_39_KA_i: anon_39 = 105;
pub const anon_39_KA_j: anon_39 = 106;
pub const anon_39_KA_k: anon_39 = 107;
pub const anon_39_KA_l: anon_39 = 108;
pub const anon_39_KA_m: anon_39 = 109;
pub const anon_39_KA_n: anon_39 = 110;
pub const anon_39_KA_o: anon_39 = 111;
pub const anon_39_KA_p: anon_39 = 112;
pub const anon_39_KA_q: anon_39 = 113;
pub const anon_39_KA_r: anon_39 = 114;
pub const anon_39_KA_s: anon_39 = 115;
pub const anon_39_KA_t: anon_39 = 116;
pub const anon_39_KA_u: anon_39 = 117;
pub const anon_39_KA_v: anon_39 = 118;
pub const anon_39_KA_w: anon_39 = 119;
pub const anon_39_KA_x: anon_39 = 120;
pub const anon_39_KA_y: anon_39 = 121;
pub const anon_39_KA_z: anon_39 = 122;
pub const anon_39_KA_LBRACE: anon_39 = 123;
pub const anon_39_KA_BAR: anon_39 = 124;
pub const anon_39_KA_RBRACE: anon_39 = 125;
pub const anon_39_KA_TILDA: anon_39 = 126;
pub const anon_39_KA_ESC: anon_39 = 27;
pub const anon_39_KA_EXTEND: anon_39 = 27;
pub const anon_39_KA_RETURN: anon_39 = 13;
pub const anon_39_KA_BACKSPACE: anon_39 = 8;
pub const anon_39_KA_TAB: anon_39 = 9;
pub const anon_39_KA_DELETE: anon_39 = 46;
pub const anon_39_KA_INSERT: anon_39 = 45;
pub const anon_39_KA_PGDN: anon_39 = 34;
pub const anon_39_KA_DOWNRIGHT: anon_39 = 34;
pub const anon_39_KA_DOWN: anon_39 = 40;
pub const anon_39_KA_END: anon_39 = 35;
pub const anon_39_KA_DOWNLEFT: anon_39 = 35;
pub const anon_39_KA_RIGHT: anon_39 = 39;
pub const anon_39_KA_KEYPAD5: anon_39 = 41;
pub const anon_39_KA_LEFT: anon_39 = 37;
pub const anon_39_KA_PGUP: anon_39 = 33;
pub const anon_39_KA_UPRIGHT: anon_39 = 33;
pub const anon_39_KA_UP: anon_39 = 38;
pub const anon_39_KA_HOME: anon_39 = 36;
pub const anon_39_KA_UPLEFT: anon_39 = 36;
pub const anon_39_KA_F12: anon_39 = 123;
pub const anon_39_KA_F11: anon_39 = 122;
pub const anon_39_KA_F10: anon_39 = 121;
pub const anon_39_KA_F9: anon_39 = 120;
pub const anon_39_KA_F8: anon_39 = 119;
pub const anon_39_KA_F7: anon_39 = 118;
pub const anon_39_KA_F6: anon_39 = 117;
pub const anon_39_KA_F5: anon_39 = 116;
pub const anon_39_KA_F4: anon_39 = 115;
pub const anon_39_KA_F3: anon_39 = 114;
pub const anon_39_KA_F2: anon_39 = 113;
pub const anon_39_KA_F1: anon_39 = 112;
pub const anon_39_KA_LMOUSE: anon_39 = 1;
pub const anon_39_KA_RMOUSE: anon_39 = 2;
pub const anon_39_KA_SHIFT_BIT: anon_39 = 256;
pub const anon_39_KA_CTRL_BIT: anon_39 = 512;
pub const anon_39_KA_ALT_BIT: anon_39 = 1024;
pub const anon_39_KA_RLSE_BIT: anon_39 = 2048;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_0: KeyNumType = 48;
pub const KeyNumType_KN_1: KeyNumType = 49;
pub const KeyNumType_KN_2: KeyNumType = 50;
pub const KeyNumType_KN_3: KeyNumType = 51;
pub const KeyNumType_KN_4: KeyNumType = 52;
pub const KeyNumType_KN_5: KeyNumType = 53;
pub const KeyNumType_KN_6: KeyNumType = 54;
pub const KeyNumType_KN_7: KeyNumType = 55;
pub const KeyNumType_KN_8: KeyNumType = 56;
pub const KeyNumType_KN_9: KeyNumType = 57;
pub const KeyNumType_KN_A: KeyNumType = 65;
pub const KeyNumType_KN_B: KeyNumType = 66;
pub const KeyNumType_KN_BACKSLASH: KeyNumType = 220;
pub const KeyNumType_KN_BACKSPACE: KeyNumType = 8;
pub const KeyNumType_KN_C: KeyNumType = 67;
pub const KeyNumType_KN_CAPSLOCK: KeyNumType = 20;
pub const KeyNumType_KN_CENTER: KeyNumType = 12;
pub const KeyNumType_KN_COMMA: KeyNumType = 188;
pub const KeyNumType_KN_D: KeyNumType = 68;
pub const KeyNumType_KN_DELETE: KeyNumType = 46;
pub const KeyNumType_KN_DOWN: KeyNumType = 40;
pub const KeyNumType_KN_DOWNLEFT: KeyNumType = 35;
pub const KeyNumType_KN_DOWNRIGHT: KeyNumType = 34;
pub const KeyNumType_KN_E: KeyNumType = 69;
pub const KeyNumType_KN_END: KeyNumType = 35;
pub const KeyNumType_KN_EQUAL: KeyNumType = 187;
pub const KeyNumType_KN_ESC: KeyNumType = 27;
pub const KeyNumType_KN_E_DELETE: KeyNumType = 46;
pub const KeyNumType_KN_E_DOWN: KeyNumType = 98;
pub const KeyNumType_KN_E_END: KeyNumType = 97;
pub const KeyNumType_KN_E_HOME: KeyNumType = 103;
pub const KeyNumType_KN_E_INSERT: KeyNumType = 45;
pub const KeyNumType_KN_E_LEFT: KeyNumType = 100;
pub const KeyNumType_KN_E_PGDN: KeyNumType = 99;
pub const KeyNumType_KN_E_PGUP: KeyNumType = 105;
pub const KeyNumType_KN_E_RIGHT: KeyNumType = 102;
pub const KeyNumType_KN_E_UP: KeyNumType = 104;
pub const KeyNumType_KN_F: KeyNumType = 70;
pub const KeyNumType_KN_F1: KeyNumType = 112;
pub const KeyNumType_KN_F10: KeyNumType = 121;
pub const KeyNumType_KN_F11: KeyNumType = 122;
pub const KeyNumType_KN_F12: KeyNumType = 123;
pub const KeyNumType_KN_F2: KeyNumType = 113;
pub const KeyNumType_KN_F3: KeyNumType = 114;
pub const KeyNumType_KN_F4: KeyNumType = 115;
pub const KeyNumType_KN_F5: KeyNumType = 116;
pub const KeyNumType_KN_F6: KeyNumType = 117;
pub const KeyNumType_KN_F7: KeyNumType = 118;
pub const KeyNumType_KN_F8: KeyNumType = 119;
pub const KeyNumType_KN_F9: KeyNumType = 120;
pub const KeyNumType_KN_G: KeyNumType = 71;
pub const KeyNumType_KN_GRAVE: KeyNumType = 192;
pub const KeyNumType_KN_H: KeyNumType = 72;
pub const KeyNumType_KN_HOME: KeyNumType = 36;
pub const KeyNumType_KN_I: KeyNumType = 73;
pub const KeyNumType_KN_INSERT: KeyNumType = 45;
pub const KeyNumType_KN_J: KeyNumType = 74;
pub const KeyNumType_KN_K: KeyNumType = 75;
pub const KeyNumType_KN_KEYPAD_ASTERISK: KeyNumType = 106;
pub const KeyNumType_KN_KEYPAD_MINUS: KeyNumType = 109;
pub const KeyNumType_KN_KEYPAD_PLUS: KeyNumType = 107;
pub const KeyNumType_KN_KEYPAD_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_KEYPAD_SLASH: KeyNumType = 111;
pub const KeyNumType_KN_L: KeyNumType = 76;
pub const KeyNumType_KN_LALT: KeyNumType = 18;
pub const KeyNumType_KN_LBRACKET: KeyNumType = 219;
pub const KeyNumType_KN_LCTRL: KeyNumType = 17;
pub const KeyNumType_KN_LEFT: KeyNumType = 37;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
pub const KeyNumType_KN_LSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_M: KeyNumType = 77;
pub const KeyNumType_KN_MINUS: KeyNumType = 189;
pub const KeyNumType_KN_N: KeyNumType = 78;
pub const KeyNumType_KN_NUMLOCK: KeyNumType = 144;
pub const KeyNumType_KN_O: KeyNumType = 79;
pub const KeyNumType_KN_P: KeyNumType = 80;
pub const KeyNumType_KN_PAUSE: KeyNumType = 19;
pub const KeyNumType_KN_PERIOD: KeyNumType = 190;
pub const KeyNumType_KN_PGDN: KeyNumType = 34;
pub const KeyNumType_KN_PGUP: KeyNumType = 33;
pub const KeyNumType_KN_PRNTSCRN: KeyNumType = 42;
pub const KeyNumType_KN_Q: KeyNumType = 81;
pub const KeyNumType_KN_R: KeyNumType = 82;
pub const KeyNumType_KN_RALT: KeyNumType = 18;
pub const KeyNumType_KN_RBRACKET: KeyNumType = 221;
pub const KeyNumType_KN_RCTRL: KeyNumType = 17;
pub const KeyNumType_KN_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_RIGHT: KeyNumType = 39;
pub const KeyNumType_KN_RMOUSE: KeyNumType = 2;
pub const KeyNumType_KN_RSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_S: KeyNumType = 83;
pub const KeyNumType_KN_SCROLLLOCK: KeyNumType = 145;
pub const KeyNumType_KN_SEMICOLON: KeyNumType = 186;
pub const KeyNumType_KN_SLASH: KeyNumType = 191;
pub const KeyNumType_KN_SPACE: KeyNumType = 32;
pub const KeyNumType_KN_SQUOTE: KeyNumType = 222;
pub const KeyNumType_KN_T: KeyNumType = 84;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_U: KeyNumType = 85;
pub const KeyNumType_KN_UP: KeyNumType = 38;
pub const KeyNumType_KN_UPLEFT: KeyNumType = 36;
pub const KeyNumType_KN_UPRIGHT: KeyNumType = 33;
pub const KeyNumType_KN_V: KeyNumType = 86;
pub const KeyNumType_KN_W: KeyNumType = 87;
pub const KeyNumType_KN_X: KeyNumType = 88;
pub const KeyNumType_KN_Y: KeyNumType = 89;
pub const KeyNumType_KN_Z: KeyNumType = 90;
pub const KeyNumType_KN_SHIFT_BIT: KeyNumType = 256;
pub const KeyNumType_KN_CTRL_BIT: KeyNumType = 512;
pub const KeyNumType_KN_ALT_BIT: KeyNumType = 1024;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
impl fixed {}
impl fixed {}
impl RGBClass {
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
            let mut __v: HSVClass = <HSVClass>::zero_init();
            HSVClass::construct_1(&raw mut __v, (hue as u8), (saturation as u8), (value as u8));
            __v
        });
    }
}
impl HSVClass {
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
            let mut __v: RGBClass = <RGBClass>::zero_init();
            RGBClass::construct_1(&raw mut __v, (red as u8), (green as u8), (blue as u8));
            __v
        });
    }
}
impl PaletteClass {
    pub unsafe fn operator_eq(this: *const Self, palette: *const PaletteClass) -> i32 {
        return ((({
            let sa = core::slice::from_raw_parts(
                ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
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
}
impl CopyAssignableUnsafe for PaletteClass {
    unsafe fn copy_assign(this: *mut Self, palette: *const PaletteClass) -> *mut PaletteClass {
        if (((this).cast_const()) == (palette)) {
            return &mut (*this);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_37_COLOR_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        let _rgb: *const RGBClass = &(*palette).Palette[(index) as usize];
                        assign_unsafe!((*this).Palette[(index) as usize] = *_rgb)
                    });
                }
                index.prefix_inc();
            }
        }
        return &mut (*this);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *const Self, mut _a0: i32, mut _a1: Option<unsafe fn()>) {
        (unsafe { CNC_Record_SetPalette_41() });
    }
}
pub static mut OriginalPalette_42: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut InGamePalette_43: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CCPalette_44: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Sub_Saturate_46(__return: *mut fixed, value: *mut fixed, mut amount: i32) {
    let mut under: fixed = {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_1(&raw mut __v, amount);
        __v
    };
    if ((unsafe { fixed::to_u32(&raw const (*value)) })
        < (unsafe { fixed::to_u32(&raw const under) }))
    {
        __return.write(
            ({
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            }),
        );
        return;
    }
    __return.write(
        ({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_2(
                &raw mut __v,
                (unsafe { fixed::to_u32(&raw const (*value)) })
                    .wrapping_sub((unsafe { fixed::to_u32(&raw const under) })),
            );
            __v
        }),
    );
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
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn Still_Playing(this: *mut Self) -> i32 {
        return (unsafe { CNC_Theme_Still_Playing_47() });
    }
}
pub static mut Theme_48: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    Name: *const libc::c_char,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (unsafe { CCFileClass::Set_Name(this, name) });
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write(std::ptr::null());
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct INIClass {}
impl DefaultConstructibleUnsafe for INIClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = <INIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Fixed_Raw_50(value: *mut fixed) -> u32 {
    let mut raw_: u32 = 0_u32;
    {
        let mut __tmp_25 = { ((&mut raw_ as *mut u32) as *mut ::libc::c_void) };
        let mut __tmp_26 = { ((value) as *const ::libc::c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_26, __tmp_25, ::std::mem::size_of::<u32>())
        }
        __tmp_25
    };
    return (raw_);
}
pub unsafe fn Fixed_From_Raw_51(__return: *mut fixed, mut raw_: u32) {
    object_unsafe!(value, fixed);
    {
        let mut __tmp_27 = { ((&mut value as *mut fixed) as *mut ::libc::c_void) };
        let mut __tmp_28 = { ((&mut raw_ as *mut u32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_28, __tmp_27, ::std::mem::size_of::<u32>())
        }
        __tmp_27
    };
    ConstructFromUnsafe::construct_from(__return, &(value));
    return;
}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return (unsafe { CNC_File_Is_Available_52() });
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return (unsafe { CNC_File_Read_53(buffer, size) });
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return (unsafe { CNC_File_Write_54(buffer, size) });
    }
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (unsafe { CNC_File_Close_55() });
    }
}
impl CCFileClass {
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const libc::c_char) {
        (*this).Name = name;
        (unsafe { CNC_File_Set_Name_56(name) });
    }
}
impl INIClass {
    pub unsafe fn Load(this: *mut Self, _a0: *mut CCFileClass) -> i32 {
        return (unsafe { CNC_INI_Load_57() });
    }
}
impl INIClass {
    pub unsafe fn Save(this: *mut Self, _a0: *mut CCFileClass) -> i32 {
        return (unsafe { CNC_INI_Save_58() });
    }
}
impl INIClass {
    pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut def: i32,
    ) -> i32 {
        return (unsafe { CNC_INI_Get_Int_59(section, entry, def) });
    }
}
impl INIClass {
    pub unsafe fn Get_Fixed(
        this: *mut Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        def: *mut fixed,
    ) {
        __return.write(
            ({
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    Fixed_From_Raw_51(
                        &raw mut __v,
                        (unsafe {
                            CNC_INI_Get_Fixed_Bits_60(
                                section,
                                entry,
                                (unsafe {
                                    let mut _value: fixed = <fixed>::zero_init();
                                    ConstructFromUnsafe::construct_from(&raw mut _value, def);
                                    Fixed_Raw_50(&mut _value)
                                }),
                            )
                        }),
                    )
                });
                __v
            }),
        );
        return;
    }
}
impl INIClass {
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut def: i32,
    ) -> i32 {
        return (unsafe { CNC_INI_Get_Bool_61(section, entry, def) });
    }
}
impl INIClass {
    pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: i32,
    ) {
        (unsafe { CNC_INI_Put_Int_62(section, entry, value) });
    }
}
impl INIClass {
    pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        value: *mut fixed,
    ) {
        (unsafe {
            CNC_INI_Put_Fixed_63(
                section,
                entry,
                (unsafe {
                    let mut _value: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _value, value);
                    Fixed_Raw_50(&mut _value)
                }),
            )
        });
    }
}
impl INIClass {
    pub unsafe fn Put_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: i32,
    ) {
        (unsafe { CNC_INI_Put_Bool_64(section, entry, value) });
    }
}
pub type anon_65 = u32;
pub const anon_65_MAX_SCROLL_SETTING: anon_65 = 7;
pub const anon_65_MAX_SPEED_SETTING: anon_65 = 7;
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct OptionsClass {
    pub GameSpeed: u32,
    pub ScrollRate: i32,
    pub Volume: fixed,
    pub ScoreVolume: fixed,
    pub MultiScoreVolume: fixed,
    pub Brightness: fixed,
    pub Tint: fixed,
    pub Saturation: fixed,
    pub Contrast: fixed,
    pub AutoScroll: u32,
    pub IsScoreRepeat: u32,
    pub IsScoreShuffle: u32,
    pub IsPaletteScroll: u32,
    pub KeyForceMove1: KeyNumType,
    pub KeyForceMove2: KeyNumType,
    pub KeyForceAttack1: KeyNumType,
    pub KeyForceAttack2: KeyNumType,
    pub KeySelect1: KeyNumType,
    pub KeySelect2: KeyNumType,
    pub KeyScatter: KeyNumType,
    pub KeyStop: KeyNumType,
    pub KeyGuard: KeyNumType,
    pub KeyNext: KeyNumType,
    pub KeyPrevious: KeyNumType,
    pub KeyFormation: KeyNumType,
    pub KeyHome1: KeyNumType,
    pub KeyHome2: KeyNumType,
    pub KeyBase: KeyNumType,
    pub KeyResign: KeyNumType,
    pub KeyAlliance: KeyNumType,
    pub KeyBookmark1: KeyNumType,
    pub KeyBookmark2: KeyNumType,
    pub KeyBookmark3: KeyNumType,
    pub KeyBookmark4: KeyNumType,
    pub KeySelectView: KeyNumType,
    pub KeyRepair: KeyNumType,
    pub KeyRepairOn: KeyNumType,
    pub KeyRepairOff: KeyNumType,
    pub KeySell: KeyNumType,
    pub KeySellOn: KeyNumType,
    pub KeySellOff: KeyNumType,
    pub KeyMap: KeyNumType,
    pub KeySidebarUp: KeyNumType,
    pub KeySidebarDown: KeyNumType,
    pub KeyOption1: KeyNumType,
    pub KeyOption2: KeyNumType,
    pub KeyScrollLeft: KeyNumType,
    pub KeyScrollRight: KeyNumType,
    pub KeyScrollUp: KeyNumType,
    pub KeyScrollDown: KeyNumType,
    pub KeyQueueMove1: KeyNumType,
    pub KeyQueueMove2: KeyNumType,
    pub KeyTeam1: KeyNumType,
    pub KeyTeam2: KeyNumType,
    pub KeyTeam3: KeyNumType,
    pub KeyTeam4: KeyNumType,
    pub KeyTeam5: KeyNumType,
    pub KeyTeam6: KeyNumType,
    pub KeyTeam7: KeyNumType,
    pub KeyTeam8: KeyNumType,
    pub KeyTeam9: KeyNumType,
    pub KeyTeam10: KeyNumType,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(3_u32);
        (&raw mut (*this).ScrollRate).write(3);
        fixed::construct_6(&raw mut (*this).Volume, c".8".as_ptr());
        fixed::construct_6(&raw mut (*this).ScoreVolume, c".6".as_ptr());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).MultiScoreVolume);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Brightness,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Tint,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Saturation,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Contrast,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        (&raw mut (*this).AutoScroll).write((true as u32));
        (&raw mut (*this).IsScoreRepeat).write((false as u32));
        (&raw mut (*this).IsScoreShuffle).write((false as u32));
        (&raw mut (*this).IsPaletteScroll).write((true as u32));
        (&raw mut (*this).KeyForceMove1).write(KeyNumType_KN_LALT);
        (&raw mut (*this).KeyForceMove2).write(KeyNumType_KN_RALT);
        (&raw mut (*this).KeyForceAttack1).write(KeyNumType_KN_LCTRL);
        (&raw mut (*this).KeyForceAttack2).write(KeyNumType_KN_RCTRL);
        (&raw mut (*this).KeySelect1).write(KeyNumType_KN_LSHIFT);
        (&raw mut (*this).KeySelect2).write(KeyNumType_KN_RSHIFT);
        (&raw mut (*this).KeyScatter).write(KeyNumType_KN_X);
        (&raw mut (*this).KeyStop).write(KeyNumType_KN_S);
        (&raw mut (*this).KeyGuard).write(KeyNumType_KN_G);
        (&raw mut (*this).KeyNext).write(KeyNumType_KN_N);
        (&raw mut (*this).KeyPrevious).write(KeyNumType_KN_B);
        (&raw mut (*this).KeyFormation).write(KeyNumType_KN_F);
        (&raw mut (*this).KeyHome1).write(KeyNumType_KN_HOME);
        (&raw mut (*this).KeyHome2).write(KeyNumType_KN_E_HOME);
        (&raw mut (*this).KeyBase).write(KeyNumType_KN_H);
        (&raw mut (*this).KeyResign).write(KeyNumType_KN_R);
        (&raw mut (*this).KeyAlliance).write(KeyNumType_KN_A);
        (&raw mut (*this).KeyBookmark1).write(KeyNumType_KN_F9);
        (&raw mut (*this).KeyBookmark2).write(KeyNumType_KN_F10);
        (&raw mut (*this).KeyBookmark3).write(KeyNumType_KN_F11);
        (&raw mut (*this).KeyBookmark4).write(KeyNumType_KN_F12);
        (&raw mut (*this).KeySelectView).write(KeyNumType_KN_E);
        (&raw mut (*this).KeyRepair).write(KeyNumType_KN_T);
        (&raw mut (*this).KeyRepairOn).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyRepairOff).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeySell).write(KeyNumType_KN_Y);
        (&raw mut (*this).KeySellOn).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeySellOff).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyMap).write(KeyNumType_KN_U);
        (&raw mut (*this).KeySidebarUp).write(KeyNumType_KN_UP);
        (&raw mut (*this).KeySidebarDown).write(KeyNumType_KN_DOWN);
        (&raw mut (*this).KeyOption1).write(KeyNumType_KN_ESC);
        (&raw mut (*this).KeyOption2).write(KeyNumType_KN_SPACE);
        (&raw mut (*this).KeyScrollLeft).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyScrollRight).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyScrollUp).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyScrollDown).write(KeyNumType_KN_NONE);
        (&raw mut (*this).KeyQueueMove1).write(KeyNumType_KN_Q);
        (&raw mut (*this).KeyQueueMove2).write(KeyNumType_KN_Q);
        (&raw mut (*this).KeyTeam1).write(KeyNumType_KN_1);
        (&raw mut (*this).KeyTeam2).write(KeyNumType_KN_2);
        (&raw mut (*this).KeyTeam3).write(KeyNumType_KN_3);
        (&raw mut (*this).KeyTeam4).write(KeyNumType_KN_4);
        (&raw mut (*this).KeyTeam5).write(KeyNumType_KN_5);
        (&raw mut (*this).KeyTeam6).write(KeyNumType_KN_6);
        (&raw mut (*this).KeyTeam7).write(KeyNumType_KN_7);
        (&raw mut (*this).KeyTeam8).write(KeyNumType_KN_8);
        (&raw mut (*this).KeyTeam9).write(KeyNumType_KN_9);
        (&raw mut (*this).KeyTeam10).write(KeyNumType_KN_0);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut HotkeyName_66: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"DOSHotkeys".as_ptr() });
impl OptionsClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe {
            Set_Score_Vol_67(
                (unsafe { fixed::operator_mul_16(&raw const (*this).ScoreVolume, 256) }),
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Process(this: *mut Self) {}
}
impl OptionsClass {
    pub unsafe fn Set_Shuffle(this: *mut Self, mut on: i32) {
        (*this).IsScoreShuffle = (on as u32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Repeat(this: *mut Self, mut on: i32) {
        (*this).IsScoreRepeat = (on as u32);
    }
}
impl OptionsClass {
    pub unsafe fn Set_Score_Volume(this: *mut Self, volume: *mut fixed, mut feedback: bool) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _value: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _value, volume);
                Sub_Saturate_46(&raw mut _arg0, &mut _value, 1)
            });
            assign_unsafe!((*this).ScoreVolume = _arg0)
        });
        (unsafe {
            Set_Score_Vol_67(
                (unsafe { fixed::operator_mul_16(&raw const (*this).ScoreVolume, 256) }),
            )
        });
        if (feedback)
            && (!((unsafe {
                ThemeClass::Still_Playing(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_48)),
                )
            }) != 0))
        {
            (unsafe {
                Sound_Effect_68(
                    62,
                    ((unsafe { fixed::to_u32(&raw const (*this).ScoreVolume) }) as i32),
                )
            });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Set_Sound_Volume(this: *mut Self, volume: *mut fixed, mut feedback: bool) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _value: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _value, volume);
                Sub_Saturate_46(&raw mut _arg0, &mut _value, 1)
            });
            assign_unsafe!((*this).Volume = _arg0)
        });
        if feedback {
            (unsafe { Sound_Effect_69(62) });
        }
    }
}
impl OptionsClass {
    pub unsafe fn Set_Brightness(this: *mut Self, brightness: *mut fixed) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
                        &raw mut _rvalue,
                        brightness,
                    )
                });
                fixed::operator_add_19(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
                    &raw mut _arg0,
                    &mut _rvalue,
                )
            });
            assign_unsafe!((*this).Brightness = _arg0)
        });
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_42)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                &mut _brightness,
                &mut _color,
                &mut _tint,
                &mut _contrast,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                0,
                None,
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Get_Brightness(this: *const Self, __return: *mut fixed) {
        __return.write({
            let mut __tmp_29: fixed = <fixed>::zero_init();
            ({
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div_17(
                        &(*{
                            (unsafe {
                                fixed::operator_sub_21(
                                    &raw const (*this).Brightness,
                                    &raw mut __tmp_29,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
                                )
                            });
                            &mut __tmp_29
                        }),
                        &raw mut __v,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
                    )
                });
                __v
            })
        });
        return;
    }
}
impl OptionsClass {
    pub unsafe fn Set_Saturation(this: *mut Self, color: *mut fixed) {
        assign_unsafe!((*this).Saturation = (*color));
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_42)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                &mut _brightness,
                &mut _color,
                &mut _tint,
                &mut _contrast,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                0,
                None,
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Get_Saturation(this: *const Self, __return: *mut fixed) {
        ConstructFromUnsafe::construct_from(__return, &((*this).Saturation));
        return;
    }
}
impl OptionsClass {
    pub unsafe fn Set_Contrast(this: *mut Self, contrast: *mut fixed) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_mul_15(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
                        &raw mut _rvalue,
                        contrast,
                    )
                });
                fixed::operator_add_19(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
                    &raw mut _arg0,
                    &mut _rvalue,
                )
            });
            assign_unsafe!((*this).Contrast = _arg0)
        });
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_42)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                &mut _brightness,
                &mut _color,
                &mut _tint,
                &mut _contrast,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                0,
                None,
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Get_Contrast(this: *const Self, __return: *mut fixed) {
        __return.write({
            let mut __tmp_30: fixed = <fixed>::zero_init();
            ({
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div_17(
                        &(*{
                            (unsafe {
                                fixed::operator_sub_21(
                                    &raw const (*this).Contrast,
                                    &raw mut __tmp_30,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
                                )
                            });
                            &mut __tmp_30
                        }),
                        &raw mut __v,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
                    )
                });
                __v
            })
        });
        return;
    }
}
impl OptionsClass {
    pub unsafe fn Set_Tint(this: *mut Self, tint: *mut fixed) {
        assign_unsafe!((*this).Tint = (*tint));
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_42)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                &mut _brightness,
                &mut _color,
                &mut _tint,
                &mut _contrast,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                0,
                None,
            )
        });
    }
}
impl OptionsClass {
    pub unsafe fn Get_Tint(this: *const Self, __return: *mut fixed) {
        ConstructFromUnsafe::construct_from(__return, &((*this).Tint));
        return;
    }
}
impl OptionsClass {
    pub unsafe fn Adjust_Palette(
        this: *const Self,
        oldpal: *const PaletteClass,
        newpal: *mut PaletteClass,
        brightness: *mut fixed,
        color: *mut fixed,
        tint: *mut fixed,
        contrast: *mut fixed,
    ) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_37_COLOR_COUNT as i32)) {
                'for_body: {
                    if ((index) == (16)) {
                        (unsafe {
                            let _rgb: *const RGBClass = &(*(unsafe {
                                PaletteClass::operator_index_4(&raw const (*oldpal), (index as u32))
                            }));
                            assign_unsafe!(
                                (*(unsafe {
                                    PaletteClass::operator_index_3(
                                        &raw mut (*newpal),
                                        (index as u32),
                                    )
                                })) = *_rgb
                            )
                        });
                    } else {
                        let mut hsv: HSVClass = (unsafe {
                            RGBClass::to_HSVClass(
                                &raw const (*(unsafe {
                                    PaletteClass::operator_index_4(
                                        &raw const (*oldpal),
                                        (index as u32),
                                    )
                                })),
                            )
                        });
                        let mut temp: i32 = 0_i32;
                        temp = (((unsafe { HSVClass::Value_Component(&raw const hsv) })
                            * (unsafe { fixed::operator_mul_16(&raw const (*brightness), 256) }))
                            / (128));
                        temp = (if ((temp) < (0)) {
                            (0)
                        } else {
                            (if ((temp) > (255)) { (255) } else { (temp) })
                        });
                        let mut v: i32 = temp;
                        temp = (((((v) - (128))
                            * (unsafe { fixed::operator_mul_16(&raw const (*contrast), 256) }))
                            / (128))
                            + (128));
                        temp = (if ((temp) < (0)) {
                            (0)
                        } else {
                            (if ((temp) > (255)) { (255) } else { (temp) })
                        });
                        v = temp;
                        temp = (((unsafe { HSVClass::Saturation_Component(&raw const hsv) })
                            * (unsafe { fixed::operator_mul_16(&raw const (*color), 256) }))
                            / (128));
                        temp = (if ((temp) < (0)) {
                            (0)
                        } else {
                            (if ((temp) > (255)) { (255) } else { (temp) })
                        });
                        let mut s: i32 = temp;
                        temp = (((unsafe { HSVClass::Hue_Component(&raw const hsv) })
                            * (unsafe { fixed::operator_mul_16(&raw const (*tint), 256) }))
                            / (128));
                        temp = (if ((temp) < (0)) {
                            (0)
                        } else {
                            (if ((temp) > (255)) { (255) } else { (temp) })
                        });
                        let mut h: i32 = temp;
                        {
                            let mut __tmp_31: HSVClass = <HSVClass>::zero_init();
                            (unsafe {
                                let mut _rgb: RGBClass = (unsafe {
                                    HSVClass::to_RGBClass(
                                        &(*{
                                            HSVClass::construct_1(
                                                &raw mut __tmp_31,
                                                (h as u8),
                                                (s as u8),
                                                (v as u8),
                                            );
                                            &mut __tmp_31
                                        }),
                                    )
                                });
                                assign_unsafe!(
                                    (*(unsafe {
                                        PaletteClass::operator_index_3(
                                            &raw mut (*newpal),
                                            (index as u32),
                                        )
                                    })) = _rgb
                                )
                            })
                        };
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl OptionsClass {
    pub unsafe fn Load_Settings(this: *mut Self) {
        object_unsafe!(file, CCFileClass::construct_1(c"REDALERT.INI".as_ptr()));
        object_unsafe!(ini, INIClass);
        (unsafe { INIClass::Load(&raw mut ini, &mut file) });
        (*this).GameSpeed = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                c"GameSpeed".as_ptr(),
                ((*this).GameSpeed as i32),
            )
        }) as u32);
        (*this).ScrollRate = (unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                c"ScrollRate".as_ptr(),
                (*this).ScrollRate,
            )
        });
        (unsafe {
            let mut _brightness: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).Brightness);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"Brightness".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Brightness(this, &mut _brightness)
        });
        (unsafe {
            let mut _volume: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).Volume);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"Volume".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Sound_Volume(this, &mut _volume, false)
        });
        (unsafe {
            let mut _volume: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).ScoreVolume);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"ScoreVolume".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Score_Volume(this, &mut _volume, false)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _def: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).MultiScoreVolume);
                INIClass::Get_Fixed(
                    &raw mut ini,
                    &raw mut _arg0,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                    c"MultiplayerScoreVolume".as_ptr(),
                    &mut _def,
                )
            });
            assign_unsafe!((*this).MultiScoreVolume = _arg0)
        });
        (unsafe {
            let mut _contrast: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).Contrast);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"Contrast".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Contrast(this, &mut _contrast)
        });
        (unsafe {
            let mut _color: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).Saturation);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"Color".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Saturation(this, &mut _color)
        });
        (unsafe {
            let mut _tint: fixed = {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _def: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _def, &(*this).Tint);
                    INIClass::Get_Fixed(
                        &raw mut ini,
                        &raw mut __v,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                        c"Tint".as_ptr(),
                        &mut _def,
                    )
                });
                __v
            };
            OptionsClass::Set_Tint(this, &mut _tint)
        });
        (*this).AutoScroll = ((unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                c"AutoScroll".as_ptr(),
                ((*this).AutoScroll as i32),
            )
        }) as u32);
        (unsafe {
            let _on: i32 = (unsafe {
                INIClass::Get_Bool(
                    &raw mut ini,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                    c"IsScoreRepeat".as_ptr(),
                    ((*this).IsScoreRepeat as i32),
                )
            });
            OptionsClass::Set_Repeat(this, _on)
        });
        (unsafe {
            let _on: i32 = (unsafe {
                INIClass::Get_Bool(
                    &raw mut ini,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                    c"IsScoreShuffle".as_ptr(),
                    ((*this).IsScoreShuffle as i32),
                )
            });
            OptionsClass::Set_Shuffle(this, _on)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SlowPalette_45)) = (unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                c"SlowPalette".as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SlowPalette_45)),
            )
        });
        (*this).IsPaletteScroll = ((unsafe {
            INIClass::Get_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_70)),
                c"PaletteScroll".as_ptr(),
                ((*this).IsPaletteScroll as i32),
            )
        }) as u32);
        (*this).KeyForceMove1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceMove1".as_ptr(),
                ((*this).KeyForceMove1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyForceMove2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceMove2".as_ptr(),
                ((*this).KeyForceMove2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyForceAttack1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceAttack1".as_ptr(),
                ((*this).KeyForceAttack1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyForceAttack2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceAttack2".as_ptr(),
                ((*this).KeyForceAttack2 as i32),
            )
        }) as KeyNumType);
        (*this).KeySelect1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelect1".as_ptr(),
                ((*this).KeySelect1 as i32),
            )
        }) as KeyNumType);
        (*this).KeySelect2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelect2".as_ptr(),
                ((*this).KeySelect2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyScatter = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScatter".as_ptr(),
                ((*this).KeyScatter as i32),
            )
        }) as KeyNumType);
        (*this).KeyStop = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyStop".as_ptr(),
                ((*this).KeyStop as i32),
            )
        }) as KeyNumType);
        (*this).KeyGuard = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyGuard".as_ptr(),
                ((*this).KeyGuard as i32),
            )
        }) as KeyNumType);
        (*this).KeyNext = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyNext".as_ptr(),
                ((*this).KeyNext as i32),
            )
        }) as KeyNumType);
        (*this).KeyPrevious = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyPrevious".as_ptr(),
                ((*this).KeyPrevious as i32),
            )
        }) as KeyNumType);
        (*this).KeyFormation = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyFormation".as_ptr(),
                ((*this).KeyFormation as i32),
            )
        }) as KeyNumType);
        (*this).KeyHome1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyHome1".as_ptr(),
                ((*this).KeyHome1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyHome2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyHome2".as_ptr(),
                ((*this).KeyHome2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyBase = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBase".as_ptr(),
                ((*this).KeyBase as i32),
            )
        }) as KeyNumType);
        (*this).KeyResign = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyResign".as_ptr(),
                ((*this).KeyResign as i32),
            )
        }) as KeyNumType);
        (*this).KeyAlliance = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyAlliance".as_ptr(),
                ((*this).KeyAlliance as i32),
            )
        }) as KeyNumType);
        (*this).KeyBookmark1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark1".as_ptr(),
                ((*this).KeyBookmark1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyBookmark2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark2".as_ptr(),
                ((*this).KeyBookmark2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyBookmark3 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark3".as_ptr(),
                ((*this).KeyBookmark3 as i32),
            )
        }) as KeyNumType);
        (*this).KeyBookmark4 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark4".as_ptr(),
                ((*this).KeyBookmark4 as i32),
            )
        }) as KeyNumType);
        (*this).KeySelectView = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelectView".as_ptr(),
                ((*this).KeySelectView as i32),
            )
        }) as KeyNumType);
        (*this).KeyRepair = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairToggle".as_ptr(),
                ((*this).KeyRepair as i32),
            )
        }) as KeyNumType);
        (*this).KeyRepairOn = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairOn".as_ptr(),
                ((*this).KeyRepairOn as i32),
            )
        }) as KeyNumType);
        (*this).KeyRepairOff = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairOff".as_ptr(),
                ((*this).KeyRepairOff as i32),
            )
        }) as KeyNumType);
        (*this).KeySell = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellToggle".as_ptr(),
                ((*this).KeySell as i32),
            )
        }) as KeyNumType);
        (*this).KeySellOn = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellOn".as_ptr(),
                ((*this).KeySellOn as i32),
            )
        }) as KeyNumType);
        (*this).KeySellOff = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellOff".as_ptr(),
                ((*this).KeySellOff as i32),
            )
        }) as KeyNumType);
        (*this).KeyMap = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyMapToggle".as_ptr(),
                ((*this).KeyMap as i32),
            )
        }) as KeyNumType);
        (*this).KeySidebarUp = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySidebarUp".as_ptr(),
                ((*this).KeySidebarUp as i32),
            )
        }) as KeyNumType);
        (*this).KeySidebarDown = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySidebarDown".as_ptr(),
                ((*this).KeySidebarDown as i32),
            )
        }) as KeyNumType);
        (*this).KeyOption1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyOption1".as_ptr(),
                ((*this).KeyOption1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyOption2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyOption2".as_ptr(),
                ((*this).KeyOption2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyScrollLeft = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollLeft".as_ptr(),
                ((*this).KeyScrollLeft as i32),
            )
        }) as KeyNumType);
        (*this).KeyScrollRight = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollRight".as_ptr(),
                ((*this).KeyScrollRight as i32),
            )
        }) as KeyNumType);
        (*this).KeyScrollUp = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollUp".as_ptr(),
                ((*this).KeyScrollUp as i32),
            )
        }) as KeyNumType);
        (*this).KeyScrollDown = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollDown".as_ptr(),
                ((*this).KeyScrollDown as i32),
            )
        }) as KeyNumType);
        (*this).KeyQueueMove1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyQueueMove1".as_ptr(),
                ((*this).KeyQueueMove1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyQueueMove2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyQueueMove2".as_ptr(),
                ((*this).KeyQueueMove2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam1 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam1".as_ptr(),
                ((*this).KeyTeam1 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam2 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam2".as_ptr(),
                ((*this).KeyTeam2 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam3 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam3".as_ptr(),
                ((*this).KeyTeam3 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam4 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam4".as_ptr(),
                ((*this).KeyTeam4 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam5 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam5".as_ptr(),
                ((*this).KeyTeam5 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam6 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam6".as_ptr(),
                ((*this).KeyTeam6 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam7 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam7".as_ptr(),
                ((*this).KeyTeam7 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam8 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam8".as_ptr(),
                ((*this).KeyTeam8 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam9 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam9".as_ptr(),
                ((*this).KeyTeam9 as i32),
            )
        }) as KeyNumType);
        (*this).KeyTeam10 = ((unsafe {
            INIClass::Get_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam10".as_ptr(),
                ((*this).KeyTeam10 as i32),
            )
        }) as KeyNumType);
    }
}
static mut OPTIONS_70: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Options".as_ptr() });
impl OptionsClass {
    pub unsafe fn Save_Settings(this: *mut Self) {
        object_unsafe!(file, CCFileClass::construct_1(c"REDALERT.INI".as_ptr()));
        object_unsafe!(ini, INIClass);
        if ((unsafe { CCFileClass::Is_Available(&raw mut file) }) != 0) {
            (unsafe { INIClass::Load(&raw mut ini, &mut file) });
        };
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"GameSpeed".as_ptr(),
                ((*this).GameSpeed as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"ScrollRate".as_ptr(),
                (*this).ScrollRate,
            )
        });
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).Brightness);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"Brightness".as_ptr(),
                &mut _value,
            )
        });
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).Volume);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"Volume".as_ptr(),
                &mut _value,
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_49)).Type as i32)
            == (GameType_GAME_NORMAL as i32))
        {
            (unsafe {
                let mut _value: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).ScoreVolume);
                INIClass::Put_Fixed(
                    &raw mut ini,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                    c"ScoreVolume".as_ptr(),
                    &mut _value,
                )
            });
        }
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).MultiScoreVolume);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"MultiplayerScoreVolume".as_ptr(),
                &mut _value,
            )
        });
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).Contrast);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"Contrast".as_ptr(),
                &mut _value,
            )
        });
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).Saturation);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"Color".as_ptr(),
                &mut _value,
            )
        });
        (unsafe {
            let mut _value: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _value, &(*this).Tint);
            INIClass::Put_Fixed(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"Tint".as_ptr(),
                &mut _value,
            )
        });
        (unsafe {
            INIClass::Put_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"AutoScroll".as_ptr(),
                ((*this).AutoScroll as i32),
            )
        });
        (unsafe {
            INIClass::Put_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"IsScoreRepeat".as_ptr(),
                ((*this).IsScoreRepeat as i32),
            )
        });
        (unsafe {
            INIClass::Put_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"IsScoreShuffle".as_ptr(),
                ((*this).IsScoreShuffle as i32),
            )
        });
        (unsafe {
            INIClass::Put_Bool(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OPTIONS_71)),
                c"PaletteScroll".as_ptr(),
                ((*this).IsPaletteScroll as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceMove1".as_ptr(),
                ((*this).KeyForceMove1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceMove2".as_ptr(),
                ((*this).KeyForceMove2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceAttack1".as_ptr(),
                ((*this).KeyForceAttack1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyForceAttack2".as_ptr(),
                ((*this).KeyForceAttack2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelect1".as_ptr(),
                ((*this).KeySelect1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelect2".as_ptr(),
                ((*this).KeySelect2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScatter".as_ptr(),
                ((*this).KeyScatter as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyStop".as_ptr(),
                ((*this).KeyStop as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyGuard".as_ptr(),
                ((*this).KeyGuard as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyNext".as_ptr(),
                ((*this).KeyNext as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyPrevious".as_ptr(),
                ((*this).KeyPrevious as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyFormation".as_ptr(),
                ((*this).KeyFormation as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyHome1".as_ptr(),
                ((*this).KeyHome1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyHome2".as_ptr(),
                ((*this).KeyHome2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBase".as_ptr(),
                ((*this).KeyBase as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyResign".as_ptr(),
                ((*this).KeyResign as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyAlliance".as_ptr(),
                ((*this).KeyAlliance as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark1".as_ptr(),
                ((*this).KeyBookmark1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark2".as_ptr(),
                ((*this).KeyBookmark2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark3".as_ptr(),
                ((*this).KeyBookmark3 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyBookmark4".as_ptr(),
                ((*this).KeyBookmark4 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySelectView".as_ptr(),
                ((*this).KeySelectView as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairToggle".as_ptr(),
                ((*this).KeyRepair as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairOn".as_ptr(),
                ((*this).KeyRepairOn as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyRepairOff".as_ptr(),
                ((*this).KeyRepairOff as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellToggle".as_ptr(),
                ((*this).KeySell as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellOn".as_ptr(),
                ((*this).KeySellOn as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySellOff".as_ptr(),
                ((*this).KeySellOff as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyMapToggle".as_ptr(),
                ((*this).KeyMap as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySidebarUp".as_ptr(),
                ((*this).KeySidebarUp as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeySidebarDown".as_ptr(),
                ((*this).KeySidebarDown as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyOption1".as_ptr(),
                ((*this).KeyOption1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyOption2".as_ptr(),
                ((*this).KeyOption2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollLeft".as_ptr(),
                ((*this).KeyScrollLeft as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollRight".as_ptr(),
                ((*this).KeyScrollRight as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollUp".as_ptr(),
                ((*this).KeyScrollUp as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyScrollDown".as_ptr(),
                ((*this).KeyScrollDown as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyQueueMove1".as_ptr(),
                ((*this).KeyQueueMove1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyQueueMove2".as_ptr(),
                ((*this).KeyQueueMove2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam1".as_ptr(),
                ((*this).KeyTeam1 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam2".as_ptr(),
                ((*this).KeyTeam2 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam3".as_ptr(),
                ((*this).KeyTeam3 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam4".as_ptr(),
                ((*this).KeyTeam4 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam5".as_ptr(),
                ((*this).KeyTeam5 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam6".as_ptr(),
                ((*this).KeyTeam6 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam7".as_ptr(),
                ((*this).KeyTeam7 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam8".as_ptr(),
                ((*this).KeyTeam8 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam9".as_ptr(),
                ((*this).KeyTeam9 as i32),
            )
        });
        (unsafe {
            INIClass::Put_Int(
                &raw mut ini,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HotkeyName_66)),
                c"KeyTeam10".as_ptr(),
                ((*this).KeyTeam10 as i32),
            )
        });
        (unsafe { INIClass::Save(&raw mut ini, &mut file) });
    }
}
static mut OPTIONS_71: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Options".as_ptr() });
impl OptionsClass {
    pub unsafe fn Set(this: *mut Self) {
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            OptionsClass::Set_Brightness(this, &mut _brightness)
        });
        (unsafe {
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Set_Contrast(this, &mut _contrast)
        });
        (unsafe {
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            OptionsClass::Set_Saturation(this, &mut _color)
        });
        (unsafe {
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            OptionsClass::Set_Tint(this, &mut _tint)
        });
        (unsafe {
            let mut _volume: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _volume, &(*this).Volume);
            OptionsClass::Set_Sound_Volume(this, &mut _volume, false)
        });
        (unsafe {
            let mut _volume: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _volume, &(*this).ScoreVolume);
            OptionsClass::Set_Score_Volume(this, &mut _volume, false)
        });
        (unsafe {
            let _on: i32 = ((*this).IsScoreRepeat as i32);
            OptionsClass::Set_Repeat(this, _on)
        });
        (unsafe {
            let _on: i32 = ((*this).IsScoreShuffle as i32);
            OptionsClass::Set_Shuffle(this, _on)
        });
    }
}
impl OptionsClass {
    pub unsafe fn Normalize_Delay(this: *const Self, mut delay: i32) -> i32 {
        if (delay != 0) {
            if ((delay) < (5)) {
                delay = (*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_72))
                    [((delay) - (1)) as usize][((*this).GameSpeed) as usize];
            } else {
                delay = (((((delay) * (8)) as u32)
                    .wrapping_div((((*this).GameSpeed).wrapping_add(1_u32))))
                    as i32);
            }
        }
        return (delay);
    }
}
static mut _adjust_72: std::cell::LazyCell<[[i32; 8]; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]
});
impl OptionsClass {
    pub unsafe fn Fixup_Palette(this: *const Self) {
        (unsafe {
            let mut _brightness: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _brightness, &(*this).Brightness);
            let mut _color: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _color, &(*this).Saturation);
            let mut _tint: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _tint, &(*this).Tint);
            let mut _contrast: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _contrast, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                this,
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_42)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43)),
                &mut _brightness,
                &mut _color,
                &mut _tint,
                &mut _contrast,
            )
        });
        assign_unsafe!(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_44)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_43))
        );
    }
}
impl OptionsClass {
    pub unsafe fn Normalize_Volume(this: *const Self, mut volume: i32) -> i32 {
        return (unsafe {
            let _lvalue: i32 = volume;
            operator_mul_1(_lvalue, &(*this).Volume)
        });
    }
}
impl DefaultConstructibleUnsafe for WWKeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("WWKeyboardClass::default_constructor is never defined")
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
impl WeaklyEqualityComparableWithUnsafe for PaletteClass {
    unsafe fn not_equal(this: *const Self, palette: *const Self) -> bool {
        ((PaletteClass::operator_ne(this, palette)) != 0)
    }
    unsafe fn equal(this: *const Self, palette: *const Self) -> bool {
        ((PaletteClass::operator_eq(this, palette)) != 0)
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
    std::cell::LazyCell::force(&*&raw const OriginalPalette_42);
    std::cell::LazyCell::force(&*&raw const InGamePalette_43);
    std::cell::LazyCell::force(&*&raw const CCPalette_44);
    std::cell::LazyCell::force(&*&raw const Theme_48);
    std::cell::LazyCell::force(&*&raw const HotkeyName_66);
}
