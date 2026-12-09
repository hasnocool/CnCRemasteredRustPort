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
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type CrateType = u8;
pub const CrateType_CRATE_MONEY: CrateType = 0;
pub const CrateType_CRATE_UNIT: CrateType = 1;
pub const CrateType_CRATE_PARA_BOMB: CrateType = 2;
pub const CrateType_CRATE_HEAL_BASE: CrateType = 3;
pub const CrateType_CRATE_CLOAK: CrateType = 4;
pub const CrateType_CRATE_EXPLOSION: CrateType = 5;
pub const CrateType_CRATE_NAPALM: CrateType = 6;
pub const CrateType_CRATE_SQUAD: CrateType = 7;
pub const CrateType_CRATE_DARKNESS: CrateType = 8;
pub const CrateType_CRATE_REVEAL: CrateType = 9;
pub const CrateType_CRATE_SONAR: CrateType = 10;
pub const CrateType_CRATE_ARMOR: CrateType = 11;
pub const CrateType_CRATE_SPEED: CrateType = 12;
pub const CrateType_CRATE_FIREPOWER: CrateType = 13;
pub const CrateType_CRATE_ICBM: CrateType = 14;
pub const CrateType_CRATE_TIMEQUAKE: CrateType = 15;
pub const CrateType_CRATE_INVULN: CrateType = 16;
pub const CrateType_CRATE_VORTEX: CrateType = 17;
pub const CrateType_CRATE_COUNT: CrateType = 18;
pub const CrateType_CRATE_FIRST: CrateType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_COUNT: MPHType = 1;
pub const MPHType_MPH_FIRST: MPHType = 0;
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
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
pub unsafe fn operator_inc_36(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_37(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return old;
}
pub unsafe fn operator_post_inc_38(n: *mut CrateType, mut _a1: i32) -> CrateType {
    let mut old: CrateType = (*n);
    (*n) = ((((*n) as i32) + (1)) as CrateType);
    return old;
}
pub unsafe fn operator_post_inc_39(n: *mut LandType, mut _a1: i32) -> LandType {
    let mut old: LandType = (*n);
    (*n) = ((((*n) as i32) + (1)) as LandType);
    return old;
}
pub unsafe fn operator_post_inc_40(n: *mut ThemeType, mut _a1: i32) -> ThemeType {
    let mut old: ThemeType = (*n);
    (*n) = ((((*n) as i32) + (1)) as ThemeType);
    return old;
}
pub unsafe fn operator_post_inc_41(n: *mut MissionType, mut _a1: i32) -> MissionType {
    let mut old: MissionType = (*n);
    (*n) = ((((*n) as i32) + (1)) as MissionType);
    return old;
}
pub unsafe fn operator_post_inc_42(n: *mut UnitType, mut _a1: i32) -> UnitType {
    let mut old: UnitType = (*n);
    (*n) = ((((*n) as i32) + (1)) as UnitType);
    return old;
}
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub const AnimType_ANIM_COUNT: AnimType = 7;
pub const AnimType_ANIM_FIRST: AnimType = 0;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct GroundType {
    pub Cost: [fixed; 5],
    pub Build: bool,
}
impl DefaultConstructibleUnsafe for GroundType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cost).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: fixed = <fixed>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Build).write(false);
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
pub struct CCINIClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct WarheadTypeClass {}
impl WarheadTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .WarheadTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for WarheadTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for WarheadTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadTypeClass = <WarheadTypeClass>::zero_init();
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
pub struct WeaponTypeClass {}
impl WeaponTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .WeaponTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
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
pub struct BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .BulletTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .UnitTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .InfantryTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .VesselTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .AircraftTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .BuildingTypeClassNews
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct Warheads_Heap {}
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
pub struct Weapons_Heap {}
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
pub struct BulletTypes_Heap {}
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
pub struct UnitTypes_Heap {}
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
pub struct InfantryTypes_Heap {}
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
pub struct VesselTypes_Heap {}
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
pub struct AircraftTypes_Heap {}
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
pub struct BuildingTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct MissionControlClass {
    pub Mission: MissionType,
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
pub struct ChronalVortexClass {}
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
pub struct SpecialClass {
    pub UseMCVDeploy: bool,
    pub IsMCVDeploy: bool,
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct DifficultyClass {
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
    pub RepairDelay: fixed,
    pub BuildDelay: fixed,
    pub IsBuildSlowdown: u32,
    pub IsWallDestroyer: u32,
    pub IsContentScan: u32,
}
impl DefaultConstructibleUnsafe for DifficultyClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).FirepowerBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).GroundspeedBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).AirspeedBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ArmorBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ROFBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).CostBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BuildSpeedBias);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RepairDelay);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BuildDelay);
        (&raw mut (*this).IsBuildSlowdown).write(0_u32);
        (&raw mut (*this).IsWallDestroyer).write(0_u32);
        (&raw mut (*this).IsContentScan).write(0_u32);
    }
}
pub type RulesClass_eHealthBarDisplayMode = u32;
pub const RulesClass_eHealthBarDisplayMode_HB_DAMAGED: RulesClass_eHealthBarDisplayMode = 0;
pub const RulesClass_eHealthBarDisplayMode_HB_ALWAYS: RulesClass_eHealthBarDisplayMode = 1;
pub const RulesClass_eHealthBarDisplayMode_HB_SELECTED: RulesClass_eHealthBarDisplayMode = 2;
pub type RulesClass_eResourceBarDisplayMode = u32;
pub const RulesClass_eResourceBarDisplayMode_RB_SELECTED: RulesClass_eResourceBarDisplayMode = 0;
pub const RulesClass_eResourceBarDisplayMode_RB_ALWAYS: RulesClass_eResourceBarDisplayMode = 1;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct RulesClass {
    pub TurboBoost: fixed,
    pub AttackInterval: fixed,
    pub AttackDelay: fixed,
    pub PowerEmergencyFraction: fixed,
    pub BadgerBombCount: i32,
    pub AirstripRatio: fixed,
    pub AirstripLimit: i32,
    pub HelipadRatio: fixed,
    pub HelipadLimit: i32,
    pub TeslaRatio: fixed,
    pub TeslaLimit: i32,
    pub AARatio: fixed,
    pub AALimit: i32,
    pub DefenseRatio: fixed,
    pub DefenseLimit: i32,
    pub WarRatio: fixed,
    pub WarLimit: i32,
    pub BarracksRatio: fixed,
    pub BarracksLimit: i32,
    pub RefineryLimit: i32,
    pub RefineryRatio: fixed,
    pub BaseSizeAdd: i32,
    pub PowerSurplus: i32,
    pub InfantryReserve: i32,
    pub InfantryBaseMult: i32,
    pub ChronoDuration: fixed,
    pub WaterCrateChance: fixed,
    pub SoloCrateMoney: i32,
    pub GPSTechLevel: i32,
    pub UnitCrateType: UnitType,
    pub PatrolTime: fixed,
    pub TeamDelay: fixed,
    pub CloakDelay: fixed,
    pub GameSpeedBias: fixed,
    pub NervousBias: fixed,
    pub VortexRange: u16,
    pub VortexSpeed: MPHType,
    pub VortexDamage: i32,
    pub VortexChance: fixed,
    pub ExplosionSpread: fixed,
    pub SupressRadius: u16,
    pub ParaInfantryTechLevel: i32,
    pub SpyPlaneTechLevel: i32,
    pub ParaBombTechLevel: i32,
    pub MaxIQ: i32,
    pub IQSuperWeapons: i32,
    pub IQProduction: i32,
    pub IQGuardArea: i32,
    pub IQRepairSell: i32,
    pub IQCrush: i32,
    pub IQScatter: i32,
    pub IQContentScan: i32,
    pub IQAircraft: i32,
    pub IQHarvester: i32,
    pub IQSellBack: i32,
    pub SilverCrate: CrateType,
    pub WoodCrate: CrateType,
    pub WaterCrate: CrateType,
    pub CrateMinimum: i32,
    pub CrateMaximum: i32,
    pub LZScanRadius: u16,
    pub MPDefaultMoney: i32,
    pub MPMaxMoney: i32,
    pub IsMPShadowGrow: u32,
    pub IsMPBasesOn: u32,
    pub IsMPTiberiumGrow: u32,
    pub IsMPCrates: u32,
    pub IsMPAIPlayers: u32,
    pub IsMPCaptureTheFlag: u32,
    pub DropZoneRadius: u16,
    pub MessageDelay: fixed,
    pub SavourDelay: fixed,
    pub AVMineDamage: i32,
    pub APMineDamage: i32,
    pub MaxPlayers: i32,
    pub BaseDefenseDelay: fixed,
    pub SuspendPriority: i32,
    pub SuspendDelay: fixed,
    pub SurvivorFraction: fixed,
    pub ReloadRate: fixed,
    pub AutocreateTime: fixed,
    pub BuildupTime: fixed,
    pub OreDumpRate: i32,
    pub AtomDamage: i32,
    pub Diff: [DifficultyClass; 3],
    pub IsComputerParanoid: bool,
    pub IsCurleyShuffle: bool,
    pub IsFlashLowPower: bool,
    pub IsCompEasyBonus: bool,
    pub IsFineDifficulty: bool,
    pub IsExplosiveHarvester: u32,
    pub IsMCVDeploy: u32,
    pub IsAllyReveal: u32,
    pub IsSeparate: u32,
    pub IsTreeTarget: u32,
    pub IsMineAware: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsNamed: u32,
    pub IsAutoCrush: u32,
    pub IsSmartDefense: u32,
    pub IsScatter: u32,
    pub IsChronoKill: u32,
    pub ProneDamageBias: fixed,
    pub QuakeDamagePercent: fixed,
    pub QuakeChance: fixed,
    pub GrowthRate: fixed,
    pub ShroudRate: fixed,
    pub CrateTime: fixed,
    pub TimerWarning: fixed,
    pub SonarTime: fixed,
    pub ChronoTime: fixed,
    pub ParaBombTime: fixed,
    pub ParaInfantryTime: fixed,
    pub ParaSaboteurTime: fixed,
    pub SpyTime: fixed,
    pub IronCurtainTime: fixed,
    pub GPSTime: fixed,
    pub NukeTime: fixed,
    pub SpeakDelay: fixed,
    pub DamageDelay: fixed,
    pub Gravity: i32,
    pub GapShroudRadius: i32,
    pub GapRegenInterval: fixed,
    pub RadarJamRadius: u16,
    pub Incoming: MPHType,
    pub MinDamage: i32,
    pub MaxDamage: i32,
    pub RepairStep: i32,
    pub RepairPercent: fixed,
    pub URepairStep: i32,
    pub URepairPercent: fixed,
    pub RepairRate: fixed,
    pub ConditionGreen: fixed,
    pub ConditionYellow: fixed,
    pub ConditionRed: fixed,
    pub RandomAnimateTime: fixed,
    pub BailCount: i32,
    pub GoldValue: i32,
    pub GemValue: i32,
    pub AircraftMax: i32,
    pub AnimMax: i32,
    pub BuildingMax: i32,
    pub BulletMax: i32,
    pub FactoryMax: i32,
    pub InfantryMax: i32,
    pub OverlayMax: i32,
    pub SmudgeMax: i32,
    pub TeamMax: i32,
    pub TeamTypeMax: i32,
    pub TemplateMax: i32,
    pub TerrainMax: i32,
    pub TriggerMax: i32,
    pub UnitMax: i32,
    pub VesselMax: i32,
    pub ProjectileMax: i32,
    pub WeaponMax: i32,
    pub WarheadMax: i32,
    pub TrigTypeMax: i32,
    pub CloseEnoughDistance: u16,
    pub StrayDistance: u16,
    pub CrushDistance: u16,
    pub CrateRadius: u16,
    pub HomingScatter: u16,
    pub BallisticScatter: u16,
    pub RefundPercent: fixed,
    pub IronCurtainDuration: fixed,
    pub BridgeStrength: i32,
    pub BuildSpeedBias: fixed,
    pub C4Delay: fixed,
    pub RepairThreshhold: i32,
    pub PathDelay: fixed,
    pub MovieTime: fixed,
    pub ChronoTechLevel: i32,
    pub TiberiumShortScan: u16,
    pub TiberiumLongScan: u16,
    pub HealthBarDisplayMode: RulesClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: RulesClass_eResourceBarDisplayMode,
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
pub struct StubINIEntry {
    pub Section: [libc::c_char; 64],
    pub Entry: [libc::c_char; 64],
    pub Value: [libc::c_char; 128],
}
impl Default for StubINIEntry {
    fn default() -> Self {
        unsafe {
            StubINIEntry {
                Section: [(0 as libc::c_char); 64],
                Entry: [(0 as libc::c_char); 64],
                Value: [(0 as libc::c_char); 128],
            }
        }
    }
}
pub static mut StubINI_62: std::cell::LazyCell<[StubINIEntry; 512]> =
    std::cell::LazyCell::new(|| unsafe { [<StubINIEntry>::default(); 512] });
pub static mut StubINICount_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Stub_INI_Clear_64() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_63)) = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[StubINIEntry; 512]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
}
pub unsafe fn Stub_INI_Set_65(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut value: *const libc::c_char,
) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_63)) >= (512)) {
        return;
    }
    let e: *mut StubINIEntry = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_63)).postfix_inc())
            as usize];
    (unsafe {
        libc::snprintf(
            (*e).Section.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(section).is_null() {
                section
            } else {
                c"".as_ptr()
            }),
        )
    });
    (unsafe {
        libc::snprintf(
            (*e).Entry.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(entry).is_null() {
                entry
            } else {
                c"".as_ptr()
            }),
        )
    });
    (unsafe {
        libc::snprintf(
            (*e).Value.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(value).is_null() {
                value
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn Stub_INI_Find_66(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
) -> *mut StubINIEntry {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINICount_63))) {
            'for_body: {
                if ((libc::strcasecmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62))[(i) as usize]
                        .Section
                        .as_mut_ptr())
                    .cast_const(),
                    if !(section).is_null() {
                        section
                    } else {
                        c"".as_ptr()
                    },
                )) != (0))
                {
                    break 'for_body;
                }
                if ((entry).is_null())
                    || ((libc::strcasecmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62))
                            [(i) as usize]
                            .Entry
                            .as_mut_ptr())
                        .cast_const(),
                        entry,
                    )) == (0))
                {
                    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubINI_62))
                        [(i) as usize] as *mut StubINIEntry);
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null_mut();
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
pub struct RulesStubRecord {
    pub WarheadTypeClassNews: i32,
    pub WeaponTypeClassNews: i32,
    pub BulletTypeClassNews: i32,
    pub UnitTypeClassNews: i32,
    pub InfantryTypeClassNews: i32,
    pub VesselTypeClassNews: i32,
    pub AircraftTypeClassNews: i32,
    pub BuildingTypeClassNews: i32,
    pub WarheadTypeClassReadINI: i32,
    pub WeaponTypeClassReadINI: i32,
    pub BulletTypeClassReadINI: i32,
    pub UnitTypeClassReadINI: i32,
    pub InfantryTypeClassReadINI: i32,
    pub VesselTypeClassReadINI: i32,
    pub AircraftTypeClassReadINI: i32,
    pub BuildingTypeClassReadINI: i32,
    pub HouseReadINI: i32,
    pub MissionReadINI: i32,
    pub ThemeSets: i32,
    pub ThemeScenario: [i32; 31],
    pub ThemeOwners: [i32; 31],
    pub VortexRange: i32,
    pub VortexSpeed: i32,
    pub VortexDamage: i32,
    pub GroundSets: i32,
    pub AnimFromNameCalls: i32,
    pub OwnerFromNameCalls: i32,
    pub StrTrimCalls: i32,
}
pub static mut StubRecord_43: std::cell::LazyCell<RulesStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <RulesStubRecord>::default() });
impl CCINIClass {
    pub unsafe fn Is_Present_1(this: *const Self, mut section: *const libc::c_char) -> bool {
        return !((unsafe { Stub_INI_Find_66(section, std::ptr::null()) }).is_null());
    }
}
impl CCINIClass {
    pub unsafe fn Is_Present_2(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        return !((unsafe { Stub_INI_Find_66(section, entry) }).is_null());
    }
}
impl CCINIClass {
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            (unsafe { atoi_32(((*e).Value.as_mut_ptr()).cast_const()) })
        } else {
            defvalue
        };
    }
}
impl CCINIClass {
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        let mut c: libc::c_char = (*e).Value[(0) as usize];
        if ((((c as i32) == (('y' as libc::c_char) as i32))
            || ((c as i32) == (('Y' as libc::c_char) as i32)))
            || ((c as i32) == (('t' as libc::c_char) as i32)))
            || ((c as i32) == (('T' as libc::c_char) as i32))
        {
            return true;
        }
        if ((((c as i32) == (('n' as libc::c_char) as i32))
            || ((c as i32) == (('N' as libc::c_char) as i32)))
            || ((c as i32) == (('f' as libc::c_char) as i32)))
            || ((c as i32) == (('F' as libc::c_char) as i32))
        {
            return false;
        }
        return ((unsafe { atoi_32(((*e).Value.as_mut_ptr()).cast_const()) }) != (0));
    }
}
impl CCINIClass {
    pub unsafe fn Get_Fixed_5(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        defvalue: *mut fixed,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut __v, defvalue);
                __v
            }
        });
        return;
    }
}
impl CCINIClass {
    pub unsafe fn Get_Fixed_6(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, defvalue);
                __v
            }
        });
        return;
    }
}
impl CCINIClass {
    pub unsafe fn Get_Fixed_7(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_4(&raw mut __v, defvalue);
                __v
            }
        });
        return;
    }
}
impl CCINIClass {
    pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: u16,
    ) -> u16 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            ((unsafe { atoi_32(((*e).Value.as_mut_ptr()).cast_const()) }) as u16)
        } else {
            defvalue
        };
    }
}
impl CCINIClass {
    pub unsafe fn Get_MPHType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: MPHType,
    ) -> MPHType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            ((unsafe { atoi_32(((*e).Value.as_mut_ptr()).cast_const()) }) as MPHType)
        } else {
            defvalue
        };
    }
}
impl CCINIClass {
    pub unsafe fn Get_UnitType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: UnitType,
    ) -> UnitType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (((::std::mem::size_of::<[*const libc::c_char; 14]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
                    as i32))
            {
                'for_body: {
                    if ((libc::strcasecmp(
                        ((*e).Value.as_mut_ptr()).cast_const(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut names_67))[(i) as usize],
                    )) == (0))
                    {
                        return ((i) as UnitType);
                    }
                }
                i.postfix_inc();
            }
        }
        if ((libc::strcasecmp(
            ((*e).Value.as_mut_ptr()).cast_const(),
            c"UNIT_NONE".as_ptr(),
        )) == (0))
        {
            return UnitType_UNIT_NONE;
        }
        return defvalue;
    }
}
static mut names_67: std::cell::LazyCell<[*const libc::c_char; 14]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"UNIT_HTANK".as_ptr(),
            c"UNIT_MTANK".as_ptr(),
            c"UNIT_MTANK2".as_ptr(),
            c"UNIT_LTANK".as_ptr(),
            c"UNIT_APC".as_ptr(),
            c"UNIT_MINELAYER".as_ptr(),
            c"UNIT_JEEP".as_ptr(),
            c"UNIT_HARVESTER".as_ptr(),
            c"UNIT_ARTY".as_ptr(),
            c"UNIT_MRJ".as_ptr(),
            c"UNIT_MGG".as_ptr(),
            c"UNIT_MCV".as_ptr(),
            c"UNIT_V2_LAUNCHER".as_ptr(),
            c"UNIT_TRUCK".as_ptr(),
        ]
    });
impl CCINIClass {
    pub unsafe fn Get_CrateType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: CrateType,
    ) -> CrateType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (((::std::mem::size_of::<[*const libc::c_char; 18]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
                    as i32))
            {
                'for_body: {
                    if ((libc::strcasecmp(
                        ((*e).Value.as_mut_ptr()).cast_const(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut names_68))[(i) as usize],
                    )) == (0))
                    {
                        return ((i) as CrateType);
                    }
                }
                i.postfix_inc();
            }
        }
        return defvalue;
    }
}
static mut names_68: std::cell::LazyCell<[*const libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"CRATE_MONEY".as_ptr(),
            c"CRATE_UNIT".as_ptr(),
            c"CRATE_PARA_BOMB".as_ptr(),
            c"CRATE_HEAL_BASE".as_ptr(),
            c"CRATE_CLOAK".as_ptr(),
            c"CRATE_EXPLOSION".as_ptr(),
            c"CRATE_NAPALM".as_ptr(),
            c"CRATE_SQUAD".as_ptr(),
            c"CRATE_DARKNESS".as_ptr(),
            c"CRATE_REVEAL".as_ptr(),
            c"CRATE_SONAR".as_ptr(),
            c"CRATE_ARMOR".as_ptr(),
            c"CRATE_SPEED".as_ptr(),
            c"CRATE_FIREPOWER".as_ptr(),
            c"CRATE_ICBM".as_ptr(),
            c"CRATE_TIMEQUAKE".as_ptr(),
            c"CRATE_INVULN".as_ptr(),
            c"CRATE_VORTEX".as_ptr(),
        ]
    });
impl CCINIClass {
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> i32 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        let mut value: *const libc::c_char = if !(e).is_null() {
            ((*e).Value.as_mut_ptr()).cast_const()
        } else {
            (if !(defvalue).is_null() {
                defvalue
            } else {
                c"".as_ptr()
            })
        };
        if (!((buffer).is_null())) && ((size) > (0)) {
            (unsafe {
                libc::snprintf(
                    buffer as *mut libc::c_char,
                    (size as usize) as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (value),
                )
            });
        }
        return ((!((e).is_null())) as i32);
    }
}
impl WarheadTypeClass {}
impl WarheadTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .WarheadTypeClassReadINI
            .postfix_inc();
    }
}
impl WeaponTypeClass {}
impl WeaponTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .WeaponTypeClassReadINI
            .postfix_inc();
    }
}
impl BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .BulletTypeClassReadINI
            .postfix_inc();
    }
}
impl UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .UnitTypeClassReadINI
            .postfix_inc();
    }
}
impl InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .InfantryTypeClassReadINI
            .postfix_inc();
    }
}
impl VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .VesselTypeClassReadINI
            .postfix_inc();
    }
}
impl AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .AircraftTypeClassReadINI
            .postfix_inc();
    }
}
impl BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .BuildingTypeClassReadINI
            .postfix_inc();
    }
}
impl Warheads_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .WarheadTypeClassNews;
    }
}
impl Warheads_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WarheadTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_69))
            as *mut WarheadTypeClass);
    }
}
static mut dummy_69: std::cell::LazyCell<WarheadTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: WarheadTypeClass = <WarheadTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl Warheads_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut Warheads_44: std::cell::LazyCell<Warheads_Heap> =
    std::cell::LazyCell::new(|| unsafe { <Warheads_Heap>::default() });
impl Weapons_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).WeaponTypeClassNews;
    }
}
impl Weapons_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WeaponTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_70))
            as *mut WeaponTypeClass);
    }
}
static mut dummy_70: std::cell::LazyCell<WeaponTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl Weapons_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut Weapons_45: std::cell::LazyCell<Weapons_Heap> =
    std::cell::LazyCell::new(|| unsafe { <Weapons_Heap>::default() });
impl BulletTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).BulletTypeClassNews;
    }
}
impl BulletTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_71))
            as *mut BulletTypeClass);
    }
}
static mut dummy_71: std::cell::LazyCell<BulletTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl BulletTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut BulletTypes_46: std::cell::LazyCell<BulletTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <BulletTypes_Heap>::default() });
impl UnitTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).UnitTypeClassNews;
    }
}
impl UnitTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_72))
            as *mut UnitTypeClass);
    }
}
static mut dummy_72: std::cell::LazyCell<UnitTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl UnitTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut UnitTypes_47: std::cell::LazyCell<UnitTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <UnitTypes_Heap>::default() });
impl InfantryTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .InfantryTypeClassNews;
    }
}
impl InfantryTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_73))
            as *mut InfantryTypeClass);
    }
}
static mut dummy_73: std::cell::LazyCell<InfantryTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl InfantryTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut InfantryTypes_48: std::cell::LazyCell<InfantryTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <InfantryTypes_Heap>::default() });
impl VesselTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).VesselTypeClassNews;
    }
}
impl VesselTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut VesselTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_74))
            as *mut VesselTypeClass);
    }
}
static mut dummy_74: std::cell::LazyCell<VesselTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl VesselTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut VesselTypes_49: std::cell::LazyCell<VesselTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <VesselTypes_Heap>::default() });
impl AircraftTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .AircraftTypeClassNews;
    }
}
impl AircraftTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_75))
            as *mut AircraftTypeClass);
    }
}
static mut dummy_75: std::cell::LazyCell<AircraftTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl AircraftTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut AircraftTypes_50: std::cell::LazyCell<AircraftTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <AircraftTypes_Heap>::default() });
impl BuildingTypes_Heap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .BuildingTypeClassNews;
    }
}
impl BuildingTypes_Heap {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_76))
            as *mut BuildingTypeClass);
    }
}
static mut dummy_76: std::cell::LazyCell<BuildingTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl BuildingTypes_Heap {
    pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}
pub static mut BuildingTypes_51: std::cell::LazyCell<BuildingTypes_Heap> =
    std::cell::LazyCell::new(|| unsafe { <BuildingTypes_Heap>::default() });
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_77));
    }
}
static mut dummy_77: std::cell::LazyCell<HouseTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl HouseTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .HouseReadINI
            .postfix_inc();
    }
}
impl MissionControlClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .MissionReadINI
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Base_Name(this: *const Self, mut theme: ThemeType) -> *const libc::c_char {
        let mut index: i32 = (theme as i32);
        if ((index) < (0)) || ((index) >= (ThemeType_THEME_COUNT as i32)) {
            return c"".as_ptr();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut names_78))[(index) as usize];
    }
}
static mut names_78: std::cell::LazyCell<[*const libc::c_char; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"BIGF".as_ptr(),
            c"CRUS".as_ptr(),
            c"FAC1".as_ptr(),
            c"FAC2".as_ptr(),
            c"HELL".as_ptr(),
            c"RUN1".as_ptr(),
            c"SMSH".as_ptr(),
            c"TREN".as_ptr(),
            c"WORK".as_ptr(),
            c"AWAIT".as_ptr(),
            c"DENSE_R".as_ptr(),
            c"FOGGER1A".as_ptr(),
            c"MUD1A".as_ptr(),
            c"RADIO2".as_ptr(),
            c"ROLLOUT".as_ptr(),
            c"SNAKE".as_ptr(),
            c"TERMINAT".as_ptr(),
            c"TWIN".as_ptr(),
            c"VECTOR1A".as_ptr(),
            c"MAP".as_ptr(),
            c"SCORE".as_ptr(),
            c"INTRO".as_ptr(),
            c"CREDITS".as_ptr(),
            c"2ND_HAND".as_ptr(),
            c"ARAZOID".as_ptr(),
            c"BACKSTAB".as_ptr(),
            c"CHAOS2".as_ptr(),
            c"SHUT_IT".as_ptr(),
            c"TWINMIX1".as_ptr(),
            c"UNDER3".as_ptr(),
            c"VR2".as_ptr(),
        ]
    });
impl ThemeClass {
    pub unsafe fn Set_Theme_Data(
        this: *mut Self,
        mut theme: ThemeType,
        mut scenario: i32,
        mut owners: i32,
    ) {
        let mut index: i32 = (theme as i32);
        if ((index) < (0)) || ((index) >= (ThemeType_THEME_COUNT as i32)) {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
            .ThemeSets
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).ThemeScenario
            [(index) as usize] = scenario;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).ThemeOwners
            [(index) as usize] = owners;
    }
}
impl ChronalVortexClass {
    pub unsafe fn Set_Range(this: *mut Self, mut range: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).VortexRange = range;
    }
}
impl ChronalVortexClass {
    pub unsafe fn Set_Speed(this: *mut Self, mut speed: MPHType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).VortexSpeed =
            (speed as i32);
    }
}
impl ChronalVortexClass {
    pub unsafe fn Set_Damage(this: *mut Self, mut damage: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43)).VortexDamage = damage;
    }
}
pub static mut Ground_53: std::cell::LazyCell<[GroundType; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 9, _>(|_| {
            let mut __v: GroundType = <GroundType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut MissionControl_54: std::cell::LazyCell<[MissionControlClass; 23]> =
    std::cell::LazyCell::new(|| unsafe { [<MissionControlClass>::default(); 23] });
pub static mut Theme_55: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut ChronalVortex_56: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { <ChronalVortexClass>::default() });
pub static mut Special_57: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { <SpecialClass>::default() });
pub static mut Rule_52: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CrateData_58: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 18] });
pub static mut CrateNames_59: std::cell::LazyCell<[*const libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Money".as_ptr(),
            c"Unit".as_ptr(),
            c"ParaBomb".as_ptr(),
            c"HealBase".as_ptr(),
            c"Cloak".as_ptr(),
            c"Explosion".as_ptr(),
            c"Napalm".as_ptr(),
            c"Squad".as_ptr(),
            c"Darkness".as_ptr(),
            c"Reveal".as_ptr(),
            c"Sonar".as_ptr(),
            c"Armor".as_ptr(),
            c"Speed".as_ptr(),
            c"Firepower".as_ptr(),
            c"ICBM".as_ptr(),
            c"TimeQuake".as_ptr(),
            c"Invuln".as_ptr(),
            c"Vortex".as_ptr(),
        ]
    });
pub static mut CrateShares_60: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 18] });
pub static mut CrateAnims_61: std::cell::LazyCell<[AnimType; 18]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 18] });
pub unsafe fn Anim_From_Name_79(mut name: *const libc::c_char) -> AnimType {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
        .AnimFromNameCalls
        .postfix_inc();
    if (name).is_null() {
        return AnimType_ANIM_NONE;
    }
    if ((libc::strcasecmp(name, c"FBALL1".as_ptr())) == (0)) {
        return AnimType_ANIM_FBALL1;
    }
    if ((libc::strcasecmp(name, c"FBALL_FADE".as_ptr())) == (0)) {
        return AnimType_ANIM_FBALL_FADE;
    }
    if ((libc::strcasecmp(name, c"FRAG1".as_ptr())) == (0)) {
        return AnimType_ANIM_FRAG1;
    }
    if ((libc::strcasecmp(name, c"VEH_HIT1".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT1;
    }
    if ((libc::strcasecmp(name, c"VEH_HIT2".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT2;
    }
    if ((libc::strcasecmp(name, c"VEH_HIT3".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT3;
    }
    if ((libc::strcasecmp(name, c"ART_EXP1".as_ptr())) == (0)) {
        return AnimType_ANIM_ART_EXP1;
    }
    return AnimType_ANIM_NONE;
}
pub unsafe fn Owner_From_Name_80(mut text: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
        .OwnerFromNameCalls
        .postfix_inc();
    if (text).is_null() {
        return 0;
    }
    if ((libc::strcasecmp(text, c"Allies".as_ptr())) == (0)) {
        return (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
            | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
            | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
            | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
            | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
            | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
            | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32);
    }
    if ((libc::strcasecmp(text, c"Soviet".as_ptr())) == (0)) {
        return (((((1_i64) << (HousesType_HOUSE_USSR as i32))
            | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
            | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32);
    }
    if ((libc::strcasecmp(text, c"Others".as_ptr())) == (0)) {
        return ((((((((((((1_i64) << (HousesType_HOUSE_NEUTRAL as i32))
            | ((1_i64) << (HousesType_HOUSE_JP as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI1 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI2 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI3 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI4 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI5 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI6 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI7 as i32)))
            | ((1_i64) << (HousesType_HOUSE_MULTI8 as i32))) as i32);
    }
    return 0;
}
pub unsafe fn strtrim_81(mut buffer: *mut libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_43))
        .StrTrimCalls
        .postfix_inc();
    if (buffer).is_null() {
        return;
    }
    let mut start: *mut libc::c_char = buffer;
    'loop_: while (((*start) as i32) != (0))
        && ((((*start) as i32) == ((' ' as libc::c_char) as i32))
            || (((*start) as i32) == (('\t' as libc::c_char) as i32)))
    {
        start.postfix_inc();
    }
    let mut end: *mut libc::c_char = start.offset((libc::strlen((start).cast_const())) as isize);
    'loop_: while ((end) > (start))
        && ((((*end.offset((-1_i32) as isize)) as i32) == ((' ' as libc::c_char) as i32))
            || (((*end.offset((-1_i32) as isize)) as i32) == (('\t' as libc::c_char) as i32)))
    {
        end.postfix_dec();
    }
    {
        let mut __tmp_0 = { (buffer as *mut ::libc::c_void) };
        let mut __tmp_1 = { (start as *const ::libc::c_void) };
        let mut __tmp_2 = {
            ((((end as usize - start as usize) / ::std::mem::size_of::<libc::c_char>()) as i64)
                as usize)
        };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
        }
        __tmp_0
    };
    (*buffer.offset(
        (((end as usize - start as usize) / ::std::mem::size_of::<libc::c_char>()) as i64) as isize,
    )) = (0 as libc::c_char);
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        fixed::construct_4(&raw mut (*this).TurboBoost, c"1.5".as_ptr());
        fixed::construct_1(&raw mut (*this).AttackInterval, 3);
        fixed::construct_1(&raw mut (*this).AttackDelay, 5);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).PowerEmergencyFraction,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _3_4_26)),
        );
        (&raw mut (*this).BadgerBombCount).write(1);
        fixed::construct_4(&raw mut (*this).AirstripRatio, c".12".as_ptr());
        (&raw mut (*this).AirstripLimit).write(5);
        fixed::construct_4(&raw mut (*this).HelipadRatio, c".12".as_ptr());
        (&raw mut (*this).HelipadLimit).write(5);
        fixed::construct_4(&raw mut (*this).TeslaRatio, c".16".as_ptr());
        (&raw mut (*this).TeslaLimit).write(10);
        fixed::construct_4(&raw mut (*this).AARatio, c".14".as_ptr());
        (&raw mut (*this).AALimit).write(10);
        fixed::construct_4(&raw mut (*this).DefenseRatio, c".5".as_ptr());
        (&raw mut (*this).DefenseLimit).write(40);
        fixed::construct_4(&raw mut (*this).WarRatio, c".1".as_ptr());
        (&raw mut (*this).WarLimit).write(2);
        fixed::construct_4(&raw mut (*this).BarracksRatio, c".16".as_ptr());
        (&raw mut (*this).BarracksLimit).write(2);
        (&raw mut (*this).RefineryLimit).write(4);
        fixed::construct_4(&raw mut (*this).RefineryRatio, c".16".as_ptr());
        (&raw mut (*this).BaseSizeAdd).write(3);
        (&raw mut (*this).PowerSurplus).write(50);
        (&raw mut (*this).InfantryReserve).write(2000);
        (&raw mut (*this).InfantryBaseMult).write(2);
        fixed::construct_1(&raw mut (*this).ChronoDuration, 3);
        fixed::construct_4(&raw mut (*this).WaterCrateChance, c".2".as_ptr());
        (&raw mut (*this).SoloCrateMoney).write(2000);
        (&raw mut (*this).GPSTechLevel).write(0);
        (&raw mut (*this).UnitCrateType).write(UnitType_UNIT_NONE);
        fixed::construct_4(&raw mut (*this).PatrolTime, c".016".as_ptr());
        fixed::construct_4(&raw mut (*this).TeamDelay, c".6".as_ptr());
        fixed::construct_1(&raw mut (*this).CloakDelay, 0);
        fixed::construct_1(&raw mut (*this).GameSpeedBias, 1);
        fixed::construct_1(&raw mut (*this).NervousBias, 1);
        (&raw mut (*this).VortexRange).write((((10) * (256)) as u16));
        (&raw mut (*this).VortexSpeed).write(((10) as MPHType));
        (&raw mut (*this).VortexDamage).write(200);
        fixed::construct_4(&raw mut (*this).VortexChance, c".2".as_ptr());
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).ExplosionSpread,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        (&raw mut (*this).SupressRadius).write(256_u16);
        (&raw mut (*this).ParaInfantryTechLevel).write(10);
        (&raw mut (*this).SpyPlaneTechLevel).write(10);
        (&raw mut (*this).ParaBombTechLevel).write(10);
        (&raw mut (*this).MaxIQ).write(5);
        (&raw mut (*this).IQSuperWeapons).write(4);
        (&raw mut (*this).IQProduction).write(5);
        (&raw mut (*this).IQGuardArea).write(4);
        (&raw mut (*this).IQRepairSell).write(3);
        (&raw mut (*this).IQCrush).write(2);
        (&raw mut (*this).IQScatter).write(3);
        (&raw mut (*this).IQContentScan).write(4);
        (&raw mut (*this).IQAircraft).write(4);
        (&raw mut (*this).IQHarvester).write(3);
        (&raw mut (*this).IQSellBack).write(2);
        (&raw mut (*this).SilverCrate).write(CrateType_CRATE_HEAL_BASE);
        (&raw mut (*this).WoodCrate).write(CrateType_CRATE_MONEY);
        (&raw mut (*this).WaterCrate).write(CrateType_CRATE_MONEY);
        (&raw mut (*this).CrateMinimum).write(1);
        (&raw mut (*this).CrateMaximum).write(255);
        (&raw mut (*this).LZScanRadius).write((((16) * (256)) as u16));
        (&raw mut (*this).MPDefaultMoney).write(3000);
        (&raw mut (*this).MPMaxMoney).write(10000);
        (&raw mut (*this).IsMPShadowGrow).write((true as u32));
        (&raw mut (*this).IsMPBasesOn).write((true as u32));
        (&raw mut (*this).IsMPTiberiumGrow).write((true as u32));
        (&raw mut (*this).IsMPCrates).write((true as u32));
        (&raw mut (*this).IsMPAIPlayers).write((false as u32));
        (&raw mut (*this).IsMPCaptureTheFlag).write((false as u32));
        (&raw mut (*this).DropZoneRadius).write((((4) * (256)) as u16));
        fixed::construct_4(&raw mut (*this).MessageDelay, c".6".as_ptr());
        fixed::construct_4(&raw mut (*this).SavourDelay, c".03".as_ptr());
        (&raw mut (*this).AVMineDamage).write(1200);
        (&raw mut (*this).APMineDamage).write(1000);
        (&raw mut (*this).MaxPlayers).write(8);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).BaseDefenseDelay,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
        );
        (&raw mut (*this).SuspendPriority).write(20);
        fixed::construct_1(&raw mut (*this).SuspendDelay, 2);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).SurvivorFraction,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        fixed::construct_4(&raw mut (*this).ReloadRate, c".05".as_ptr());
        fixed::construct_1(&raw mut (*this).AutocreateTime, 5);
        fixed::construct_4(&raw mut (*this).BuildupTime, c".05".as_ptr());
        (&raw mut (*this).OreDumpRate).write(2);
        (&raw mut (*this).AtomDamage).write(1000);
        (&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: DifficultyClass = <DifficultyClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).IsComputerParanoid).write(true);
        (&raw mut (*this).IsCurleyShuffle).write(false);
        (&raw mut (*this).IsFlashLowPower).write(true);
        (&raw mut (*this).IsCompEasyBonus).write(true);
        (&raw mut (*this).IsFineDifficulty).write(false);
        (&raw mut (*this).IsExplosiveHarvester).write((false as u32));
        (&raw mut (*this).IsMCVDeploy).write((false as u32));
        (&raw mut (*this).IsAllyReveal).write((true as u32));
        (&raw mut (*this).IsSeparate).write((false as u32));
        (&raw mut (*this).IsTreeTarget).write((false as u32));
        (&raw mut (*this).IsMineAware).write((true as u32));
        (&raw mut (*this).IsTGrowth).write((true as u32));
        (&raw mut (*this).IsTSpread).write((true as u32));
        (&raw mut (*this).IsNamed).write((false as u32));
        (&raw mut (*this).IsAutoCrush).write((false as u32));
        (&raw mut (*this).IsSmartDefense).write((false as u32));
        (&raw mut (*this).IsScatter).write((false as u32));
        (&raw mut (*this).IsChronoKill).write((true as u32));
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).ProneDamageBias,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        fixed::construct_4(&raw mut (*this).QuakeDamagePercent, c".33".as_ptr());
        fixed::construct_4(&raw mut (*this).QuakeChance, c".2".as_ptr());
        fixed::construct_1(&raw mut (*this).GrowthRate, 2);
        fixed::construct_1(&raw mut (*this).ShroudRate, 4);
        fixed::construct_1(&raw mut (*this).CrateTime, 10);
        fixed::construct_1(&raw mut (*this).TimerWarning, 2);
        fixed::construct_1(&raw mut (*this).SonarTime, 14);
        fixed::construct_1(&raw mut (*this).ChronoTime, 3);
        fixed::construct_1(&raw mut (*this).ParaBombTime, 14);
        fixed::construct_1(&raw mut (*this).ParaInfantryTime, 2);
        fixed::construct_1(&raw mut (*this).ParaSaboteurTime, 14);
        fixed::construct_1(&raw mut (*this).SpyTime, 2);
        fixed::construct_1(&raw mut (*this).IronCurtainTime, 14);
        fixed::construct_1(&raw mut (*this).GPSTime, 1);
        fixed::construct_1(&raw mut (*this).NukeTime, 14);
        fixed::construct_1(&raw mut (*this).SpeakDelay, 2);
        fixed::construct_1(&raw mut (*this).DamageDelay, 1);
        (&raw mut (*this).Gravity).write(3);
        (&raw mut (*this).GapShroudRadius).write(10);
        fixed::construct_4(&raw mut (*this).GapRegenInterval, c".1".as_ptr());
        (&raw mut (*this).RadarJamRadius).write((((10) * (256)) as u16));
        (&raw mut (*this).Incoming).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).MinDamage).write(1);
        (&raw mut (*this).MaxDamage).write(1000);
        (&raw mut (*this).RepairStep).write(5);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).RepairPercent,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
        );
        (&raw mut (*this).URepairStep).write(5);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).URepairPercent,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
        );
        fixed::construct_4(&raw mut (*this).RepairRate, c".016".as_ptr());
        fixed::construct_1(&raw mut (*this).ConditionGreen, 1);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).ConditionYellow,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).ConditionRed,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
        );
        fixed::construct_4(&raw mut (*this).RandomAnimateTime, c".083".as_ptr());
        (&raw mut (*this).BailCount).write(28);
        (&raw mut (*this).GoldValue).write(35);
        (&raw mut (*this).GemValue).write(110);
        (&raw mut (*this).AircraftMax).write(100);
        (&raw mut (*this).AnimMax).write(100);
        (&raw mut (*this).BuildingMax).write(500);
        (&raw mut (*this).BulletMax).write(40);
        (&raw mut (*this).FactoryMax).write(20);
        (&raw mut (*this).InfantryMax).write(500);
        (&raw mut (*this).OverlayMax).write(1);
        (&raw mut (*this).SmudgeMax).write(1);
        (&raw mut (*this).TeamMax).write(60);
        (&raw mut (*this).TeamTypeMax).write(60);
        (&raw mut (*this).TemplateMax).write(1);
        (&raw mut (*this).TerrainMax).write(500);
        (&raw mut (*this).TriggerMax).write(60);
        (&raw mut (*this).UnitMax).write(500);
        (&raw mut (*this).VesselMax).write(100);
        (&raw mut (*this).ProjectileMax).write(20);
        (&raw mut (*this).WeaponMax).write(20);
        (&raw mut (*this).WarheadMax).write(20);
        (&raw mut (*this).TrigTypeMax).write(80);
        (&raw mut (*this).CloseEnoughDistance).write(640_u16);
        (&raw mut (*this).StrayDistance).write(512_u16);
        (&raw mut (*this).CrushDistance).write(384_u16);
        (&raw mut (*this).CrateRadius).write(640_u16);
        (&raw mut (*this).HomingScatter).write(512_u16);
        (&raw mut (*this).BallisticScatter).write(256_u16);
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).RefundPercent,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).IronCurtainDuration,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_23)),
        );
        (&raw mut (*this).BridgeStrength).write(1000);
        fixed::construct_1(&raw mut (*this).BuildSpeedBias, 1);
        fixed::construct_4(&raw mut (*this).C4Delay, c".03".as_ptr());
        (&raw mut (*this).RepairThreshhold).write(1000);
        fixed::construct_4(&raw mut (*this).PathDelay, c".016".as_ptr());
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).MovieTime,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_25)),
        );
        (&raw mut (*this).ChronoTechLevel).write(1);
        (&raw mut (*this).TiberiumShortScan).write(1536_u16);
        (&raw mut (*this).TiberiumLongScan).write(8192_u16);
        (&raw mut (*this).HealthBarDisplayMode).write(RulesClass_eHealthBarDisplayMode_HB_SELECTED);
        (&raw mut (*this).ResourceBarDisplayMode)
            .write(RulesClass_eResourceBarDisplayMode_RB_SELECTED);
    }
}
pub unsafe fn _Scale_To_256_82(mut val: i32) -> i32 {
    {
        let mut __tmp_0: fixed = <fixed>::zero_init();
        val = (unsafe {
            fixed::operator_mul_16(
                &(*{
                    fixed::construct_5(&raw mut __tmp_0, 100, 256);
                    &mut __tmp_0
                }),
                val,
            )
        })
    };
    val = (if ((val) < (255)) { (val) } else { (255) });
    return (val);
}
pub unsafe fn Difficulty_Get_83(
    ini: *mut CCINIClass,
    diff: *mut DifficultyClass,
    mut section: *const libc::c_char,
) {
    if (unsafe { CCINIClass::Is_Present_1(&raw const (*ini), section) }) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"FirePower".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).FirepowerBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Groundspeed".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).GroundspeedBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Airspeed".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).AirspeedBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Armor".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).ArmorBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"ROF".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).ROFBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Cost".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).CostBias = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_7(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"RepairDelay".as_ptr(),
                    c".02".as_ptr(),
                )
            });
            assign_unsafe!((*diff).RepairDelay = _arg0)
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_7(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"BuildDelay".as_ptr(),
                    c".03".as_ptr(),
                )
            });
            assign_unsafe!((*diff).BuildDelay = _arg0)
        });
        (*diff).IsBuildSlowdown = ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"BuildSlowdown".as_ptr(), false)
        }) as u32);
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"BuildTime".as_ptr(),
                    1,
                )
            });
            assign_unsafe!((*diff).BuildSpeedBias = _arg0)
        });
        (*diff).IsWallDestroyer = ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"DestroyWalls".as_ptr(), true)
        }) as u32);
        (*diff).IsContentScan = ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"ContentScan".as_ptr(), false)
        }) as u32);
    }
}
impl RulesClass {
    pub unsafe fn Process(this: *mut Self, ini: *mut CCINIClass) -> bool {
        (unsafe { RulesClass::General(this, ini) });
        (unsafe { RulesClass::MPlayer(this, ini) });
        (unsafe { RulesClass::Recharge(this, ini) });
        (unsafe { RulesClass::Heap_Maximums(this, ini) });
        (unsafe { RulesClass::AI(this, ini) });
        (unsafe { RulesClass::Powerups(this, ini) });
        (unsafe { RulesClass::Land_Types(this, ini) });
        (unsafe { RulesClass::Themes(this, ini) });
        (unsafe { RulesClass::IQ(this, ini) });
        (unsafe { RulesClass::Objects(this, ini) });
        (unsafe { RulesClass::Difficulty(this, ini) });
        return (true);
    }
}
impl RulesClass {
    pub unsafe fn General(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).TurboBoost);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"TurboBoost".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).TurboBoost = _arg0)
            });
            (*this).BadgerBombCount = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"BadgerBombCount".as_ptr(),
                    (*this).BadgerBombCount,
                )
            });
            (*this).IsCurleyShuffle = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"CurleyShuffle".as_ptr(),
                    (*this).IsCurleyShuffle,
                )
            });
            (*this).IsFlashLowPower = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"FlashLowPower".as_ptr(),
                    (*this).IsFlashLowPower,
                )
            });
            (*this).IsChronoKill = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"ChronoKillCargo".as_ptr(),
                    ((*this).IsChronoKill != 0),
                )
            }) as u32);
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).ChronoDuration,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ChronoDuration".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ChronoDuration = _arg0)
            });
            (*this).IsFineDifficulty = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"FineDiffControl".as_ptr(),
                    (*this).IsFineDifficulty,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).WaterCrateChance,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"WaterCrateChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).WaterCrateChance = _arg0)
            });
            (*this).SoloCrateMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"SoloCrateMoney".as_ptr(),
                    (*this).SoloCrateMoney,
                )
            });
            (*this).ParaBombTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"ParabombTech".as_ptr(),
                    (*this).ParaBombTechLevel,
                )
            });
            (*this).GPSTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"GPSTechLevel".as_ptr(),
                    (*this).GPSTechLevel,
                )
            });
            (*this).UnitCrateType = (unsafe {
                CCINIClass::Get_UnitType(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"UnitCrateType".as_ptr(),
                    (*this).UnitCrateType,
                )
            });
            {
                let mut __tmp_1: fixed = <fixed>::zero_init();
                (*this).IsExplosiveHarvester = (unsafe {
                    fixed::to_u32(
                        &(*{
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut __tmp_1,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                                    c"OreExplosive".as_ptr(),
                                    ((*this).IsExplosiveHarvester as i32),
                                )
                            });
                            &mut __tmp_1
                        }),
                    )
                })
            };
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).GapRegenInterval,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"GapRegenInterval".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).GapRegenInterval = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).TeamDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"TeamDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).TeamDelay = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).CloakDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"SubmergeDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).CloakDelay = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).GameSpeedBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"GameSpeedBias".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).GameSpeedBias = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).NervousBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"BaseBias".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).NervousBias = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).ExplosionSpread,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ExpSpread".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ExplosionSpread = _arg0)
            });
            (*this).SupressRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"FireSupress".as_ptr(),
                    (*this).SupressRadius,
                )
            });
            (*this).ParaInfantryTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"ParaTech".as_ptr(),
                    (*this).ParaInfantryTechLevel,
                )
            });
            (*this).SpyPlaneTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"SpyPlaneTech".as_ptr(),
                    (*this).SpyPlaneTechLevel,
                )
            });
            (*this).SilverCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"SilverCrate".as_ptr(),
                    (*this).SilverCrate,
                )
            });
            (*this).WoodCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"WoodCrate".as_ptr(),
                    (*this).WoodCrate,
                )
            });
            (*this).WaterCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"WaterCrate".as_ptr(),
                    (*this).WaterCrate,
                )
            });
            (*this).CrateMinimum = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"CrateMinimum".as_ptr(),
                    (*this).CrateMinimum,
                )
            });
            (*this).CrateMaximum = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"CrateMaximum".as_ptr(),
                    (*this).CrateMaximum,
                )
            });
            (*this).IsScatter = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"PlayerScatter".as_ptr(),
                    ((*this).IsScatter != 0),
                )
            }) as u32);
            (*this).IsSmartDefense = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"PlayerReturnFire".as_ptr(),
                    ((*this).IsSmartDefense != 0),
                )
            }) as u32);
            (*this).IsAutoCrush = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"PlayerAutoCrush".as_ptr(),
                    ((*this).IsAutoCrush != 0),
                )
            }) as u32);
            (*this).IsNamed = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"NamedCivilians".as_ptr(),
                    ((*this).IsNamed != 0),
                )
            }) as u32);
            (*this).IsTGrowth = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"OreGrows".as_ptr(),
                    ((*this).IsTGrowth != 0),
                )
            }) as u32);
            (*this).IsTSpread = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"OreSpreads".as_ptr(),
                    ((*this).IsTSpread != 0),
                )
            }) as u32);
            (*this).IsMineAware = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"MineAware".as_ptr(),
                    ((*this).IsMineAware != 0),
                )
            }) as u32);
            (*this).IsTreeTarget = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"TreeTargeting".as_ptr(),
                    ((*this).IsTreeTarget != 0),
                )
            }) as u32);
            (*this).IsSeparate = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"SeparateAircraft".as_ptr(),
                    ((*this).IsSeparate != 0),
                )
            }) as u32);
            (*this).DropZoneRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"DropZoneRadius".as_ptr(),
                    (*this).DropZoneRadius,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).MessageDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"MessageDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).MessageDelay = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).SavourDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"SavourDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SavourDelay = _arg0)
            });
            (*this).AVMineDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"AVMineDamage".as_ptr(),
                    (*this).AVMineDamage,
                )
            });
            (*this).APMineDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"APMineDamage".as_ptr(),
                    (*this).APMineDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).BaseDefenseDelay,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"BaseDefenseDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).BaseDefenseDelay = _arg0)
            });
            (*this).SuspendPriority = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"SuspendPriority".as_ptr(),
                    (*this).SuspendPriority,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).SuspendDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"SuspendDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SuspendDelay = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).SurvivorFraction,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"SurvivorRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SurvivorFraction = _arg0)
            });
            (*this).RadarJamRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"RadarJamRadius".as_ptr(),
                    (*this).RadarJamRadius,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).ReloadRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ReloadRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ReloadRate = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).RandomAnimateTime,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"IdleActionFrequency".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).RandomAnimateTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).BuildupTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"BuildupTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).BuildupTime = _arg0)
            });
            (*this).OreDumpRate = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"OreTruckRate".as_ptr(),
                    (*this).OreDumpRate,
                )
            });
            (*this).AtomDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"AtomDamage".as_ptr(),
                    (*this).AtomDamage,
                )
            });
            (*this).BailCount = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"BailCount".as_ptr(),
                    (*this).BailCount,
                )
            });
            (*this).BallisticScatter = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"BallisticScatter".as_ptr(),
                    (*this).BallisticScatter,
                )
            });
            (*this).BridgeStrength = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"BridgeStrength".as_ptr(),
                    (*this).BridgeStrength,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).BuildSpeedBias,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"BuildSpeed".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).BuildSpeedBias = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut _arg0, 1);
                assign_unsafe!((*this).ConditionGreen = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).ConditionRed);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ConditionRed".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ConditionRed = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).ConditionYellow,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ConditionYellow".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ConditionYellow = _arg0)
            });
            (*this).CrateRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"CrateRadius".as_ptr(),
                    (*this).CrateRadius,
                )
            });
            (*this).CrushDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"Crush".as_ptr(),
                    (*this).CrushDistance,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).DamageDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"DamageDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).DamageDelay = _arg0)
            });
            (*this).GapShroudRadius = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"GapRadius".as_ptr(),
                    (*this).GapShroudRadius,
                )
            });
            (*this).GemValue = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"GemValue".as_ptr(),
                    (*this).GemValue,
                )
            });
            (*this).GoldValue = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"GoldValue".as_ptr(),
                    (*this).GoldValue,
                )
            });
            (*this).Gravity = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"Gravity".as_ptr(),
                    (*this).Gravity,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).GrowthRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"GrowthRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).GrowthRate = _arg0)
            });
            (*this).HomingScatter = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"HomingScatter".as_ptr(),
                    (*this).HomingScatter,
                )
            });
            (*this).Incoming = (unsafe {
                CCINIClass::Get_MPHType(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"Incoming".as_ptr(),
                    MPHType_MPH_IMMOBILE,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).IronCurtainDuration,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"IronCurtain".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).IronCurtainDuration = _arg0)
            });
            (*this).IsAllyReveal = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"AllyReveal".as_ptr(),
                    ((*this).IsAllyReveal != 0),
                )
            }) as u32);
            (*this).IsMCVDeploy = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"MCVUndeploy".as_ptr(),
                    ((*this).IsMCVDeploy != 0),
                )
            }) as u32);
            (*this).MaxDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"MaxDamage".as_ptr(),
                    (*this).MaxDamage,
                )
            });
            (*this).MinDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"MinDamage".as_ptr(),
                    (*this).MinDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).ProneDamageBias,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ProneDamage".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ProneDamageBias = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).QuakeDamagePercent,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"QuakeDamage".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).QuakeDamagePercent = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).QuakeChance);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"QuakeChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).QuakeChance = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).RefundPercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"RefundPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).RefundPercent = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).RepairPercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"RepairPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).RepairPercent = _arg0)
            });
            (*this).RepairStep = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"RepairStep".as_ptr(),
                    (*this).RepairStep,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).URepairPercent,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"URepairPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).URepairPercent = _arg0)
            });
            (*this).URepairStep = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"URepairStep".as_ptr(),
                    (*this).URepairStep,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).RepairRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"RepairRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).RepairRate = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).ShroudRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"ShroudRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ShroudRate = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).SpeakDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"SpeakDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SpeakDelay = _arg0)
            });
            (*this).StrayDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"Stray".as_ptr(),
                    (*this).StrayDistance,
                )
            });
            (*this).CloseEnoughDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"CloseEnough".as_ptr(),
                    (*this).CloseEnoughDistance,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).TimerWarning);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"TimerWarning".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).TimerWarning = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).MovieTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"MovieTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).MovieTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).C4Delay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"C4Delay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).C4Delay = _arg0)
            });
            (*this).ChronoTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"ChronoTechLevel".as_ptr(),
                    (*this).ChronoTechLevel,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).CrateTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"CrateRegen".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).CrateTime = _arg0)
            });
            (*this).VortexRange = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"VortexRange".as_ptr(),
                    (*this).VortexRange,
                )
            });
            (*this).VortexSpeed = ((unsafe {
                _Scale_To_256_82(
                    (unsafe {
                        CCINIClass::Get_Int(
                            &raw const (*ini),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                            c"VortexSpeed".as_ptr(),
                            ((*this).VortexSpeed as i32),
                        )
                    }),
                )
            }) as MPHType);
            (*this).VortexDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                    c"VortexDamage".as_ptr(),
                    (*this).VortexDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).VortexChance);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GENERAL_84)),
                        c"VortexChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).VortexChance = _arg0)
            });
            (unsafe {
                ChronalVortexClass::Set_Range(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_56)),
                    (((*this).VortexRange as i32) / (256)),
                )
            });
            (unsafe {
                ChronalVortexClass::Set_Speed(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_56)),
                    (*this).VortexSpeed,
                )
            });
            (unsafe {
                ChronalVortexClass::Set_Damage(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_56)),
                    (*this).VortexDamage,
                )
            });
            return (true);
        }
        return (false);
    }
}
static mut GENERAL_84: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"General".as_ptr() });
impl RulesClass {
    pub unsafe fn MPlayer(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
            )
        }) {
            (*this).MPDefaultMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"Money".as_ptr(),
                    (*this).MPDefaultMoney,
                )
            });
            (*this).MPMaxMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"MaxMoney".as_ptr(),
                    (*this).MPMaxMoney,
                )
            });
            (*this).IsMPShadowGrow = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"ShadowGrow".as_ptr(),
                    ((*this).IsMPShadowGrow != 0),
                )
            }) as u32);
            (*this).IsMPBasesOn = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"Bases".as_ptr(),
                    ((*this).IsMPBasesOn != 0),
                )
            }) as u32);
            (*this).IsMPTiberiumGrow = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"OreGrows".as_ptr(),
                    ((*this).IsMPTiberiumGrow != 0),
                )
            }) as u32);
            (*this).IsMPCrates = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"Crates".as_ptr(),
                    ((*this).IsMPCrates != 0),
                )
            }) as u32);
            (*this).IsMPCaptureTheFlag = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPLAYER_85)),
                    c"CaptureTheFlag".as_ptr(),
                    ((*this).IsMPCaptureTheFlag != 0),
                )
            }) as u32);
            return (true);
        }
        return (false);
    }
}
static mut MPLAYER_85: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"MultiplayerDefaults".as_ptr() });
impl RulesClass {
    pub unsafe fn Recharge(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).SonarTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"Sonar".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SonarTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).ChronoTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"Chrono".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ChronoTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).ParaBombTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"ParaBomb".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ParaBombTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).ParaInfantryTime,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"Paratrooper".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).ParaInfantryTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).SpyTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"SpyPlane".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).SpyTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).IronCurtainTime,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"IronCurtain".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).IronCurtainTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).GPSTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"GPS".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).GPSTime = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).NukeTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECHARGE_86)),
                        c"Nuke".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).NukeTime = _arg0)
            });
            return (true);
        }
        return (false);
    }
}
static mut RECHARGE_86: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Recharge".as_ptr() });
impl RulesClass {
    pub unsafe fn Heap_Maximums(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
            )
        }) {
            (*this).MaxPlayers = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Players".as_ptr(),
                    (*this).MaxPlayers,
                )
            });
            (*this).AircraftMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Aircraft".as_ptr(),
                    (*this).AircraftMax,
                )
            });
            (*this).AnimMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Anim".as_ptr(),
                    (*this).AnimMax,
                )
            });
            (*this).BuildingMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Building".as_ptr(),
                    (*this).BuildingMax,
                )
            });
            (*this).BulletMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Bullet".as_ptr(),
                    (*this).BulletMax,
                )
            });
            (*this).FactoryMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Factory".as_ptr(),
                    (*this).FactoryMax,
                )
            });
            (*this).InfantryMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Infantry".as_ptr(),
                    (*this).InfantryMax,
                )
            });
            (*this).OverlayMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Overlay".as_ptr(),
                    (*this).OverlayMax,
                )
            });
            (*this).SmudgeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Smudge".as_ptr(),
                    (*this).SmudgeMax,
                )
            });
            (*this).TeamMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Team".as_ptr(),
                    (*this).TeamMax,
                )
            });
            (*this).TeamTypeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"TeamType".as_ptr(),
                    (*this).TeamTypeMax,
                )
            });
            (*this).TemplateMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Template".as_ptr(),
                    (*this).TemplateMax,
                )
            });
            (*this).TerrainMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Terrain".as_ptr(),
                    (*this).TerrainMax,
                )
            });
            (*this).TriggerMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Trigger".as_ptr(),
                    (*this).TriggerMax,
                )
            });
            (*this).UnitMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Unit".as_ptr(),
                    (*this).UnitMax,
                )
            });
            (*this).VesselMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Vessel".as_ptr(),
                    (*this).VesselMax,
                )
            });
            (*this).ProjectileMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Projectile".as_ptr(),
                    (*this).ProjectileMax,
                )
            });
            (*this).WeaponMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Weapon".as_ptr(),
                    (*this).WeaponMax,
                )
            });
            (*this).WarheadMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"Warhead".as_ptr(),
                    (*this).WarheadMax,
                )
            });
            (*this).TrigTypeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAXIMUMS_87)),
                    c"TrigType".as_ptr(),
                    (*this).TrigTypeMax,
                )
            });
        }
        (*this).AnimMax = (if (((*this).AnimMax) > (200)) {
            ((*this).AnimMax)
        } else {
            (200)
        });
        (unsafe {
            Warheads_Heap::Set_Heap(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_44)),
                (*this).WarheadMax,
            )
        });
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"SA".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"HE".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"AP".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"Fire".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"HollowPoint".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"Super".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"Organic".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(<WarheadTypeClass>::zero_init()));
            WarheadTypeClass::construct_1(__p, c"Nuke".as_ptr());
            __p
        };
        (unsafe {
            Weapons_Heap::Set_Heap(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_45)),
                (*this).WeaponMax,
            )
        });
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Colt45".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"ZSU-23".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Vulcan".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Maverick".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Camera".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"FireballLauncher".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Sniper".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"ChainGun".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Pistol".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"M1Carbine".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Dragon".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Hellfire".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Grenade".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"75mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"90mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"105mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"120mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"TurretGun".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"MammothTusk".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"155mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"M60mg".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Napalm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"TeslaZap".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Nike".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"8Inch".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Stinger".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"TorpTube".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"2Inch".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"DepthCharge".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"ParaBomb".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"DogJaw".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Heal".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"SCUD".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"Flamer".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(<WeaponTypeClass>::zero_init()));
            WeaponTypeClass::construct_1(__p, c"RedEye".as_ptr());
            __p
        };
        return (true);
    }
}
static mut MAXIMUMS_87: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Maximums".as_ptr() });
impl RulesClass {
    pub unsafe fn AI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).AttackInterval,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"AttackInterval".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AttackInterval = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).AttackDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"AttackDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AttackDelay = _arg0)
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).PatrolTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"PatrolScan".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).PatrolTime = _arg0)
            });
            (*this).RepairThreshhold = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"CreditReserve".as_ptr(),
                    (*this).RepairThreshhold,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).PathDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"PathDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).PathDelay = _arg0)
            });
            (*this).TiberiumShortScan = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"OreNearScan".as_ptr(),
                    (*this).TiberiumShortScan,
                )
            });
            (*this).TiberiumLongScan = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"OreFarScan".as_ptr(),
                    (*this).TiberiumLongScan,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).AutocreateTime,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"AutocreateTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AutocreateTime = _arg0)
            });
            (*this).InfantryReserve = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"InfantryReserve".as_ptr(),
                    (*this).InfantryReserve,
                )
            });
            (*this).InfantryBaseMult = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"InfantryBaseMult".as_ptr(),
                    (*this).InfantryBaseMult,
                )
            });
            (*this).PowerSurplus = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"PowerSurplus".as_ptr(),
                    (*this).PowerSurplus,
                )
            });
            (*this).BaseSizeAdd = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"BaseSizeAdd".as_ptr(),
                    (*this).BaseSizeAdd,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).RefineryRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"RefineryRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).RefineryRatio = _arg0)
            });
            (*this).RefineryLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"RefineryLimit".as_ptr(),
                    (*this).RefineryLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).BarracksRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"BarracksRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).BarracksRatio = _arg0)
            });
            (*this).BarracksLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"BarracksLimit".as_ptr(),
                    (*this).BarracksLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).WarRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"WarRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).WarRatio = _arg0)
            });
            (*this).WarLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"WarLimit".as_ptr(),
                    (*this).WarLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).DefenseRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"DefenseRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).DefenseRatio = _arg0)
            });
            (*this).DefenseLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"DefenseLimit".as_ptr(),
                    (*this).DefenseLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).AARatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"AARatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AARatio = _arg0)
            });
            (*this).AALimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"AALimit".as_ptr(),
                    (*this).AALimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).TeslaRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"TeslaRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).TeslaRatio = _arg0)
            });
            (*this).TeslaLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"TeslaLimit".as_ptr(),
                    (*this).TeslaLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).HelipadRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"HelipadRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).HelipadRatio = _arg0)
            });
            (*this).HelipadLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"HelipadLimit".as_ptr(),
                    (*this).HelipadLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).AirstripRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"AirstripRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AirstripRatio = _arg0)
            });
            (*this).AirstripLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"AirstripLimit".as_ptr(),
                    (*this).AirstripLimit,
                )
            });
            (*this).IsCompEasyBonus = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"CompEasyBonus".as_ptr(),
                    (*this).IsCompEasyBonus,
                )
            });
            (*this).IsComputerParanoid = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                    c"Paranoid".as_ptr(),
                    (*this).IsComputerParanoid,
                )
            });
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(
                        &raw mut _defvalue,
                        &(*this).PowerEmergencyFraction,
                    );
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AI_88)),
                        c"PowerEmergency".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).PowerEmergencyFraction = _arg0)
            });
            return (true);
        }
        return (false);
    }
}
static mut AI_88: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"AI".as_ptr() });
impl RulesClass {
    pub unsafe fn Powerups(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut POWERUPS_89)),
            )
        }) {
            {
                let mut crate_: CrateType = CrateType_CRATE_FIRST;
                'loop_: while ((crate_ as i32) < (CrateType_CRATE_COUNT as i32)) {
                    'for_body: {
                        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                        if ((unsafe {
                            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                            CCINIClass::Get_String(
                                &raw const (*ini),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut POWERUPS_89)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateNames_59))
                                    [(crate_) as usize],
                                c"0,NONE".as_ptr(),
                                _buffer,
                                _size,
                            )
                        }) != 0)
                        {
                            let mut token: *mut libc::c_char =
                                (unsafe { strtok_90(buffer.as_mut_ptr(), c",".as_ptr()) });
                            if !(token).is_null() {
                                (unsafe { strtrim_81(token) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateShares_60))
                                    [(crate_) as usize] =
                                    (unsafe { atoi_32((token).cast_const()) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) });
                            if !(token).is_null() {
                                (unsafe { strtrim_81(token) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateAnims_61))
                                    [(crate_) as usize] =
                                    (unsafe { Anim_From_Name_79((token).cast_const()) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) });
                            if !((token).is_null()) {
                                if !((libc::strpbrk(token, c".%".as_ptr())).is_null()) {
                                    {
                                        let mut __tmp_2: fixed = <fixed>::zero_init();
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CrateData_58,
                                        ))[(crate_) as usize] = (unsafe {
                                            fixed::operator_mul_16(
                                                &(*{
                                                    fixed::construct_4(
                                                        &raw mut __tmp_2,
                                                        (token).cast_const(),
                                                    );
                                                    &mut __tmp_2
                                                }),
                                                256,
                                            )
                                        })
                                    };
                                } else {
                                    (unsafe { strtrim_81(token) });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CrateData_58,
                                    ))[(crate_) as usize] =
                                        (unsafe { atoi_32((token).cast_const()) });
                                }
                            }
                        }
                    }
                    (unsafe {
                        let _n: *mut CrateType = &mut crate_;
                        operator_post_inc_38(_n, 0)
                    });
                }
            }
            return (true);
        }
        return (false);
    }
}
static mut POWERUPS_89: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Powerups".as_ptr() });
impl RulesClass {
    pub unsafe fn Land_Types(this: *mut Self, ini: *mut CCINIClass) -> bool {
        {
            let mut land: LandType = LandType_LAND_FIRST;
            'loop_: while ((land as i32) < (LandType_LAND_COUNT as i32)) {
                'for_body: {
                    let mut gptr: *mut GroundType =
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_53))
                            [(land) as usize] as *mut GroundType);
                    if (unsafe {
                        CCINIClass::Is_Present_1(
                            &raw const (*ini),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                [(land) as usize],
                        )
                    }) {
                        (unsafe {
                            let mut _arg0: fixed = <fixed>::zero_init();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                        [(land) as usize],
                                    c"Foot".as_ptr(),
                                    1,
                                )
                            });
                            assign_unsafe!((*gptr).Cost[(SpeedType_SPEED_FOOT) as usize] = _arg0)
                        });
                        (unsafe {
                            let mut _arg0: fixed = <fixed>::zero_init();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                        [(land) as usize],
                                    c"Track".as_ptr(),
                                    1,
                                )
                            });
                            assign_unsafe!((*gptr).Cost[(SpeedType_SPEED_TRACK) as usize] = _arg0)
                        });
                        (unsafe {
                            let mut _arg0: fixed = <fixed>::zero_init();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                        [(land) as usize],
                                    c"Wheel".as_ptr(),
                                    1,
                                )
                            });
                            assign_unsafe!((*gptr).Cost[(SpeedType_SPEED_WHEEL) as usize] = _arg0)
                        });
                        (unsafe {
                            let mut _arg0: fixed = <fixed>::zero_init();
                            fixed::construct_1(&raw mut _arg0, 1);
                            assign_unsafe!((*gptr).Cost[(SpeedType_SPEED_WINGED) as usize] = _arg0)
                        });
                        (unsafe {
                            let mut _arg0: fixed = <fixed>::zero_init();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                        [(land) as usize],
                                    c"Float".as_ptr(),
                                    1,
                                )
                            });
                            assign_unsafe!((*gptr).Cost[(SpeedType_SPEED_FLOAT) as usize] = _arg0)
                        });
                        (*gptr).Build = (unsafe {
                            CCINIClass::Get_Bool(
                                &raw const (*ini),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _lands_91))
                                    [(land) as usize],
                                c"Buildable".as_ptr(),
                                false,
                            )
                        });
                    }
                }
                (unsafe {
                    let _n: *mut LandType = &mut land;
                    operator_post_inc_39(_n, 0)
                });
            }
        }
        return (true);
    }
}
static mut _lands_91: std::cell::LazyCell<[*const libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Clear".as_ptr(),
            c"Road".as_ptr(),
            c"Water".as_ptr(),
            c"Rock".as_ptr(),
            c"Wall".as_ptr(),
            c"Ore".as_ptr(),
            c"Beach".as_ptr(),
            c"Rough".as_ptr(),
            c"River".as_ptr(),
        ]
    });
impl RulesClass {
    pub unsafe fn Themes(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut THEMECONTROL_92)),
            )
        }) {
            {
                let mut theme: ThemeType = ThemeType_THEME_FIRST;
                'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                    'for_body: {
                        if (unsafe {
                            CCINIClass::Is_Present_2(
                                &raw const (*ini),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut THEMECONTROL_92)),
                                (unsafe {
                                    ThemeClass::Base_Name(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Theme_55,
                                        )),
                                        theme,
                                    )
                                }),
                            )
                        }) {
                            let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                            let mut scen: i32 = 1;
                            let mut owners: i32 = (((((((((((1_i64)
                                << (HousesType_HOUSE_ENGLAND as i32))
                                | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                                | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                                | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                                | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                                | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                                | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                                | ((((1_i64) << (HousesType_HOUSE_USSR as i32))
                                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
                                | (((((((((((1_i64) << (HousesType_HOUSE_NEUTRAL as i32))
                                    | ((1_i64) << (HousesType_HOUSE_JP as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI1 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI2 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI3 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI4 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI5 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI6 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI7 as i32)))
                                    | ((1_i64) << (HousesType_HOUSE_MULTI8 as i32))))
                                as i32);
                            (unsafe {
                                let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                CCINIClass::Get_String(
                                    &raw const (*ini),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut THEMECONTROL_92,
                                    )),
                                    (unsafe {
                                        ThemeClass::Base_Name(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Theme_55,
                                            )),
                                            theme,
                                        )
                                    }),
                                    c"".as_ptr(),
                                    _buffer,
                                    _size,
                                )
                            });
                            let mut token: *const libc::c_char =
                                (unsafe { strtok_90(buffer.as_mut_ptr(), c",".as_ptr()) })
                                    .cast_const();
                            if !((token).is_null()) {
                                scen = (unsafe { atoi_32(token) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const();
                            if !((token).is_null()) {
                                owners = (unsafe { Owner_From_Name_80(token) });
                            }
                            (unsafe {
                                ThemeClass::Set_Theme_Data(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_55,
                                    )),
                                    theme,
                                    scen,
                                    owners,
                                )
                            });
                        }
                    }
                    (unsafe {
                        let _n: *mut ThemeType = &mut theme;
                        operator_post_inc_40(_n, 0)
                    });
                }
            }
            return (true);
        }
        return (false);
    }
}
static mut THEMECONTROL_92: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"ThemeControl".as_ptr() });
impl RulesClass {
    pub unsafe fn IQ(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
            )
        }) {
            (*this).MaxIQ = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"MaxIQLevels".as_ptr(),
                    (*this).MaxIQ,
                )
            });
            (*this).IQSuperWeapons = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"SuperWeapons".as_ptr(),
                    (*this).IQSuperWeapons,
                )
            });
            (*this).IQProduction = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"Production".as_ptr(),
                    (*this).IQProduction,
                )
            });
            (*this).IQGuardArea = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"GuardArea".as_ptr(),
                    (*this).IQGuardArea,
                )
            });
            (*this).IQRepairSell = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"RepairSell".as_ptr(),
                    (*this).IQRepairSell,
                )
            });
            (*this).IQCrush = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"AutoCrush".as_ptr(),
                    (*this).IQCrush,
                )
            });
            (*this).IQScatter = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"Scatter".as_ptr(),
                    (*this).IQScatter,
                )
            });
            (*this).IQContentScan = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"ContentScan".as_ptr(),
                    (*this).IQContentScan,
                )
            });
            (*this).IQAircraft = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"Aircraft".as_ptr(),
                    (*this).IQAircraft,
                )
            });
            (*this).IQHarvester = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"Harvester".as_ptr(),
                    (*this).IQHarvester,
                )
            });
            (*this).IQSellBack = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IQCONTROL_93)),
                    c"SellBack".as_ptr(),
                    (*this).IQSellBack,
                )
            });
            return (true);
        }
        return (false);
    }
}
static mut IQCONTROL_93: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"IQ".as_ptr() });
impl RulesClass {
    pub unsafe fn Objects(this: *mut Self, ini: *mut CCINIClass) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    Warheads_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_44)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        WarheadTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                Warheads_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Warheads_44,
                                    )),
                                    index,
                                )
                            })),
                            ini,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        {
            let mut proj: i32 = 0;
            'loop_: while ((proj)
                < (unsafe {
                    BulletTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_46)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BulletTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                BulletTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BulletTypes_46,
                                    )),
                                    proj,
                                )
                            })),
                            ini,
                        )
                    });
                }
                proj.postfix_inc();
            }
        }
        {
            let mut windex: i32 = 0;
            'loop_: while ((windex)
                < (unsafe {
                    Weapons_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_45)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        WeaponTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                Weapons_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Weapons_45,
                                    )),
                                    windex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                windex.postfix_inc();
            }
        }
        {
            let mut uindex: i32 = 0;
            'loop_: while ((uindex)
                < (unsafe {
                    UnitTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_47)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        UnitTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                UnitTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut UnitTypes_47,
                                    )),
                                    uindex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                uindex.postfix_inc();
            }
        }
        {
            let mut iindex: i32 = 0;
            'loop_: while ((iindex)
                < (unsafe {
                    InfantryTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut InfantryTypes_48,
                        )),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        InfantryTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                InfantryTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut InfantryTypes_48,
                                    )),
                                    iindex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                iindex.postfix_inc();
            }
        }
        {
            let mut vindex: i32 = 0;
            'loop_: while ((vindex)
                < (unsafe {
                    VesselTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut VesselTypes_49)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        VesselTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                VesselTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut VesselTypes_49,
                                    )),
                                    vindex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                vindex.postfix_inc();
            }
        }
        {
            let mut aindex: i32 = 0;
            'loop_: while ((aindex)
                < (unsafe {
                    AircraftTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut AircraftTypes_50,
                        )),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AircraftTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                AircraftTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut AircraftTypes_50,
                                    )),
                                    aindex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                aindex.postfix_inc();
            }
        }
        {
            let mut bindex: i32 = 0;
            'loop_: while ((bindex)
                < (unsafe {
                    BuildingTypes_Heap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut BuildingTypes_51,
                        )),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BuildingTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                BuildingTypes_Heap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut BuildingTypes_51,
                                    )),
                                    bindex,
                                )
                            })),
                            ini,
                        )
                    });
                }
                bindex.postfix_inc();
            }
        }
        {
            let mut house: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        HouseTypeClass::Read_INI(
                            &raw mut (*(unsafe { HouseTypeClass::As_Reference(house) })),
                            ini,
                        )
                    });
                }
                (unsafe {
                    let _ht: *mut HousesType = &mut house;
                    operator_post_inc_37(_ht, 0)
                });
            }
        }
        {
            let mut mission: MissionType = MissionType_MISSION_FIRST;
            'loop_: while ((mission as i32) < (MissionType_MISSION_COUNT as i32)) {
                'for_body: {
                    let mut miss: *mut MissionControlClass =
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_54))
                            [(mission) as usize]
                            as *mut MissionControlClass);
                    (*miss).Mission = mission;
                    (unsafe { MissionControlClass::Read_INI(&raw mut (*miss), ini) });
                }
                (unsafe {
                    let _n: *mut MissionType = &mut mission;
                    operator_post_inc_41(_n, 0)
                });
            }
        }
        return (true);
    }
}
impl RulesClass {
    pub unsafe fn Difficulty(this: *mut Self, ini: *mut CCINIClass) -> bool {
        return (true);
    }
}
pub unsafe fn Is_MCV_Deploy_94() -> bool {
    return (if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).UseMCVDeploy {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_57)).IsMCVDeploy as i32)
    } else {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_52)).IsMCVDeploy as i32)
    } != 0);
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
    std::cell::LazyCell::force(&*&raw const StubINI_62);
    std::cell::LazyCell::force(&*&raw const StubINICount_63);
    std::cell::LazyCell::force(&*&raw const StubRecord_43);
    std::cell::LazyCell::force(&*&raw const Warheads_44);
    std::cell::LazyCell::force(&*&raw const Weapons_45);
    std::cell::LazyCell::force(&*&raw const BulletTypes_46);
    std::cell::LazyCell::force(&*&raw const UnitTypes_47);
    std::cell::LazyCell::force(&*&raw const InfantryTypes_48);
    std::cell::LazyCell::force(&*&raw const VesselTypes_49);
    std::cell::LazyCell::force(&*&raw const AircraftTypes_50);
    std::cell::LazyCell::force(&*&raw const BuildingTypes_51);
    std::cell::LazyCell::force(&*&raw const Ground_53);
    std::cell::LazyCell::force(&*&raw const MissionControl_54);
    std::cell::LazyCell::force(&*&raw const Theme_55);
    std::cell::LazyCell::force(&*&raw const ChronalVortex_56);
    std::cell::LazyCell::force(&*&raw const Special_57);
    std::cell::LazyCell::force(&*&raw const Rule_52);
    std::cell::LazyCell::force(&*&raw const CrateData_58);
    std::cell::LazyCell::force(&*&raw const CrateNames_59);
    std::cell::LazyCell::force(&*&raw const CrateShares_60);
    std::cell::LazyCell::force(&*&raw const CrateAnims_61);
}
